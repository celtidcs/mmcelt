//! Guarda el mapa en su archivo sin detener la interfaz.
//!
//! Escribir el mapa puede tardar, sobre todo en una unidad de red o sincronizada, y mientras
//! tanto la ventana no respondía. Aquí un único trabajador estable recibe una copia del mapa y
//! su destino, la escribe y calcula la huella del archivo resultante; la interfaz recoge el
//! resultado en un fotograma posterior y lo registra.
//!
//! Los guardados se atienden en el orden en que se piden, de uno en uno: dos seguidos no se
//! cruzan y en el disco queda siempre el último. Si no se puede crear el hilo, el guardado se
//! hace en el momento, como antes, y el resultado se entrega por el mismo camino.
//!
//! El mismo trabajador escribe la copia de recuperación periódica. Al ir por la misma cola, una
//! copia pedida antes de un guardado se escribe antes que él, y el guardado, al registrarse,
//! la descarta ya escrita: nunca queda en el disco una copia más vieja que el archivo.

use crate::envio_agente::{instantanea_guardada, InstantaneaGuardada};
use crate::error::{AppError, AppResult};
use crate::model::{Proyecto, RevisionProyecto};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::Arc;
use std::thread::JoinHandle;

/// Escribe un mapa en un archivo.
pub(crate) use crate::proyectos::EscritorDeMapas;

/// Escribe la copia de recuperación de un mapa en una carpeta de datos, con el archivo del
/// usuario al que corresponde.
pub(crate) type EscritorDeCopias =
    Arc<dyn Fn(&Path, &Proyecto, Option<&Path>) -> AppResult<()> + Send + Sync>;

/// La copia de recuperación de verdad, en el disco.
fn copias_en_disco() -> EscritorDeCopias {
    Arc::new(|carpeta, proyecto, ruta_original| {
        crate::autoguardado::escribir_recuperacion_en(carpeta, proyecto, ruta_original)
    })
}

/// Qué hace un guardado con el archivo del mapa abierto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ModoDelGuardado {
    /// Guarda el mapa en su archivo, que pasa a ser el del mapa abierto.
    Archivo,
    /// Guarda una copia en otro sitio; el mapa abierto sigue con su archivo.
    Copia,
    /// Pone al día `antes`, el archivo anterior, si lo hay, y después guarda el mapa en el
    /// destino, que pasa a ser el suyo. Si `antes` no se puede escribir, el destino no se toca.
    Traslado {
        /// El archivo que se pone al día primero.
        antes: Option<PathBuf>,
        /// El archivo que tenía el mapa al pedir el traslado. Si el traslado falla, los
        /// guardados pedidos detrás hacia el destino nuevo van a este.
        registrado: Option<PathBuf>,
    },
}

impl ModoDelGuardado {
    /// Si el destino pasa a ser el archivo del mapa abierto.
    pub(crate) fn cambia_el_archivo(&self) -> bool {
        !matches!(self, ModoDelGuardado::Copia)
    }
}

/// Un guardado pedido: la copia del mapa tal como estaba al pedirlo, su destino y su modo.
struct TrabajoGuardado {
    proyecto: Proyecto,
    destino: PathBuf,
    modo: ModoDelGuardado,
    /// Si se pidió mientras un traslado a ese mismo destino seguía en curso.
    tras_un_traslado: bool,
}

/// Una copia de recuperación pedida: el mapa tal como estaba, la carpeta de datos y el archivo
/// del usuario al que corresponde.
struct PeticionDeCopia {
    proyecto: Proyecto,
    carpeta: PathBuf,
    ruta_original: Option<PathBuf>,
}

/// Lo que se le pide al trabajador.
enum Trabajo {
    Mapa(TrabajoGuardado),
    Copia(PeticionDeCopia),
}

/// Lo que devuelve el trabajador al terminar una copia de recuperación.
pub(crate) struct ResultadoCopia {
    /// La revisión del mapa que se copió.
    pub revision: RevisionProyecto,
    /// Si la escritura salió bien.
    pub resultado: AppResult<()>,
}

/// Un trabajo terminado.
pub(crate) enum Terminado {
    /// Un guardado del mapa.
    Mapa(ResultadoGuardado),
    /// Una copia de recuperación.
    Copia(ResultadoCopia),
}

/// Lo que devuelve el trabajador al terminar un guardado.
pub(crate) struct ResultadoGuardado {
    /// El destino pedido.
    pub destino: PathBuf,
    /// El modo con que se pidió.
    pub modo: ModoDelGuardado,
    /// Lo que quedó en el archivo: la revisión de la copia y los nodos aún resaltados.
    pub instantanea: InstantaneaGuardada,
    /// Huella del archivo nada más escribirlo, o `None` si no se pudo escribir o leer.
    pub huella: Option<u64>,
    /// Si la escritura salió bien.
    pub resultado: AppResult<()>,
}

