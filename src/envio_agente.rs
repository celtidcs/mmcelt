//! Caso de uso completo para entregar un mapa confirmado a un agente de IA.
//!
//! La interfaz solo reúne la intención del usuario y representa el resultado. El orden de las
//! operaciones, sus cortes por error y la diferencia entre consola y MCP viven aquí para poder
//! comprobarse sin `egui`.

use crate::conectores::IdAgente;
use crate::error::{AppError, AppResult};
use crate::lanzador_agentes::{
    EjecutableConfirmado, EjecutorDeConsola, ResultadoLanzamiento as ProcesoIniciado,
};
use crate::model::{Proyecto, RevisionProyecto};
use crate::proyecto_trabajo::ContextoProyecto;
use crate::sesiones_agentes::{
    ConfirmacionSesion, EstadoLanzamiento, PromptSesionCompuesto, SesionPreparada,
};
use crate::textos::Idioma;
use crate::trabajador_unico::TrabajadorConUnaEspera;
use std::path::{Path, PathBuf};

/// Datos ya aprobados en la vista previa que necesita el recorrido de envío.
#[derive(Clone)]
pub struct SolicitudEnvio {
    /// Proyecto canónico dentro del cual deben quedar mapa y expediente.
    pub contexto: ContextoProyecto,
    /// Instantánea inmutable que el usuario acaba de revisar.
    pub confirmacion: ConfirmacionSesion,
    /// Consola exacta mostrada en pantalla, si el producto dispone de ella.
    pub ejecutable: Option<EjecutableConfirmado>,
    /// Indica que el agente puede recibir y devolver el mapa aunque no haya consola.
    pub conectado_por_mcp: bool,
}

/// Resultado del paso de guardado que precede a cualquier entrega.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoPreparacion {
    /// El mapa quedó guardado en la ruta indicada y puede exportarse.
    Preparado { ruta_mapa: PathBuf },
}

/// Resultado completo que la interfaz traduce a vigilancia y estado visual.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoLanzamiento {
    /// El expediente está listo para un cliente que se comunica únicamente mediante MCP.
    PreparadoMcp { sesion: SesionPreparada },
    /// El sistema confirmó la creación del proceso de consola.
    Iniciado { sesion: SesionPreparada, pid: u32 },
    /// El encargo llegó a la conversación que el agente ya tenía: por su espera, por la cola de
    /// Codex o reanudándola en una consola nueva.
    Entregado {
        sesion: SesionPreparada,
        entrega: crate::lanzador_agentes::escucha::Entrega,
    },
}

/// Estado visible de la confirmación de «Enviar a…».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EstadoEnvio {
    /// No hay ninguna preparación en curso ni un resultado reciente que mostrar.
    #[default]
    Inactivo,
    /// El mapa, el Markdown y el expediente se están escribiendo fuera de la interfaz.
    Preparando,
    /// La preparación terminó y el agente recibió el expediente.
    Preparado,
    /// Algún paso falló; el borrador visible se conserva para reintentar.
    Fallido,
}

/// Copia autosuficiente de todo lo que el trabajador necesita para preparar un envío.
pub struct TrabajoEnvio {
    /// Solicitud confirmada que conserva agente, capacidades y prompt aprobado.
    pub solicitud: SolicitudEnvio,
    /// Instantánea del mapa que debe persistirse sin volver a tocar la interfaz.
    pub proyecto: Proyecto,
    /// Destino ya elegido para guardar y vigilar el mapa.
    pub ruta_mapa: PathBuf,
    /// Idioma del documento para la IA: en él se exportará el documento para el agente y saldrá
    /// la orden de su consola.
    pub idioma: Idioma,
}

/// Lo que contiene el archivo que escribe el envío: la instantánea del mapa tomada al pedirlo.
///
/// Mientras el trabajador guarda, la persona puede seguir editando o abrir nodos nuevos de la
/// IA. Eso no está en el archivo, y al recoger el resultado tiene que seguir contando como
/// pendiente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstantaneaGuardada {
    /// Revisión del mapa que se escribió.
    pub revision: RevisionProyecto,
    /// Nodos que en el archivo siguen resaltados como nuevos de la IA.
    pub resaltados: std::collections::HashSet<uuid::Uuid>,
}

