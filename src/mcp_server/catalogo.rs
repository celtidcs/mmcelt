//! Catálogo público de herramientas MCP.
//!
//! Contiene exclusivamente los nombres, descripciones y esquemas que recibe el agente al
//! llamar a `tools/list`. Mantenerlos juntos permite comparar el contrato anunciado con los
//! DTO que valida `argumentos`.

use crate::textos::{Idioma, TextoAgente};
use serde_json::{json, Value};

/// Devuelve la descripción de las herramientas para `tools/list`, en el idioma de la persona.
///
/// Los nombres y esquemas se mantienen estables: un agente ya configurado no debe
/// necesitar cambios si el servidor evoluciona. Solo cambian las descripciones, que son prosa
/// y salen de [`TextoAgente`]; los nombres de herramientas, las claves y los valores canónicos
/// que citan se conservan sin traducir en todos los idiomas.
///
/// La ayuda del campo `file_path` es un solo texto,
/// [`TextoAgente::CatalogoAyudaCampoRuta`], porque lo usan seis campos y una explicación de
/// dónde puede escribir un agente no puede decir cosas distintas según la herramienta.
///
/// # Parámetros
/// - `idioma`: el idioma en que se redactan las descripciones.
pub(crate) fn descripcion_herramientas(idioma: Idioma) -> Value {
    json!([
        herramienta_informacion_del_espacio(idioma),
        herramienta_crear_mapa(idioma),
        herramienta_leer_mapa(idioma),
        herramienta_leer_correcciones_humanas(idioma),
        herramienta_sincronizar_progreso(idioma),
        herramienta_exportar_markdown(idioma),
    ])
}

/// La herramienta que dice dónde puede trabajar el agente y qué mapas hay allí.
///
/// Va la primera del listado a propósito: es la que responde a la pregunta con la que empieza
/// cualquier agente —«¿dónde puedo trabajar y qué hay ahí?»— y la que evita que las demás se
/// llamen con rutas inventadas.
///
/// # Devuelve
/// Su descripción en el formato que espera el protocolo MCP, redactada en `idioma`.
fn herramienta_informacion_del_espacio(idioma: Idioma) -> Value {
    json!({
        // Va la primera a propósito: es la que responde a la pregunta con la que empieza
        // cualquier agente —«¿dónde puedo trabajar y qué hay ahí?»— y la que evita que
        // las demás se llamen con rutas inventadas.
        "name": "mmcelt_workspace_info",
        "description": TextoAgente::CatalogoInformacionDelEspacio.en(idioma),
        "inputSchema": {
            "type": "object",
            "properties": {},
            "required": []
        }
    })
}

/// La herramienta que crea un mapa nuevo y su Markdown acompañante.
///
/// # Devuelve
/// Su descripción en el formato que espera el protocolo MCP, redactada en `idioma`.
fn herramienta_crear_mapa(idioma: Idioma) -> Value {
    json!({
        "name": "mmcelt_create_mindmap",
        "description": TextoAgente::CatalogoCrearMapa.en(idioma),
        "inputSchema": {
            "type": "object",
            "properties": {
                "file_path": { "type": "string", "description": TextoAgente::CatalogoAyudaCampoRuta.en(idioma) },
                "agent_name": { "type": "string", "description": TextoAgente::CatalogoNombreDelAgenteQueCrea.en(idioma) },
                "work_finished": { "type": "boolean", "description": TextoAgente::CatalogoTrabajoTerminado.en(idioma) },
                "title": { "type": "string", "description": TextoAgente::CatalogoTituloDelProyecto.en(idioma) },
                "creator_vision": { "type": "string", "description": TextoAgente::CatalogoVisionDelCreador.en(idioma) },
                "project_goals": { "type": "string", "description": TextoAgente::CatalogoObjetivosDelProyecto.en(idioma) },
                "target_audience": { "type": "string", "description": TextoAgente::CatalogoPublicoObjetivo.en(idioma) },
                "mindmap_data": {
                    "type": "object",
                    "description": TextoAgente::CatalogoDatosDelMapa.en(idioma),
                    "properties": {
                        "root_node": {
                            "type": "object",
                            "description": TextoAgente::CatalogoNodoRaiz.en(idioma),
                        },
                        "cross_connections": {
                            "type": "array",
                            "description": TextoAgente::CatalogoConexionesAlCrear.en(idioma),
                        }
                    }
                }
            },
            "required": ["file_path", "title", "mindmap_data"]
        }
    })
}

/// La herramienta que devuelve el contenido de un mapa que ya existe.
///
/// # Devuelve
/// Su descripción en el formato que espera el protocolo MCP, redactada en `idioma`.
fn herramienta_leer_mapa(idioma: Idioma) -> Value {
    json!({
        "name": "mmcelt_read_mindmap",
        "description": TextoAgente::CatalogoLeerMapa.en(idioma),
        "inputSchema": {
            "type": "object",
            "properties": { "file_path": { "type": "string", "description": TextoAgente::CatalogoAyudaCampoRuta.en(idioma) } },
            "required": ["file_path"]
        }
    })
}

