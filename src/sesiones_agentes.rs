//! Preparación neutral de las instrucciones que MMCelt entrega a un agente externo.
//!
//! Este módulo no abre procesos ni escribe expedientes. Su única responsabilidad es reunir las
//! fuentes autorizadas y componer un prompt visible y reproducible antes del lanzamiento.

use crate::conectores::IdAgente;
use crate::configuracion_agente_proyecto::EstadoFuenteNativa;
use crate::error::MotivoSesionInvalida;
use crate::error::{AppError, AppResult, CampoEntrada, MotivoEntradaInvalida, OperacionDeFormato};
use crate::proyecto_trabajo::ContextoProyecto;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(crate) use crate::configuracion_agente_proyecto::NOMBRES_FUENTES_NATIVAS;
use uuid::Uuid;

/// Dónde y con qué nombres queda cada envío a un agente en la carpeta visible para la persona.
pub(crate) mod carpeta_del_envio;
/// Historial de encargos legible para la persona y cierre del expediente cuando el agente termina.
pub(crate) mod historial_de_encargos;

/// Ruta portable de las instrucciones comunes que el usuario decide compartir con todo agente.
pub const RUTA_REGLAS_COMUNES: &str =
    crate::proyecto_trabajo::carpeta_de_control!("instrucciones-agente.md");

/// Tamaño máximo de cada bloque que puede escribir directamente la persona.
pub const BYTES_MAXIMOS_BLOQUE_EDITABLE: usize = 65_536;
/// Tamaño máximo de la cadena completa antes de crear un expediente o abrir un proceso.
pub const BYTES_MAXIMOS_PROMPT: usize = 16 * 1024 * 1024;

/// Archivo de instrucciones propio de un producto detectado en la raíz del proyecto.
///
/// Estas fuentes se presentan en la vista previa para que el usuario conozca las reglas que cada
/// herramienta puede descubrir por su cuenta. MMCelt no las incorpora al prompt común sin una
/// decisión expresa, porque sus ámbitos y precedencias no son equivalentes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FuenteInstrucciones {
    /// Nombre canónico del archivo nativo.
    pub nombre: &'static str,
    /// Ruta absoluta validada dentro del proyecto.
    pub ruta: PathBuf,
    /// Contenido disponible para la vista previa.
    pub contenido: String,
    /// Indica si el usuario decidió incorporarlo al prompt común.
    pub incorporada: bool,
    /// Resultado de compararlo con la última versión aceptada por la persona.
    pub estado: EstadoFuenteNativa,
    /// Versión aceptada anterior, disponible para comparar cuando el archivo cambia.
    pub contenido_anterior: Option<String>,
}

/// Contenido editable de una sesión antes de abrir la consola del agente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BorradorSesion {
    /// Producto que recibirá el prompt, sin inferir reglas por su nombre visible.
    pub agente: IdAgente,
    /// Contrato compartido para devolver trabajo a MMCelt mediante MCP.
    pub contrato_mmcelt: String,
    /// Reglas comunes y portables del proyecto.
    pub reglas_proyecto: String,
    /// Representación del mapa que el usuario está enviando.
    pub contexto_mapa: String,
    /// Petición concreta para esta ejecución.
    pub encargo: String,
    /// Fuentes nativas mostradas aparte y no incorporadas silenciosamente.
    pub fuentes_nativas: Vec<FuenteInstrucciones>,
    /// Cabeceras del encargo, ya en el idioma del documento.
    pub cabeceras: CabecerasDelEncargo,
}

/// Cabeceras de los bloques del encargo de una sesión, ya traducidas.
///
/// Este módulo no elige idioma: las entrega `cabeceras_del_encargo`, en el catálogo de textos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CabecerasDelEncargo {
    /// Cabecera del contrato MMCelt.
    pub contrato: &'static str,
    /// Orden de precedencia entre los bloques.
    pub precedencia: &'static str,
    /// Cabecera de las reglas comunes del proyecto.
    pub reglas: &'static str,
    /// Cabecera del contexto del mapa.
    pub contexto: &'static str,
    /// Cabecera del encargo de la sesión.
    pub encargo: &'static str,
    /// Cabecera de cada fuente nativa aceptada; le sigue su nombre.
    pub fuente_nativa: &'static str,
}

/// Huella SHA-256 del texto exacto que se mostró antes de confirmar una sesión.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HuellaPrompt([u8; 32]);

