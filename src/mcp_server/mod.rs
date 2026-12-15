//! Fachada del servidor MCP integrado.
//!
//! El resto de la aplicación solo necesita arrancar el servidor o, en pruebas, entregar una
//! línea JSON-RPC. El protocolo, los argumentos, los errores y las operaciones permanecen en
//! módulos separados para que cada frontera tenga un único motivo de cambio.

mod contexto;
pub(crate) use contexto::EspacioMcp;

mod actualizaciones;
mod argumentos;
mod catalogo;
mod ediciones;
pub(crate) mod error;
pub(crate) mod idioma;
mod operaciones;
pub(crate) mod protocolo;
mod seguridad;

#[cfg(test)]
pub(crate) use argumentos::{exigir_identidad, ReferenciaIncompleta, ReferenciaNodoPrestada};
#[cfg(test)]
pub(crate) use catalogo::descripcion_herramientas;
#[cfg(test)]
pub(crate) use ediciones::{decidir_borrado, quitar_etiquetas, BorradoRechazado};
pub use operaciones::ejecutar;
#[cfg(test)]
pub(crate) use operaciones::idioma_del_usuario;
pub(crate) use operaciones::VARIABLE_ESPACIO_TRABAJO;
#[cfg(test)]
pub(crate) use operaciones::{el_mapa_es_solo_de_la_ia, procesar_peticion};
