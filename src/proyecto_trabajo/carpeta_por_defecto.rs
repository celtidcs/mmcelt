//! Carpeta de mapas que MMCelt propone por omisión, y que crea él mismo cuando hace falta.
//!
//! Con un mapa sin guardar, la carpeta de trabajo es la que propone el programa
//! (`Documentos/MapasMentales` o su equivalente). Si todavía no existe, MMCelt la crea en el
//! momento en que la necesita, porque es suya. Una carpeta que eligió la persona, o la de un
//! mapa guardado, no se crea nunca a sus espaldas: si falta, la validación del proyecto sigue
//! avisando de que no existe.
//!
//! La decisión es una función pura (`decidir`); la única que toca el disco es
//! `crear_la_carpeta_por_defecto_si_falta`.

use crate::error::{AppError, AppResult, MotivoCarpetaInvalida};
use std::path::Path;

/// Lo que hay que hacer con la carpeta de trabajo antes de usarla como proyecto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DecisionSobreLaCarpeta {
    /// Se usa tal cual. Si no vale como proyecto, la validación posterior lo dirá.
    UsarTalCual,
    /// Es la carpeta por omisión de MMCelt y falta en el disco: se crea antes de usarla.
    CrearLaPorDefecto,
}

/// Decide si hay que crear la carpeta de trabajo antes de usarla.
///
/// # Parámetros
/// - `en_uso`: la carpeta de trabajo actual.
/// - `por_defecto`: la carpeta que MMCelt propone por omisión, o `None` si no se conoce. Las
///   aplicaciones de prueba la dejan en `None` para no tocar nunca la carpeta de documentos real.
/// - `existe`: si `en_uso` existe ya en el disco.
///
/// # Devuelve
/// [`DecisionSobreLaCarpeta::CrearLaPorDefecto`] solo si `en_uso` es la carpeta por omisión y no
/// existe; en cualquier otro caso, [`DecisionSobreLaCarpeta::UsarTalCual`].
pub(crate) fn decidir(
    en_uso: &Path,
    por_defecto: Option<&Path>,
    existe: bool,
) -> DecisionSobreLaCarpeta {
    let Some(por_defecto) = por_defecto else {
        return DecisionSobreLaCarpeta::UsarTalCual;
    };
    if existe || !es_la_misma_carpeta(en_uso, por_defecto) {
        return DecisionSobreLaCarpeta::UsarTalCual;
    }
    DecisionSobreLaCarpeta::CrearLaPorDefecto
}

/// Compara dos carpetas sin el prefijo de ruta extendida de Windows, que una ruta resuelta lleva
/// y una sin resolver no.
fn es_la_misma_carpeta(una: &Path, otra: &Path) -> bool {
    let una = crate::model::limpiar_ruta_para_interfaz(una);
    let otra = crate::model::limpiar_ruta_para_interfaz(otra);
    Path::new(&una) == Path::new(&otra)
}

/// Crea la carpeta por omisión de MMCelt si es la que está en uso y todavía no existe.
///
/// Se llama justo antes de validar la carpeta de trabajo como proyecto: al abrir «Proyecto e
/// instrucciones para la IA» y al preparar un envío a un agente.
///
/// # Parámetros
/// - `en_uso`: la carpeta de trabajo actual.
/// - `por_defecto`: la carpeta que MMCelt propone por omisión, o `None` si no se conoce.
///
/// # Errores
/// [`AppError::CarpetaProyectoInvalida`] con el motivo
/// [`MotivoCarpetaInvalida::NoSePudoCrearLaCarpetaPorDefecto`], que lleva la explicación del
/// sistema operativo, si la carpeta por omisión falta y no se puede crear.
///
/// # Efectos secundarios
/// Puede crear la carpeta por omisión y las que le falten por encima. Ninguna otra.
pub(crate) fn crear_la_carpeta_por_defecto_si_falta(
    en_uso: &Path,
    por_defecto: Option<&Path>,
) -> AppResult<()> {
    match decidir(en_uso, por_defecto, en_uso.exists()) {
        DecisionSobreLaCarpeta::UsarTalCual => Ok(()),
        DecisionSobreLaCarpeta::CrearLaPorDefecto => {
            std::fs::create_dir_all(en_uso).map_err(|error| {
                AppError::carpeta_proyecto_invalida(
                    en_uso,
                    MotivoCarpetaInvalida::NoSePudoCrearLaCarpetaPorDefecto {
                        causa: error.to_string(),
                    },
                )
            })
        }
    }
}
