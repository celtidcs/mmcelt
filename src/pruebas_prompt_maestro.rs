//! Lo que MMCelt dirige al agente fuera del servidor MCP sale en el idioma de la persona sin
//! romper el contrato que el agente tiene que copiar.
//!
//! El prompt maestro se traduce entero, pero su JSON de ejemplo tiene que seguir llevando en
//! cada idioma las mismas claves y los mismos valores canónicos que en castellano: es lo que
//! el modelo imita para que MMCelt pueda importar su respuesta. Y la orden con la que se abre
//! la consola de un agente sale en el idioma pedido sin perder la referencia al expediente.
//!
//! Archivo de pruebas hijo de `audit_checks`.

use crate::ai_bridge::prompt_maestro_para_ia;
use crate::textos::Idioma;
use std::collections::BTreeMap;

/// Valores canónicos de las enumeraciones que el prompt maestro enseña al modelo.
const VALORES_CANONICOS: [&str; 21] = [
    "Idea",
    "Investigando",
    "EnProgreso",
    "DudaBloqueo",
    "Completado",
    "Descartado",
    "IdeaCentral",
    "PilarEstrategico",
    "Subtema",
    "HipotesisDuda",
    "AccionTarea",
    "RecursoHerramienta",
    "Baja",
    "Media",
    "Alta",
    "Critica",
    "Dependencia",
    "InspiradoPor",
    "Bloquea",
    "AlternativaA",
    "Sinergia",
];

/// Cuántas veces aparece cada clave JSON (`"clave":`) en el texto.
///
/// Se busca cada `":` y se retrocede hasta la comilla anterior; solo cuenta lo que tiene forma
/// de clave (letras ASCII, cifras y guion bajo), así que la prosa entre comillas no entra.
fn claves_json(texto: &str) -> BTreeMap<&str, usize> {
    let mut claves = BTreeMap::new();
    let mut desde = 0;
    while let Some(posicion) = texto[desde..].find("\":") {
        let cierre = desde + posicion;
        if let Some(apertura) = texto[..cierre].rfind('"') {
            let clave = &texto[apertura + 1..cierre];
            if !clave.is_empty() && clave.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                *claves.entry(clave).or_insert(0) += 1;
            }
        }
        desde = cierre + 2;
    }
    claves
}

/// Cuántas veces aparece cada valor canónico entre comillas (`"EnProgreso"`).
///
/// Las comillas evitan contar «Idea» dentro de un título de ejemplo como «Idea Central».
fn valores_canonicos_citados(texto: &str) -> BTreeMap<&'static str, usize> {
    VALORES_CANONICOS
        .iter()
        .map(|valor| (*valor, texto.matches(&format!("\"{valor}\"")).count()))
        .collect()
}

/// El JSON de ejemplo lleva en cada idioma las mismas claves que en castellano, las mismas
/// veces, y ninguna llave se queda escrita como marcador.
#[test]
fn el_prompt_maestro_conserva_las_claves_json_en_cada_idioma() {
    let castellano = prompt_maestro_para_ia(Idioma::Espanol);
    let esperadas = claves_json(&castellano);
    assert!(
        esperadas.contains_key("root_node") && esperadas.contains_key("relation_type"),
        "el castellano no trae el JSON de ejemplo: {esperadas:?}"
    );
    for idioma in Idioma::TODOS {
        let prompt = prompt_maestro_para_ia(idioma);
        assert_eq!(
            claves_json(&prompt),
            esperadas,
            "el prompt maestro en {idioma:?} no lleva las claves JSON del castellano"
        );
        assert!(
            !prompt.contains("llave_abierta") && !prompt.contains("llave_cerrada"),
            "el prompt maestro en {idioma:?} deja un marcador de llave sin sustituir"
        );
        assert_eq!(
            prompt.matches('{').count(),
            prompt.matches('}').count(),
            "el prompt maestro en {idioma:?} no equilibra sus llaves"
        );
    }
}

