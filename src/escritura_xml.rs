//! Escritura de los documentos XML que exporta MMCelt (OPML y FreeMind) sin entrar en pánico:
//! cada evento devuelve el error de su destino.

use crate::error::{AppError, AppResult};
use quick_xml::events::Event;
use quick_xml::writer::Writer;
use std::io::Write;

/// Espacios de sangría de cada nivel en los documentos exportados.
const SANGRIA: usize = 2;

/// Escribe los eventos de un documento y convierte un fallo del destino en un error.
pub(crate) struct EscritorXml<W: Write> {
    escritor: Writer<W>,
    /// Qué documento se escribe, para decir dónde falló.
    documento: &'static str,
}

impl<W: Write> EscritorXml<W> {
    /// Prepara la escritura del documento `documento` sobre `destino`, con sangría.
    pub(crate) fn nuevo(destino: W, documento: &'static str) -> Self {
        Self {
            escritor: Writer::new_with_indent(destino, b' ', SANGRIA),
            documento,
        }
    }

    /// Escribe un evento.
    ///
    /// # Errores
    /// [`AppError::Escritura`] si el destino no admite lo escrito.
    pub(crate) fn evento<'a>(&mut self, evento: impl Into<Event<'a>>) -> AppResult<()> {
        self.escritor
            .write_event(evento)
            .map_err(|error| AppError::escritura(self.documento, error))
    }

    /// Termina la escritura y devuelve el destino.
    pub(crate) fn destino(self) -> W {
        self.escritor.into_inner()
    }
}

/// Convierte en texto un documento escrito en memoria.
///
/// # Errores
/// [`AppError::Escritura`] si los bytes no son UTF-8.
pub(crate) fn texto_del_documento(bytes: Vec<u8>, documento: &'static str) -> AppResult<String> {
    String::from_utf8(bytes).map_err(|error| {
        AppError::escritura(
            documento,
            std::io::Error::new(std::io::ErrorKind::InvalidData, error),
        )
    })
}