/// La herramienta con la que el agente se entera de lo que le ha corregido una persona.
///
/// Es la mitad del control humano: sin ella, el agente no tendría forma de saber qué nodos se
/// han marcado como equivocados ni qué camino se ha descartado.
///
/// # Devuelve
/// Su descripción en el formato que espera el protocolo MCP, redactada en `idioma`.
fn herramienta_leer_correcciones_humanas(idioma: Idioma) -> Value {
    json!({
        "name": "mmcelt_get_human_feedback",
        "description": TextoAgente::CatalogoCorreccionesHumanas.en(idioma),
        "inputSchema": {
            "type": "object",
            "properties": { "file_path": { "type": "string", "description": TextoAgente::CatalogoAyudaCampoRuta.en(idioma) } },
            "required": ["file_path"]
        }
    })
}

/// La herramienta con la que el agente informa de por dónde va.
///
/// Es la que más cuidado exige de las seis: escribe sobre el mapa del usuario, así que su
/// descripción tiene que dejar claro qué respeta y qué no.
///
/// # Devuelve
/// Su descripción en el formato que espera el protocolo MCP, redactada en `idioma`.
fn herramienta_sincronizar_progreso(idioma: Idioma) -> Value {
    json!({
        "name": "mmcelt_sync_ai_progress",
        "description": TextoAgente::CatalogoSincronizar.en(idioma),
        "inputSchema": {
            "type": "object",
            "properties": {
                "file_path": { "type": "string", "description": TextoAgente::CatalogoAyudaCampoRuta.en(idioma) },
                "agent_name": { "type": "string", "description": TextoAgente::CatalogoNombreDelAgenteQueModifica.en(idioma) },
                "work_finished": { "type": "boolean", "description": TextoAgente::CatalogoTrabajoTerminado.en(idioma) },
                "node_updates": {
                    "type": "array",
                    "description": TextoAgente::CatalogoActualizacionesDeNodos.en(idioma),
                    "items": {
                        "type": "object",
                        "properties": {
                            "id": { "type": "string", "description": TextoAgente::CatalogoIdDelNodo.en(idioma) },
                            "title": { "type": "string", "description": TextoAgente::CatalogoTituloDelNodo.en(idioma) },
                            "parent_id": { "type": "string", "description": TextoAgente::CatalogoIdDelPadre.en(idioma) },
                            "parent_title": { "type": "string", "description": TextoAgente::CatalogoTituloDelPadre.en(idioma) },
                            "status": { "type": "string", "description": TextoAgente::CatalogoEstadoDelNodo.en(idioma) },
                            "notes": { "type": "string" },
                            "priority": { "type": "string", "description": TextoAgente::CatalogoPrioridadDelNodo.en(idioma) },
                            "role": { "type": "string", "description": TextoAgente::CatalogoRolDelNodo.en(idioma) },
                            "tags": {
                                "type": "array",
                                "description": TextoAgente::CatalogoEtiquetasDelNodo.en(idioma),
                                "items": { "type": "string" }
                            },
                            "file_path": { "type": "string", "description": TextoAgente::CatalogoRutaDeCodigoDelNodo.en(idioma) },
                            "new_title": { "type": "string", "description": TextoAgente::CatalogoNuevoTituloDelNodo.en(idioma) },
                            "remove_tags": {
                                "type": "array",
                                "description": TextoAgente::CatalogoEtiquetasQueQuitar.en(idioma),
                                "items": { "type": "string" }
                            },
                            "delete": { "type": "boolean", "description": TextoAgente::CatalogoBorrarElNodo.en(idioma) }
                        },
                        "anyOf": [
                            { "required": ["id"] },
                            { "required": ["title"] }
                        ]
                    }
                },
                "cross_connections": {
                    "type": "array",
                    "description": TextoAgente::CatalogoConexionesAlSincronizar.en(idioma),
                    "items": {
                        "type": "object",
                        "properties": {
                            "from_id": { "type": "string", "description": TextoAgente::CatalogoIdDeOrigen.en(idioma) },
                            "to_id": { "type": "string", "description": TextoAgente::CatalogoIdDeDestino.en(idioma) },
                            "from_title": { "type": "string", "description": TextoAgente::CatalogoTituloDeOrigen.en(idioma) },
                            "to_title": { "type": "string", "description": TextoAgente::CatalogoTituloDeDestino.en(idioma) },
                            "label": { "type": "string", "description": TextoAgente::CatalogoMotivoDeLaRelacion.en(idioma) },
                            "relation_type": { "type": "string", "description": TextoAgente::CatalogoTipoDeRelacion.en(idioma) }
                        },
                        "allOf": [
                            { "anyOf": [
                                { "required": ["from_id"] },
                                { "required": ["from_title"] }
                            ] },
                            { "anyOf": [
                                { "required": ["to_id"] },
                                { "required": ["to_title"] }
                            ] }
                        ]
                    }
                }
            },
            "required": ["file_path", "node_updates"]
        }
    })
}

/// La herramienta que vuelve a generar el Markdown de un mapa para dárselo a una IA.
///
/// # Devuelve
/// Su descripción en el formato que espera el protocolo MCP, redactada en `idioma`.
fn herramienta_exportar_markdown(idioma: Idioma) -> Value {
    json!({
        "name": "mmcelt_export_ai_markdown",
        "description": TextoAgente::CatalogoExportarMarkdown.en(idioma),
        "inputSchema": {
            "type": "object",
            "properties": {
                "mmcelt_file_path": { "type": "string", "description": TextoAgente::CatalogoAyudaCampoRuta.en(idioma) },
                "output_md_path": { "type": "string", "description": TextoAgente::CatalogoAyudaCampoRuta.en(idioma) }
            },
            "required": ["mmcelt_file_path", "output_md_path"]
        }
    })
}
