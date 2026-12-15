//! Contratos de entrada de las herramientas MCP.
//!
//! Este módulo es la frontera entre el JSON que entrega un agente y las operaciones que
//! pueden leer o modificar un mapa. Después de deserializar estos tipos, el resto del servidor
//! trabaja con campos Rust conocidos; no consulta claves sueltas de `serde_json::Value`.

use serde::Deserialize;

/// Herramienta que no recibe opciones.
#[derive(Debug, Deserialize)]
pub(crate) struct ArgumentosSinContenido {}

/// Ruta común a las herramientas que leen un mapa.
#[derive(Debug, Deserialize)]
pub(crate) struct ArgumentosLeerMapa {
    /// Ruta relativa del mapa dentro del espacio autorizado.
    pub(crate) file_path: String,
}

/// Datos necesarios para crear un mapa nuevo.
#[derive(Debug, Deserialize)]
pub(crate) struct ArgumentosCrearMapa {
    /// Ruta relativa donde se creará el archivo `.mmcelt`.
    pub(crate) file_path: String,
    /// Nombre del agente que quedará en el recibo de devolución.
    pub(crate) agent_name: Option<String>,
    /// El agente marca así su última entrega: la aplicación desbloquea el mapa al recibirla.
    #[serde(default)]
    pub(crate) work_finished: bool,
    /// Título general del proyecto nuevo.
    pub(crate) title: String,
    /// Visión de la persona creadora que el agente debe preservar.
    pub(crate) creator_vision: Option<String>,
    /// Objetivos del proyecto que justifican el mapa.
    pub(crate) project_goals: Option<String>,
    /// Público o contexto de uso al que se dirige el proyecto.
    pub(crate) target_audience: Option<String>,
    /// Jerarquía y conexiones propuestas con el contrato común de importación.
    pub(crate) mindmap_data: crate::ai_bridge::AiJsonProject,
}

/// Una referencia a un nodo, válida tanto para actualizaciones como para extremos de aristas.
#[derive(Debug, Deserialize)]
pub(crate) struct ReferenciaNodo {
    /// UUID del nodo, que tiene prioridad cuando también llega un título.
    pub(crate) id: Option<String>,
    /// Título que basta si es único y sirve para comprobar un UUID recibido.
    pub(crate) title: Option<String>,
}

/// Qué referencia de un lote llegó sin `id` ni título, para que quien responde redacte el motivo.
///
/// Este módulo decide **qué** falla y en **qué** posición; no redacta el mensaje, porque el
/// mensaje va en el idioma de la persona y se compone en el módulo de textos. Las posiciones se
/// cuentan desde uno, que es como las nombra el mensaje.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReferenciaIncompleta {
    /// La actualización de nodo que ocupa esa posición en `node_updates`.
    Actualizacion(usize),
    /// El extremo de origen de la conexión que ocupa esa posición en `cross_connections`.
    OrigenDeConexion(usize),
    /// El extremo de destino de la conexión que ocupa esa posición en `cross_connections`.
    DestinoDeConexion(usize),
}

/// Cambio solicitado sobre un nodo existente o nuevo.
#[derive(Debug, Deserialize)]
pub(crate) struct ActualizacionNodo {
    /// Identidad del nodo a modificar o crear.
    #[serde(flatten)]
    pub(crate) nodo: ReferenciaNodo,
    /// UUID del padre solicitado para un nodo nuevo.
    pub(crate) parent_id: Option<String>,
    /// Título del padre, usado si es único o para contrastar su UUID.
    pub(crate) parent_title: Option<String>,
    /// Nombre canónico del nuevo estado de trabajo.
    pub(crate) status: Option<String>,
    /// Notas que el agente propone añadir al nodo.
    pub(crate) notes: Option<String>,
    /// Nombre canónico de la prioridad solicitada.
    pub(crate) priority: Option<String>,
    /// Nombre canónico del rol arquitectónico solicitado.
    pub(crate) role: Option<String>,
    /// Etiquetas que se sumarán sin borrar las escritas por la persona.
    pub(crate) tags: Option<Vec<String>>,
    /// Ruta de código propuesta para el nodo.
    pub(crate) file_path: Option<String>,
    /// Título nuevo del nodo señalado por `id`: es la única forma de renombrarlo, porque `title`
    /// identifica al nodo y no puede a la vez decir cómo se llamará.
    pub(crate) new_title: Option<String>,
    /// Etiquetas que se quitan del nodo, sin distinguir mayúsculas de minúsculas.
    pub(crate) remove_tags: Option<Vec<String>>,
    /// Pide borrar el nodo. Ausente equivale a `false`.
    #[serde(default)]
    pub(crate) delete: bool,
}

/// Dice si dos etiquetas son la misma sin distinguir mayúsculas de minúsculas.
///
/// Compara con las reglas de Unicode y no solo con las del ASCII, para que «Ñandú» y «ñandú»,
/// o una etiqueta en cirílico escrita con otra caja, se reconozcan como la misma. Ignora los
/// espacios de los extremos, igual que al añadirlas.
pub(crate) fn misma_etiqueta(una: &str, otra: &str) -> bool {
    una.trim().to_lowercase() == otra.trim().to_lowercase()
}

impl ActualizacionNodo {
    /// Valida las combinaciones que JSON Schema expresa mediante `anyOf`.
    ///
    /// # Errores
    ///
    /// [`ReferenciaIncompleta::Actualizacion`] con la posición contada desde uno.
    pub(crate) fn validar(&self, posicion: usize) -> Result<(), ReferenciaIncompleta> {
        exigir_identidad(
            self.nodo.prestada(),
            ReferenciaIncompleta::Actualizacion(posicion + 1),
        )
    }
}

