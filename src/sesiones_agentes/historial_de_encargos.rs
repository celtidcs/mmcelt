//! Historial de los encargos enviados a los agentes y cierre de su expediente al terminar.
//!
//! MMCelt anota en el historial de encargos de la carpeta visible para la persona, en texto
//! plano, cada envío con el estado en que quedó y el encargo sangrado, y la línea de fin cuando
//! el agente entrega su trabajo final. Es el único que escribe ese archivo. Los expedientes que
//! se cierran son los de [`super`], estén en la carpeta de envíos o en la de las versiones
//! anteriores.

use super::{
    carpeta_del_envio, comprobar_ruta_interior, hacer_relativa, leer_los_expedientes,
    nombre_visible_del_agente, resolver_ruta_del_mapa, sesion_que_termina, EstadoLanzamiento,
    MetadatosSesion, SesionPreparada,
};
use crate::conectores::IdAgente;
use crate::error::{AppError, AppResult, OperacionDeFormato};
use crate::proyecto_trabajo::ContextoProyecto;
use crate::textos::{Idioma, Texto};
use jiff::tz::TimeZone;
use jiff::Timestamp;
use std::path::Path;

impl EstadoLanzamiento {
    /// Cómo se nombra este estado en el historial de encargos, que lee la persona.
    pub fn texto_del_historial(self) -> Texto {
        match self {
            EstadoLanzamiento::Preparado => Texto::HistorialEstadoPreparado,
            EstadoLanzamiento::Iniciado => Texto::HistorialEstadoIniciado,
            EstadoLanzamiento::Fallido => Texto::HistorialEstadoFallido,
            EstadoLanzamiento::Terminado => Texto::HistorialEstadoTerminado,
        }
    }
}

/// Sangría de cada línea del encargo en el historial, para que lo que escribió la persona no
/// se confunda con las entradas del propio historial. Es texto plano: sin símbolos que solo
/// tengan sentido en Markdown.
const SANGRIA_DEL_ENCARGO: &str = "    ";