/// Cada idioma cita los mismos valores canónicos que el castellano, las mismas veces.
#[test]
fn el_prompt_maestro_cita_los_valores_canonicos_del_castellano() {
    let esperados = valores_canonicos_citados(&prompt_maestro_para_ia(Idioma::Espanol));
    for (valor, veces) in &esperados {
        assert!(*veces > 0, "el castellano no cita {valor}");
    }
    for idioma in Idioma::TODOS {
        assert_eq!(
            valores_canonicos_citados(&prompt_maestro_para_ia(idioma)),
            esperados,
            "el prompt maestro en {idioma:?} no cita los valores canónicos del castellano"
        );
    }
}

/// La orden con la que se abre la consola sale en inglés y sigue llevando la referencia al
/// expediente de inicio.
#[test]
fn la_orden_de_la_consola_sale_en_el_idioma_pedido() {
    let (raiz, contexto, mut borrador) = super::datos_de_expediente("orden-en-ingles");
    borrador.agente = crate::conectores::IdAgente::ClaudeCode;
    let prompt = super::prompt_de_sesion(&borrador);
    let sesion = crate::sesiones_agentes::preparar_sesion(
        &contexto,
        std::path::Path::new("mapa.mmcelt"),
        &prompt,
    )
    .expect("preparar sesión para orden");
    let ejecutable = std::env::current_exe().expect("localizar ejecutable de pruebas");
    let mut agente_detectado = super::agente_cli_para_vista_previa(ejecutable);
    agente_detectado.id = crate::conectores::IdAgente::ClaudeCode;
    let ejecutable =
        crate::lanzador_agentes::confirmar_ejecutable(&agente_detectado, contexto.raiz())
            .expect("confirmar ejecutable de pruebas");
    let inicio = sesion
        .ruta_inicio
        .canonicalize()
        .expect("inicio.md canónico");
    let referencia = crate::lanzador_agentes::ruta_portable(
        inicio
            .strip_prefix(contexto.raiz())
            .expect("inicio.md dentro del proyecto"),
    );

    let orden = crate::lanzador_agentes::orden_para(
        crate::conectores::IdAgente::ClaudeCode,
        ejecutable,
        &contexto,
        &sesion,
        Idioma::Ingles,
    )
    .expect("componer orden");
    std::fs::remove_dir_all(raiz).expect("limpiar orden");

    let mensaje = orden.argumentos.join(" ");
    assert!(!mensaje.contains("expediente"), "{mensaje}");
    assert!(mensaje.contains(&referencia), "{mensaje}");
    assert!(
        Idioma::TODOS.iter().any(|idioma| referencia
            .ends_with(crate::textos::Texto::NombreDeLasInstruccionesDelEnvio.en(*idioma))),
        "{referencia}"
    );
}

/// El prompt maestro sale en el idioma pedido, no siempre en castellano.
#[test]
fn el_prompt_maestro_sale_en_el_idioma_pedido() {
    let castellano = prompt_maestro_para_ia(Idioma::Espanol);
    for idioma in Idioma::TODOS {
        if idioma != Idioma::Espanol {
            assert_ne!(
                prompt_maestro_para_ia(idioma),
                castellano,
                "el prompt maestro en {idioma:?} es el castellano"
            );
        }
    }
}

/// Un mapa que llega de una IA sin título ni autor, o un esquema importado, se nombra en el
/// idioma de la persona.
#[test]
fn los_valores_por_defecto_de_la_importacion_salen_en_el_idioma_pedido() {
    let sin_titulo: crate::ai_bridge::AiJsonProject = serde_json::from_value(serde_json::json!({
        "root_node": { "title": "Raíz" }
    }))
    .expect("el JSON de prueba debería deserializar");
    let importado = crate::ai_bridge::construir_proyecto_desde_json(sin_titulo, Idioma::Ingles)
        .expect("el mapa se construye");
    assert_eq!(importado.proyecto.title, "AI project");
    assert_eq!(importado.proyecto.author, "AI Copilot");

    let esquema = crate::ai_bridge::importar_de_texto_de_ia("- Uno\n- Dos", Idioma::Ingles)
        .expect("el esquema se importa");
    assert_eq!(esquema.proyecto.title, "Imported mind map");
}