/// Cuántos trabajos pedidos faltan por recoger, de cada clase.
#[derive(Default)]
struct EnCurso {
    mapas: usize,
    copias: usize,
}

impl EnCurso {
    /// Cuenta un trabajo recogido.
    fn recogido(&mut self, terminado: &Terminado) {
        match terminado {
            Terminado::Mapa(_) => self.mapas = self.mapas.saturating_sub(1),
            Terminado::Copia(_) => self.copias = self.copias.saturating_sub(1),
        }
    }

    /// Si falta por recoger algún trabajo, de la clase que sea.
    fn hay_alguno(&self) -> bool {
        self.mapas + self.copias > 0
    }
}

/// El trabajador de guardado y los guardados pedidos que aún no se han recogido.
pub(crate) struct GuardadoEnSegundoPlano {
    solicitudes: Option<Sender<Trabajo>>,
    resultados: Receiver<Terminado>,
    trabajador: Option<JoinHandle<()>>,
    /// Quien escribe en el momento si no hay hilo, con los mismos escritores que el trabajador.
    sin_hilo: Escribiente,
    /// Resultados de los trabajos hechos en el momento, a la espera de recogerse.
    hechos_sin_hilo: VecDeque<Terminado>,
    /// Lo pedido cuyo resultado todavía no se ha recogido.
    en_curso: EnCurso,
    /// El destino del último guardado pedido que cambia el archivo del mapa, mientras haya
    /// guardados en curso: es adonde debe ir el siguiente Ctrl+S.
    destino_pendiente: Option<PathBuf>,
    /// Si `destino_pendiente` es el de un traslado todavía sin recoger.
    destino_de_traslado: bool,
    /// Cuántos guardados del mapa se han pedido desde que se creó: quien lee un archivo sabe así
    /// si se pidió alguno mientras leía, hacia el destino que sea.
    pedidos: u64,
}

impl GuardadoEnSegundoPlano {
    /// Arranca el trabajador, que escribe el mapa con `escritor` y la copia de recuperación en
    /// el disco, y despierta a `ctx` al terminar.
    pub(crate) fn nuevo(ctx: egui::Context, escritor: EscritorDeMapas) -> Self {
        Self::con_escritores(ctx, escritor, copias_en_disco())
    }