/// Describe lo que quedará en el archivo al guardar `proyecto`.
pub fn instantanea_guardada(proyecto: &Proyecto) -> InstantaneaGuardada {
    InstantaneaGuardada {
        revision: proyecto.revision(),
        resaltados: proyecto
            .nodes
            .iter()
            .filter(|(_, nodo)| nodo.nuevo_de_la_ia)
            .map(|(id, _)| *id)
            .collect(),
    }
}

/// Resultado que vuelve del trabajador al estado gráfico.
pub struct ResultadoTrabajoEnvio {
    /// Ruta del mapa al que pertenece el resultado, usada para descartar respuestas obsoletas.
    pub ruta_mapa: PathBuf,
    /// Permite registrar correctamente un guardado aunque falle un paso posterior.
    pub mapa_guardado: bool,
    /// Huella calculada en el trabajador para que la interfaz no tenga que releer el mapa.
    pub huella_guardada: Option<u64>,
    /// Lo que contiene el archivo, si se guardó.
    pub instantanea: InstantaneaGuardada,
    /// Sesión preparada o fallo tipado del primer paso que no pudo completarse.
    pub resultado: AppResult<ResultadoLanzamiento>,
}

/// Ejecuta como máximo un envío y deja otro en espera, sin crear un hilo por clic.
pub struct EnvioEnSegundoPlano {
    trabajador: TrabajadorConUnaEspera<TrabajoEnvio, ResultadoTrabajoEnvio>,
}

impl EnvioEnSegundoPlano {
    /// Arranca el trabajador real y lo vincula al repintado de la aplicación.
    pub fn nuevo(ctx: egui::Context) -> Self {
        Self::con_funcion_interna(ctx, ejecutar_trabajo)
    }

    /// Intenta iniciar una preparación sin bloquear a quien dibuja el fotograma.
    pub fn solicitar(&self, trabajo: TrabajoEnvio) -> bool {
        self.trabajador.solicitar(trabajo)
    }

    /// Recoge el resultado, si ya está disponible, sin esperar.
    pub fn intentar_recibir(&self) -> Option<ResultadoTrabajoEnvio> {
        self.trabajador.intentar_recibir()
    }

    fn con_funcion_interna<F>(ctx: egui::Context, ejecutar: F) -> Self
    where
        F: Fn(TrabajoEnvio) -> ResultadoTrabajoEnvio + Send + 'static,
    {
        Self {
            trabajador: TrabajadorConUnaEspera::nuevo(
                ctx,
                NOMBRE_DEL_HILO_DEL_ENVIO,
                "crear el trabajador de envío; no se podrá enviar el mapa a un agente",
                ejecutar,
            ),
        }
    }

    /// Trabajador de prueba que ejecuta `ejecutar` en lugar del envío real.
    #[cfg(test)]
    pub(crate) fn con_funcion<F>(ctx: egui::Context, ejecutar: F) -> Self
    where
        F: Fn(TrabajoEnvio) -> ResultadoTrabajoEnvio + Send + 'static,
    {
        Self::con_funcion_interna(ctx, ejecutar)
    }
}

/// Nombre del hilo que prepara los envíos a un agente.
const NOMBRE_DEL_HILO_DEL_ENVIO: &str = "mmcelt-envio";

/// Persistencia local poseída por el trabajador, sin referencias al estado de `egui`.
struct PersistenciaEnvioLocal {
    proyecto: Proyecto,
    ruta_mapa: PathBuf,
    idioma: Idioma,
    mapa_guardado: bool,
    /// Huella de lo que escribió MMCelt, tomada nada más guardar y antes de lanzar el agente:
    /// si se tomara después, podría ser ya la de lo que escribió el agente, y la aplicación lo
    /// daría por propio y no lo recargaría.
    huella_guardada: Option<u64>,
}

impl PersistenciaEnvio for PersistenciaEnvioLocal {
    fn guardar(&mut self) -> AppResult<ResultadoPreparacion> {
        crate::storage::guardar_proyecto_en_archivo(&self.proyecto, &self.ruta_mapa)?;
        self.mapa_guardado = true;
        self.huella_guardada = crate::proyectos::huella(&self.ruta_mapa);
        Ok(ResultadoPreparacion::Preparado {
            ruta_mapa: self.ruta_mapa.clone(),
        })
    }

