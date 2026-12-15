//! Nombre de las copias de seguridad que se guardan junto a su original.
//!
//! Una copia se llama como el archivo original completo, más la marca de tiempo y la
//! terminación `.bak`: `config.toml.20260823-101530.bak`. Si dos copias coinciden en el mismo
//! segundo, la segunda lleva un número: `config.toml.20260823-101530-2.bak`. El prefijo común
//! de todas las copias de un archivo es su nombre completo seguido de un punto, y la poda lo usa
//! para reconocer exactamente las copias de ese original y ningún otro archivo.

use crate::carpeta_de_trabajo::marcas_de_tiempo::primer_nombre_libre_con;
use std::path::{Path, PathBuf};

/// Formato de la marca de tiempo que distingue una copia de otra.
///
/// Hasta el segundo: dos escrituras del mismo archivo dentro del mismo segundo son
/// improbables, y el desempate lo resuelve [`nombre_libre`] añadiendo un número.
const FORMATO_MARCA: &str = "%Y%m%d-%H%M%S";

/// Terminación de todas las copias junto al original.
pub(super) const TERMINACION_DE_LAS_COPIAS: &str = ".bak";

/// Prefijo común del nombre de todas las copias de un archivo, hasta el punto que precede a
/// la marca de tiempo: `config.toml.` para `config.toml`.
///
/// Se compone con el nombre completo del original, extensión incluida, para que no haya dos
/// originales con el mismo prefijo: antes, un archivo sin extensión `x` y otro llamado `x.bak`
/// compartían `x.bak.`, y la poda de uno podía borrar las copias del otro. Con el nombre
/// completo, las copias de `x` empiezan por `x.` seguido directamente de las cifras de la
/// fecha, y las de `x.bak` por `x.bak.`, que no son cifras.
///
/// # Devuelve
/// El prefijo, o `None` si la ruta no tiene nombre de archivo.
pub(super) fn prefijo_de_las_copias(ruta: &Path) -> Option<String> {
    let nombre = ruta.file_name()?.to_string_lossy();
    Some(format!("{nombre}."))
}

/// Compone un nombre de copia que no esté ya ocupado.
///
/// Parte del nombre con marca de tiempo y, si ese archivo ya existe —dos escrituras dentro
/// del mismo segundo—, va probando con un número al final hasta encontrar uno libre. Sin
/// esto, la copia de esas dos escrituras seguiría pisándose, que es justo lo que este módulo
/// existe para evitar. El desempate es el mismo que el de las copias de la carpeta visible
/// ([`primer_nombre_libre_con`]), con el mismo límite de intentos.
///
/// # Parámetros
/// - `ruta`: el archivo original.
///
/// # Devuelve
/// Una ruta que no existe en el momento de comprobarlo; si todas las candidatas lo están, la
/// última, y el error lo dará la copia.
pub(super) fn nombre_libre(ruta: &Path) -> PathBuf {
    let prefijo = prefijo_de_las_copias(ruta).unwrap_or_default();
    let marca = jiff::ZonedDateTime::now()
        .strftime(FORMATO_MARCA)
        .to_string();
    let nombre = primer_nombre_libre_con(
        |repeticion| nombre_con_repeticion(&prefijo, &marca, repeticion),
        |candidato| ruta.with_file_name(candidato).exists(),
    );
    ruta.with_file_name(nombre)
}

/// El nombre de una copia con su número de repetición; la primera no lleva número.
///
/// # Parámetros
/// - `prefijo`: el de [`prefijo_de_las_copias`].
/// - `marca`: la marca de tiempo con el formato [`FORMATO_MARCA`].
/// - `repeticion`: 1 para la primera copia de ese segundo, 2 para la segunda...
fn nombre_con_repeticion(prefijo: &str, marca: &str, repeticion: u32) -> String {
    if repeticion <= 1 {
        format!("{prefijo}{marca}{TERMINACION_DE_LAS_COPIAS}")
    } else {
        format!("{prefijo}{marca}-{repeticion}{TERMINACION_DE_LAS_COPIAS}")
    }
}