impl HuellaPrompt {
    /// Devuelve los 32 bytes de la huella para compararlos o persistirlos sin reformatearlos.
    pub fn bytes(self) -> [u8; 32] {
        self.0
    }
}

/// Resultado inmutable del único compositor de prompts de sesión.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptSesionCompuesto {
    agente: IdAgente,
    contrato: String,
    reglas_proyecto: String,
    contexto_mapa: String,
    encargo: String,
    texto: String,
    huella: HuellaPrompt,
    fuentes_nativas: Vec<FuenteInstrucciones>,
}

/// Instantánea que demuestra qué se revisó y qué estado debía seguir vigente al lanzarlo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmacionSesion {
    /// Prompt inmutable que se mostrará, persistirá y entregará sin recomponerlo.
    pub prompt: PromptSesionCompuesto,
    /// Revisión del mapa con la que se generó su contexto.
    pub revision_mapa: crate::model::RevisionProyecto,
    /// Huella de las reglas portables observadas al preparar la vista.
    pub huella_reglas: [u8; 32],
    /// Huella del encargo exacto confirmado.
    pub huella_encargo: [u8; 32],
    /// Huellas de todas las fuentes nativas detectadas, indexadas por nombre.
    pub huellas_fuentes: BTreeMap<String, [u8; 32]>,
}

impl ConfirmacionSesion {
    /// Cierra una vista validada junto con las identidades de sus entradas cambiantes.
    pub fn nueva(
        prompt: PromptSesionCompuesto,
        revision_mapa: crate::model::RevisionProyecto,
        reglas: &str,
        encargo: &str,
        fuentes: &[FuenteInstrucciones],
    ) -> Self {
        Self {
            prompt,
            revision_mapa,
            huella_reglas: huella_texto(reglas),
            huella_encargo: huella_texto(encargo),
            huellas_fuentes: huellas_de_fuentes(fuentes),
        }
    }

    /// Comprueba que ninguna entrada cambió desde que la persona revisó la vista.
    ///
    /// # Errores
    ///
    /// Devuelve [`AppError::ConfirmacionCaducada`] ante la primera diferencia.
    #[cfg(test)]
    pub fn validar(
        &self,
        revision_mapa: crate::model::RevisionProyecto,
        reglas: &str,
        encargo: &str,
        fuentes: &[FuenteInstrucciones],
    ) -> AppResult<()> {
        self.validar_el_mapa_y_el_encargo(revision_mapa, encargo)?;
        self.validar_las_instrucciones(reglas, fuentes)
    }

    /// Comprueba lo que está en memoria: que no cambiaron ni el mapa ni el encargo.
    ///
    /// # Errores
    ///
    /// Devuelve [`AppError::ConfirmacionCaducada`] si alguno cambió.
    pub fn validar_el_mapa_y_el_encargo(
        &self,
        revision_mapa: crate::model::RevisionProyecto,
        encargo: &str,
    ) -> AppResult<()> {
        if self.revision_mapa != revision_mapa || self.huella_encargo != huella_texto(encargo) {
            return Err(AppError::ConfirmacionCaducada);
        }
        Ok(())
    }

    /// Comprueba lo que está en el disco: que no cambiaron las reglas ni las fuentes nativas.
    ///
    /// # Errores
    ///
    /// Devuelve [`AppError::ConfirmacionCaducada`] si alguna cambió.
    pub fn validar_las_instrucciones(
        &self,
        reglas: &str,
        fuentes: &[FuenteInstrucciones],
    ) -> AppResult<()> {
        if self.huella_reglas != huella_texto(reglas)
            || self.huellas_fuentes != huellas_de_fuentes(fuentes)
        {
            return Err(AppError::ConfirmacionCaducada);
        }
        Ok(())
    }
}

/// Calcula una huella SHA-256 estable sobre los bytes UTF-8 visibles.
fn huella_texto(texto: &str) -> [u8; 32] {
    Sha256::digest(texto.as_bytes()).into()
}

/// Identifica el conjunto completo de fuentes, incluida una adición o eliminación.
fn huellas_de_fuentes(fuentes: &[FuenteInstrucciones]) -> BTreeMap<String, [u8; 32]> {
    fuentes
        .iter()
        .map(|fuente| (fuente.nombre.to_string(), huella_texto(&fuente.contenido)))
        .collect()
}