    fn exportar(&mut self, ruta_mapa: &Path) -> AppResult<()> {
        let ruta_markdown = crate::model::ruta_del_documento_para_ia(ruta_mapa);
        crate::storage::exportar_proyecto_a_markdown(&self.proyecto, &ruta_markdown, self.idioma)
    }
}

/// Comprueba que las reglas y las fuentes nativas del disco son las que la persona revisó.
///
/// Se leen en el hilo del envío, y no en la interfaz: si cambiaron, no se escribe nada.
///
/// # Errores
/// [`AppError::ConfirmacionCaducada`] si cambiaron, o el error de leerlas.
pub(crate) fn comprobar_las_instrucciones(solicitud: &SolicitudEnvio) -> AppResult<()> {
    let reglas = crate::sesiones_agentes::cargar_reglas_comunes(&solicitud.contexto)?;
    let fuentes = crate::sesiones_agentes::detectar_fuentes_nativas(&solicitud.contexto)?;
    solicitud
        .confirmacion
        .validar_las_instrucciones(&reglas, &fuentes)
}

/// Exige que el agente tenga consola o conexión MCP: sin ninguna de las dos no hay sesión.
///
/// # Errores
/// [`AppError::AgenteNoDisponible`] con [`crate::error::MotivoAgenteNoDisponible::SinConsolaNiMcp`].
pub(crate) fn exigir_consola_o_mcp(hay_consola: bool, hay_mcp: bool) -> AppResult<()> {
    if hay_consola || hay_mcp {
        Ok(())
    } else {
        Err(AppError::AgenteNoDisponible {
            motivo: crate::error::MotivoAgenteNoDisponible::SinConsolaNiMcp,
        })
    }
}

fn ejecutar_trabajo(trabajo: TrabajoEnvio) -> ResultadoTrabajoEnvio {
    let ruta_mapa = trabajo.ruta_mapa.clone();
    let instantanea = instantanea_guardada(&trabajo.proyecto);
    if let Err(error) = comprobar_las_instrucciones(&trabajo.solicitud) {
        return ResultadoTrabajoEnvio {
            ruta_mapa,
            mapa_guardado: false,
            huella_guardada: None,
            instantanea,
            resultado: Err(error),
        };
    }
    match trabajo.solicitud.contexto.contiene(&ruta_mapa) {
        Ok(true) => {}
        Ok(false) => {
            let error = AppError::RutaFueraDelProyectoConDetalle {
                ruta: ruta_mapa.clone(),
                raiz: trabajo.solicitud.contexto.raiz().to_path_buf(),
            };
            return ResultadoTrabajoEnvio {
                ruta_mapa,
                mapa_guardado: false,
                huella_guardada: None,
                instantanea,
                resultado: Err(error),
            };
        }
        Err(error) => {
            return ResultadoTrabajoEnvio {
                ruta_mapa,
                mapa_guardado: false,
                huella_guardada: None,
                instantanea,
                resultado: Err(error),
            };
        }
    }
    let mut persistencia = PersistenciaEnvioLocal {
        proyecto: trabajo.proyecto,
        ruta_mapa: trabajo.ruta_mapa,
        idioma: trabajo.idioma,
        mapa_guardado: false,
        huella_guardada: None,
    };
    let ejecutor = crate::lanzador_agentes::ConsolaDelSistema;
    let cola = crate::lanzador_agentes::escucha::ColaDelSistema;
    let lanzador =
        LanzadorConEjecutor::nuevo(&ejecutor, trabajo.idioma).con_la_cola_de_codex(&cola);
    let sesiones = RepositorioSesionesLocal;
    let resultado = EnvioAAgente::nuevo(&lanzador, &mut persistencia, &sesiones)
        .con_historial_en(trabajo.idioma)
        .ejecutar(trabajo.solicitud);
    ResultadoTrabajoEnvio {
        ruta_mapa,
        mapa_guardado: persistencia.mapa_guardado,
        huella_guardada: persistencia.huella_guardada,
        instantanea,
        resultado,
    }
}

