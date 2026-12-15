//! Renombrado, retirada de etiquetas y borrado que pide un agente sobre un nodo.
//!
//! Primero se comprueba, en la frontera y antes de abrir el mapa, que la petición no se
//! contradiga ([`validar_cambios_del_lote`]); después se decide sobre cada nodo.
//!
//! Aquí solo se decide y se cambia el modelo en memoria: nada lee ni escribe el disco, y los
//! rechazos se devuelven como tipos para que quien responde los redacte en el idioma de la
//! persona. Así cada regla se puede probar sin servidor ni archivos.

use super::argumentos::{misma_etiqueta, ActualizacionNodo, ArgumentosSincronizar};
use crate::model::{EstadoRevision, Nodo};

/// Motivo por el que no se puede borrar un nodo que pidió borrar un agente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BorradoRechazado {
    /// El nodo es la raíz del mapa, que sostiene todo lo demás.
    EsLaRaiz,
    /// El nodo no es trabajo exclusivo de la IA: lo escribió, lo revisó o lo corrigió una
    /// persona. Lo que corresponde entonces es descartarlo, no borrarlo.
    NoEsSoloDeLaIa,
    /// El nodo tiene hijos; el dato es cuántos.
    TieneHijos(usize),
}

/// Dice si un nodo lo creó la IA y ninguna persona lo ha tocado desde entonces.
///
/// Solo nace en [`EstadoRevision::GeneradoPorIA`] lo que escribe un agente, y cualquier edición
/// de la persona en la aplicación lo saca de ese estado o deja la marca de contacto humano. El
/// contacto humano lo decide [`Nodo::la_ultima_mano_es_de_la_ia`], el mismo criterio que
/// atribuye los descartes: un nodo que la persona descartó o eligió a mano como «Generado por
/// IA» no se puede borrar. Una corrección escrita también es de la persona, aunque el estado no
/// haya cambiado, así que también cuenta como contacto humano.
///
/// # Parámetros
/// - `nodo`: el nodo que se quiere borrar.
pub(crate) fn nadie_ha_tocado_el_nodo_de_la_ia(nodo: &Nodo) -> bool {
    nodo.review_status == EstadoRevision::GeneradoPorIA
        && nodo.la_ultima_mano_es_de_la_ia()
        && nodo.correction_feedback.trim().is_empty()
}

/// Decide si un agente puede borrar un nodo.
///
/// Borrar es irreversible desde el punto de vista de la persona: no queda nada que revisar. Por
/// eso solo se admite sobre una hoja que la IA escribió y que nadie ha tocado, que es borrar un
/// borrador propio. Todo lo demás se descarta con `status` y la persona decide.
///
/// Las comprobaciones van en este orden, y gana la primera que falla: la raíz; que el nodo sea
/// solo de la IA, porque a un nodo de la persona no le vale de nada borrar antes sus hijos; y
/// por último que no tenga hijos.
///
/// # Parámetros
/// - `nodo`: el nodo que se quiere borrar.
/// - `raiz`: el identificador de la raíz del mapa.
///
/// # Errores
/// El [`BorradoRechazado`] que corresponda.
pub(crate) fn decidir_borrado(nodo: &Nodo, raiz: uuid::Uuid) -> Result<(), BorradoRechazado> {
    if nodo.id == raiz {
        return Err(BorradoRechazado::EsLaRaiz);
    }
    if !nadie_ha_tocado_el_nodo_de_la_ia(nodo) {
        return Err(BorradoRechazado::NoEsSoloDeLaIa);
    }
    if !nodo.children.is_empty() {
        return Err(BorradoRechazado::TieneHijos(nodo.children.len()));
    }
    Ok(())
}

/// Cambia el título de un nodo.
///
/// # Parámetros
/// - `nodo`: el nodo que se renombra.
/// - `nuevo_titulo`: el título que pidió el agente; se guarda sin los espacios de los extremos.
///   La frontera ya ha rechazado el vacío.
///
/// # Devuelve
/// `true` si el título ha cambiado de verdad.
pub(crate) fn renombrar(nodo: &mut Nodo, nuevo_titulo: &str) -> bool {
    let nuevo_titulo = nuevo_titulo.trim();
    if nuevo_titulo.is_empty() || nodo.title == nuevo_titulo {
        return false;
    }
    nodo.title = nuevo_titulo.to_string();
    true
}

/// Quita de un nodo las etiquetas pedidas, sin distinguir mayúsculas de minúsculas.
///
/// Las que el nodo no tiene se ignoran: pedir que no esté algo que ya no está no es un error.
/// La etiqueta `protegida` no se quita nunca, porque es la que deja rastro de que el nodo lo
/// creó un agente.
///
/// # Parámetros
/// - `nodo`: el nodo del que se quitan.
/// - `quitar`: las etiquetas que pidió quitar el agente.
/// - `protegida`: la etiqueta de origen que se conserva siempre.
///
/// # Devuelve
/// `true` si el nodo ha perdido alguna etiqueta.
pub(crate) fn quitar_etiquetas(nodo: &mut Nodo, quitar: &[String], protegida: &str) -> bool {
    let antes = nodo.tags.len();
    nodo.tags.retain(|puesta| {
        let pedida = quitar
            .iter()
            .any(|etiqueta| !etiqueta.trim().is_empty() && misma_etiqueta(puesta, etiqueta));
        !pedida || misma_etiqueta(puesta, protegida)
    });
    nodo.tags.len() != antes
}

