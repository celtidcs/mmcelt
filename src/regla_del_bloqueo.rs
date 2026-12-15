//! Qué se puede hacer con el mapa mientras un agente trabaja en él.
//!
//! La regla es una sola y no tiene excepciones: desde que se envía el mapa a un agente hasta
//! que la aplicación carga lo que el agente entrega, el mapa no se cambia, no se sustituye por
//! otro y la aplicación no se cierra. Se puede verlo, recorrerlo, seleccionar, buscar y
//! exportarlo. La única salida antes de tiempo es «Recuperar el control», por si el agente se
//! cae y no entrega nunca.
//!
//! Todas las pantallas, menús y atajos preguntan aquí antes de actuar, y la lista de acciones
//! está en un solo `match`: una acción nueva no compila hasta que se decide si se permite.
//! Antes cada pantalla hacía su propia comprobación, y las que no la hacían dejaban abrir otro
//! mapa o cambiar la ruta del bloqueado.

use super::AplicacionMapaMental;

/// Lo que la persona puede pedir que cambie el mapa abierto o su archivo.
///
/// Ver, recorrer, seleccionar, buscar y exportar no están en la lista porque no cambian nada y
/// se permiten siempre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AccionSobreElMapa {
    /// Cambiar el contenido: nodos, conexiones o datos del proyecto.
    Editar,
    /// Deshacer o rehacer, que sustituyen el mapa por una instantánea del historial.
    DeshacerORehacer,
    /// Escribir el archivo del mapa, que en ese momento es del agente.
    Guardar,
    /// Poner otro mapa en su lugar: nuevo, abrir, importar, pegar de una IA o recuperar.
    SustituirElMapa,
    /// Mover el archivo del mapa a otra carpeta.
    TrasladarElMapa,
    /// Cerrar la aplicación.
    Cerrar,
    /// Enviar un encargo a un agente: mientras uno trabaja en el mapa, el siguiente encargo
    /// esperaría a un mapa que el agente aún no ha devuelto.
    EnviarAlAgente,
}

impl AccionSobreElMapa {
    /// Si la acción se puede hacer ahora con el mapa abierto en `app`.
    pub(crate) fn se_permite_en(self, app: &AplicacionMapaMental) -> bool {
        !app.agentes.bloqueo.esta_bloqueado() || self.se_permite_con_un_agente_trabajando()
    }

    /// Si la acción se permite mientras un agente trabaja en el mapa.
    fn se_permite_con_un_agente_trabajando(self) -> bool {
        match self {
            Self::Editar
            | Self::DeshacerORehacer
            | Self::Guardar
            | Self::SustituirElMapa
            | Self::TrasladarElMapa
            | Self::Cerrar
            | Self::EnviarAlAgente => false,
        }
    }
}
