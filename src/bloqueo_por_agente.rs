//! Bloqueo del mapa mientras un agente trabaja en él (0.16.0).
//!
//! Al confirmar un envío, el mapa deja de poder editarse: si la persona y el agente cambian el
//! mismo archivo a la vez, uno de los dos pierde su trabajo. El bloqueo se levanta cuando el
//! agente declara en su recibo de entrega (`.mmcelt/devolucion.json`) que ha terminado, o
//! cuando la persona pulsa «Recuperar el control», por si el agente falla y no avisa nunca.
//!
//! Mientras dura, se puede ver, recorrer, seleccionar, buscar y exportar. Cualquier cambio del
//! contenido que llegue a producirse, por el camino que sea, se deshace al final del fotograma
//! volviendo a la copia del mapa: así ninguna vía de edición queda sin cubrir.

use crate::devolucion_agentes::{
    leer_recibo, leer_recibo_sin_repetir, registrar_fallo_del_recibo, ReciboDevolucion,
    RegistroDelRecibo,
};
use crate::model::Proyecto;
use crate::trabajador_unico::TrabajadorUnico;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use uuid::Uuid;

/// La acción del fin del agente, que se ejecuta como mucho una vez por bloqueo.
pub(crate) mod accion_del_fin;
use accion_del_fin::AccionDelFin;

/// Cada cuánto se lee el recibo de entrega mientras el mapa está bloqueado. Es el mismo ritmo
/// que la comprobación periódica del archivo del mapa.
pub(crate) const INTERVALO_DE_LECTURA_DEL_RECIBO: Duration =
    crate::vigilante::INTERVALO_DE_COMPROBACION;

/// Estado del bloqueo de un mapa enviado a un agente.
#[derive(Default)]
pub(crate) struct BloqueoPorAgente {
    activo: Option<Bloqueo>,
    /// Cuántas veces se ha bloqueado: distingue una comprobación del bloqueo para el que se
    /// pidió de la de un bloqueo anterior que llegue tarde.
    bloqueos: u64,
}

/// Lo que hace falta para mirar en el disco si el agente ha terminado. Se mira en otro hilo:
/// leer el recibo y la huella del mapa en una unidad lenta detenía la ventana cada 2 s.
pub(crate) struct PeticionDelFin {
    /// El bloqueo para el que se pidió.
    bloqueo: u64,
    /// La carpeta del proyecto, donde el agente deja su recibo.
    raiz: PathBuf,
    /// El archivo del mapa bloqueado.
    ruta_mapa: PathBuf,
    /// La entrega que ya estaba en el recibo al bloquear.
    entrega_previa: Option<Uuid>,
    /// Huella del último recibo dañado que ya se registró en este bloqueo.
    recibo_danado: Option<u64>,
    /// Lo que hay que hacer, en el hilo del fin, cuando el agente entrega su trabajo final.
    /// Comparte con el bloqueo la constancia de si ya se hizo.
    al_terminar: Option<AccionDelFin>,
}

/// Acción que se ejecuta una sola vez, en el hilo del fin, cuando el agente entrega su trabajo
/// final; recibe la ruta del mapa.
///
/// Quien bloquea el mapa decide qué hacer (por ejemplo, dar por terminado el expediente del
/// envío): este módulo solo la guarda y la ejecuta, sin saber nada de expedientes.
pub(crate) type AlTerminar = Arc<dyn Fn(&Path) + Send + Sync>;

/// Lo que se vio en el disco al mirar si el agente había terminado.
pub(crate) struct FinDelAgente {
    /// El bloqueo para el que se pidió.
    bloqueo: u64,
    /// La huella del mapa en disco si el recibo declara terminada la entrega final.
    huella_final: Option<u64>,
    /// Huella del último recibo dañado que se registró, contando esta mirada.
    recibo_danado: Option<u64>,
}

