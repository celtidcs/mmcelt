//! Los argumentos de `--esperar-encargo` y `--anotar-hilo`, y la carpeta que nombran.
//!
//! Las dos órdenes las ejecuta el agente, no la persona: los fallos se explican por la salida de
//! errores con detalles técnicos, y el código de salida dice si se pudo.

use super::protocolo::agente_por_nombre;
use crate::conectores::IdAgente;
use std::path::{Path, PathBuf};

/// Argumento que precede a la raíz del proyecto.
const ARGUMENTO_CARPETA: &str = "--carpeta";

/// Argumento que precede al nombre corto del agente.
const ARGUMENTO_AGENTE: &str = "--agente";

/// Código de salida de una orden terminada con normalidad.
pub(crate) const SALIDA_CORRECTA: i32 = 0;

/// Código de salida cuando falla el disco.
pub(crate) const SALIDA_FALLO_DE_DISCO: i32 = 1;

/// Código de salida cuando los argumentos o la carpeta no valen.
pub(crate) const SALIDA_ARGUMENTOS_NO_VALIDOS: i32 = 2;

/// Lo que dicen los argumentos de una de las dos órdenes, sin comprobar aún contra el disco.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OpcionesDeLaOrden {
    /// La raíz del proyecto, tal como se escribió.
    pub carpeta: PathBuf,
    /// El agente nombrado con `--agente`, si se nombró.
    pub agente: Option<IdAgente>,
}

/// Lee los argumentos del proceso de la orden `modo` (`--esperar-encargo` o `--anotar-hilo`).
///
/// # Parámetros
/// - `argumentos`: los del proceso, con el nombre del programa en primer lugar.
/// - `modo`: el argumento que eligió la orden; se acepta y se salta.
///
/// # Errores
/// La explicación, si falta la carpeta o un valor, el agente no se conoce o sobra algo.
pub(crate) fn leer_las_opciones(
    argumentos: &[String],
    modo: &str,
) -> Result<OpcionesDeLaOrden, String> {
    let mut carpeta = None;
    let mut agente = None;
    let mut resto = argumentos.iter().skip(1);
    while let Some(argumento) = resto.next() {
        match argumento.as_str() {
            otro if otro == modo => {}
            ARGUMENTO_CARPETA => {
                let valor = resto
                    .next()
                    .ok_or_else(|| format!("falta la ruta tras {ARGUMENTO_CARPETA}"))?;
                carpeta = Some(PathBuf::from(valor));
            }
            ARGUMENTO_AGENTE => {
                let valor = resto
                    .next()
                    .ok_or_else(|| format!("falta el agente tras {ARGUMENTO_AGENTE}"))?;
                agente = Some(agente_por_nombre(valor).ok_or_else(|| {
                    format!("agente «{valor}» desconocido: vale claude, codex o agy")
                })?);
            }
            otro => return Err(format!("argumento desconocido «{otro}»")),
        }
    }
    let carpeta =
        carpeta.ok_or_else(|| format!("falta {ARGUMENTO_CARPETA} <raíz del proyecto>"))?;
    Ok(OpcionesDeLaOrden { carpeta, agente })
}

/// Comprueba que `carpeta` es la raíz de un proyecto al que MMCelt ya ha enviado algo.
///
/// # Devuelve
/// La raíz canónica.
///
/// # Errores
/// La explicación, si no existe, no es una carpeta o no tiene la carpeta de control de MMCelt.
pub(crate) fn raiz_del_proyecto(carpeta: &Path) -> Result<PathBuf, String> {
    let raiz = carpeta
        .canonicalize()
        .map_err(|error| format!("no se puede abrir {}: {error}", carpeta.display()))?;
    let control = raiz.join(crate::proyecto_trabajo::CARPETA_DE_CONTROL);
    if raiz.is_dir() && control.is_dir() {
        Ok(raiz)
    } else {
        Err(format!(
            "{} no es la raíz de un proyecto de MMCelt: falta su carpeta {}",
            carpeta.display(),
            crate::proyecto_trabajo::CARPETA_DE_CONTROL
        ))
    }
}
