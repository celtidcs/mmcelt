//! El léame de la carpeta de trabajo con agentes.
//!
//! Es texto plano, sin símbolos de Markdown, porque lo abre una persona con el editor que tenga
//! a mano. Cita los nombres reales de lo que hay en la carpeta, en el idioma en que se crearon,
//! cuántas copias de seguridad se conservan y la ruta completa del archivo de preferencias en el
//! que se cambia esa cifra. Solo se reescribe si su contenido cambia, para no tocar la fecha del
//! archivo ni despertar a quien lo esté vigilando.

use super::CarpetaParaPersonas;
use crate::error::{AppError, AppResult};
use crate::textos::Texto;
use std::path::{Path, PathBuf};

/// Nombre del archivo de preferencias que cita el léame si no se puede saber su ruta completa.
const ARCHIVO_DE_PREFERENCIAS_SIN_RUTA: &str = "preferencias.json";

/// La ruta del archivo de preferencias que cita el léame: la completa de este equipo, o solo su
/// nombre si no se puede determinar la carpeta de datos del usuario.
pub(crate) fn preferencias_para_el_leeme() -> PathBuf {
    crate::preferencias::ruta_de_las_preferencias()
        .unwrap_or_else(|| PathBuf::from(ARCHIVO_DE_PREFERENCIAS_SIN_RUTA))
}

/// Compone el léame de una carpeta visible.
///
/// # Parámetros
/// - `carpeta`: la carpeta visible, de la que se toman los nombres reales de sus elementos.
/// - `copias_por_archivo`: cuántas copias de seguridad se conservan de cada archivo.
/// - `preferencias`: la ruta del archivo de preferencias que se cita; ver
///   [`preferencias_para_el_leeme`]. Las pruebas inyectan una.
pub(crate) fn componer(
    carpeta: &CarpetaParaPersonas,
    copias_por_archivo: usize,
    preferencias: &Path,
) -> String {
    let nombre = |texto| {
        carpeta
            .ruta_de(texto)
            .file_name()
            .map(|nombre| nombre.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let idioma = carpeta.idioma();
    Texto::LeemeDeLaCarpetaDeTrabajo
        .en(idioma)
        .replace("{historial}", &nombre(Texto::NombreDelHistorialDeEncargos))
        .replace("{envios}", &nombre(Texto::CarpetaDeLosEnvios))
        .replace("{copias}", &nombre(Texto::CarpetaDeLasCopiasDeSeguridad))
        .replace("{encargo}", Texto::NombreDelEncargoDelEnvio.en(idioma))
        .replace(
            "{instrucciones}",
            Texto::NombreDeLasInstruccionesDelEnvio.en(idioma),
        )
        .replace("{datos}", Texto::NombreDeLosDatosDelEnvio.en(idioma))
        .replace("{copias_por_archivo}", &copias_por_archivo.to_string())
        .replace("{preferencias}", &preferencias.display().to_string())
}

/// Escribe el léame de la carpeta visible si falta o si su contenido ha cambiado.
///
/// La cifra de copias es la que tenga elegida el usuario en sus preferencias.
///
/// # Errores
/// Devuelve el error de crear la carpeta, de leer el léame que había o de escribir el nuevo.
///
/// # Efectos secundarios
/// Crea la carpeta visible si no existía.
pub(crate) fn actualizar(carpeta: &CarpetaParaPersonas) -> AppResult<()> {
    escribir(carpeta, crate::preferencias::copias_de_seguridad_elegidas())
}

/// Escribe el léame con una cifra de copias dada, si su contenido ha cambiado.
///
/// Cita el archivo de preferencias de [`preferencias_para_el_leeme`].
///
/// # Errores
/// Los de [`actualizar`].
pub(crate) fn escribir(carpeta: &CarpetaParaPersonas, copias_por_archivo: usize) -> AppResult<()> {
    let ruta = carpeta.ruta_de(Texto::NombreDelLeemeDeLaCarpeta);
    let contenido = componer(carpeta, copias_por_archivo, &preferencias_para_el_leeme());
    match std::fs::read_to_string(&ruta) {
        Ok(anterior) if anterior == contenido => return Ok(()),
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(AppError::lectura(&ruta, error)),
    }
    std::fs::create_dir_all(carpeta.ruta())
        .map_err(|error| AppError::escritura(carpeta.ruta(), error))?;
    crate::storage::escribir_de_forma_atomica(&ruta, contenido.as_bytes())
}
