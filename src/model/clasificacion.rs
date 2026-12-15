//! # Clasificación de un nodo (`model/clasificacion.rs`)
//!
//! Estado de madurez, prioridad, control humano y rol de un nodo, cambiados por operaciones con
//! nombre en vez de escribiendo el campo desde la interfaz.
//!
//! Las cuatro comparten dos reglas. **Solo un cambio real marca el mapa como modificado**: elegir
//! en un menú el valor que ya tenía no es un cambio, y marcarlo como tal pediría guardar un mapa
//! idéntico y metería un paso vacío en el historial de deshacer. Y **son operaciones de la
//! persona**: cada cambio real deja constancia de que lo ha hecho ella
//! ([`Nodo::registrar_la_edicion_de_una_persona`]), para que un descarte suyo no se atribuya a
//! la IA ni el agente pueda borrar el nodo.

use super::tipos::{EstadoNodo, EstadoRevision, Nodo, PrioridadNodo, Proyecto, RolNodo};
use jiff::Timestamp;
use uuid::Uuid;

impl Proyecto {
    /// Cambia el estado de madurez de un nodo.
    ///
    /// # Parámetros
    /// - `id`: el nodo.
    /// - `valor`: el estado nuevo.
    ///
    /// # Devuelve
    /// `true` si el nodo existe y su estado ha cambiado; solo entonces se marca el mapa.
    pub fn fijar_estado(&mut self, id: Uuid, valor: EstadoNodo) -> bool {
        self.cambiar_si_difiere(id, |nodo| &mut nodo.status, valor)
    }

    /// Cambia la prioridad de un nodo.
    ///
    /// # Devuelve
    /// `true` si el nodo existe y su prioridad ha cambiado.
    pub fn fijar_prioridad(&mut self, id: Uuid, valor: PrioridadNodo) -> bool {
        self.cambiar_si_difiere(id, |nodo| &mut nodo.priority, valor)
    }

    /// Cambia el estado de control humano (revisión) de un nodo.
    ///
    /// # Devuelve
    /// `true` si el nodo existe y su estado de revisión ha cambiado.
    pub fn fijar_revision(&mut self, id: Uuid, valor: EstadoRevision) -> bool {
        self.cambiar_si_difiere(id, |nodo| &mut nodo.review_status, valor)
    }

    /// Cambia el rol de un nodo.
    ///
    /// # Devuelve
    /// `true` si el nodo existe y su rol ha cambiado.
    pub fn fijar_rol(&mut self, id: Uuid, valor: RolNodo) -> bool {
        self.cambiar_si_difiere(id, |nodo| &mut nodo.role, valor)
    }

    /// Escribe `valor` en el campo que elige `campo` si es distinto del que hay.
    ///
    /// Es la única pieza que decide «¿ha cambiado?» para las cuatro operaciones: así la regla
    /// vive en un solo sitio. Un cambio real deja además constancia de que lo hizo la persona.
    fn cambiar_si_difiere<T: PartialEq>(
        &mut self,
        id: Uuid,
        campo: fn(&mut Nodo) -> &mut T,
        valor: T,
    ) -> bool {
        let Some(nodo) = self.nodes.get_mut(&id) else {
            return false;
        };
        if *campo(nodo) == valor {
            return false;
        }
        let antes = nodo.clone();
        *campo(nodo) = valor;
        nodo.registrar_la_edicion_de_una_persona(&antes);
        self.updated_at = Timestamp::now();
        self.marcar_modificado();
        true
    }
}