/// Persistencia mínima que el caso de uso necesita para guardar y exportar el mapa.
pub trait PersistenciaEnvio {
    /// Guarda el mapa y devuelve la ruta que ya está preparada para los pasos siguientes.
    fn guardar(&mut self) -> AppResult<ResultadoPreparacion>;

    /// Escribe la representación Markdown junto al mapa ya guardado.
    fn exportar(&mut self, ruta_mapa: &Path) -> AppResult<()>;
}

/// Repositorio mínimo de expedientes y sus transiciones de estado.
pub trait RepositorioSesiones {
    /// Persiste el expediente con el prompt aprobado.
    fn preparar(
        &self,
        contexto: &ContextoProyecto,
        ruta_mapa: &Path,
        prompt: &PromptSesionCompuesto,
    ) -> AppResult<SesionPreparada>;

    /// Persiste una transición sin alterar la sesión en memoria antes de escribirla.
    fn actualizar(
        &self,
        contexto: &ContextoProyecto,
        sesion: &mut SesionPreparada,
        estado: EstadoLanzamiento,
    ) -> AppResult<()>;

    /// Deja constancia legible para la persona de un envío ya resuelto, en `idioma`.
    ///
    /// Por omisión no anota nada: un repositorio que no escribe en disco no tiene historial.
    fn anotar_en_el_historial(
        &self,
        _contexto: &ContextoProyecto,
        _sesion: &SesionPreparada,
        _idioma: Idioma,
    ) -> AppResult<()> {
        Ok(())
    }
}

/// Lo que hay que decir en la barra de estado sobre cómo llegó el encargo, si no fue en una
/// consola nueva.
pub(crate) fn aviso_del_lanzamiento(
    resultado: &ResultadoLanzamiento,
) -> Option<crate::textos::Texto> {
    match resultado {
        ResultadoLanzamiento::Entregado { entrega, .. } => {
            crate::lanzador_agentes::escucha::aviso_de_la_entrega(entrega)
        }
        ResultadoLanzamiento::PreparadoMcp { .. } | ResultadoLanzamiento::Iniciado { .. } => None,
    }
}

/// La parte del contrato que le dice a `agente` cómo recibir los encargos siguientes en la
/// conversación que abra este envío.
pub(crate) fn contrato_de_los_encargos_siguientes(
    agente: IdAgente,
    raiz: &Path,
    idioma: Idioma,
) -> String {
    crate::lanzador_agentes::escucha::contrato_para(agente, raiz, idioma)
}

/// Límite que convierte un expediente en un proceso, sin exponer detalles de consola al caso de uso.
pub trait LanzadorAgente {
    /// Abre la consola exacta usando programa y argumentos separados.
    fn lanzar(
        &self,
        agente: IdAgente,
        ejecutable: EjecutableConfirmado,
        contexto: &ContextoProyecto,
        sesion: &SesionPreparada,
    ) -> AppResult<ProcesoIniciado>;

    /// Hace llegar el encargo al agente. Si no se sabe más, abre una consola como [`Self::lanzar`];
    /// el lanzador real lo manda a la conversación que el agente ya tenga abierta.
    fn entregar(
        &self,
        agente: IdAgente,
        ejecutable: EjecutableConfirmado,
        contexto: &ContextoProyecto,
        sesion: &SesionPreparada,
    ) -> AppResult<crate::lanzador_agentes::escucha::Entrega> {
        self.lanzar(agente, ejecutable, contexto, sesion)
            .map(
                |proceso| crate::lanzador_agentes::escucha::Entrega::ConsolaNueva {
                    pid: proceso.pid,
                },
            )
    }
}

/// Coordinador del recorrido guardar → exportar → expediente → lanzar.
pub struct EnvioAAgente<'a, E, P, S> {
    lanzador: &'a E,
    persistencia: &'a mut P,
    sesiones: &'a S,
    /// Idioma del historial de encargos; sin él, el envío no se anota en el historial.
    idioma_del_historial: Option<Idioma>,
}