/// Combinación de campos de una actualización que no se puede aplicar.
///
/// Se detecta en la frontera, antes de abrir el mapa, porque no depende de lo que haya en él:
/// es la propia petición la que se contradice. Este módulo decide **qué** falla y en **qué**
/// posición, contada desde uno; el mensaje lo redacta quien responde, en el idioma de la persona.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CambioNoValido {
    /// `new_title` llegó sin `id`: renombrar exige señalar el nodo por su UUID.
    NuevoTituloSinId(usize),
    /// `new_title` llegó vacío o hecho solo de espacios.
    NuevoTituloVacio(usize),
    /// La misma etiqueta está a la vez en `tags` y en `remove_tags`.
    EtiquetaParaAnadirYQuitar {
        /// Posición de la actualización, contada desde uno.
        numero: usize,
        /// La etiqueta en conflicto, tal como llegó en `tags`.
        etiqueta: String,
    },
    /// `delete` llegó sin `id`: borrar exige señalar el nodo por su UUID.
    BorradoSinId(usize),
    /// `delete` llegó junto con otros cambios del nodo.
    BorradoConOtrosCampos(usize),
}

/// Valida en todo el lote las combinaciones de renombrado, retirada de etiquetas y borrado.
///
/// # Errores
///
/// El primer [`CambioNoValido`] del lote, en el orden en que llegó.
///
/// # Parámetros
/// - `argumentos`: el lote completo que pidió sincronizar el agente.
pub(crate) fn validar_cambios_del_lote(
    argumentos: &ArgumentosSincronizar,
) -> Result<(), CambioNoValido> {
    for (posicion, actualizacion) in argumentos.node_updates.iter().enumerate() {
        validar_cambios(actualizacion, posicion)?;
    }
    Ok(())
}

/// Valida las combinaciones de renombrado, retirada de etiquetas y borrado.
///
/// Las reglas son:
/// - `delete` exige `id` y no admite ningún otro cambio; `title` sí, porque es identidad y
///   sirve para comprobar que el UUID es el del nodo que el agente cree.
/// - `new_title` exige `id` y no puede estar vacío.
/// - Una etiqueta no puede estar a la vez en `tags` y en `remove_tags`.
///
/// # Parámetros
/// - `actualizacion`: la actualización que se valida.
/// - `posicion`: el lugar de la actualización en `node_updates`, contado desde cero.
///
/// # Errores
/// El primer [`CambioNoValido`] que se encuentra, con la posición contada desde uno.
fn validar_cambios(
    actualizacion: &ActualizacionNodo,
    posicion: usize,
) -> Result<(), CambioNoValido> {
    let numero = posicion + 1;
    let tiene_id = actualizacion
        .nodo
        .id
        .as_deref()
        .is_some_and(|id| !id.trim().is_empty());

    if actualizacion.delete {
        if !tiene_id {
            return Err(CambioNoValido::BorradoSinId(numero));
        }
        if trae_cambios_ademas_de_la_identidad(actualizacion) {
            return Err(CambioNoValido::BorradoConOtrosCampos(numero));
        }
        return Ok(());
    }

    if let Some(nuevo_titulo) = actualizacion.new_title.as_deref() {
        if !tiene_id {
            return Err(CambioNoValido::NuevoTituloSinId(numero));
        }
        if nuevo_titulo.trim().is_empty() {
            return Err(CambioNoValido::NuevoTituloVacio(numero));
        }
    }

    match etiqueta_para_anadir_y_quitar(actualizacion) {
        Some(etiqueta) => Err(CambioNoValido::EtiquetaParaAnadirYQuitar {
            numero,
            etiqueta: etiqueta.to_string(),
        }),
        None => Ok(()),
    }
}

/// Dice si la actualización trae algún campo además de `id` y `title`.
///
/// Cuenta la presencia del campo, no su contenido: una cadena vacía junto a `delete` revela
/// igualmente que el agente mezcla dos operaciones.
fn trae_cambios_ademas_de_la_identidad(actualizacion: &ActualizacionNodo) -> bool {
    actualizacion.parent_id.is_some()
        || actualizacion.parent_title.is_some()
        || actualizacion.status.is_some()
        || actualizacion.notes.is_some()
        || actualizacion.priority.is_some()
        || actualizacion.role.is_some()
        || actualizacion.tags.is_some()
        || actualizacion.file_path.is_some()
        || actualizacion.new_title.is_some()
        || actualizacion.remove_tags.is_some()
}

/// Devuelve la primera etiqueta de `tags` que también figura en `remove_tags`.
fn etiqueta_para_anadir_y_quitar(actualizacion: &ActualizacionNodo) -> Option<&str> {
    let anadidas = actualizacion.tags.as_deref().unwrap_or_default();
    let quitadas = actualizacion.remove_tags.as_deref().unwrap_or_default();
    anadidas
        .iter()
        .map(String::as_str)
        .filter(|etiqueta| !etiqueta.trim().is_empty())
        .find(|etiqueta| {
            quitadas
                .iter()
                .any(|quitada| misma_etiqueta(etiqueta, quitada))
        })
}
