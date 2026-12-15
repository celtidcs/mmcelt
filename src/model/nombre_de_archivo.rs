//! Nombre de archivo que la interfaz propone para un mapa o un documento.
//!
//! Son funciones puras: no tocan el disco. Viven en el modelo para que la interfaz pueda usarlas
//! sin depender del módulo que guarda los archivos. También deciden por su nombre si un archivo
//! es un mapa, cómo se llama el documento para la IA que lo acompaña y qué nombres no valen en
//! ningún sistema.

use std::path::{Path, PathBuf};

/// Caracteres que Windows no admite en un nombre de archivo y que pueden venir en el título
/// de un mapa, incluidos los separadores de ruta de Windows y de Linux
/// (<https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file>).
///
/// La comilla doble va como `\u{22}`: escrita entre comillas simples, los extractores de
/// cadenas de las pruebas de auditoría la tomarían por el principio de una cadena.
const CARACTERES_PROHIBIDOS_EN_NOMBRES: [char; 9] =
    ['/', '\\', ':', '?', '*', '\u{22}', '<', '>', '|'];

/// Nombres que Windows reserva en cualquier carpeta aunque lleven extensión, incluidos los
/// puertos con el número en superíndice (misma fuente que los caracteres prohibidos).
const NOMBRES_RESERVADOS_EN_WINDOWS: [&str; 28] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "COM¹", "COM²", "COM³", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8",
    "LPT9", "LPT¹", "LPT²", "LPT³",
];

/// Extensión de los mapas de MMCelt, sin el punto.
pub const EXTENSION_DE_MAPA: &str = "mmcelt";

/// Extensión de los documentos Markdown que se exportan para la IA, sin el punto.
pub const EXTENSION_MARKDOWN: &str = "md";

/// Sufijo del documento para la IA que acompaña a un mapa (`<mapa>_AI.md`).
///
/// No se traduce: es el nombre que buscan y reescriben el servidor MCP y el envío a un agente,
/// así que el que se propone al exportar tiene que ser el mismo en cualquier idioma.
pub const SUFIJO_DEL_DOCUMENTO_PARA_IA: &str = "AI";

/// Lo que ocupa en un nombre propuesto cada carácter que no se puede usar.
const SUSTITUTO_DE_CARACTER_PROHIBIDO: char = '-';

/// Nombre que se propone cuando el título no deja ninguno válido: vacío, solo espacios o uno
/// que Windows reserva.
///
/// No se traduce, igual que el nombre por defecto de la subcarpeta de código: la función que lo
/// usa no recibe el idioma, y es un nombre de archivo que la persona cambia en el mismo diálogo.
pub const NOMBRE_DE_RESERVA: &str = "mapa";

/// Dice si un archivo es un mapa de MMCelt por su extensión, sin distinguir mayúsculas.
///
/// `PLAN.MMCELT` es el mismo archivo que `plan.mmcelt` en Windows, así que las dos
/// formas cuentan como mapa en cualquier sistema: la decisión no cambia según dónde se ejecute.
pub fn es_ruta_de_mapa(ruta: &Path) -> bool {
    ruta.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case(EXTENSION_DE_MAPA))
}

/// Dice si un carácter no puede ir en un nombre de archivo en ningún sistema.
///
/// Son los de control y los de [`CARACTERES_PROHIBIDOS_EN_NOMBRES`]. Es la regla común de los
/// nombres que propone el programa y de la subcarpeta de código que se le indica al agente.
pub fn es_caracter_prohibido_en_nombres(caracter: char) -> bool {
    caracter.is_control() || CARACTERES_PROHIBIDOS_EN_NOMBRES.contains(&caracter)
}

/// Dice si Windows reserva un nombre de archivo o de carpeta.
///
/// Mira lo que hay antes del primer punto, sin los espacios del final y sin distinguir
/// mayúsculas, porque Windows trata `NUL.txt` y `nul.tar.gz` igual que `NUL`.
pub fn es_nombre_reservado_en_windows(nombre: &str) -> bool {
    let base = match nombre.split_once('.') {
        Some((base, _)) => base,
        None => nombre,
    };
    NOMBRES_RESERVADOS_EN_WINDOWS
        .iter()
        .any(|reservado| reservado.eq_ignore_ascii_case(base.trim_end()))
}