    /// Arranca el trabajador con un escritor para el mapa y otro para la copia de recuperación.
    pub(crate) fn con_escritores(
        ctx: egui::Context,
        escritor: EscritorDeMapas,
        copias: EscritorDeCopias,
    ) -> Self {
        let (solicitudes_tx, solicitudes_rx) = channel::<Trabajo>();
        let (resultados_tx, resultados) = channel::<Terminado>();
        let mut del_trabajador = Escribiente::nuevo(escritor.clone(), copias.clone());
        let hilo = std::thread::Builder::new()
            .name("mmcelt-guardado".to_string())
            .spawn(move || {
                while let Ok(trabajo) = solicitudes_rx.recv() {
                    let resultado = del_trabajador.atender(trabajo);
                    if resultados_tx.send(resultado).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            });
        let (solicitudes, trabajador) = match hilo {
            Ok(trabajador) => (Some(solicitudes_tx), Some(trabajador)),
            Err(error) => {
                crate::error::registrar(
                    &AppError::escritura("el trabajador de guardado del mapa", error),
                    "crear el trabajador de guardado; se guardará en el hilo de la interfaz",
                );
                (None, None)
            }
        };
        Self {
            solicitudes,
            resultados,
            trabajador,
            sin_hilo: Escribiente::nuevo(escritor, copias),
            hechos_sin_hilo: VecDeque::new(),
            en_curso: EnCurso::default(),
            destino_pendiente: None,
            destino_de_traslado: false,
            pedidos: 0,
        }
    }

    /// Un guardado sin trabajador, como si no se hubiera podido crear el hilo.
    #[cfg(test)]
    pub(crate) fn sin_trabajador(escritor: EscritorDeMapas) -> Self {
        let (_, resultados) = channel::<Terminado>();
        Self {
            solicitudes: None,
            resultados,
            trabajador: None,
            sin_hilo: Escribiente::nuevo(escritor, copias_en_disco()),
            hechos_sin_hilo: VecDeque::new(),
            en_curso: EnCurso::default(),
            destino_pendiente: None,
            destino_de_traslado: false,
            pedidos: 0,
        }
    }

    /// Pide guardar `proyecto` en `destino`, de la forma que dice `modo`, sin esperar a que se
    /// escriba.
    ///
    /// Sin trabajador, o si el trabajador ya no está, se escribe en el momento.
    pub(crate) fn solicitar(
        &mut self,
        proyecto: Proyecto,
        destino: PathBuf,
        modo: ModoDelGuardado,
    ) {
        self.en_curso.mapas += 1;
        self.pedidos += 1;
        let tras_un_traslado = modo == ModoDelGuardado::Archivo
            && self.destino_de_traslado
            && self.destino_pendiente.as_ref() == Some(&destino);
        if modo.cambia_el_archivo() {
            self.destino_pendiente = Some(destino.clone());
            self.destino_de_traslado =
                matches!(modo, ModoDelGuardado::Traslado { .. }) || tras_un_traslado;
        }
        self.enviar(Trabajo::Mapa(TrabajoGuardado {
            proyecto,
            destino,
            modo,
            tras_un_traslado,
        }));
    }

    /// Pide escribir la copia de recuperación de `proyecto` en `carpeta`, sin esperar.
    pub(crate) fn solicitar_copia(
        &mut self,
        proyecto: Proyecto,
        carpeta: PathBuf,
        ruta_original: Option<PathBuf>,
    ) {
        self.en_curso.copias += 1;
        self.enviar(Trabajo::Copia(PeticionDeCopia {
            proyecto,
            carpeta,
            ruta_original,
        }));
    }

    /// Entrega un trabajo al trabajador o, si no lo hay, lo hace en el momento.
    fn enviar(&mut self, trabajo: Trabajo) {
        let trabajo = match &self.solicitudes {
            Some(solicitudes) => match solicitudes.send(trabajo) {
                Ok(()) => return,
                Err(devuelto) => devuelto.0,
            },
            None => trabajo,
        };
        let resultado = self.sin_hilo.atender(trabajo);
        self.hechos_sin_hilo.push_back(resultado);
    }

    /// Dice si hay algún guardado del mapa pedido cuyo resultado no se ha recogido.
    pub(crate) fn hay_guardados_en_curso(&self) -> bool {
        self.en_curso.mapas > 0
    }

    /// Cuántos guardados del mapa se han pedido hasta ahora, a cualquier destino.
    pub(crate) fn guardados_pedidos(&self) -> u64 {
        self.pedidos
    }

    /// Dice si hay algún guardado o alguna copia de recuperación sin recoger.
    pub(crate) fn hay_trabajo_en_curso(&self) -> bool {
        self.en_curso.hay_alguno()
    }

    /// Adonde irá el archivo del mapa cuando terminen los guardados en curso, si alguno lo
    /// cambia.
    pub(crate) fn destino_pendiente(&self) -> Option<&Path> {
        self.destino_pendiente.as_deref()
    }

    /// Recoge el resultado de un trabajo terminado, si lo hay, sin esperar.
    pub(crate) fn intentar_recibir(&mut self) -> Option<Terminado> {
        let resultado = match self.hechos_sin_hilo.pop_front() {
            Some(resultado) => Some(resultado),
            None => match self.resultados.try_recv() {
                Ok(resultado) => Some(resultado),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => {
                    // El trabajador ya no está: lo pedido no va a llegar.
                    self.en_curso = EnCurso::default();
                    None
                }
            },
        };
        if let Some(terminado) = &resultado {
            self.en_curso.recogido(terminado);
        }
        self.olvidar_el_destino_si_no_queda_nada();
        resultado
    }

    /// Espera a que terminen todos los trabajos pedidos y devuelve sus resultados en orden.
    ///
    /// Bloquea a quien llama: es para cuando hay que saber cómo terminó antes de seguir, como
    /// al cerrar la aplicación o al cambiar de mapa.
    pub(crate) fn esperar(&mut self) -> Vec<Terminado> {
        let mut terminados = Vec::new();
        while self.hay_trabajo_en_curso() {
            let resultado = match self.hechos_sin_hilo.pop_front() {
                Some(resultado) => resultado,
                None => match self.resultados.recv() {
                    Ok(resultado) => resultado,
                    Err(_) => {
                        self.en_curso = EnCurso::default();
                        break;
                    }
                },
            };
            self.en_curso.recogido(&resultado);
            terminados.push(resultado);
        }
        self.olvidar_el_destino_si_no_queda_nada();
        terminados
    }

    /// Sin guardados en curso, el archivo del mapa vuelve a ser el que ya está registrado.
    fn olvidar_el_destino_si_no_queda_nada(&mut self) {
        if self.en_curso.mapas == 0 {
            self.destino_pendiente = None;
            self.destino_de_traslado = false;
        }
    }
}

impl Drop for GuardadoEnSegundoPlano {
    fn drop(&mut self) {
        // Cerrar el emisor deja que el trabajador termine lo pedido y salga de `recv`: así un
        // guardado en curso al cerrar la aplicación llega entero al disco.
        self.solicitudes.take();
        if let Some(trabajador) = self.trabajador.take() {
            let _ = trabajador.join();
        }
    }
}

/// Quien escribe los guardados, en el trabajador o, sin hilo, en el momento.
///
/// Recuerda el último traslado que falló. Un Ctrl+S pulsado mientras el traslado estaba en
/// curso se pidió hacia el destino nuevo; si se escribiera allí, el traslado quedaría hecho a
/// medias: el mapa en la carpeta nueva sin haber puesto al día el archivo anterior. Ese
/// guardado va, en cambio, al archivo que el mapa tenía registrado. Solo se desvía lo que se
/// pidió con el traslado en curso: lo que se pida después, aunque vaya a la misma carpeta (otro
/// mapa que está allí, por ejemplo), va adonde se pidió.
struct Escribiente {
    escritor: EscritorDeMapas,
    copias: EscritorDeCopias,
    /// El destino de un traslado que no se hizo y el archivo al que vuelven los guardados
    /// pedidos hacia él.
    traslado_fallido: Option<(PathBuf, Option<PathBuf>)>,
}

impl Escribiente {
    fn nuevo(escritor: EscritorDeMapas, copias: EscritorDeCopias) -> Self {
        Self {
            escritor,
            copias,
            traslado_fallido: None,
        }
    }

