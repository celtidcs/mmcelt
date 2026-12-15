//! Copias de seguridad de un archivo antes de sobrescribirlo.
//!
//! Existe para que haya **una sola** forma de guardar lo que se va a pisar. Había dos, y
//! divergieron: la de la configuración de los agentes ponía marca de tiempo en el nombre, y
//! la del servidor MCP usaba siempre el mismo, `archivo.mmcelt.bak`.
//!
//! Esa diferencia no era cosmética. El servidor promete que no sobrescribe en silencio, pero
//! como el nombre era fijo y copiar sobrescribe sin avisar, bastaba con que un agente
//! escribiera dos veces sobre el mismo archivo para que la segunda copia machacara a la
//! primera: el trabajo del usuario quedaba fuera del disco, y lo que se conservaba era el
//! primer intento del propio agente.

use std::path::{Path, PathBuf};

/// Nombre de cada copia junto a su original: marca de tiempo, desempate y prefijo común.
mod nombre_de_la_copia;
/// Poda de las copias antiguas: deja solo las más recientes de cada archivo.
pub(crate) mod poda;

/// Guarda una copia del archivo antes de que se sobrescriba.
///
/// La copia se llama como el original más la marca de tiempo y la extensión `.bak`, de modo
/// que las copias sucesivas conviven en vez de pisarse: `proyecto.mmcelt.20260823-101530.bak`.
///
/// # Parámetros
/// - `ruta`: el archivo que está a punto de sobrescribirse.
///
/// # Devuelve
/// La ruta de la copia creada, o `None` si el archivo no existía y no había nada que copiar.
///
/// # Errores
/// Devuelve el error del sistema si la copia no se puede escribir.
pub fn copiar_antes_de_sobrescribir(ruta: &Path) -> std::io::Result<Option<PathBuf>> {
    if !ruta.exists() {
        return Ok(None);
    }

    let destino = nombre_de_la_copia::nombre_libre(ruta);
    std::fs::copy(ruta, &destino)?;
    Ok(Some(destino))
}

/// Guarda una copia del archivo antes de sobrescribirlo y borra las más antiguas que sobren.
///
/// Es la forma de copiar de la configuración de los agentes: la copia queda junto al original,
/// con el nombre de [`copiar_antes_de_sobrescribir`], y de las de ese mismo archivo se
/// conservan las que haya elegido el usuario (`copias_de_seguridad_por_archivo` en sus
/// preferencias). Solo se borran archivos con el nombre exacto de una copia de ese original, y
/// nunca la que se acaba de hacer.
///
/// # Parámetros
/// - `ruta`: el archivo que está a punto de sobrescribirse.
///
/// # Devuelve
/// La ruta de la copia creada, o `None` si el archivo no existía y no había nada que copiar.
///
/// # Errores
/// Devuelve el error del sistema si la copia no se puede escribir. Un fallo al borrar las
/// copias antiguas no impide la escritura que viene después: se registra y se sigue.
pub fn copiar_y_conservar_las_ultimas(ruta: &Path) -> std::io::Result<Option<PathBuf>> {
    let copia = copiar_antes_de_sobrescribir(ruta)?;
    if let Some(recien_hecha) = &copia {
        poda::podar_las_copias_junto_al_original(ruta, recien_hecha);
    }
    Ok(copia)
}