impl PromptSesionCompuesto {
    /// Devuelve el producto para el que se confirmó esta composición.
    pub fn agente(&self) -> IdAgente {
        self.agente
    }

    /// Devuelve el contrato protegido que se incluyó en la composición.
    pub fn contrato(&self) -> &str {
        &self.contrato
    }

    /// Devuelve las reglas del proyecto, incluidas las fuentes aceptadas.
    pub fn reglas_proyecto(&self) -> &str {
        &self.reglas_proyecto
    }

    /// Devuelve la representación protegida del mapa.
    pub fn contexto_mapa(&self) -> &str {
        &self.contexto_mapa
    }

    /// Devuelve el único encargo de esta sesión.
    pub fn encargo(&self) -> &str {
        &self.encargo
    }

    /// Devuelve la cadena exacta que ve el agente y que se guarda en las instrucciones completas
    /// del envío.
    pub fn texto(&self) -> &str {
        &self.texto
    }

    /// Devuelve la huella SHA-256 calculada sobre [`Self::texto`].
    pub fn huella(&self) -> HuellaPrompt {
        self.huella
    }
}

/// Valida y compone una sola representación inmutable de los cuatro bloques de la sesión.
///
/// # Errores
///
/// Rechaza controles invisibles, bloques editables de más de 65.536 bytes y una composición final
/// superior a 16 MiB. Ningún llamador debe reconstruir la cadena por su cuenta.
pub fn componer_prompt_validado(borrador: &BorradorSesion) -> AppResult<PromptSesionCompuesto> {
    validar_bloque_editable(
        CampoEntrada::Reglas,
        "reglas del proyecto",
        &borrador.reglas_proyecto,
    )?;
    validar_bloque_editable(CampoEntrada::Encargo, "encargo", &borrador.encargo)?;
    validar_sin_controles(CampoEntrada::ContratoMmcelt, &borrador.contrato_mmcelt)?;
    validar_sin_controles(CampoEntrada::Contexto, &borrador.contexto_mapa)?;

    let mut reglas_proyecto = borrador.reglas_proyecto.clone();
    for fuente in borrador
        .fuentes_nativas
        .iter()
        .filter(|fuente| fuente.incorporada)
    {
        validar_sin_controles(CampoEntrada::FuenteNativa, &fuente.contenido)?;
        reglas_proyecto.push_str(borrador.cabeceras.fuente_nativa);
        reglas_proyecto.push_str(fuente.nombre);
        reglas_proyecto.push_str("\n\n");
        reglas_proyecto.push_str(&fuente.contenido);
    }

    // El encargo manda sobre las reglas: las reglas dicen cómo trabajar y el encargo, qué hacer.
    // Va al final para que el agente lo lea el último.
    let cabeceras = &borrador.cabeceras;
    let mut texto = String::new();
    texto.push_str(cabeceras.contrato);
    texto.push_str(cabeceras.precedencia);
    texto.push_str(&borrador.contrato_mmcelt);
    // Sin reglas no hay cabecera: un título seguido de nada hace creer al agente que falta
    // algo o que las reglas se perdieron por el camino.
    if !reglas_proyecto.trim().is_empty() {
        texto.push_str(cabeceras.reglas);
        texto.push_str(&reglas_proyecto);
    }
    texto.push_str(cabeceras.contexto);
    texto.push_str(&borrador.contexto_mapa);
    texto.push_str(cabeceras.encargo);
    texto.push_str(&borrador.encargo);
    if texto.len() > BYTES_MAXIMOS_PROMPT {
        return Err(AppError::EntradaDemasiadoGrande {
            origen: "prompt de sesión".to_string(),
            limite: BYTES_MAXIMOS_PROMPT as u64,
        });
    }
    let huella = HuellaPrompt(Sha256::digest(texto.as_bytes()).into());

    Ok(PromptSesionCompuesto {
        agente: borrador.agente,
        contrato: borrador.contrato_mmcelt.clone(),
        reglas_proyecto,
        contexto_mapa: borrador.contexto_mapa.clone(),
        encargo: borrador.encargo.clone(),
        texto,
        huella,
        fuentes_nativas: borrador.fuentes_nativas.clone(),
    })
}