    /// Hace un trabajo: un guardado del mapa o una copia de recuperación.
    fn atender(&mut self, trabajo: Trabajo) -> Terminado {
        match trabajo {
            Trabajo::Mapa(guardado) => Terminado::Mapa(self.guardar(guardado)),
            Trabajo::Copia(copia) => Terminado::Copia(ResultadoCopia {
                revision: copia.proyecto.revision(),
                resultado: (self.copias)(
                    &copia.carpeta,
                    &copia.proyecto,
                    copia.ruta_original.as_deref(),
                ),
            }),
        }
    }

    /// Escribe un guardado, llevando al archivo registrado lo que iba a un traslado fallido.
    fn guardar(&mut self, mut trabajo: TrabajoGuardado) -> ResultadoGuardado {
        match &trabajo.modo {
            ModoDelGuardado::Traslado { .. } => self.traslado_fallido = None,
            ModoDelGuardado::Copia => {}
            ModoDelGuardado::Archivo => {
                if let Some((fallido, registrado)) = &self.traslado_fallido {
                    if trabajo.tras_un_traslado && *fallido == trabajo.destino {
                        match registrado {
                            Some(registrado) => trabajo.destino = registrado.clone(),
                            None => return sin_traslado(trabajo),
                        }
                    }
                }
            }
        }
        let resultado = escribir(&self.escritor, trabajo);
        if let (Err(_), ModoDelGuardado::Traslado { registrado, .. }) =
            (&resultado.resultado, &resultado.modo)
        {
            self.traslado_fallido = Some((resultado.destino.clone(), registrado.clone()));
        }
        resultado
    }
}

/// Un guardado hacia la carpeta de un traslado que no se hizo, cuando el mapa no tenía otro
/// archivo al que volver: no se escribe nada y se dice por qué.
fn sin_traslado(trabajo: TrabajoGuardado) -> ResultadoGuardado {
    let instantanea = instantanea_guardada(&trabajo.proyecto);
    let error = AppError::escritura(
        trabajo.destino.clone(),
        std::io::Error::other("el mapa no se trasladó a esta carpeta"),
    );
    ResultadoGuardado {
        destino: trabajo.destino,
        modo: trabajo.modo,
        instantanea,
        huella: None,
        resultado: Err(error),
    }
}

/// Escribe la copia del mapa y toma la huella del archivo recién escrito.
///
/// La huella se toma aquí, nada más escribir: si se tomara después en la interfaz, podría ser
/// ya la de lo que escribió otro proceso, y la aplicación lo daría por propio.
fn escribir(escritor: &EscritorDeMapas, trabajo: TrabajoGuardado) -> ResultadoGuardado {
    let instantanea = instantanea_guardada(&trabajo.proyecto);
    let antes = match &trabajo.modo {
        ModoDelGuardado::Traslado { antes, .. } => antes.as_deref(),
        ModoDelGuardado::Archivo | ModoDelGuardado::Copia => None,
    };
    let resultado = antes
        .map_or(Ok(()), |anterior| escritor(&trabajo.proyecto, anterior))
        .and_then(|()| escritor(&trabajo.proyecto, &trabajo.destino));
    let huella = resultado
        .is_ok()
        .then(|| crate::proyectos::huella(&trabajo.destino))
        .flatten();
    ResultadoGuardado {
        destino: trabajo.destino,
        modo: trabajo.modo,
        instantanea,
        huella,
        resultado,
    }
}
