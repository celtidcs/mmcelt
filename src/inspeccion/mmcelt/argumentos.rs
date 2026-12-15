//! # Argumentos del modo de inspección de MMCelt
//!
//! `mmcelt --inspeccion --carpeta <ruta> [--idioma <etiqueta>]`. La carpeta es obligatoria: es la
//! única en la que la inspección lee y escribe. El idioma se da con una etiqueta como las del
//! sistema (`es`, `en-GB`, `zh_CN`); sin él, la interfaz sale en castellano, que es el idioma de
//! fábrica de las preferencias.

use crate::textos::Idioma;
use inspeccion_egui::{CarpetaConfinada, CodigoDeFallo, Fallo};
use std::path::PathBuf;

/// Argumento que activa el modo. Se acepta y se salta al leer el resto.
const ARGUMENTO_DEL_MODO: &str = "--inspeccion";

/// Argumento que precede a la carpeta autorizada.
const ARGUMENTO_CARPETA: &str = "--carpeta";

/// Argumento que precede a la etiqueta del idioma.
const ARGUMENTO_IDIOMA: &str = "--idioma";

/// Lo que piden los argumentos, ya comprobado contra el disco.
#[derive(Debug, Clone)]
pub(crate) struct OpcionesDeInspeccion {
    /// La única carpeta en la que se lee y se escribe.
    pub(crate) carpeta: CarpetaConfinada,
    /// El idioma de la interfaz.
    pub(crate) idioma: Idioma,
}

/// Lee los argumentos y comprueba la carpeta.
///
/// # Parámetros
/// - `argumentos`: los del proceso, con el nombre del programa en primer lugar.
///
/// # Errores
/// [`CodigoDeFallo::ArgumentosNoValidos`] o [`CodigoDeFallo::RutaInexistente`].
pub(crate) fn leer(argumentos: &[String]) -> Result<OpcionesDeInspeccion, Fallo> {
    let (carpeta, idioma) = interpretar(argumentos)?;
    Ok(OpcionesDeInspeccion {
        carpeta: CarpetaConfinada::nueva(&carpeta)?,
        idioma,
    })
}

/// Interpreta los argumentos sin tocar el disco.
///
/// # Devuelve
/// La carpeta pedida, tal como se escribió, y el idioma.
pub(crate) fn interpretar(argumentos: &[String]) -> Result<(PathBuf, Idioma), Fallo> {
    let no_valido = |detalle: String| Fallo::nuevo(CodigoDeFallo::ArgumentosNoValidos, detalle);
    let mut carpeta = None;
    let mut idioma = Idioma::default();
    let mut resto = argumentos.iter().skip(1);
    while let Some(argumento) = resto.next() {
        match argumento.as_str() {
            ARGUMENTO_DEL_MODO => {}
            ARGUMENTO_CARPETA => {
                let valor = resto
                    .next()
                    .ok_or_else(|| no_valido(format!("falta la ruta tras {ARGUMENTO_CARPETA}")))?;
                carpeta = Some(PathBuf::from(valor));
            }
            ARGUMENTO_IDIOMA => {
                let valor = resto.next().ok_or_else(|| {
                    no_valido(format!("falta la etiqueta tras {ARGUMENTO_IDIOMA}"))
                })?;
                idioma = Idioma::desde_etiqueta_del_sistema(valor)
                    .ok_or_else(|| no_valido(format!("idioma «{valor}» no disponible")))?;
            }
            otro => return Err(no_valido(format!("argumento desconocido «{otro}»"))),
        }
    }
    let carpeta = carpeta.ok_or_else(|| {
        no_valido(format!(
            "falta {ARGUMENTO_CARPETA} <ruta>: la inspección necesita una carpeta propia"
        ))
    })?;
    Ok((carpeta, idioma))
}