/// Comprueba tamaño y controles de un campo que la persona puede editar.
fn validar_bloque_editable(
    campo: CampoEntrada,
    nombre_origen: &'static str,
    contenido: &str,
) -> AppResult<()> {
    if contenido.len() > BYTES_MAXIMOS_BLOQUE_EDITABLE {
        return Err(AppError::EntradaDemasiadoGrande {
            origen: nombre_origen.to_string(),
            limite: BYTES_MAXIMOS_BLOQUE_EDITABLE as u64,
        });
    }
    validar_sin_controles(campo, contenido)
}

/// Rechaza controles distintos del salto de línea y el tabulador, que sí forman parte del texto.
fn validar_sin_controles(campo: CampoEntrada, contenido: &str) -> AppResult<()> {
    if contenido
        .chars()
        .any(|caracter| caracter.is_control() && caracter != '\n' && caracter != '\t')
    {
        return Err(AppError::EntradaInvalida {
            campo,
            motivo: MotivoEntradaInvalida::CaracteresDeControlInvisibles,
        });
    }
    Ok(())
}

/// Lee las reglas comunes de la ubicación portable del proyecto.
///
/// La ausencia del archivo representa un perfil común todavía vacío. Cualquier otro fallo de
/// lectura se propaga con su ruta, y un enlace que salga de la raíz se rechaza antes de leerlo.
///
/// # Errores
///
/// Devuelve un error si la ruta resuelve fuera del proyecto o si el archivo existe pero no se
/// puede leer como texto UTF-8.
pub fn cargar_reglas_comunes(contexto: &ContextoProyecto) -> AppResult<String> {
    let ruta = contexto.resolver_relativa(Path::new(RUTA_REGLAS_COMUNES))?;
    if !ruta.exists() {
        return Ok(String::new());
    }
    std::fs::read_to_string(&ruta).map_err(|error| AppError::lectura(&ruta, error))
}

/// Guarda las reglas comunes dentro de la carpeta portable mediante reemplazo atómico.
///
/// # Errores
///
/// Devuelve un error si el destino sale del proyecto o no se puede crear ni escribir.
///
/// # Efectos secundarios
///
/// Crea `.mmcelt` cuando aún no existe y reemplaza `instrucciones-agente.md` atómicamente.
pub fn guardar_reglas_comunes(contexto: &ContextoProyecto, contenido: &str) -> AppResult<()> {
    let ruta = contexto.resolver_relativa(Path::new(RUTA_REGLAS_COMUNES))?;
    let carpeta = ruta.parent().ok_or(AppError::RutaFueraDelProyecto)?;
    std::fs::create_dir_all(carpeta).map_err(|error| AppError::escritura(carpeta, error))?;
    crate::storage::escribir_de_forma_atomica(&ruta, contenido.as_bytes())
}

/// Detecta los archivos de instrucciones propios de los agentes en la raíz autorizada.
///
/// Solo reconoce nombres concretos y no recorre subcarpetas. Cada ruta pasa por el límite
/// canónico de [`ContextoProyecto`] antes de tocar el archivo, incluida la resolución de enlaces.
///
/// # Errores
///
/// Devuelve un error si una ruta nativa escapa del proyecto o si un archivo detectado no se puede
/// leer como texto UTF-8.
pub fn detectar_fuentes_nativas(
    contexto: &ContextoProyecto,
) -> AppResult<Vec<FuenteInstrucciones>> {
    let configuracion = crate::configuracion_agente_proyecto::cargar_configuracion(contexto)?;
    let mut fuentes = Vec::new();
    for nombre in NOMBRES_FUENTES_NATIVAS {
        let ruta = contexto.resolver_relativa(Path::new(nombre))?;
        if !ruta.exists() {
            continue;
        }
        let contenido =
            std::fs::read_to_string(&ruta).map_err(|error| AppError::lectura(&ruta, error))?;
        let (estado, incorporada, contenido_anterior) =
            crate::configuracion_agente_proyecto::evaluar_fuente(
                &configuracion,
                nombre,
                &contenido,
            );
        fuentes.push(FuenteInstrucciones {
            nombre,
            ruta,
            contenido,
            incorporada,
            estado,
            contenido_anterior,
        });
    }
    Ok(fuentes)
}

/// Versión inicial del contrato JSON de los expedientes de sesión.
const VERSION_FORMATO_SESION: u32 = 1;

/// Estado durable del intento de lanzamiento de una consola externa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EstadoLanzamiento {
    /// El prompt está persistido, pero todavía no se ha abierto la consola.
    Preparado,
    /// El sistema operativo confirmó la creación del proceso.
    Iniciado,
    /// La apertura de la consola devolvió un error.
    Fallido,
    /// El agente declaró en su recibo que había terminado el encargo sobre el mapa.
    Terminado,
}