impl<'a, E, P, S> EnvioAAgente<'a, E, P, S>
where
    E: LanzadorAgente,
    P: PersistenciaEnvio,
    S: RepositorioSesiones,
{
    /// Reúne dependencias pequeñas sin ocultarlas en un contenedor global.
    pub fn nuevo(lanzador: &'a E, persistencia: &'a mut P, sesiones: &'a S) -> Self {
        Self {
            lanzador,
            persistencia,
            sesiones,
            idioma_del_historial: None,
        }
    }

    /// Anota cada envío resuelto en el historial de encargos, escrito en `idioma`.
    pub fn con_historial_en(mut self, idioma: Idioma) -> Self {
        self.idioma_del_historial = Some(idioma);
        self
    }

    /// Anota el envío en el historial, si se pidió. Un fallo se registra y no cambia el
    /// resultado del envío: el historial es un registro para la persona, no parte de la
    /// entrega.
    fn anotar_en_el_historial(&self, contexto: &ContextoProyecto, sesion: &SesionPreparada) {
        let Some(idioma) = self.idioma_del_historial else {
            return;
        };
        if let Err(error) = self
            .sesiones
            .anotar_en_el_historial(contexto, sesion, idioma)
        {
            crate::error::registrar(&error, "anotar el envío en el historial de encargos");
        }
    }

    /// Ejecuta la entrega en orden y detiene los pasos posteriores ante el primer fallo.
    ///
    /// # Errores
    ///
    /// Devuelve el primer error al guardar o exportar el mapa, validar su pertenencia al proyecto,
    /// preparar el expediente, abrir la consola o persistir el estado del lanzamiento.
    ///
    /// # Efectos secundarios
    ///
    /// Guarda y exporta el mapa, crea el expediente de sesión y, cuando hay un ejecutable CLI,
    /// abre su consola. Si solo existe MCP, deja el expediente preparado sin crear un proceso.
    pub fn ejecutar(&mut self, solicitud: SolicitudEnvio) -> AppResult<ResultadoLanzamiento> {
        exigir_consola_o_mcp(solicitud.ejecutable.is_some(), solicitud.conectado_por_mcp)?;
        let ResultadoPreparacion::Preparado { ruta_mapa } = self.persistencia.guardar()?;
        if !solicitud.contexto.contiene(&ruta_mapa)? {
            return Err(AppError::RutaFueraDelProyectoConDetalle {
                ruta: ruta_mapa,
                raiz: solicitud.contexto.raiz().to_path_buf(),
            });
        }
        self.persistencia.exportar(&ruta_mapa)?;
        let mut sesion = self.sesiones.preparar(
            &solicitud.contexto,
            &ruta_mapa,
            &solicitud.confirmacion.prompt,
        )?;
        let Some(ejecutable) = solicitud.ejecutable else {
            self.anotar_en_el_historial(&solicitud.contexto, &sesion);
            return Ok(ResultadoLanzamiento::PreparadoMcp { sesion });
        };
        let entrega = match self.lanzador.entregar(
            solicitud.confirmacion.prompt.agente(),
            ejecutable,
            &solicitud.contexto,
            &sesion,
        ) {
            Ok(entrega) => entrega,
            Err(error) => {
                // Registrar el intento fallido es secundario: si también falla, el error que
                // explica por qué no se abrió la consola sigue siendo el resultado principal,
                // y el secundario queda en el registro.
                if let Err(secundario) = self.sesiones.actualizar(
                    &solicitud.contexto,
                    &mut sesion,
                    EstadoLanzamiento::Fallido,
                ) {
                    crate::error::registrar(&secundario, "anotar el lanzamiento fallido");
                }
                self.anotar_en_el_historial(&solicitud.contexto, &sesion);
                return Err(error);
            }
        };
        self.sesiones.actualizar(
            &solicitud.contexto,
            &mut sesion,
            EstadoLanzamiento::Iniciado,
        )?;
        self.anotar_en_el_historial(&solicitud.contexto, &sesion);
        Ok(match entrega {
            crate::lanzador_agentes::escucha::Entrega::ConsolaNueva { pid } => {
                ResultadoLanzamiento::Iniciado { sesion, pid }
            }
            otra => ResultadoLanzamiento::Entregado {
                sesion,
                entrega: otra,
            },
        })
    }
}

