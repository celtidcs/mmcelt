//! La acción que se ejecuta cuando el agente entrega su trabajo final, como mucho una vez por
//! bloqueo.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use super::AlTerminar;

/// La acción de fin de un bloqueo, con la constancia de si ya se ejecutó.
///
/// Cada mirada al disco lleva una copia de la acción, y puede haber más de una mirada en vuelo
/// para el mismo bloqueo: una que tardó en volver y otra pedida después. Las copias comparten
/// la constancia, así que la primera que ve el trabajo terminado la ejecuta y las demás ya no.
///
/// Invariante: la acción se ejecuta como mucho una vez entre todas las copias de un mismo
/// bloqueo. Un bloqueo nuevo crea una acción nueva, con su propia constancia.
#[derive(Clone)]
pub(crate) struct AccionDelFin {
    /// Lo que pidió quien bloqueó el mapa.
    accion: AlTerminar,
    /// Si alguna copia ya la ejecutó.
    ejecutada: Arc<AtomicBool>,
}

impl AccionDelFin {
    /// Prepara la acción de fin de un bloqueo nuevo, todavía sin ejecutar.
    ///
    /// # Parámetros
    /// - `accion`: lo que hay que hacer cuando el agente entregue su trabajo final.
    pub(crate) fn nueva(accion: AlTerminar) -> Self {
        Self {
            accion,
            ejecutada: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Ejecuta la acción si ninguna copia la ha ejecutado aún, y deja constancia de ello.
    ///
    /// # Parámetros
    /// - `ruta_mapa`: el mapa sobre el que trabajaba el agente.
    ///
    /// # Devuelve
    /// `true` si la ha ejecutado esta llamada; `false` si ya se había ejecutado antes.
    pub(crate) fn ejecutar_una_sola_vez(&self, ruta_mapa: &Path) -> bool {
        if self.ejecutada.swap(true, Ordering::SeqCst) {
            return false;
        }
        (self.accion)(ruta_mapa);
        true
    }
}