/// Datos reproducibles de una sesión, sin información de cuenta ni credenciales.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetadatosSesion {
    /// Versión del esquema persistido.
    pub version_formato: u32,
    /// Identidad aleatoria de esta confirmación concreta.
    pub id_sesion: Uuid,
    /// Momento UTC en que se confirmó el prompt.
    pub fecha_utc: Timestamp,
    /// Producto elegido por identidad estable.
    pub agente: IdAgente,
    /// Ruta del mapa relativa a la raíz autorizada.
    pub mapa_relativo: PathBuf,
    /// Fuentes que el usuario incorporó expresamente al perfil común.
    pub fuentes_incorporadas: Vec<PathBuf>,
    /// Fuentes nativas visibles que la herramienta puede descubrir por su cuenta.
    pub fuentes_nativas_detectadas: Vec<PathBuf>,
    /// Longitud en bytes UTF-8 del prompt exacto guardado en las instrucciones completas.
    pub prompt_bytes: usize,
    /// Último estado persistido del lanzamiento.
    pub estado: EstadoLanzamiento,
    /// Encargo exacto de este envío, tal como lo confirmó la persona. Los expedientes escritos
    /// antes de que existiera este campo se leen con el encargo vacío.
    #[serde(default)]
    pub encargo: String,
    /// Momento UTC en que el agente dio por terminado el encargo, si ya lo hizo. Los
    /// expedientes escritos antes de que existiera este campo se leen sin él.
    #[serde(default)]
    pub terminado_utc: Option<Timestamp>,
}

/// Expediente ya confirmado y cerrado, listo para pasarlo al lanzador de consola.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SesionPreparada {
    /// Carpeta definitiva de esta sesión, dentro de la carpeta de envíos.
    pub carpeta: PathBuf,
    /// Archivo con las instrucciones completas que lee el agente: el prompt aprobado.
    pub ruta_inicio: PathBuf,
    /// Archivo JSON con los datos del envío, cuyos cambios de estado se escriben atómicamente.
    pub ruta_metadatos: PathBuf,
    /// Copia en memoria de los mismos metadatos persistidos.
    pub metadatos: MetadatosSesion,
}

/// Persiste un prompt confirmado antes de abrir ningún proceso externo.
///
/// Primero valida el mapa y todas las fuentes. Después escribe dentro de una carpeta temporal y
/// solo la renombra al nombre definitivo cuando los tres archivos están cerrados. Un error retira
/// exclusivamente los archivos conocidos y esa carpeta temporal ya validada.
///
/// El idioma de los nombres es el elegido por el usuario y la hora del nombre de la carpeta, la
/// del equipo; ver [`preparar_sesion_en`].
///
/// # Errores
///
/// Devuelve un error si el mapa o alguna fuente están fuera del proyecto, si no puede crear el
/// expediente, si falla su serialización o si cualquiera de las escrituras atómicas falla.
///
/// # Efectos secundarios
///
/// Crea una carpeta en la carpeta de envíos de la carpeta visible para la persona y guarda en
/// ella el encargo, el prompt aprobado y sus metadatos. Pone al día el léame de esa carpeta.
pub fn preparar_sesion(
    contexto: &ContextoProyecto,
    ruta_mapa: &Path,
    prompt: &PromptSesionCompuesto,
) -> AppResult<SesionPreparada> {
    preparar_sesion_en(
        contexto,
        ruta_mapa,
        prompt,
        &carpeta_del_envio::entorno_del_sistema(),
    )
}

