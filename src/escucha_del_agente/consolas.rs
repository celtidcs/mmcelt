//! Las consolas que este MMCelt abrió para cada agente, y si siguen abiertas.
//!
//! El latido de la espera no basta para saberlo: una consola cerrada hace menos de veinte
//! segundos aún parece viva, y una recién sincronizada puede no haber dejado todavía su espera.
//! En Windows, la consola la abre el paso intermedio de MMCelt (`--abrir-en-consola`), que vive
//! exactamente lo que vive el agente; MMCelt conserva su proceso y le pregunta si ha terminado.
//! Conservarlo también impide que el sistema dé su identificador a otro proceso.
//!
//! Fuera de Windows la consola la abre un emulador de terminal que termina enseguida, así que
//! su proceso no dice nada del agente: allí la consola siempre es
//! [`EstadoDeLaConsola::Desconocida`] y manda el latido.

use super::decision::EstadoDeLaConsola;
use crate::conectores::IdAgente;
use std::path::Path;

/// Quien anota las consolas abiertas para cada agente y sabe si siguen abiertas.
///
/// La entrega lo recibe inyectado: el real pregunta al sistema y el de las pruebas responde lo
/// que se le diga.
pub(crate) trait ConsolasAbiertas {
    /// Anota que la consola del proceso `pid` es la de `agente` en el proyecto de raíz `raiz`.
    ///
    /// Sustituye a la que hubiera anotada antes para ese agente y ese proyecto.
    fn anotar(&self, raiz: &Path, agente: IdAgente, pid: u32);

    /// Lo que se sabe de la última consola anotada para `agente` en el proyecto de raíz `raiz`.
    fn estado(&self, raiz: &Path, agente: IdAgente) -> EstadoDeLaConsola;
}

/// Las consolas que abrió este proceso de MMCelt, en un registro común a todos los envíos.
///
/// No tiene estado propio: cada envío crea su lanzador, y el registro tiene que sobrevivirles.
pub(crate) struct ConsolasDelSistema;

impl ConsolasAbiertas for ConsolasDelSistema {
    fn anotar(&self, raiz: &Path, agente: IdAgente, pid: u32) {
        sistema::anotar(raiz, agente, pid);
    }

    fn estado(&self, raiz: &Path, agente: IdAgente) -> EstadoDeLaConsola {
        sistema::estado(raiz, agente)
    }
}

/// Traduce lo que dice el sistema del proceso de una consola.
///
/// # Parámetros
/// - `abierto`: `Some(true)` si el proceso sigue en marcha, `Some(false)` si terminó y `None` si
///   no se sabe (no es un proceso que este MMCelt conserve, o el sistema no respondió).
// Fuera de Windows se llama siempre con `None`: así cada estado tiene en todos los sistemas un
// solo sitio que lo construye, y el programa, que prohíbe el código muerto, compila en todos.
pub(crate) fn estado_por_el_proceso(abierto: Option<bool>) -> EstadoDeLaConsola {
    match abierto {
        Some(true) => EstadoDeLaConsola::Abierta,
        Some(false) => EstadoDeLaConsola::Cerrada,
        None => EstadoDeLaConsola::Desconocida,
    }
}

// El lanzador de Windows le entrega aquí el proceso de cada consola que abre.
#[cfg(windows)]
pub(crate) use sistema::guardar_el_proceso;

// Si el proceso de una consola sigue en marcha: fuera del registro, solo lo usan las pruebas.
#[cfg(all(windows, test))]
pub(crate) use sistema::sigue_abierto;

/// El registro de Windows: los procesos de las consolas y la consola de cada agente.
#[cfg(windows)]
mod sistema {
    use super::estado_por_el_proceso;
    use super::EstadoDeLaConsola;
    use crate::conectores::IdAgente;
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::process::Child;
    use std::sync::{Mutex, PoisonError};

    /// Los procesos de las consolas abiertas, por su identificador.
    ///
    /// Los que terminan se conservan: su identificador anotado sigue diciendo que la consola se
    /// cerró, y mientras se conservan el sistema no se lo da a otro proceso. Son unos pocos por
    /// sesión de MMCelt.
    static PROCESOS: Mutex<BTreeMap<u32, Child>> = Mutex::new(BTreeMap::new());

    /// La última consola anotada para cada proyecto (por su raíz) y agente.
    static ANOTADAS: Mutex<BTreeMap<(PathBuf, IdAgente), u32>> = Mutex::new(BTreeMap::new());

    /// Conserva `proceso`, el del paso intermedio de una consola recién abierta.
    ///
    /// # Devuelve
    /// Su identificador.
    pub(crate) fn guardar_el_proceso(proceso: Child) -> u32 {
        let pid = proceso.id();
        // Un hilo que se cayó con el cerrojo tomado no deja el registro a medias: como mucho
        // falta un proceso, y su consola se vería como desconocida.
        PROCESOS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(pid, proceso);
        pid
    }

    /// Si el proceso `pid` que conserva este MMCelt sigue en marcha.
    ///
    /// # Devuelve
    /// `None` si no es uno de los suyos o el sistema no responde; el fallo queda en el registro.
    pub(crate) fn sigue_abierto(pid: u32) -> Option<bool> {
        let mut procesos = PROCESOS.lock().unwrap_or_else(PoisonError::into_inner);
        let proceso = procesos.get_mut(&pid)?;
        match proceso.try_wait() {
            Ok(None) => Some(true),
            Ok(Some(_)) => Some(false),
            Err(error) => {
                crate::error::registrar(
                    &crate::error::AppError::lectura("consola del agente", error),
                    "comprobar si la consola del agente sigue abierta",
                );
                None
            }
        }
    }

    /// Anota que la consola de `agente` en el proyecto de raíz `raiz` es la del proceso `pid`.
    pub(super) fn anotar(raiz: &Path, agente: IdAgente, pid: u32) {
        ANOTADAS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert((raiz.to_path_buf(), agente), pid);
    }

    /// Lo que se sabe de la consola anotada para `agente` en el proyecto de raíz `raiz`.
    pub(super) fn estado(raiz: &Path, agente: IdAgente) -> EstadoDeLaConsola {
        let anotado = ANOTADAS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&(raiz.to_path_buf(), agente))
            .copied();
        estado_por_el_proceso(anotado.and_then(sigue_abierto))
    }
}

/// Fuera de Windows no hay registro: el proceso que se lanza es el del emulador de terminal, que
/// termina enseguida y no dice nada del agente.
#[cfg(not(windows))]
mod sistema {
    use super::EstadoDeLaConsola;
    use crate::conectores::IdAgente;
    use std::path::Path;

    /// No anota nada: no hay proceso que diga si la consola sigue abierta.
    pub(super) fn anotar(_raiz: &Path, _agente: IdAgente, _pid: u32) {}

    /// Siempre [`EstadoDeLaConsola::Desconocida`]: manda el latido.
    pub(super) fn estado(_raiz: &Path, _agente: IdAgente) -> EstadoDeLaConsola {
        super::estado_por_el_proceso(None)
    }
}