/// Sangra un texto de la persona línea a línea.
fn citar(texto: &str) -> String {
    texto
        .trim_end()
        .lines()
        .map(|linea| format!("{SANGRIA_DEL_ENCARGO}{linea}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Compone la entrada del historial de un envío: fecha, agente, mapa, estado y encargo.
///
/// La fecha va en la hora local de `zona`, como el nombre de la carpeta del envío, y con su
/// diferencia con UTC (ver [`carpeta_del_envio::fecha_del_historial`]). Los datos del
/// expediente siguen en UTC: son para la máquina.
///
/// # Parámetros
/// - `sesion`: los metadatos del expediente, con el estado en que quedó el envío.
/// - `idioma`: la lengua en que se escribe el historial.
/// - `zona`: la zona horaria del equipo; las pruebas inyectan una fija.
pub fn entrada_del_historial(sesion: &MetadatosSesion, idioma: Idioma, zona: &TimeZone) -> String {
    let fecha = carpeta_del_envio::fecha_del_historial(sesion.fecha_utc, zona);
    let mapa = sesion.mapa_relativo.display().to_string();
    crate::ai_export::rellenar(
        Texto::HistorialEncargoEnviado.en(idioma),
        &[
            &fecha,
            nombre_visible_del_agente(sesion.agente),
            &mapa,
            sesion.estado.texto_del_historial().en(idioma),
            &citar(&sesion.encargo),
        ],
    )
}

/// Compone la línea del historial que dice que el agente terminó el encargo de un mapa.
///
/// # Parámetros
/// - `sesion`: los metadatos del expediente ya terminado.
/// - `terminado_utc`: cuándo lo dio por terminado.
/// - `idioma`: la lengua en que se escribe el historial.
/// - `zona`: la zona horaria en que se escribe la fecha, como en [`entrada_del_historial`].
pub fn linea_de_fin_del_historial(
    sesion: &MetadatosSesion,
    terminado_utc: Timestamp,
    idioma: Idioma,
    zona: &TimeZone,
) -> String {
    let fecha = carpeta_del_envio::fecha_del_historial(terminado_utc, zona);
    let mapa = sesion.mapa_relativo.display().to_string();
    crate::ai_export::rellenar(
        Texto::HistorialEncargoTerminado.en(idioma),
        &[&fecha, nombre_visible_del_agente(sesion.agente), &mapa],
    )
}

/// Añade un texto al final del historial que ya había, con su encabezado si aún no tenía nada.
///
/// # Parámetros
/// - `anterior`: el contenido del historial, vacío si el archivo no existe.
/// - `nuevo`: la entrada o la línea que se añade.
/// - `idioma`: la lengua del encabezado, si hace falta escribirlo.
pub fn historial_con(anterior: &str, nuevo: &str, idioma: Idioma) -> String {
    let mut historial = if anterior.trim().is_empty() {
        Texto::HistorialEncargosTitulo.en(idioma).to_string()
    } else {
        anterior.to_string()
    };
    historial.push_str(nuevo);
    historial
}

/// Cerrojo de todo el proceso que hace de una sola pieza leer el historial y reescribirlo.
///
/// Lo escriben dos hilos distintos: el del envío, al anotar un encargo, y el del fin del agente,
/// al anotar que terminó. Sin el cerrojo, los dos podían leer el mismo contenido y el segundo en
/// escribir borraba la línea del primero. MMCelt es el único programa que escribe el historial,
/// así que basta con un cerrojo dentro del proceso.
static CERROJO_DEL_HISTORIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Añade un texto al historial de encargos del proyecto.
///
/// Leer lo que había y reescribirlo con la línea nueva se hace bajo [`CERROJO_DEL_HISTORIAL`],
/// para que dos anotaciones simultáneas no se pierdan una a otra. Un cerrojo envenenado por un
/// hilo que falló se sigue usando: el historial se reescribe siempre entero y de forma atómica,
/// así que no puede haber quedado a medias.
///
/// # Errores
///
/// Devuelve un error si el historial está fuera del proyecto, si existe y no se puede leer o si
/// no se puede escribir.
///
/// # Efectos secundarios
///
/// Crea la carpeta visible si aún no existe y reemplaza atómicamente el historial.
fn anadir_al_historial(contexto: &ContextoProyecto, nuevo: &str, idioma: Idioma) -> AppResult<()> {
    let _turno = CERROJO_DEL_HISTORIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let ruta = carpeta_del_envio::ruta_del_historial(contexto.raiz(), idioma);
    comprobar_ruta_interior(contexto, &ruta)?;
    let carpeta = ruta.parent().ok_or(AppError::RutaFueraDelProyecto)?;
    std::fs::create_dir_all(carpeta).map_err(|error| AppError::escritura(carpeta, error))?;
    let anterior = match std::fs::read_to_string(&ruta) {
        Ok(contenido) => contenido,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(AppError::lectura(&ruta, error)),
    };
    let historial = historial_con(&anterior, nuevo, idioma);
    crate::storage::escribir_de_forma_atomica(&ruta, historial.as_bytes())
}

/// Anota en el historial de encargos un envío ya resuelto, con el estado en que quedó.
///
/// # Errores
///
/// Los de escribir el historial: ruta fuera del proyecto, lectura o escritura fallidas.
///
/// # Efectos secundarios
///
/// Añade una entrada al final del historial de encargos de la carpeta visible.
pub fn anotar_el_envio(
    contexto: &ContextoProyecto,
    sesion: &SesionPreparada,
    idioma: Idioma,
) -> AppResult<()> {
    anadir_al_historial(
        contexto,
        &entrada_del_historial(&sesion.metadatos, idioma, &TimeZone::system()),
        idioma,
    )
}

/// Da por terminado el expediente del agente que acaba de terminar su encargo sobre un mapa.
///
/// Busca, entre los expedientes del proyecto, el que elige [`sesion_que_termina`]; lo pasa a
/// [`EstadoLanzamiento::Terminado`] con la fecha `ahora` y lo anota en el historial, con la
/// hora local del equipo. Un expediente que no se puede leer se salta: no es el que se busca, y
/// no debe impedir cerrar los demás.
///
/// # Parámetros
/// - `contexto`: el proyecto en que trabajaba el agente.
/// - `agente`: el agente que ha terminado.
/// - `ruta_mapa`: el mapa sobre el que trabajaba.
/// - `idioma`: la lengua en que se escribe el historial.
/// - `ahora`: el momento del cierre, inyectado para poder probarlo sin reloj.
///
/// # Devuelve
/// `true` si había un expediente que cerrar; `false` si no lo había, que no es un error.
///
/// # Errores
///
/// Devuelve un error si el mapa o el expediente salen del proyecto, si la carpeta de
/// expedientes no se puede leer o si falla la escritura del expediente o del historial.
pub fn terminar_la_sesion(
    contexto: &ContextoProyecto,
    agente: IdAgente,
    ruta_mapa: &Path,
    idioma: Idioma,
    ahora: Timestamp,
) -> AppResult<bool> {
    let mapa_absoluto = resolver_ruta_del_mapa(contexto, ruta_mapa)?;
    let mapa_relativo = hacer_relativa(contexto, &mapa_absoluto)?;
    let (archivos, sesiones) = leer_los_expedientes(contexto)?;
    let elegida = sesion_que_termina(&sesiones, agente, &mapa_relativo)
        .and_then(|posicion| Some((archivos.get(posicion)?, sesiones.get(posicion)?)));
    let Some((archivo, sesion)) = elegida else {
        return Ok(false);
    };

    comprobar_ruta_interior(contexto, archivo)?;
    let mut terminada = sesion.clone();
    terminada.estado = EstadoLanzamiento::Terminado;
    terminada.terminado_utc = Some(ahora);
    let json = serde_json::to_vec_pretty(&terminada)
        .map_err(|error| AppError::formato(OperacionDeFormato::SerializarEstadoSesion, error))?;
    crate::storage::escribir_de_forma_atomica(archivo, &json)?;
    anadir_al_historial(
        contexto,
        &linea_de_fin_del_historial(&terminada, ahora, idioma, &TimeZone::system()),
        idioma,
    )?;
    Ok(true)
}

/// Acción que da por terminado el expediente del envío, y lo anota en el historial de
/// encargos, cuando el agente entrega su trabajo final.
///
/// Se ejecuta en el hilo del fin del agente. Un fallo se registra y no impide quitar el
/// bloqueo: el expediente y el historial son un registro para la persona, y el mapa ya vuelve a
/// ser suyo.
pub(crate) fn cerrar_la_sesion_al_terminar(
    contexto: ContextoProyecto,
    agente: IdAgente,
    idioma: Idioma,
) -> std::sync::Arc<dyn Fn(&Path) + Send + Sync> {
    std::sync::Arc::new(move |ruta_mapa: &Path| {
        if let Err(error) =
            terminar_la_sesion(&contexto, agente, ruta_mapa, idioma, Timestamp::now())
        {
            crate::error::registrar(&error, "dar por terminada la sesión del agente");
        }
    })
}
