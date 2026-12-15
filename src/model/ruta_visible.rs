//! Forma legible de una ruta, sin los prefijos técnicos que añade el sistema.
//!
//! En Windows, `canonicalize` antepone el prefijo de ruta extendida (`\\?\`, o `\\?\UNC\` en una
//! carpeta de red). Sirve al sistema, pero a la persona la confunde y algunas herramientas de
//! consola no lo entienden. Son funciones puras sobre el texto de la ruta: no tocan el disco.
//! Viven en el modelo para que la interfaz, la conexión con los agentes y su lanzador las usen
//! sin depender unos de otros.

use std::path::Path;

/// Prefijo de ruta extendida de una carpeta de red en Windows.
const PREFIJO_EXTENDIDO_DE_RED: &str = r"\\?\UNC\";

/// Prefijo de ruta extendida de Windows para una unidad local.
const PREFIJO_EXTENDIDO: &str = r"\\?\";

/// Comienzo de una ruta de red corriente (`\\servidor\recurso`).
const COMIENZO_DE_RUTA_DE_RED: &str = r"\\";

/// Texto de la ruta sin el prefijo de ruta extendida de Windows.
///
/// Es el único sitio que lo retira: la interfaz lo usa para enseñar rutas y el lanzador de
/// agentes para componer los argumentos de consola.
///
/// # Parámetros
/// - `ruta`: la ruta tal como la devolvió el sistema.
///
/// # Devuelve
/// La ruta sin `\\?\`; una de red, `\\?\UNC\servidor\recurso`, vuelve a `\\servidor\recurso`.
/// Cualquier otra ruta se devuelve igual.
pub fn limpiar_ruta_para_interfaz(ruta: &Path) -> String {
    let texto = ruta.display().to_string();
    if let Some(resto) = texto.strip_prefix(PREFIJO_EXTENDIDO_DE_RED) {
        format!("{COMIENZO_DE_RUTA_DE_RED}{resto}")
    } else if let Some(resto) = texto.strip_prefix(PREFIJO_EXTENDIDO) {
        resto.to_string()
    } else {
        texto
    }
}