/// Persiste un prompt confirmado con un idioma, una zona horaria y un momento dados.
///
/// La carpeta del envío se llama con la fecha y la hora local, el agente y el mapa
/// ([`carpeta_del_envio::nombre_de_la_carpeta`]); si ya existe una con ese nombre, se le añade
/// ` (2)`, ` (3)`...
///
/// # Errores
///
/// Los de [`preparar_sesion`].
///
/// # Efectos secundarios
///
/// Los de [`preparar_sesion`].
pub(crate) fn preparar_sesion_en(
    contexto: &ContextoProyecto,
    ruta_mapa: &Path,
    prompt: &PromptSesionCompuesto,
    entorno: &carpeta_del_envio::EntornoDelEnvio,
) -> AppResult<SesionPreparada> {
    let mapa_absoluto = resolver_ruta_del_mapa(contexto, ruta_mapa)?;
    let mapa_relativo = hacer_relativa(contexto, &mapa_absoluto)?;
    let fuentes_incorporadas = rutas_relativas_de_fuentes(contexto, prompt, true)?;
    let fuentes_nativas_detectadas = rutas_relativas_de_fuentes(contexto, prompt, false)?;
    let id_sesion = Uuid::new_v4();
    let metadatos = MetadatosSesion {
        version_formato: VERSION_FORMATO_SESION,
        id_sesion,
        fecha_utc: entorno.ahora,
        agente: prompt.agente,
        mapa_relativo,
        fuentes_incorporadas,
        fuentes_nativas_detectadas,
        prompt_bytes: prompt.texto.len(),
        estado: EstadoLanzamiento::Preparado,
        encargo: prompt.encargo.clone(),
        terminado_utc: None,
    };
    let json = serde_json::to_vec_pretty(&metadatos).map_err(|error| {
        AppError::formato(OperacionDeFormato::SerializarExpedienteSesion, error)
    })?;

    let carpeta_de_envios =
        carpeta_del_envio::carpeta_de_los_envios(contexto.raiz(), entorno.idioma);
    let nombre_final = carpeta_del_envio::nombre_de_la_carpeta(&metadatos, &entorno.zona);
    let carpeta_prevista =
        carpeta_del_envio::primera_carpeta_libre(&carpeta_de_envios, &nombre_final);
    let carpeta_temporal = carpeta_de_envios.join(format!(".tmp-{id_sesion}"));
    comprobar_ruta_interior(contexto, &carpeta_prevista)?;
    comprobar_ruta_interior(contexto, &carpeta_temporal)?;

    std::fs::create_dir_all(&carpeta_de_envios)
        .map_err(|error| AppError::escritura(&carpeta_de_envios, error))?;
    std::fs::create_dir(&carpeta_temporal)
        .map_err(|error| AppError::escritura(&carpeta_temporal, error))?;

    let archivos = carpeta_del_envio::archivos_del_envio(entorno.idioma);
    let escritura = (|| -> AppResult<PathBuf> {
        crate::storage::escribir_de_forma_atomica(
            &carpeta_temporal.join(archivos.encargo),
            prompt.encargo.as_bytes(),
        )?;
        crate::storage::escribir_de_forma_atomica(
            &carpeta_temporal.join(archivos.instrucciones),
            prompt.texto.as_bytes(),
        )?;
        crate::storage::escribir_de_forma_atomica(&carpeta_temporal.join(archivos.datos), &json)?;
        // Otro envío del mismo minuto puede ocupar el nombre previsto entre la elección y el
        // renombrado: se reintenta con el siguiente nombre libre.
        carpeta_del_envio::mover_a_la_primera_carpeta_libre(
            &carpeta_temporal,
            &carpeta_de_envios,
            &nombre_final,
        )
    })();
    let carpeta_final = match escritura {
        Ok(carpeta_final) => carpeta_final,
        Err(error) => {
            limpiar_temporal_conocido(&carpeta_temporal, archivos);
            return Err(error);
        }
    };
    carpeta_del_envio::actualizar_el_leeme(contexto.raiz(), entorno.idioma);

    Ok(SesionPreparada {
        ruta_inicio: carpeta_final.join(archivos.instrucciones),
        ruta_metadatos: carpeta_final.join(archivos.datos),
        carpeta: carpeta_final,
        metadatos,
    })
}

/// Persiste una transición de lanzamiento y solo después actualiza la copia en memoria.
///
/// # Errores
///
/// Devuelve un error si el expediente ya no pertenece al proyecto, su estructura o identidad no
/// coinciden con los metadatos, no se puede serializar o falla la escritura atómica.
///
/// # Efectos secundarios
///
/// Reemplaza de forma atómica los datos del envío; la copia en memoria solo cambia si la
/// escritura acaba.
pub fn actualizar_estado(
    contexto: &ContextoProyecto,
    sesion: &mut SesionPreparada,
    estado: EstadoLanzamiento,
) -> AppResult<()> {
    validar_destinos_sesion(contexto, sesion)?;
    let mut actualizados = sesion.metadatos.clone();
    actualizados.estado = estado;
    let json = serde_json::to_vec_pretty(&actualizados)
        .map_err(|error| AppError::formato(OperacionDeFormato::SerializarEstadoSesion, error))?;
    crate::storage::escribir_de_forma_atomica(&sesion.ruta_metadatos, &json)?;
    sesion.metadatos = actualizados;
    Ok(())
}

