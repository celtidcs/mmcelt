//! Busca los agentes instalados sin detener la interfaz.
//!
//! Buscar los agentes recorre las carpetas de cada cuenta, lee su configuración y prueba cada
//! carpeta del `PATH` con cada extensión de `PATHEXT`, y la ventana no respondía mientras
//! tanto. Aquí la búsqueda la hace un trabajador ([`TrabajadorUnico`]); la interfaz la pide y
//! recoge la lista en un fotograma posterior. Una búsqueda pedida mientras hay otra en curso
//! se repite al terminar, para que la lista sea la de las preferencias de ese momento.

use crate::conectores::{Agente, CuentaManual, RutasDeAgentes};
use crate::trabajador_unico::{Tarea, TrabajadorUnico};
use std::sync::Arc;

/// El nombre del hilo que busca los agentes.
const NOMBRE_DEL_HILO: &str = "mmcelt-busqueda-de-agentes";

/// Con qué preferencias se busca.
pub(crate) struct PeticionDeBusqueda {
    /// El programa elegido a mano para cada agente.
    pub rutas: RutasDeAgentes,
    /// Las cuentas dadas de alta a mano.
    pub manuales: Vec<CuentaManual>,
}

/// Lo que queda al recoger una búsqueda terminada.
pub(crate) struct BusquedaRecogida {
    /// Los agentes encontrados.
    pub agentes: Vec<Agente>,
    /// Si la persona la pidió y hay que decirle que terminó.
    pub avisar: bool,
    /// Si se pidió otra mientras esta seguía en curso y hay que repetirla.
    pub repetir: bool,
}

/// La búsqueda en curso, si la hay, y lo pedido mientras tanto.
pub(crate) struct BusquedaDeAgentes {
    trabajador: TrabajadorUnico<PeticionDeBusqueda, Vec<Agente>>,
    /// Si la búsqueda en curso la pidió la persona.
    avisar: bool,
    /// Si se pidió otra búsqueda mientras esta seguía en curso.
    repetir: bool,
}

impl BusquedaDeAgentes {
    /// Arranca el trabajador, que busca en el disco y despierta a `ctx` al terminar.
    pub(crate) fn nueva(ctx: egui::Context) -> Self {
        Self::con(
            ctx,
            Arc::new(|peticion: &PeticionDeBusqueda| {
                crate::conectores::detectar_agentes_con_rutas(&peticion.rutas, &peticion.manuales)
            }),
        )
    }

    /// Arranca el trabajador con la forma de buscar `tarea`.
    pub(crate) fn con(ctx: egui::Context, tarea: Tarea<PeticionDeBusqueda, Vec<Agente>>) -> Self {
        Self {
            trabajador: TrabajadorUnico::nuevo(ctx, NOMBRE_DEL_HILO, tarea),
            avisar: false,
            repetir: false,
        }
    }

    /// Una búsqueda sin hilo, como si no se hubiera podido crear.
    #[cfg(test)]
    pub(crate) fn sin_hilo(tarea: Tarea<PeticionDeBusqueda, Vec<Agente>>) -> Self {
        Self {
            trabajador: TrabajadorUnico::sin_hilo(tarea),
            avisar: false,
            repetir: false,
        }
    }

    /// Pide una búsqueda sin esperar. Si ya hay una en curso, la repite al terminar.
    ///
    /// `avisar` dice si la pidió la persona: entonces se le dirá que ha terminado.
    pub(crate) fn pedir(&mut self, peticion: PeticionDeBusqueda, avisar: bool) {
        self.avisar |= avisar;
        if !self.trabajador.solicitar(peticion) {
            self.repetir = true;
        }
    }

    /// Dice si hay una búsqueda en curso.
    pub(crate) fn buscando(&self) -> bool {
        self.trabajador.hay_uno_en_curso()
    }

    /// Recoge la búsqueda terminada, si la hay, sin esperar.
    pub(crate) fn recoger(&mut self) -> Option<BusquedaRecogida> {
        let agentes = self.trabajador.intentar_recibir()?;
        let recogida = BusquedaRecogida {
            agentes,
            avisar: self.avisar && !self.repetir,
            repetir: self.repetir,
        };
        if !self.repetir {
            self.avisar = false;
        }
        self.repetir = false;
        Some(recogida)
    }
}