/// Datos del bloqueo en curso.
struct Bloqueo {
    /// Su número, de [`BloqueoPorAgente::bloqueos`].
    numero: u64,
    /// El mapa tal como debe seguir: el enviado o la última entrega del agente.
    copia: Proyecto,
    /// Entrega que ya estaba en el recibo al bloquear: no cuenta como la del agente actual.
    entrega_previa: Option<Uuid>,
    /// Última vez que se leyó el recibo.
    ultima_lectura: Option<Instant>,
    /// Huella del archivo del mapa cuando llegó el recibo de la entrega final. El bloqueo se
    /// quita al cargar exactamente ese contenido, no una lectura anterior que llegue después.
    huella_final: Option<u64>,
    /// Huella del último recibo dañado que se registró: el mismo contenido no se vuelve a
    /// registrar cada vez que se mira, mientras dure el bloqueo.
    recibo_danado: Option<u64>,
    /// Lo que hay que hacer cuando el agente entregue su trabajo final, si se pidió algo, con
    /// la constancia de si ya se hizo.
    al_terminar: Option<AccionDelFin>,
}

impl BloqueoPorAgente {
    /// Bloquea el mapa tal como está ahora. `raiz` es la carpeta del proyecto, donde el agente
    /// deja su recibo. `al_terminar` se ejecuta en el hilo del fin cuando el agente entrega su
    /// trabajo final.
    pub(crate) fn bloquear(
        &mut self,
        proyecto: &Proyecto,
        raiz: &Path,
        al_terminar: Option<AlTerminar>,
    ) {
        self.bloqueos += 1;
        self.activo = Some(Bloqueo {
            numero: self.bloqueos,
            copia: proyecto.clone(),
            entrega_previa: leer_recibo(raiz).map(|recibo| recibo.id_entrega),
            ultima_lectura: None,
            huella_final: None,
            recibo_danado: None,
            al_terminar: al_terminar.map(AccionDelFin::nueva),
        });
    }

    /// Quita el bloqueo: el agente ha terminado, el envío falló o la persona recupera el control.
    pub(crate) fn desbloquear(&mut self) {
        self.activo = None;
    }

    /// Indica si el mapa está bloqueado.
    pub(crate) fn esta_bloqueado(&self) -> bool {
        self.activo.is_some()
    }

    /// Una entrega del agente ha sustituido el mapa en pantalla; `huella_cargada` es la huella
    /// del archivo leído. Si es la entrega final (la huella anotada al llegar el recibo), quita
    /// el bloqueo y devuelve `true`; si no, pasa a ser lo que hay que conservar.
    pub(crate) fn aceptar_entrega(
        &mut self,
        proyecto: &Proyecto,
        huella_cargada: Option<u64>,
    ) -> bool {
        let es_la_final = self.activo.as_ref().is_some_and(|bloqueo| {
            bloqueo.huella_final.is_some() && bloqueo.huella_final == huella_cargada
        });
        if es_la_final {
            self.desbloquear();
        } else if let Some(bloqueo) = &mut self.activo {
            bloqueo.copia = proyecto.clone();
        }
        es_la_final
    }

    /// Deshace cualquier cambio del contenido hecho con el mapa bloqueado. Devuelve `true` si
    /// había alguno.
    pub(crate) fn deshacer_cambios(&self, proyecto: &mut Proyecto) -> bool {
        let Some(bloqueo) = &self.activo else {
            return false;
        };
        if proyecto.revision() == bloqueo.copia.revision() {
            return false;
        }
        *proyecto = bloqueo.copia.clone();
        true
    }