/// Adaptador de los expedientes locales existentes.
pub struct RepositorioSesionesLocal;

impl RepositorioSesiones for RepositorioSesionesLocal {
    fn preparar(
        &self,
        contexto: &ContextoProyecto,
        ruta_mapa: &Path,
        prompt: &PromptSesionCompuesto,
    ) -> AppResult<SesionPreparada> {
        crate::sesiones_agentes::preparar_sesion(contexto, ruta_mapa, prompt)
    }

    fn actualizar(
        &self,
        contexto: &ContextoProyecto,
        sesion: &mut SesionPreparada,
        estado: EstadoLanzamiento,
    ) -> AppResult<()> {
        crate::sesiones_agentes::actualizar_estado(contexto, sesion, estado)
    }

    fn anotar_en_el_historial(
        &self,
        contexto: &ContextoProyecto,
        sesion: &SesionPreparada,
        idioma: Idioma,
    ) -> AppResult<()> {
        crate::sesiones_agentes::historial_de_encargos::anotar_el_envio(contexto, sesion, idioma)
    }
}

/// Adaptador que conserva la orden estructurada y delega solo la creación del proceso.
pub struct LanzadorConEjecutor<'a, E> {
    ejecutor: &'a E,
    /// Quien encola los encargos en la conversación abierta de Codex. Sin ella, a Codex se le
    /// reanuda la conversación en una consola nueva.
    cola: Option<&'a dyn crate::lanzador_agentes::escucha::ColaDeCodex>,
    /// Quien anota las consolas que abre y sabe si siguen abiertas: el registro de este proceso.
    consolas: &'a dyn crate::lanzador_agentes::escucha::ConsolasAbiertas,
    /// Idioma del documento para la IA, en el que sale el mensaje con el que se abre la consola.
    idioma: Idioma,
}

impl<'a, E> LanzadorConEjecutor<'a, E> {
    /// Usa el ejecutor real o un sustituto explícito de pruebas.
    ///
    /// `idioma` es el mismo con el que se exporta el documento para el agente, para que la
    /// orden de la consola y el expediente le hablen en la misma lengua. Las consolas que abre
    /// se anotan en el registro de este proceso, común a todos los envíos.
    pub fn nuevo(ejecutor: &'a E, idioma: Idioma) -> Self {
        Self {
            ejecutor,
            cola: None,
            consolas: &crate::lanzador_agentes::escucha::ConsolasDelSistema,
            idioma,
        }
    }

    /// Añade quien encola en la conversación abierta de Codex.
    pub(crate) fn con_la_cola_de_codex(
        mut self,
        cola: &'a dyn crate::lanzador_agentes::escucha::ColaDeCodex,
    ) -> Self {
        self.cola = Some(cola);
        self
    }
}

impl<E: EjecutorDeConsola> LanzadorAgente for LanzadorConEjecutor<'_, E> {
    fn lanzar(
        &self,
        agente: IdAgente,
        ejecutable: EjecutableConfirmado,
        contexto: &ContextoProyecto,
        sesion: &SesionPreparada,
    ) -> AppResult<ProcesoIniciado> {
        let orden =
            crate::lanzador_agentes::orden_para(agente, ejecutable, contexto, sesion, self.idioma)?;
        self.ejecutor.abrir(&orden)
    }

    fn entregar(
        &self,
        agente: IdAgente,
        ejecutable: EjecutableConfirmado,
        contexto: &ContextoProyecto,
        sesion: &SesionPreparada,
    ) -> AppResult<crate::lanzador_agentes::escucha::Entrega> {
        let medios = crate::lanzador_agentes::escucha::MediosDeEntrega {
            ejecutor: self.ejecutor,
            consolas: self.consolas,
            cola: self.cola,
            plazos: crate::lanzador_agentes::escucha::PLAZOS_DE_LA_BANDEJA,
            idioma: self.idioma,
        };
        crate::lanzador_agentes::escucha::entregar(&medios, agente, ejecutable, contexto, sesion)
    }
}

