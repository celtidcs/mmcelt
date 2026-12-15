//! Lo que el servidor MCP le dice al agente sale entero en cada uno de los seis idiomas.
//!
//! Archivo de pruebas hijo de `audit_checks`. Se declara allí con
//! `#[path = "pruebas_textos_del_agente.rs"] mod pruebas_textos_del_agente;`.

use crate::textos::{componer_para_el_agente, Idioma, TextoAgente};
use std::collections::{BTreeMap, BTreeSet};

/// Nombres de herramienta y valores canónicos que el agente copia en su siguiente llamada.
///
/// Ninguna traducción puede traducirlos, quitarlos ni añadirlos: si el castellano cita uno
/// dos veces, cada idioma lo cita dos veces.
const NO_TRADUCIBLES: [&str; 27] = [
    "mmcelt_workspace_info",
    "mmcelt_create_mindmap",
    "mmcelt_read_mindmap",
    "mmcelt_get_human_feedback",
    "mmcelt_sync_ai_progress",
    "mmcelt_export_ai_markdown",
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

/// Los marcadores `{nombre}` de una plantilla.
fn marcadores(plantilla: &str) -> BTreeSet<&str> {
    let mut encontrados = BTreeSet::new();
    let mut resto = plantilla;
    while let Some(apertura) = resto.find('{') {
        let tras_apertura = &resto[apertura + 1..];
        let Some(cierre) = tras_apertura.find('}') else {
            break;
        };
        encontrados.insert(&tras_apertura[..cierre]);
        resto = &tras_apertura[cierre + 1..];
    }
    encontrados
}

/// Cuántas veces aparece cada palabra no traducible, contando palabras enteras.
///
/// Se parte por todo lo que no sea letra ASCII, cifra o guion bajo, así que «IdeaCentral» no
/// cuenta como «Idea», y el chino o el ruso que rodean al nombre hacen de separador.
fn no_traducibles_citados(texto: &str) -> BTreeMap<&'static str, usize> {
    let piezas: Vec<&str> = texto
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .collect();
    NO_TRADUCIBLES
        .iter()
        .map(|palabra| (*palabra, piezas.iter().filter(|p| *p == palabra).count()))
        .collect()
}

/// Reúne todas las descripciones de un catálogo `tools/list`, en orden de aparición.
fn descripciones<'a>(valor: &'a serde_json::Value, reunidas: &mut Vec<&'a str>) {
    match valor {
        serde_json::Value::Object(campos) => {
            for (clave, hijo) in campos {
                if clave == "description" {
                    if let Some(texto) = hijo.as_str() {
                        reunidas.push(texto);
                    }
                } else {
                    descripciones(hijo, reunidas);
                }
            }
        }
        serde_json::Value::Array(elementos) => {
            for elemento in elementos {
                descripciones(elemento, reunidas);
            }
        }
        _ => {}
    }
}

/// Ningún texto dirigido al agente se queda vacío en ningún idioma.
#[test]
fn ningun_texto_para_el_agente_esta_vacio_en_ningun_idioma() {
    for idioma in Idioma::TODOS {
        for texto in TextoAgente::TODOS {
            assert!(
                !texto.en(idioma).trim().is_empty(),
                "{texto:?} está vacío en {idioma:?}"
            );
        }
    }
}

/// Cada idioma lleva exactamente los mismos marcadores que el castellano.
///
/// Un marcador que falta deja al agente sin el dato; uno que sobra, o mal escrito, sale tal
/// cual entre llaves, porque `componer_para_el_agente` no sabe con qué sustituirlo.
#[test]
fn cada_idioma_lleva_los_mismos_marcadores_que_el_castellano() {
    for texto in TextoAgente::TODOS {
        let esperados = marcadores(texto.en(Idioma::Espanol));
        for idioma in Idioma::TODOS {
            assert_eq!(
                marcadores(texto.en(idioma)),
                esperados,
                "{texto:?} en {idioma:?} no lleva los marcadores del castellano"
            );
        }
    }
}

/// El catálogo cita en cada idioma los mismos nombres de herramienta y valores canónicos que en
/// castellano, las mismas veces y en la misma descripción.
#[test]
fn el_catalogo_cita_en_cada_idioma_las_herramientas_y_los_valores_del_castellano() {
    let castellano = crate::mcp_server::descripcion_herramientas(Idioma::Espanol);
    let mut esperadas = Vec::new();
    descripciones(&castellano, &mut esperadas);
    assert!(
        !esperadas.is_empty(),
        "el catálogo en castellano no trae descripciones: {castellano}"
    );

    for idioma in Idioma::TODOS {
        let catalogo = crate::mcp_server::descripcion_herramientas(idioma);
        let mut traducidas = Vec::new();
        descripciones(&catalogo, &mut traducidas);
        assert_eq!(
            traducidas.len(),
            esperadas.len(),
            "el catálogo en {idioma:?} no tiene las mismas descripciones que en castellano"
        );
        for (original, traducida) in esperadas.iter().zip(&traducidas) {
            assert_eq!(
                no_traducibles_citados(traducida),
                no_traducibles_citados(original),
                "en {idioma:?}, «{traducida}» no cita lo mismo que «{original}»"
            );
        }
    }
}

/// Lo que se inserta en un marcador sale tal cual, aunque lleve llaves.
///
/// Un título de nodo puede llamarse «{id}». Si la sustitución volviera a examinar lo que acaba
/// de insertar, ese título se convertiría en otro dato.
#[test]
fn componer_no_vuelve_a_sustituir_lo_que_inserta() {
    let compuesto = componer_para_el_agente(
        TextoAgente::IdentificadorDeOtroTitulo,
        Idioma::Espanol,
        &[
            ("id", "1234"),
            ("titulo_real", "{titulo}"),
            ("titulo", "Cierre"),
        ],
    );
    assert!(
        compuesto.contains("«{titulo}»") && compuesto.contains("«Cierre»"),
        "{compuesto}"
    );
    assert!(compuesto.contains("1234"), "{compuesto}");
}

/// Ningún idioma deja un texto para el agente en castellano.
///
/// Un texto igual al castellano en otro idioma es uno que se quedó sin traducir: el agente lo
/// citaría a una persona que no ha elegido el castellano.
#[test]
fn ningun_idioma_deja_un_texto_en_castellano() {
    for idioma in Idioma::TODOS {
        if idioma == Idioma::Espanol {
            continue;
        }
        for texto in TextoAgente::TODOS {
            assert_ne!(
                texto.en(idioma),
                texto.en(Idioma::Espanol),
                "{texto:?} en {idioma:?} es el castellano"
            );
        }
    }
}

/// El catálogo de cada idioma no repite ninguna descripción del castellano.
///
/// Comprueba que cada herramienta del catálogo recibe el idioma pedido, y no solo que existan
/// las traducciones.
#[test]
fn el_catalogo_de_cada_idioma_no_trae_descripciones_en_castellano() {
    let castellano = crate::mcp_server::descripcion_herramientas(Idioma::Espanol);
    let mut esperadas = Vec::new();
    descripciones(&castellano, &mut esperadas);
    for idioma in Idioma::TODOS {
        if idioma == Idioma::Espanol {
            continue;
        }
        let catalogo = crate::mcp_server::descripcion_herramientas(idioma);
        let mut traducidas = Vec::new();
        descripciones(&catalogo, &mut traducidas);
        for (original, traducida) in esperadas.iter().zip(&traducidas) {
            assert_ne!(
                original, traducida,
                "el catálogo en {idioma:?} trae el castellano"
            );
        }
    }
}