    /// Mira, como mucho cada [`INTERVALO_DE_LECTURA_DEL_RECIBO`], si el agente ha declarado
    /// terminado su trabajo sobre `ruta_mapa`. Si es así, anota la huella del mapa en disco
    /// (`huella_en_disco`) y devuelve `true` una sola vez: el bloqueo sigue hasta que se carga
    /// ese contenido ([`Self::aceptar_entrega`]). El agente escribe el mapa antes que el recibo,
    /// así que esa huella es la de su entrega final.
    ///
    /// Lo hace en el momento: la aplicación lo reparte entre [`Self::pedir_comprobacion`],
    /// [`comprobar_el_fin`] en otro hilo y [`Self::anotar_comprobacion`].
    #[cfg(test)]
    pub(crate) fn comprobar_si_termino(
        &mut self,
        raiz: &Path,
        ruta_mapa: &Path,
        ahora: Instant,
        huella_en_disco: impl FnOnce() -> Option<u64>,
    ) -> bool {
        let Some(peticion) = self.pedir_comprobacion(raiz, ruta_mapa, ahora) else {
            return false;
        };
        let mut recibo_danado = peticion.recibo_danado;
        let huella_final = if la_entrega_final_esta_en_disco(
            &peticion,
            &mut recibo_danado,
            &registrar_fallo_del_recibo,
        ) {
            huella_en_disco()
        } else {
            None
        };
        self.anotar_comprobacion(FinDelAgente {
            bloqueo: peticion.bloqueo,
            huella_final,
            recibo_danado,
        })
    }

    /// Dice qué mirar en el disco para saber si el agente ha terminado su trabajo sobre
    /// `ruta_mapa`, como mucho cada [`INTERVALO_DE_LECTURA_DEL_RECIBO`].
    ///
    /// # Devuelve
    /// `None` si no hay bloqueo, si ya se sabe que terminó o si todavía no toca mirar.
    pub(crate) fn pedir_comprobacion(
        &mut self,
        raiz: &Path,
        ruta_mapa: &Path,
        ahora: Instant,
    ) -> Option<PeticionDelFin> {
        let bloqueo = self.activo.as_mut()?;
        if bloqueo.huella_final.is_some() {
            return None;
        }
        if bloqueo
            .ultima_lectura
            .is_some_and(|antes| ahora.duration_since(antes) < INTERVALO_DE_LECTURA_DEL_RECIBO)
        {
            return None;
        }
        bloqueo.ultima_lectura = Some(ahora);
        Some(PeticionDelFin {
            bloqueo: bloqueo.numero,
            raiz: raiz.to_path_buf(),
            ruta_mapa: ruta_mapa.to_path_buf(),
            entrega_previa: bloqueo.entrega_previa,
            recibo_danado: bloqueo.recibo_danado,
            al_terminar: bloqueo.al_terminar.clone(),
        })
    }

    /// Anota lo que se vio en el disco. Si el agente terminó, guarda la huella de su entrega
    /// final y devuelve `true` una sola vez: el bloqueo sigue hasta que se carga ese contenido
    /// ([`Self::aceptar_entrega`]). Lo visto para otro bloqueo no cuenta.
    pub(crate) fn anotar_comprobacion(&mut self, fin: FinDelAgente) -> bool {
        let Some(bloqueo) = self.activo.as_mut() else {
            return false;
        };
        if bloqueo.numero != fin.bloqueo || bloqueo.huella_final.is_some() {
            return false;
        }
        bloqueo.recibo_danado = fin.recibo_danado;
        bloqueo.huella_final = fin.huella_final;
        bloqueo.huella_final.is_some()
    }
}

/// El nombre del hilo que mira si el agente ha terminado.
const NOMBRE_DEL_HILO_DEL_FIN: &str = "mmcelt-fin-del-agente";

/// El trabajador que mira en el disco si el agente ha terminado.
pub(crate) type TrabajadorDelFin = TrabajadorUnico<PeticionDelFin, FinDelAgente>;

/// Arranca el trabajador del fin del agente, que despierta a `ctx` al terminar cada mirada.
pub(crate) fn trabajador_del_fin(ctx: egui::Context) -> TrabajadorDelFin {
    trabajador_del_fin_con(ctx, Arc::new(comprobar_el_fin))
}

