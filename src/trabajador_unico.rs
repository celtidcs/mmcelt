//! Un trabajador estable que hace un encargo cada vez, fuera del hilo de la interfaz.
//!
//! Abrir un mapa o mirar si un agente ha terminado leen el disco, que puede tardar, sobre todo
//! en una unidad de red o sincronizada. La interfaz pide el encargo y sigue dibujando; el
//! trabajador lo hace en su hilo y despierta a la interfaz al terminar, que recoge el resultado
//! en un fotograma posterior. Mientras uno está pendiente de recoger, no se pide otro, para que
//! dos resultados no se pisen. Si no se puede crear el hilo, el encargo se hace en el momento.

use crate::error::AppError;
use std::sync::mpsc::{
    channel, sync_channel, Receiver, Sender, SyncSender, TryRecvError, TrySendError,
};
use std::sync::Arc;
use std::thread::JoinHandle;

/// Cuántos encargos pueden esperar en [`TrabajadorConUnaEspera`] mientras se hace otro.
///
/// Uno basta: un segundo encargo de la misma clase que llega mientras se hace el primero verá
/// el estado más reciente del disco, así que guardar más repeticiones no aporta nada.
const ENCARGOS_EN_ESPERA: usize = 1;

/// Lo que el trabajador sabe hacer con cada encargo.
pub(crate) type Tarea<P, R> = Arc<dyn Fn(&P) -> R + Send + Sync>;

/// El trabajador y el encargo pedido que aún no se ha recogido.
pub(crate) struct TrabajadorUnico<P, R> {
    solicitudes: Option<Sender<P>>,
    resultados: Receiver<R>,
    trabajador: Option<JoinHandle<()>>,
    /// La misma tarea que usa el trabajador, para hacer el encargo en el momento si no hay hilo.
    tarea: Tarea<P, R>,
    /// El resultado de un encargo hecho en el momento, a la espera de recogerse.
    hecho_sin_hilo: Option<R>,
    /// Si hay un encargo pedido cuyo resultado no se ha recogido.
    en_curso: bool,
}

/// Lanza el hilo `nombre` con `cuerpo`.
///
/// Si el sistema no deja crearlo, lo registra con `consecuencia` (qué se hará sin él) y devuelve
/// `None`: quien lo pide sigue funcionando sin ese hilo, nunca entra en pánico.
pub(crate) fn lanzar_hilo(
    nombre: &str,
    consecuencia: &str,
    cuerpo: impl FnOnce() + Send + 'static,
) -> Option<std::thread::JoinHandle<()>> {
    match std::thread::Builder::new()
        .name(nombre.to_string())
        .spawn(cuerpo)
    {
        Ok(hilo) => Some(hilo),
        Err(error) => {
            crate::error::registrar(&AppError::escritura(nombre, error), consecuencia);
            None
        }
    }
}

impl<P: Send + 'static, R: Send + 'static> TrabajadorUnico<P, R> {
    /// Arranca el hilo `nombre`, que hace cada encargo con `tarea` y despierta a `ctx` al
    /// terminarlo.
    pub(crate) fn nuevo(ctx: egui::Context, nombre: &str, tarea: Tarea<P, R>) -> Self {
        let (solicitudes_tx, solicitudes_rx) = channel::<P>();
        let (resultados_tx, resultados) = channel::<R>();
        let del_trabajador = tarea.clone();
        let trabajador = lanzar_hilo(
            nombre,
            "crear un trabajador; sus encargos se harán en el hilo de la interfaz",
            move || {
                atender_encargos(&solicitudes_rx, &resultados_tx, &ctx, |peticion| {
                    del_trabajador(&peticion)
                });
            },
        );
        let solicitudes = trabajador.as_ref().map(|_| solicitudes_tx);
        Self {
            solicitudes,
            resultados,
            trabajador,
            tarea,
            hecho_sin_hilo: None,
            en_curso: false,
        }
    }

    /// Un trabajador sin hilo, como si no se hubiera podido crear.
    #[cfg(test)]
    pub(crate) fn sin_hilo(tarea: Tarea<P, R>) -> Self {
        let (_, resultados) = channel::<R>();
        Self {
            solicitudes: None,
            resultados,
            trabajador: None,
            tarea,
            hecho_sin_hilo: None,
            en_curso: false,
        }
    }

    /// Pide hacer un encargo sin esperar.
    ///
    /// # Devuelve
    /// `false`, sin pedir nada, si ya hay otro en curso: sus resultados se pisarían.
    pub(crate) fn solicitar(&mut self, peticion: P) -> bool {
        if self.en_curso {
            return false;
        }
        self.en_curso = true;
        let peticion = match &self.solicitudes {
            Some(solicitudes) => match solicitudes.send(peticion) {
                Ok(()) => return true,
                Err(devuelta) => devuelta.0,
            },
            None => peticion,
        };
        self.hecho_sin_hilo = Some((self.tarea)(&peticion));
        true
    }