#[cfg(test)]
mod pruebas_segundo_plano {
    use super::*;
    use crate::model::Proyecto;
    use crate::proyecto_trabajo::IdProyecto;
    use crate::textos::Idioma;
    use std::sync::mpsc::sync_channel;
    use std::time::{Duration, Instant};

    fn trabajo_de_prueba(carpeta: &Path) -> TrabajoEnvio {
        TrabajoEnvio {
            solicitud: SolicitudEnvio {
                contexto: ContextoProyecto::nuevo(IdProyecto::nuevo(), "prueba", carpeta)
                    .expect("contexto de prueba"),
                confirmacion: crate::sesiones_agentes::ConfirmacionSesion::nueva(
                    crate::sesiones_agentes::componer_prompt_validado(
                        &crate::sesiones_agentes::BorradorSesion {
                            agente: IdAgente::CodexCli,
                            contrato_mmcelt: String::new(),
                            reglas_proyecto: String::new(),
                            contexto_mapa: String::new(),
                            encargo: String::new(),
                            fuentes_nativas: Vec::new(),
                            cabeceras: crate::textos::cabeceras_del_encargo(
                                crate::textos::Idioma::Espanol,
                            ),
                        },
                    )
                    .expect("componer prompt de prueba"),
                    crate::model::RevisionProyecto::INICIAL,
                    "",
                    "",
                    &[],
                ),
                ejecutable: None,
                conectado_por_mcp: true,
            },
            proyecto: Proyecto::nuevo_vacio("Prueba"),
            ruta_mapa: carpeta.join("prueba.mmcelt"),
            idioma: Idioma::Espanol,
        }
    }