/// Un trabajador del fin del agente que mira en el momento, en el hilo que lo pide: el
/// resultado se recoge en el fotograma siguiente, sin depender de otro hilo.
#[cfg(test)]
pub(crate) fn trabajador_del_fin_sin_hilo() -> TrabajadorDelFin {
    TrabajadorUnico::sin_hilo(Arc::new(comprobar_el_fin))
}

/// Arranca el trabajador del fin del agente con la forma de mirar `tarea`.
pub(crate) fn trabajador_del_fin_con(
    ctx: egui::Context,
    tarea: crate::trabajador_unico::Tarea<PeticionDelFin, FinDelAgente>,
) -> TrabajadorDelFin {
    TrabajadorUnico::nuevo(ctx, NOMBRE_DEL_HILO_DEL_FIN, tarea)
}

/// Mira en el disco si el agente ha terminado: lee el recibo y, si declara terminada la entrega
/// final, la huella del mapa. Es lo que hace el trabajador del fin del agente.
///
/// Si el agente ha terminado, ejecuta además la acción que se pidió al bloquear ([`AlTerminar`]),
/// como mucho una vez por bloqueo aunque haya varias miradas en vuelo que lo vean terminado.
pub(crate) fn comprobar_el_fin(peticion: &PeticionDelFin) -> FinDelAgente {
    let fin = comprobar_el_fin_con(peticion, &registrar_fallo_del_recibo);
    if let (Some(_), Some(al_terminar)) = (&fin.huella_final, &peticion.al_terminar) {
        al_terminar.ejecutar_una_sola_vez(&peticion.ruta_mapa);
    }
    fin
}

/// Mira en el disco si el agente ha terminado, como [`comprobar_el_fin`], y registra con
/// `registrar_fallo` un recibo dañado que no se hubiera registrado ya en este bloqueo.
pub(crate) fn comprobar_el_fin_con(
    peticion: &PeticionDelFin,
    registrar_fallo: &RegistroDelRecibo<'_>,
) -> FinDelAgente {
    let mut recibo_danado = peticion.recibo_danado;
    let huella_final =
        if la_entrega_final_esta_en_disco(peticion, &mut recibo_danado, registrar_fallo) {
            crate::proyectos::huella(&peticion.ruta_mapa)
        } else {
            None
        };
    FinDelAgente {
        bloqueo: peticion.bloqueo,
        huella_final,
        recibo_danado,
    }
}

/// Dice si el recibo del disco declara terminada la entrega final del mapa pedido. Un recibo
/// dañado se registra con `registrar_fallo` si no es el último registrado (`recibo_danado`).
fn la_entrega_final_esta_en_disco(
    peticion: &PeticionDelFin,
    recibo_danado: &mut Option<u64>,
    registrar_fallo: &RegistroDelRecibo<'_>,
) -> bool {
    leer_recibo_sin_repetir(&peticion.raiz, recibo_danado, registrar_fallo).is_some_and(|recibo| {
        es_la_entrega_final(
            &recibo,
            &peticion.raiz,
            &peticion.ruta_mapa,
            peticion.entrega_previa,
        )
    })
}

/// Decide si `recibo` es la entrega final del agente para el mapa bloqueado: una entrega nueva
/// (no la que ya había al bloquear), de ese mismo mapa y marcada como trabajo terminado.
pub(crate) fn es_la_entrega_final(
    recibo: &ReciboDevolucion,
    raiz: &Path,
    ruta_mapa: &Path,
    entrega_previa: Option<Uuid>,
) -> bool {
    recibo.trabajo_terminado
        && Some(recibo.id_entrega) != entrega_previa
        && misma_ruta(&raiz.join(&recibo.map_path), ruta_mapa)
}

/// Compara dos rutas por su forma canónica cuando existen, o tal cual si no.
fn misma_ruta(una: &Path, otra: &Path) -> bool {
    let canonica = |ruta: &Path| -> PathBuf { ruta.canonicalize().unwrap_or(ruta.to_path_buf()) };
    canonica(una) == canonica(otra)
}