    /// Dice si hay un encargo pedido cuyo resultado no se ha recogido.
    pub(crate) fn hay_uno_en_curso(&self) -> bool {
        self.en_curso
    }

    /// Recoge el resultado del encargo, si ya está, sin esperar.
    pub(crate) fn intentar_recibir(&mut self) -> Option<R> {
        let resultado = match self.hecho_sin_hilo.take() {
            Some(resultado) => Some(resultado),
            None => match self.resultados.try_recv() {
                Ok(resultado) => Some(resultado),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => {
                    self.en_curso = false;
                    None
                }
            },
        };
        if resultado.is_some() {
            self.en_curso = false;
        }
        resultado
    }
}

impl<P, R> Drop for TrabajadorUnico<P, R> {
    fn drop(&mut self) {
        // Cerrar el emisor deja que el trabajador termine lo pedido y salga de `recv`.
        self.solicitudes.take();
        esperar_al_hilo(self.trabajador.take());
    }
}

/// Bucle del hilo de un trabajador: hace cada encargo, envía su resultado y despierta a `ctx`.
///
/// Termina cuando se cierra el emisor de encargos o cuando nadie recoge ya los resultados.
fn atender_encargos<P, R>(
    solicitudes: &Receiver<P>,
    resultados: &Sender<R>,
    ctx: &egui::Context,
    tarea: impl Fn(P) -> R,
) {
    while let Ok(peticion) = solicitudes.recv() {
        if resultados.send(tarea(peticion)).is_err() {
            break;
        }
        ctx.request_repaint();
    }
}

/// Espera a que termine el hilo de un trabajador, si llegó a crearse.
///
/// Un hilo que terminó con pánico no se propaga: al soltar el trabajador ya no hay nada que
/// recoger de él.
fn esperar_al_hilo(hilo: Option<JoinHandle<()>>) {
    if let Some(hilo) = hilo {
        let _ = hilo.join();
    }
}

/// Un trabajador que hace sus encargos en orden y admite uno en espera mientras hace otro.
///
/// Es el de los trabajos que la interfaz puede volver a pedir antes de recoger el anterior: el
/// envío a un agente y la carga de un cambio de fuera. A diferencia de [`TrabajadorUnico`], no
/// hace nada en el hilo de la interfaz: si el hilo no se pudo crear, rechaza los encargos.
pub(crate) struct TrabajadorConUnaEspera<P, R> {
    solicitudes: Option<SyncSender<P>>,
    resultados: Receiver<R>,
    trabajador: Option<JoinHandle<()>>,
}

impl<P: Send + 'static, R: Send + 'static> TrabajadorConUnaEspera<P, R> {
    /// Arranca el hilo `nombre`, que hace cada encargo con `tarea` y despierta a `ctx`.
    ///
    /// # Parámetros
    /// - `consecuencia`: qué deja de funcionar si el hilo no se puede crear; se registra.
    pub(crate) fn nuevo(
        ctx: egui::Context,
        nombre: &str,
        consecuencia: &str,
        tarea: impl Fn(P) -> R + Send + 'static,
    ) -> Self {
        let (solicitudes_tx, solicitudes_rx) = sync_channel::<P>(ENCARGOS_EN_ESPERA);
        // Los resultados no bloquean al trabajador durante el cierre. En la práctica hay como
        // máximo dos (uno hecho y otro en espera), porque la entrada sí está acotada.
        let (resultados_tx, resultados) = channel::<R>();
        let trabajador = lanzar_hilo(nombre, consecuencia, move || {
            atender_encargos(&solicitudes_rx, &resultados_tx, &ctx, tarea);
        });
        Self {
            solicitudes: trabajador.as_ref().map(|_| solicitudes_tx),
            resultados,
            trabajador,
        }
    }

    /// Entrega un encargo sin esperar a que se haga.
    ///
    /// # Devuelve
    /// `false`, sin encargar nada, si ya hay uno en espera o el hilo no existe.
    pub(crate) fn solicitar(&self, peticion: P) -> bool {
        let Some(solicitudes) = &self.solicitudes else {
            return false;
        };
        match solicitudes.try_send(peticion) {
            Ok(()) => true,
            Err(TrySendError::Full(_) | TrySendError::Disconnected(_)) => false,
        }
    }

    /// Recoge el resultado más antiguo que esté listo, sin esperar.
    pub(crate) fn intentar_recibir(&self) -> Option<R> {
        self.resultados.try_recv().ok()
    }

    /// Recoge el último resultado listo, sin esperar, y descarta los anteriores.
    pub(crate) fn recibir_el_ultimo(&self) -> Option<R> {
        let mut ultimo = None;
        while let Some(resultado) = self.intentar_recibir() {
            ultimo = Some(resultado);
        }
        ultimo
    }
}

impl<P, R> Drop for TrabajadorConUnaEspera<P, R> {
    fn drop(&mut self) {
        // Cerrar primero el emisor despierta a un trabajador que esté esperando `recv`.
        self.solicitudes.take();
        esperar_al_hilo(self.trabajador.take());
    }
}