/// Elige el expediente que hay que dar por terminado cuando un agente termina su encargo.
///
/// Es el más reciente de los que siguen abiertos para ese agente y ese mapa: en
/// [`EstadoLanzamiento::Iniciado`], si MMCelt abrió la consola del agente, o en
/// [`EstadoLanzamiento::Preparado`], si el envío quedó preparado para que el agente lo recogiera
/// por MCP sin consola. Un expediente fallido o ya terminado no se toca.
///
/// # Parámetros
/// - `sesiones`: los metadatos de los expedientes del proyecto, en cualquier orden.
/// - `agente`: el agente que ha terminado.
/// - `mapa_relativo`: el mapa sobre el que trabajaba, relativo a la raíz del proyecto.
///
/// # Devuelve
/// La posición del expediente en `sesiones`, o `None` si ninguno corresponde.
pub fn sesion_que_termina(
    sesiones: &[MetadatosSesion],
    agente: IdAgente,
    mapa_relativo: &Path,
) -> Option<usize> {
    sesiones
        .iter()
        .enumerate()
        .filter(|(_, sesion)| {
            matches!(
                sesion.estado,
                EstadoLanzamiento::Iniciado | EstadoLanzamiento::Preparado
            ) && sesion.agente == agente
                && sesion.mapa_relativo == mapa_relativo
        })
        .max_by_key(|(_, sesion)| sesion.fecha_utc)
        .map(|(posicion, _)| posicion)
}

/// Lee los metadatos de todos los expedientes del proyecto que se pueden leer, nuevos y de las
/// versiones anteriores.
///
/// # Devuelve
/// Los archivos de datos de los expedientes y sus metadatos, en el mismo orden. Sin
/// expedientes, las dos listas vacías.
///
/// # Errores
///
/// Devuelve un error si una carpeta de envíos existe y no se puede listar.
fn leer_los_expedientes(
    contexto: &ContextoProyecto,
) -> AppResult<(Vec<PathBuf>, Vec<MetadatosSesion>)> {
    let mut archivos = Vec::new();
    let mut sesiones = Vec::new();
    for archivo in carpeta_del_envio::archivos_de_datos_existentes(contexto.raiz())? {
        let Ok(datos) = std::fs::read(&archivo) else {
            continue;
        };
        let Ok(metadatos) = serde_json::from_slice::<MetadatosSesion>(&datos) else {
            continue;
        };
        archivos.push(archivo);
        sesiones.push(metadatos);
    }
    Ok((archivos, sesiones))
}

/// Comprueba que una transición solo pueda reescribir el JSON del expediente que la originó.
///
/// El expediente tiene que estar en una carpeta de envíos del proyecto, sus dos archivos tienen
/// que llamarse como los de un envío y estar en esa carpeta, y los datos del disco tienen que
/// ser los mismos que los de memoria: así un expediente no puede apuntar a los archivos de otro.
fn validar_destinos_sesion(contexto: &ContextoProyecto, sesion: &SesionPreparada) -> AppResult<()> {
    comprobar_ruta_interior(contexto, &sesion.carpeta)?;
    comprobar_ruta_interior(contexto, &sesion.ruta_inicio)?;
    comprobar_ruta_interior(contexto, &sesion.ruta_metadatos)?;
    let nombre_en = |ruta: &Path, es_valido: fn(&str) -> bool| {
        ruta.parent() == Some(sesion.carpeta.as_path())
            && ruta
                .file_name()
                .and_then(|nombre| nombre.to_str())
                .is_some_and(es_valido)
    };
    let estructura_valida =
        carpeta_del_envio::es_carpeta_de_un_envio(contexto.raiz(), &sesion.carpeta)?
            && nombre_en(
                &sesion.ruta_inicio,
                carpeta_del_envio::es_archivo_de_instrucciones,
            )
            && nombre_en(
                &sesion.ruta_metadatos,
                carpeta_del_envio::es_archivo_de_datos,
            );
    if !estructura_valida {
        return Err(AppError::SesionInvalida {
            ruta: sesion.carpeta.clone(),
            motivo: MotivoSesionInvalida::ExpedienteAlterado,
        });
    }

    let json_existente = std::fs::read(&sesion.ruta_metadatos)
        .map_err(|error| AppError::lectura(&sesion.ruta_metadatos, error))?;
    let metadatos_existentes: MetadatosSesion = serde_json::from_slice(&json_existente)
        .map_err(|error| AppError::formato(OperacionDeFormato::ValidarExpedienteSesion, error))?;
    if metadatos_existentes == sesion.metadatos {
        Ok(())
    } else {
        Err(AppError::SesionInvalida {
            ruta: sesion.carpeta.clone(),
            motivo: MotivoSesionInvalida::ExpedienteAlterado,
        })
    }
}