/// Referencia prestada para que la lógica de identidad no dependa de nombres JSON.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ReferenciaNodoPrestada<'a> {
    /// UUID prestado sin copiar el texto recibido.
    pub(crate) id: Option<&'a str>,
    /// Título prestado y ya separado del nombre JSON exterior.
    pub(crate) titulo: Option<&'a str>,
}

impl ReferenciaNodo {
    /// Vista prestada de la referencia recibida.
    pub(crate) fn prestada(&self) -> ReferenciaNodoPrestada<'_> {
        referencia_prestada(&self.id, &self.title)
    }
}

/// Presta un UUID y un título recibidos como una referencia a un nodo.
///
/// Es la única forma de componer una [`ReferenciaNodoPrestada`] a partir de los campos de un
/// argumento: la usan la referencia de un nodo, el padre de una actualización y los dos extremos
/// de una conexión.
pub(crate) fn referencia_prestada<'a>(
    id: &'a Option<String>,
    titulo: &'a Option<String>,
) -> ReferenciaNodoPrestada<'a> {
    ReferenciaNodoPrestada {
        id: id.as_deref(),
        titulo: titulo.as_deref(),
    }
}

/// Conexión cruzada solicitada por el agente.
#[derive(Debug, Deserialize)]
pub(crate) struct ConexionSolicitada {
    /// UUID del extremo de origen, si el agente lo conoce.
    pub(crate) from_id: Option<String>,
    /// UUID del extremo de destino, si el agente lo conoce.
    pub(crate) to_id: Option<String>,
    /// Título del origen como alternativa o comprobación del UUID.
    pub(crate) from_title: Option<String>,
    /// Título del destino como alternativa o comprobación del UUID.
    pub(crate) to_title: Option<String>,
    /// Motivo visible de la relación.
    pub(crate) label: Option<String>,
    /// Nombre canónico del tipo de relación.
    pub(crate) relation_type: Option<String>,
}

impl ConexionSolicitada {
    /// Comprueba que ambos extremos contienen UUID, título o las dos cosas.
    ///
    /// # Errores
    ///
    /// Devuelve qué extremo está incompleto y en qué posición, contada desde uno.
    pub(crate) fn validar(&self, posicion: usize) -> Result<(), ReferenciaIncompleta> {
        exigir_identidad(
            referencia_prestada(&self.from_id, &self.from_title),
            ReferenciaIncompleta::OrigenDeConexion(posicion + 1),
        )?;
        exigir_identidad(
            referencia_prestada(&self.to_id, &self.to_title),
            ReferenciaIncompleta::DestinoDeConexion(posicion + 1),
        )
    }
}

/// Exige que una referencia traiga un identificador o un título que no estén vacíos.
///
/// Es la única validación de identidad de las referencias: la usan las actualizaciones de nodo
/// y los dos extremos de cada conexión. Un texto hecho solo de espacios cuenta como vacío.
///
/// # Parámetros
/// - `referencia`: la referencia que se comprueba.
/// - `fallo`: lo que se devuelve si no trae identidad, con su clase y su posición.
///
/// # Errores
/// `fallo`, si ni el identificador ni el título traen texto.
pub(crate) fn exigir_identidad(
    referencia: ReferenciaNodoPrestada<'_>,
    fallo: ReferenciaIncompleta,
) -> Result<(), ReferenciaIncompleta> {
    let tiene_id = referencia.id.is_some_and(|id| !id.trim().is_empty());
    let tiene_titulo = referencia
        .titulo
        .is_some_and(|titulo| !titulo.trim().is_empty());
    if tiene_id || tiene_titulo {
        Ok(())
    } else {
        Err(fallo)
    }
}

/// Lote de cambios que se aplica sobre un mapa ya existente.
#[derive(Debug, Deserialize)]
pub(crate) struct ArgumentosSincronizar {
    /// Ruta relativa del mapa que recibirá el lote.
    pub(crate) file_path: String,
    /// Nombre que se incluirá en el recibo de devolución.
    pub(crate) agent_name: Option<String>,
    /// El agente marca así su última entrega: la aplicación desbloquea el mapa al recibirla.
    #[serde(default)]
    pub(crate) work_finished: bool,
    /// Cambios de nodos, aplicados solo después de validar el lote entero.
    pub(crate) node_updates: Vec<ActualizacionNodo>,
    /// Relaciones laterales que se añadirán sin duplicar las existentes.
    #[serde(default)]
    pub(crate) cross_connections: Vec<ConexionSolicitada>,
}

impl ArgumentosSincronizar {
    /// Valida las reglas de identidad que no puede representar un `derive(Deserialize)`.
    ///
    /// # Errores
    ///
    /// La primera [`ReferenciaIncompleta`] del lote, en el orden en que llegó.
    pub(crate) fn validar(&self) -> Result<(), ReferenciaIncompleta> {
        for (posicion, actualizacion) in self.node_updates.iter().enumerate() {
            actualizacion.validar(posicion)?;
        }
        for (posicion, conexion) in self.cross_connections.iter().enumerate() {
            conexion.validar(posicion)?;
        }
        Ok(())
    }
}

/// Origen y destino de la exportación del documento para IA.
#[derive(Debug, Deserialize)]
pub(crate) struct ArgumentosExportar {
    /// Ruta relativa del mapa que se va a leer.
    pub(crate) mmcelt_file_path: String,
    /// Ruta relativa del documento Markdown que se va a escribir.
    pub(crate) output_md_path: String,
}
