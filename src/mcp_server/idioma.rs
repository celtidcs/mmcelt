//! De qué idioma habla el servidor MCP cuando nadie se lo inyecta.
//!
//! Habla el idioma del documento para la IA del proyecto en que trabaja, el mismo con que la
//! aplicación prepara el envío al agente; si el proyecto no ha elegido ninguno, el de la
//! interfaz guardado en las preferencias.
//!
//! El servidor vive tanto como la sesión del agente, y la persona puede cambiar cualquiera de
//! los dos idiomas en MMCelt mientras tanto. Por eso no se lee una vez para siempre: se recuerda
//! lo último que se leyó junto con la firma (fecha de modificación y tamaño) de los dos archivos
//! de que sale, y se vuelve a leer solo cuando alguna cambia. Mirar la firma cuesta dos
//! consultas de metadatos; leer y validar los dos archivos en cada llamada costaría mucho más,
//! y el servidor reescribe el `_AI.md` en cada informe de progreso.
//!
//! La decisión está separada de la lectura para poder probarla sin disco:
//! [`elegir_idioma_del_servidor`] y [`idioma_del_proyecto_o_de_las_preferencias`] no leen nada.

use crate::configuracion_agente_proyecto::{
    ConfiguracionAgenteProyecto, RUTA_CONFIGURACION_AGENTE,
};
use crate::error::AppResult;
use crate::preferencias::Preferencias;
use crate::textos::Idioma;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;

/// Decide el idioma del servidor: manda el inyectado y, si no lo hay, el guardado.
///
/// # Parámetros
/// - `inyectado`: el que fija la variable de entorno de las pruebas, si trae uno válido.
/// - `guardado`: cómo averiguar el guardado. Solo se llama si no hay idioma inyectado, para no
///   leer el disco cuando no hace falta.
pub(crate) fn elegir_idioma_del_servidor(
    inyectado: Option<Idioma>,
    guardado: impl FnOnce() -> Idioma,
) -> Idioma {
    inyectado.unwrap_or_else(guardado)
}

/// El idioma del documento del proyecto, o el de las preferencias si no hay configuración del
/// proyecto que leer o si el proyecto no eligió ninguno.
///
/// # Parámetros
/// - `configuracion`: la del proyecto de la carpeta de trabajo, o `None` si no hay carpeta o no
///   se pudo leer.
/// - `idioma_de_las_preferencias`: el de la interfaz guardado por la aplicación.
pub(crate) fn idioma_del_proyecto_o_de_las_preferencias(
    configuracion: Option<&ConfiguracionAgenteProyecto>,
    idioma_de_las_preferencias: Idioma,
) -> Idioma {
    match configuracion {
        Some(configuracion) => crate::configuracion_agente_proyecto::idioma_del_documento(
            configuracion,
            idioma_de_las_preferencias,
        ),
        None => idioma_de_las_preferencias,
    }
}

/// Lo que identifica una versión de un archivo sin leerlo.
///
/// La fecha sola no basta en sistemas de archivos que la guardan con poca precisión: el tamaño
/// delata además casi cualquier cambio de idioma, porque el nombre de la variante cambia de
/// longitud.
#[derive(Debug, Clone, PartialEq, Eq)]
struct FirmaDeArchivo {
    /// Fecha de la última modificación, si el sistema la da.
    modificado: Option<SystemTime>,
    /// Tamaño en bytes.
    bytes: u64,
}

/// Firma de todo aquello de lo que sale el idioma guardado.
#[derive(Debug, Clone, PartialEq, Eq)]
struct FirmaDeLoGuardado {
    /// La carpeta de trabajo del proyecto, si está definida.
    espacio: Option<PathBuf>,
    /// La configuración de agentes del proyecto, si existe.
    configuracion: Option<FirmaDeArchivo>,
    /// Las preferencias de la aplicación, si existen.
    preferencias: Option<FirmaDeArchivo>,
}

/// El último idioma decidido y la firma de lo que se leyó para decidirlo.
struct IdiomaRecordado {
    /// La firma de los archivos cuando se leyeron.
    firma: FirmaDeLoGuardado,
    /// El idioma que se decidió con lo leído.
    idioma: Idioma,
}

/// Lo último que se leyó. Lo comparten todas las llamadas del proceso.
static RECORDADO: Mutex<Option<IdiomaRecordado>> = Mutex::new(None);

/// El idioma guardado en disco para el servidor, releído solo si sus archivos han cambiado.
///
/// # Parámetros
/// - `espacio`: la carpeta de trabajo del proyecto, si está definida.
/// - `cargar_preferencias`: cómo leer las preferencias de la aplicación.
///
/// # Devuelve
/// El idioma del documento del proyecto, o el de las preferencias. Si las preferencias no se
/// pueden leer, el de primer arranque.
///
/// # Efectos secundarios
/// Registra los fallos de lectura. Como el resultado se recuerda mientras no cambien los
/// archivos, un mismo fallo se registra una sola vez.
pub(crate) fn idioma_guardado(
    espacio: Option<PathBuf>,
    cargar_preferencias: fn() -> AppResult<Preferencias>,
) -> Idioma {
    let firma = FirmaDeLoGuardado {
        configuracion: espacio
            .as_deref()
            .and_then(|raiz| firma_de(&raiz.join(RUTA_CONFIGURACION_AGENTE))),
        preferencias: crate::autoguardado::directorio_datos()
            .and_then(|carpeta| firma_de(&crate::preferencias::ruta_preferencias_en(&carpeta))),
        espacio,
    };
    // Un hilo que se cayó con el cerrojo tomado no deja nada a medias: como mucho, un idioma
    // recordado que se vuelve a comparar con la firma.
    let mut recordado = RECORDADO.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(anterior) = recordado
        .as_ref()
        .filter(|anterior| anterior.firma == firma)
    {
        return anterior.idioma;
    }
    let idioma_de_las_preferencias = match cargar_preferencias() {
        Ok(preferencias) => preferencias.idioma,
        Err(error) => {
            crate::error::registrar(&error, "cargar preferencias para el servidor MCP");
            Preferencias::primer_arranque().idioma
        }
    };
    let configuracion = firma
        .espacio
        .as_deref()
        .and_then(configuracion_del_proyecto);
    let idioma = idioma_del_proyecto_o_de_las_preferencias(
        configuracion.as_ref(),
        idioma_de_las_preferencias,
    );
    *recordado = Some(IdiomaRecordado { firma, idioma });
    idioma
}

/// Firma de un archivo, o `None` si no existe o no se puede consultar.
fn firma_de(ruta: &Path) -> Option<FirmaDeArchivo> {
    let metadatos = std::fs::metadata(ruta).ok()?;
    Some(FirmaDeArchivo {
        modificado: metadatos.modified().ok(),
        bytes: metadatos.len(),
    })
}

/// Lee la configuración de agentes del proyecto de `raiz`.
///
/// # Devuelve
/// `None` si no se puede leer; el fallo queda registrado. Un proyecto sin configuración devuelve
/// la inicial, que no elige idioma.
fn configuracion_del_proyecto(raiz: &Path) -> Option<ConfiguracionAgenteProyecto> {
    let leida = crate::proyecto_trabajo::RepositorioProyecto::contexto_para_vista_previa(raiz)
        .and_then(|contexto| crate::configuracion_agente_proyecto::cargar_configuracion(&contexto));
    match leida {
        Ok(configuracion) => Some(configuracion),
        Err(error) => {
            crate::error::registrar(
                &error,
                "leer el idioma del documento del proyecto para el servidor MCP",
            );
            None
        }
    }
}