/// Resuelve una ruta absoluta o relativa y exige que permanezca dentro del proyecto.
fn resolver_ruta_del_mapa(contexto: &ContextoProyecto, ruta: &Path) -> AppResult<PathBuf> {
    let propuesta = if ruta.is_absolute() {
        ruta.to_path_buf()
    } else {
        contexto.resolver_relativa(ruta)?
    };
    comprobar_ruta_interior(contexto, &propuesta)?;
    let canonica = crate::proyecto_trabajo::canonizacion::canonizar_tolerando_reemplazo(&propuesta)
        .map_err(|error| AppError::lectura(&propuesta, error))?;
    comprobar_ruta_interior(contexto, &canonica)?;
    if canonica.is_file() {
        Ok(canonica)
    } else {
        Err(AppError::SesionInvalida {
            ruta: canonica,
            motivo: MotivoSesionInvalida::NoEsUnMapa,
        })
    }
}

/// Rechaza cualquier ruta cuya resolución canónica salga de la raíz autorizada.
fn comprobar_ruta_interior(contexto: &ContextoProyecto, ruta: &Path) -> AppResult<()> {
    if contexto.contiene(ruta)? {
        Ok(())
    } else {
        Err(AppError::RutaFueraDelProyecto)
    }
}

/// Convierte una ruta validada a su representación portable dentro del proyecto.
fn hacer_relativa(contexto: &ContextoProyecto, ruta: &Path) -> AppResult<PathBuf> {
    comprobar_ruta_interior(contexto, ruta)?;
    ruta.strip_prefix(contexto.raiz())
        .map(Path::to_path_buf)
        .map_err(|_| AppError::RutaFueraDelProyecto)
}

/// Reúne rutas relativas de fuentes incorporadas o de todas las nativas detectadas.
fn rutas_relativas_de_fuentes(
    contexto: &ContextoProyecto,
    prompt: &PromptSesionCompuesto,
    solo_incorporadas: bool,
) -> AppResult<Vec<PathBuf>> {
    prompt
        .fuentes_nativas
        .iter()
        .filter(|fuente| !solo_incorporadas || fuente.incorporada)
        .map(|fuente| hacer_relativa(contexto, &fuente.ruta))
        .collect()
}

/// Nombre con que la persona reconoce al agente en el historial y en la carpeta de un envío.
///
/// El de la interfaz para las herramientas con consola; para las identidades históricas, que
/// ya no se ofrecen, su identificador estable.
fn nombre_visible_del_agente(agente: IdAgente) -> &'static str {
    crate::conectores::nombre_visible_de_la_herramienta(agente)
        .unwrap_or_else(|| identificador_en_archivos(agente))
}

/// Nombre estable y sin espacios de un agente, el que lo identifica cuando no tiene nombre en
/// la interfaz.
fn identificador_en_archivos(agente: IdAgente) -> &'static str {
    match agente {
        IdAgente::ClaudeCode => "claude-code",
        IdAgente::ClaudeDesktop => "claude-desktop",
        IdAgente::Antigravity => "antigravity",
        IdAgente::Cursor => "cursor",
        IdAgente::Windsurf => "windsurf",
        IdAgente::CodexCli => "codex-cli",
        IdAgente::Agy => "agy",
    }
}

/// Retira solo los archivos que esta operación conoce y después intenta retirar su carpeta vacía.
fn limpiar_temporal_conocido(carpeta: &Path, archivos: carpeta_del_envio::ArchivosDelEnvio) {
    let _ = std::fs::remove_file(carpeta.join(archivos.encargo));
    let _ = std::fs::remove_file(carpeta.join(archivos.instrucciones));
    let _ = std::fs::remove_file(carpeta.join(archivos.datos));
    let _ = std::fs::remove_dir(carpeta);
}
