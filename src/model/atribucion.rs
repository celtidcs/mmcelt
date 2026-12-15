//! Atribución de lo que un nodo le pide a la IA: si lo ordenó la persona o lo hizo la propia IA.

/// Qué le pide un nodo a la IA y de quién viene la petición.
///
/// La calcula [`Nodo::atribucion_de_la_revision`](super::Nodo::atribucion_de_la_revision).
/// Separa lo que ordenó la persona de lo que hizo la propia IA y espera revisión: un descarte de
/// la IA no se puede presentar al agente siguiente como si lo hubiera decidido la persona, y una
/// corrección que la IA ya atendió no se le puede volver a exigir como si nadie la hubiera tocado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtribucionDeLaRevision {
    /// La persona exige un cambio: el nodo requiere corrección, o lleva escrita una corrección
    /// que la IA todavía no ha atendido.
    CorreccionExigida,
    /// La persona descartó este camino.
    DescartadoPorLaPersona,
    /// La IA descartó este camino y la persona aún no lo ha revisado.
    DescartadoPorLaIa,
    /// La IA ya atendió la corrección escrita y espera a que la persona la revise.
    CorreccionAtendida,
}

impl AtribucionDeLaRevision {
    /// Nombre canónico con el que la clasificación viaja por el protocolo MCP. No se traduce:
    /// el agente lo lee como un valor, no como un texto.
    pub fn nombre_canonico(self) -> &'static str {
        match self {
            AtribucionDeLaRevision::CorreccionExigida => "correction_required",
            AtribucionDeLaRevision::DescartadoPorLaPersona => "discarded_by_person",
            AtribucionDeLaRevision::DescartadoPorLaIa => "discarded_by_ai_pending_review",
            AtribucionDeLaRevision::CorreccionAtendida => "correction_attended_pending_review",
        }
    }
}