    /// Carpeta temporal con una raíz autorizada y una ruta hermana.
    fn con_destino_fuera_del_proyecto(probar: impl FnOnce(TrabajoEnvio, &Path, &Path)) {
        let carpeta =
            std::env::temp_dir().join(format!("mmcelt-envio-ruta-{}", uuid::Uuid::new_v4()));
        let autorizada = carpeta.join("autorizada");
        std::fs::create_dir_all(&autorizada).expect("crear raíz de prueba");
        struct Limpiar(PathBuf);
        impl Drop for Limpiar {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let _limpiar = Limpiar(carpeta.clone());
        let mut trabajo = trabajo_de_prueba(&autorizada);
        let ruta = carpeta.join("fuera.mmcelt");
        trabajo.ruta_mapa = ruta.clone();
        let raiz = trabajo.solicitud.contexto.raiz().to_path_buf();
        probar(trabajo, &ruta, &raiz);
    }

    /// La presentación necesita ambos datos concretos para explicar el rechazo.
    fn exigir_rutas_del_rechazo(
        resultado: AppResult<ResultadoLanzamiento>,
        ruta: &Path,
        raiz: &Path,
    ) {
        match resultado {
            Err(AppError::RutaFueraDelProyectoConDetalle {
                ruta: rechazada,
                raiz: permitida,
            }) => {
                assert_eq!(rechazada, ruta);
                assert_eq!(permitida, raiz);
            }
            otro => panic!("se esperaba rechazo con ruta y raíz: {otro:?}"),
        }
    }

    #[test]
    fn envio_sincrono_conserva_ruta_y_raiz_del_rechazo() {
        struct RutaPreparada(PathBuf);
        impl PersistenciaEnvio for RutaPreparada {
            fn guardar(&mut self) -> AppResult<ResultadoPreparacion> {
                Ok(ResultadoPreparacion::Preparado {
                    ruta_mapa: self.0.clone(),
                })
            }
            fn exportar(&mut self, _: &Path) -> AppResult<()> {
                panic!("el envío rechazado no debe exportar");
            }
        }
        con_destino_fuera_del_proyecto(|trabajo, ruta, raiz| {
            let consola = crate::lanzador_agentes::ConsolaDelSistema;
            let lanzador = LanzadorConEjecutor::nuevo(&consola, Idioma::Espanol);
            let mut persistencia = RutaPreparada(trabajo.ruta_mapa);
            let resultado =
                EnvioAAgente::nuevo(&lanzador, &mut persistencia, &RepositorioSesionesLocal)
                    .ejecutar(trabajo.solicitud);
            exigir_rutas_del_rechazo(resultado, ruta, raiz);
        });
    }

    #[test]
    fn envio_en_segundo_plano_conserva_ruta_y_raiz_del_rechazo() {
        con_destino_fuera_del_proyecto(|trabajo, ruta, raiz| {
            let rechazado = ejecutar_trabajo(trabajo);
            assert!(!rechazado.mapa_guardado);
            assert!(!ruta.exists());
            exigir_rutas_del_rechazo(rechazado.resultado, ruta, raiz);
        });
    }

    /// La huella de lo guardado se toma al guardar, antes de lanzar al agente: si se tomara al
    /// terminar el trabajo, podría ser ya la de lo que escribió el agente.
    #[test]
    fn guardar_anota_la_huella_de_lo_que_escribio_mmcelt() {
        let carpeta =
            std::env::temp_dir().join(format!("mmcelt-envio-huella-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&carpeta).expect("crear carpeta de prueba");
        let ruta = carpeta.join("mapa.mmcelt");
        let mut persistencia = PersistenciaEnvioLocal {
            proyecto: Proyecto::nuevo_vacio("Prueba".to_owned()),
            ruta_mapa: ruta.clone(),
            idioma: Idioma::Espanol,
            mapa_guardado: false,
            huella_guardada: None,
        };
        persistencia.guardar().expect("guardar el mapa");
        let huella = crate::proyectos::huella(&ruta);
        assert!(huella.is_some());
        assert_eq!(persistencia.huella_guardada, huella);
        std::fs::remove_dir_all(carpeta).expect("limpiar");
    }

    #[test]
    fn preparar_un_envio_no_bloquea_el_fotograma() {
        let carpeta = std::env::temp_dir().join(format!("mmcelt-envio-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&carpeta).expect("crear carpeta de prueba");
        let trabajo = trabajo_de_prueba(&carpeta);
        let (iniciado_tx, iniciado_rx) = sync_channel(0);
        let (continuar_tx, continuar_rx) = sync_channel(0);
        let preparador =
            EnvioEnSegundoPlano::con_funcion(egui::Context::default(), move |trabajo| {
                iniciado_tx.send(()).expect("avisar del inicio");
                continuar_rx.recv().expect("autorizar el final");
                ResultadoTrabajoEnvio {
                    ruta_mapa: trabajo.ruta_mapa,
                    mapa_guardado: true,
                    huella_guardada: Some(7),
                    instantanea: instantanea_guardada(&trabajo.proyecto),
                    resultado: Ok(ResultadoLanzamiento::PreparadoMcp {
                        sesion: SesionPreparada {
                            carpeta: PathBuf::new(),
                            ruta_inicio: PathBuf::new(),
                            ruta_metadatos: PathBuf::new(),
                            metadatos: crate::sesiones_agentes::MetadatosSesion {
                                version_formato: 1,
                                id_sesion: uuid::Uuid::nil(),
                                fecha_utc: jiff::Timestamp::UNIX_EPOCH,
                                agente: IdAgente::CodexCli,
                                mapa_relativo: PathBuf::from("prueba.mmcelt"),
                                fuentes_incorporadas: Vec::new(),
                                fuentes_nativas_detectadas: Vec::new(),
                                prompt_bytes: 0,
                                estado: EstadoLanzamiento::Preparado,
                                encargo: String::new(),
                                terminado_utc: None,
                            },
                        },
                    }),
                }
            });

        let comienzo = Instant::now();
        assert!(preparador.solicitar(trabajo));
        assert!(comienzo.elapsed() < Duration::from_millis(30));
        iniciado_rx
            .recv_timeout(Duration::from_secs(1))
            .expect("el trabajo debe comenzar");
        assert!(preparador.intentar_recibir().is_none());
        continuar_tx.send(()).expect("terminar el trabajo");

        let limite = Instant::now() + Duration::from_secs(1);
        while preparador.intentar_recibir().is_none() {
            assert!(Instant::now() < limite, "el trabajo no terminó");
            std::thread::yield_now();
        }
        drop(preparador);
        std::fs::remove_dir_all(carpeta).expect("limpiar carpeta de prueba");
    }
}