/// Nombre del documento para la IA que corresponde a un mapa con este título o nombre.
///
/// Es la única forma de componerlo: el diálogo de exportar, el envío a un agente y el servidor
/// MCP pasan por aquí, directamente o a través de [`ruta_del_documento_para_ia`], para que un
/// mapa `Plan.MMCELT` dé `Plan_AI.md` en todos ellos y no `Plan.MMCELT_AI.md` en alguno.
///
/// # Parámetros
/// - `nombre_del_mapa`: el título del mapa o el nombre de su archivo, con o sin la extensión
///   `.mmcelt`, que se quita sin distinguir mayúsculas.
///
/// # Devuelve
/// El nombre `<mapa>_AI.md`, sin carpeta.
pub fn nombre_del_documento_para_ia(nombre_del_mapa: &str) -> String {
    nombre_de_archivo_propuesto(
        sin_extension(nombre_del_mapa.trim(), EXTENSION_DE_MAPA),
        SUFIJO_DEL_DOCUMENTO_PARA_IA,
        EXTENSION_MARKDOWN,
    )
}

/// Ruta del documento para la IA que acompaña a un mapa guardado, en su misma carpeta.
///
/// Se parte del nombre del archivo sin su última extensión, sea `.mmcelt` o `.json`, y se
/// compone con [`nombre_del_documento_para_ia`]: `a.b.mmcelt` da `a.b_AI.md`.
///
/// # Parámetros
/// - `ruta_del_mapa`: la ruta del archivo del mapa.
///
/// # Devuelve
/// La ruta `<carpeta>/<mapa>_AI.md`.
pub fn ruta_del_documento_para_ia(ruta_del_mapa: &Path) -> PathBuf {
    let base = ruta_del_mapa
        .file_stem()
        .map(|nombre| nombre.to_string_lossy().into_owned())
        .unwrap_or_default();
    ruta_del_mapa.with_file_name(nombre_del_documento_para_ia(&base))
}

/// El texto sin la extensión `.extension` del final, si la trae, sin distinguir mayúsculas.
fn sin_extension<'a>(texto: &'a str, extension: &str) -> &'a str {
    let punto_y_extension = format!(".{extension}");
    // `get` y no un corte con corchetes: si el corte cae dentro de un carácter de varios
    // bytes, no hay extensión que quitar, y no debe haber pánico.
    texto
        .len()
        .checked_sub(punto_y_extension.len())
        .and_then(|corte| {
            let cola = texto.get(corte..)?;
            let cabeza = texto.get(..corte)?;
            cola.eq_ignore_ascii_case(&punto_y_extension)
                .then_some(cabeza)
        })
        .unwrap_or(texto)
}

/// Compone el nombre que se propone en el diálogo de guardar o exportar.
///
/// Parte del título del mapa: cambia por un guion los caracteres que ningún sistema admite
/// en un nombre de archivo y los de control, y quita la extensión si el título ya la traía,
/// para no proponer `plan.mmcelt.mmcelt`. Si el título no deja nada, o el nombre resultante
/// es uno que Windows reserva (`CON`, `nul`, `COM1`...), se propone [`NOMBRE_DE_RESERVA`].
///
/// # Parámetros
/// - `titulo`: el título del mapa, tal como lo escribió el usuario.
/// - `sufijo`: lo que se añade detrás del título, unido con un guion bajo, como
///   `Correcciones_IA`. Vacío si no se añade nada.
/// - `extension`: la extensión del archivo, sin el punto, como `md`.
///
/// # Devuelve
/// El nombre completo, con su extensión una sola vez.
pub fn nombre_de_archivo_propuesto(titulo: &str, sufijo: &str, extension: &str) -> String {
    let limpio: String = titulo
        .trim()
        .chars()
        .map(|caracter| {
            if es_caracter_prohibido_en_nombres(caracter) {
                SUSTITUTO_DE_CARACTER_PROHIBIDO
            } else {
                caracter
            }
        })
        .collect();
    let base = sin_extension(&limpio, extension);
    let componer = |base: &str| {
        if sufijo.is_empty() {
            base.to_string()
        } else {
            format!("{base}_{sufijo}")
        }
    };

    let mut nombre = componer(base);
    if base.is_empty() || es_nombre_reservado_en_windows(&nombre) {
        nombre = componer(NOMBRE_DE_RESERVA);
    }
    format!("{nombre}.{extension}")
}
