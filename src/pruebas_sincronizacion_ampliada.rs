//! Pruebas de cómo un agente renombra nodos, les quita etiquetas y borra los suyos al sincronizar.
//!
//! Cubren los tres campos de `node_updates` que permiten corregir lo que ya está en el mapa:
//! `new_title`, `remove_tags` y `delete`. Cada uno se prueba en lo que permite y en lo que
//! rechaza, y en que un cambio sobre un nodo aprobado por la persona devuelve ese nodo a su
//! revisión, igual que cualquier otro cambio de la IA.
//!
//! Archivo de pruebas hijo de `audit_checks`. Se declara allí con
//! `#[path = "pruebas_sincronizacion_ampliada.rs"] mod pruebas_sincronizacion_ampliada;`.
//!
//! Ninguna usa la red, un modelo ni el reloj del sistema: hablan con el servidor MCP por el mismo
//! despacho que producción, dentro de una carpeta temporal aislada.

use super::{
    aislar_espacio_mcp, escribir_mapa_humano, llamar_herramienta, nodo_titulado, pedir_al_servidor,
    texto_del_error,
};
use crate::mcp_server::{decidir_borrado, quitar_etiquetas, BorradoRechazado};
use crate::model::{EstadoRevision, Nodo, Proyecto};
use crate::storage::{cargar_proyecto_de_archivo, guardar_proyecto_en_archivo};
use std::path::Path;

/// Código JSON-RPC de los parámetros no válidos, con el que se rechaza una petición que se
/// contradice a sí misma antes de abrir el mapa (especificación JSON-RPC 2.0, apartado 5.1).
const PARAMETROS_NO_VALIDOS: i64 = -32602;

/// Nombre del mapa que usan las pruebas dentro de su carpeta aislada.
const MAPA: &str = "ampliada.mmcelt";

/// Marca como aprobado por la persona el nodo con ese título y guarda el mapa.
fn aprobar(ruta: &Path, titulo: &str) -> uuid::Uuid {
    let mut proyecto = cargar_proyecto_de_archivo(ruta).expect("el mapa debería abrirse");
    let id = nodo_titulado(&proyecto, titulo).id;
    if let Some(nodo) = proyecto.nodes.get_mut(&id) {
        nodo.review_status = EstadoRevision::AprobadoPorHumano;
    }
    guardar_proyecto_en_archivo(&proyecto, ruta).expect("el mapa debería guardarse");
    id
}

/// Llama a la sincronización y devuelve la respuesta JSON-RPC entera, sin desenvolverla.
fn sincronizar_en_bruto(actualizaciones: serde_json::Value) -> serde_json::Value {
    pedir_al_servidor(
        "tools/call",
        serde_json::json!({
            "name": "mmcelt_sync_ai_progress",
            "arguments": { "file_path": MAPA, "node_updates": actualizaciones }
        }),
    )
}

/// Llama a la sincronización y devuelve el resultado de la herramienta ya desenvuelto.
fn sincronizar(argumentos: serde_json::Value) -> serde_json::Value {
    let mut argumentos = argumentos;
    argumentos["file_path"] = serde_json::json!(MAPA);
    llamar_herramienta("mmcelt_sync_ai_progress", argumentos)
}

/// Comprueba que la petición se rechazó como parámetros no válidos y devuelve el motivo.
fn rechazo_de_parametros(respuesta: &serde_json::Value) -> String {
    assert_eq!(
        respuesta["error"]["code"], PARAMETROS_NO_VALIDOS,
        "la petición debería rechazarse por sus parámetros: {respuesta}"
    );
    respuesta["error"]["message"]
        .as_str()
        .unwrap_or_else(|| panic!("el rechazo debe traer su explicación: {respuesta}"))
        .to_string()
}

/// Crea con la propia sincronización dos nodos de la IA y una conexión desde el primero.
///
/// Devuelve los identificadores de «Paso propuesto» y «Paso hijo», que cuelga del primero, y de
/// «Paso suelto», una hoja sin hijos.
fn crear_nodos_de_la_ia(ruta: &Path) -> (uuid::Uuid, uuid::Uuid, uuid::Uuid) {
    sincronizar(serde_json::json!({
        "node_updates": [
            { "title": "Paso propuesto", "parent_title": "GhatIA" },
            { "title": "Paso hijo", "parent_title": "Paso propuesto" },
            { "title": "Paso suelto", "parent_title": "GhatIA" }
        ],
        "cross_connections": [
            { "from_title": "Paso suelto", "to_title": "Entrada del usuario", "label": "usa" },
            { "from_title": "Respuesta del modelo", "to_title": "Paso suelto", "label": "alimenta" }
        ]
    }));
    let proyecto = cargar_proyecto_de_archivo(ruta).expect("el mapa debería abrirse");
    (
        nodo_titulado(&proyecto, "Paso propuesto").id,
        nodo_titulado(&proyecto, "Paso hijo").id,
        nodo_titulado(&proyecto, "Paso suelto").id,
    )
}

/// Renombrar por `id` cambia el título, deja las notas y caduca la aprobación de la persona.
///
/// Una entrada posterior del mismo lote encuentra el nodo por su título nuevo: el índice de
/// títulos se pone al día con el renombrado y no se crea un nodo repetido.
#[test]
fn renombrar_por_id_cambia_el_titulo_y_caduca_la_aprobacion() {
    let espacio = aislar_espacio_mcp("ampliada_renombrar");
    let ruta = escribir_mapa_humano(&espacio.carpeta, MAPA);
    let id = aprobar(&ruta, "Revisión humana");
    let nodos_antes = cargar_proyecto_de_archivo(&ruta)
        .expect("el mapa debería abrirse")
        .nodes
        .len();

    let resultado = sincronizar(serde_json::json!({
        "node_updates": [
            { "id": id.to_string(), "title": "Revisión humana", "new_title": "Revisión de la persona" },
            { "title": "revisión de la persona", "notes": "nota tras renombrar" }
        ]
    }));
    assert_eq!(resultado["status"], "success", "{resultado}");

    let proyecto = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    let nodo = &proyecto.nodes[&id];
    assert_eq!(nodo.title, "Revisión de la persona");
    assert_eq!(
        nodo.review_status,
        EstadoRevision::PendienteRevision,
        "renombrar un nodo aprobado tiene que devolverlo a la revisión de la persona"
    );
    assert_eq!(
        nodo.notes, "nota tras renombrar",
        "la segunda entrada no encontró el nodo por su título nuevo"
    );
    assert_eq!(
        nodo.tags,
        vec!["humano".to_string()],
        "las etiquetas no se tocan"
    );
    assert_eq!(
        proyecto.nodes.len(),
        nodos_antes,
        "el título nuevo ha acabado creando otro nodo"
    );
}

/// Renombrar, sin ningún otro cambio en el lote, basta para caducar la aprobación de la persona.
///
/// El lote solo trae el renombrado: si el título nuevo no contara como cambio de la IA, el nodo
/// seguiría luciendo una aprobación sobre un título que la persona no ha leído.
#[test]
fn renombrar_por_si_solo_caduca_la_aprobacion() {
    let espacio = aislar_espacio_mcp("ampliada_solo_renombrar");
    let ruta = escribir_mapa_humano(&espacio.carpeta, MAPA);
    let id = aprobar(&ruta, "Revisión humana");
    let notas_antes = cargar_proyecto_de_archivo(&ruta)
        .expect("el mapa debería abrirse")
        .nodes[&id]
        .notes
        .clone();

    let resultado = sincronizar(serde_json::json!({
        "node_updates": [
            { "id": id.to_string(), "title": "Revisión humana", "new_title": "Revisión renombrada" }
        ]
    }));
    assert_eq!(resultado["status"], "success", "{resultado}");

    let proyecto = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    let nodo = &proyecto.nodes[&id];
    assert_eq!(nodo.title, "Revisión renombrada");
    assert_eq!(
        nodo.review_status,
        EstadoRevision::PendienteRevision,
        "el renombrado por sí solo tiene que devolver el nodo a la revisión de la persona"
    );
    assert_eq!(nodo.notes, notas_antes, "renombrar no toca las notas");
}

/// `new_title` sin `id` se rechaza antes de abrir el mapa: renombrar exige el UUID.
#[test]
fn renombrar_sin_id_se_rechaza() {
    let espacio = aislar_espacio_mcp("ampliada_renombrar_sin_id");
    let ruta = escribir_mapa_humano(&espacio.carpeta, MAPA);

    let respuesta = sincronizar_en_bruto(serde_json::json!([
        { "title": "Revisión humana", "new_title": "Otro nombre" }
    ]));
    let motivo = rechazo_de_parametros(&respuesta);
    assert!(motivo.contains("new_title"), "{motivo}");

    let proyecto = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    nodo_titulado(&proyecto, "Revisión humana");
    assert!(
        !proyecto.nodes.values().any(|n| n.title == "Otro nombre"),
        "se renombró o se creó un nodo pese al rechazo"
    );
}

/// Un `new_title` vacío o de solo espacios se rechaza: un nodo no se queda sin título.
#[test]
fn un_titulo_nuevo_vacio_se_rechaza() {
    let espacio = aislar_espacio_mcp("ampliada_titulo_vacio");
    let ruta = escribir_mapa_humano(&espacio.carpeta, MAPA);
    let proyecto = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    let id = nodo_titulado(&proyecto, "Revisión humana").id;

    let respuesta = sincronizar_en_bruto(serde_json::json!([
        { "id": id.to_string(), "new_title": "   " }
    ]));
    let motivo = rechazo_de_parametros(&respuesta);
    assert!(motivo.contains("new_title"), "{motivo}");

    let despues = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    assert_eq!(despues.nodes[&id].title, "Revisión humana");
}

/// `title` sigue siendo identidad aunque venga `new_title`: si no casa con el `id`, se rechaza.
#[test]
fn un_id_con_otro_titulo_se_rechaza_aunque_traiga_titulo_nuevo() {
    let espacio = aislar_espacio_mcp("ampliada_id_y_titulo");
    let ruta = escribir_mapa_humano(&espacio.carpeta, MAPA);
    let proyecto = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    let id = nodo_titulado(&proyecto, "Revisión humana").id;

    let resultado = sincronizar(serde_json::json!({
        "node_updates": [
            { "id": id.to_string(), "title": "Entrada del usuario", "new_title": "Otro nombre" }
        ]
    }));
    let error = texto_del_error(&resultado);
    assert!(
        error.contains("Revisión humana") && error.contains("Entrada del usuario"),
        "{error}"
    );

    let despues = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    assert_eq!(despues.nodes[&id].title, "Revisión humana");
}

/// `remove_tags` quita sin distinguir mayúsculas, ignora lo que no está y caduca la aprobación.
#[test]
fn quitar_etiquetas_ignora_mayusculas_y_caduca_la_aprobacion() {
    let espacio = aislar_espacio_mcp("ampliada_quitar_etiquetas");
    let ruta = escribir_mapa_humano(&espacio.carpeta, MAPA);
    let id = aprobar(&ruta, "Revisión humana");

    let resultado = sincronizar(serde_json::json!({
        "node_updates": [
            { "id": id.to_string(), "remove_tags": ["HUMANO", "inexistente"] }
        ]
    }));
    assert_eq!(resultado["status"], "success", "{resultado}");

    let proyecto = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    let nodo = &proyecto.nodes[&id];
    assert!(
        nodo.tags.is_empty(),
        "la etiqueta debería haberse quitado sin mirar mayúsculas: {:?}",
        nodo.tags
    );
    assert_eq!(
        nodo.review_status,
        EstadoRevision::PendienteRevision,
        "quitar una etiqueta de un nodo aprobado tiene que devolverlo a la revisión de la persona"
    );
}

/// Quitar etiquetas compara con las reglas de Unicode y nunca quita la etiqueta de origen.
#[test]
fn quitar_etiquetas_respeta_la_etiqueta_de_origen() {
    let mut nodo = Nodo::new("Paso", None, [0.0, 0.0]);
    nodo.tags = vec![
        "ia_progress".to_string(),
        "Ñandú".to_string(),
        "otra".to_string(),
    ];

    let quitar = ["IA_PROGRESS".to_string(), "ñANDÚ".to_string()];
    assert!(quitar_etiquetas(&mut nodo, &quitar, "ia_progress"));
    assert_eq!(
        nodo.tags,
        vec!["ia_progress".to_string(), "otra".to_string()]
    );
    assert!(
        !quitar_etiquetas(&mut nodo, &quitar, "ia_progress"),
        "repetir la retirada no cambia nada y no debe contar como cambio"
    );
}

/// La misma etiqueta en `tags` y en `remove_tags` se rechaza antes de abrir el mapa.
#[test]
fn anadir_y_quitar_la_misma_etiqueta_se_rechaza() {
    let espacio = aislar_espacio_mcp("ampliada_conflicto_etiquetas");
    let ruta = escribir_mapa_humano(&espacio.carpeta, MAPA);
    let proyecto = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    let id = nodo_titulado(&proyecto, "Revisión humana").id;

    let respuesta = sincronizar_en_bruto(serde_json::json!([
        { "id": id.to_string(), "tags": ["Flujo"], "remove_tags": ["flujo"] }
    ]));
    let motivo = rechazo_de_parametros(&respuesta);
    assert!(
        motivo.contains("Flujo"),
        "el rechazo debe nombrar la etiqueta: {motivo}"
    );

    let despues = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    assert_eq!(despues.nodes[&id].tags, vec!["humano".to_string()]);
}

/// Borrar una hoja propia de la IA la quita del mapa con todas sus conexiones cruzadas.
#[test]
fn borrar_una_hoja_propia_la_quita_con_sus_conexiones() {
    let espacio = aislar_espacio_mcp("ampliada_borrar_hoja");
    let ruta = escribir_mapa_humano(&espacio.carpeta, MAPA);
    let (_, _, suelto) = crear_nodos_de_la_ia(&ruta);

    let antes = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    assert_eq!(
        antes
            .connections
            .iter()
            .filter(|c| c.from == suelto || c.to == suelto)
            .count(),
        2,
        "la preparación debería haber dejado dos conexiones con la hoja"
    );

    let resultado = sincronizar(serde_json::json!({
        "node_updates": [ { "id": suelto.to_string(), "title": "Paso suelto", "delete": true } ]
    }));
    assert_eq!(resultado["status"], "success", "{resultado}");

    let despues = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    assert!(
        !despues.nodes.contains_key(&suelto),
        "la hoja sigue en el mapa"
    );
    assert!(
        !despues
            .connections
            .iter()
            .any(|c| c.from == suelto || c.to == suelto),
        "quedan conexiones que apuntan a un nodo borrado"
    );
    assert_eq!(despues.nodes.len(), antes.nodes.len() - 1);
    assert!(
        despues
            .nodes
            .values()
            .all(|n| !n.children.contains(&suelto)),
        "el padre sigue apuntando al nodo borrado"
    );
}

/// Un nodo de la persona no se borra, y el rechazo le dice al agente que lo descarte.
#[test]
fn borrar_un_nodo_de_la_persona_se_rechaza() {
    let espacio = aislar_espacio_mcp("ampliada_borrar_humano");
    let ruta = escribir_mapa_humano(&espacio.carpeta, MAPA);
    let proyecto = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    let id = nodo_titulado(&proyecto, "Revisión humana").id;

    let resultado = sincronizar(serde_json::json!({
        "node_updates": [ { "id": id.to_string(), "delete": true } ]
    }));
    let error = texto_del_error(&resultado);
    assert!(
        error.contains("Descartado") && error.contains("Revisión humana"),
        "el rechazo debe nombrar el nodo y decir que se use Descartado: {error}"
    );

    let despues = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    assert!(
        despues.nodes.contains_key(&id),
        "se borró un nodo de la persona"
    );
}

/// Un nodo propio con hijos no se borra: el agente tiene que quitar antes los hijos.
#[test]
fn borrar_un_nodo_con_hijos_se_rechaza() {
    let espacio = aislar_espacio_mcp("ampliada_borrar_con_hijos");
    let ruta = escribir_mapa_humano(&espacio.carpeta, MAPA);
    let (propuesto, hijo, _) = crear_nodos_de_la_ia(&ruta);

    let resultado = sincronizar(serde_json::json!({
        "node_updates": [ { "id": propuesto.to_string(), "delete": true } ]
    }));
    let error = texto_del_error(&resultado);
    assert!(error.contains("Paso propuesto"), "{error}");

    let despues = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    assert!(despues.nodes.contains_key(&propuesto));
    assert!(despues.nodes.contains_key(&hijo));
}

/// Lo que hace el inspector cuando la persona elige a mano un estado de revisión.
fn elegir_la_revision_a_mano(nodo: &mut Nodo, revision: EstadoRevision) {
    let antes = nodo.clone();
    nodo.review_status = revision;
    nodo.registrar_la_edicion_de_una_persona(&antes);
}

/// Una hoja que la persona devolvió a mano a «Generado por IA» no se borra.
///
/// El estado vuelve a ser el que deja la IA, la hoja no tiene hijos ni corrección, y aun así es
/// la persona quien la tocó por última vez: lo que corresponde es descartarla, no borrarla.
#[test]
fn borrar_una_hoja_que_la_persona_devolvio_a_la_ia_se_rechaza() {
    let espacio = aislar_espacio_mcp("ampliada_borrar_elegido_a_mano");
    let ruta = escribir_mapa_humano(&espacio.carpeta, MAPA);
    let (_, _, suelto) = crear_nodos_de_la_ia(&ruta);

    let mut proyecto = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    let raiz = proyecto.root_id;
    let nodo = proyecto
        .nodes
        .get_mut(&suelto)
        .expect("la hoja debería estar en el mapa");
    elegir_la_revision_a_mano(nodo, EstadoRevision::AprobadoPorHumano);
    elegir_la_revision_a_mano(nodo, EstadoRevision::GeneradoPorIA);
    assert_eq!(nodo.review_status, EstadoRevision::GeneradoPorIA);
    assert!(
        nodo.children.is_empty(),
        "la preparación debe dejar una hoja"
    );
    assert!(nodo.correction_feedback.trim().is_empty());
    assert_eq!(
        decidir_borrado(nodo, raiz),
        Err(BorradoRechazado::NoEsSoloDeLaIa),
        "la persona eligió a mano «Generado por IA»: la hoja ya no es solo de la IA"
    );
    guardar_proyecto_en_archivo(&proyecto, &ruta).expect("el mapa debería guardarse");

    let resultado = sincronizar(serde_json::json!({
        "node_updates": [ { "id": suelto.to_string(), "title": "Paso suelto", "delete": true } ]
    }));
    let error = texto_del_error(&resultado);
    assert!(
        error.contains("Descartado") && error.contains("Paso suelto"),
        "el rechazo debe nombrar el nodo y decir que se use Descartado: {error}"
    );

    let despues = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    assert!(
        despues.nodes.contains_key(&suelto),
        "se borró una hoja que la persona había tocado"
    );
}

/// `delete` con cualquier otro cambio, o sin `id`, se rechaza antes de abrir el mapa.
#[test]
fn borrar_junto_con_otros_campos_o_sin_id_se_rechaza() {
    let espacio = aislar_espacio_mcp("ampliada_borrar_mezclado");
    let ruta = escribir_mapa_humano(&espacio.carpeta, MAPA);
    let (_, _, suelto) = crear_nodos_de_la_ia(&ruta);

    for actualizacion in [
        serde_json::json!({ "id": suelto.to_string(), "delete": true, "notes": "y además esto" }),
        serde_json::json!({ "id": suelto.to_string(), "delete": true, "new_title": "Otro" }),
        serde_json::json!({ "id": suelto.to_string(), "delete": true, "remove_tags": ["x"] }),
        serde_json::json!({ "title": "Paso suelto", "delete": true }),
    ] {
        let respuesta = sincronizar_en_bruto(serde_json::json!([actualizacion]));
        let motivo = rechazo_de_parametros(&respuesta);
        assert!(motivo.contains("delete"), "{motivo}");
    }

    let despues = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    assert!(
        despues.nodes.contains_key(&suelto),
        "se borró pese al rechazo"
    );
}

/// La decisión de borrar: solo una hoja de la IA que nadie ha tocado y que no es la raíz.
#[test]
fn solo_se_puede_borrar_una_hoja_de_la_ia_sin_tocar() {
    let mut proyecto = Proyecto::nuevo_vacio("Decisión de borrado");
    let raiz = proyecto.root_id;
    let hoja = proyecto.anadir_hijo(raiz, "Hoja");
    let padre = proyecto.anadir_hijo(raiz, "Padre");
    proyecto.anadir_hijo(padre, "Hijo");
    for nodo in proyecto.nodes.values_mut() {
        nodo.review_status = EstadoRevision::GeneradoPorIA;
    }

    assert_eq!(decidir_borrado(&proyecto.nodes[&hoja], raiz), Ok(()));
    assert_eq!(
        decidir_borrado(&proyecto.nodes[&raiz], raiz),
        Err(BorradoRechazado::EsLaRaiz)
    );
    assert_eq!(
        decidir_borrado(&proyecto.nodes[&padre], raiz),
        Err(BorradoRechazado::TieneHijos(1))
    );

    let mut editada = proyecto.nodes[&hoja].clone();
    editada.marcar_editado_por_una_persona();
    assert_eq!(
        decidir_borrado(&editada, raiz),
        Err(BorradoRechazado::NoEsSoloDeLaIa),
        "una hoja que la persona ha editado ya no es solo de la IA"
    );

    let mut corregida = proyecto.nodes[&hoja].clone();
    corregida.correction_feedback = "Rehazlo".to_string();
    assert_eq!(
        decidir_borrado(&corregida, raiz),
        Err(BorradoRechazado::NoEsSoloDeLaIa),
        "una hoja con una corrección de la persona no se borra"
    );

    let mut aprobada = proyecto.nodes[&hoja].clone();
    aprobada.review_status = EstadoRevision::AprobadoPorHumano;
    assert_eq!(
        decidir_borrado(&aprobada, raiz),
        Err(BorradoRechazado::NoEsSoloDeLaIa)
    );
}

/// El catálogo anuncia los tres campos con su tipo y su descripción.
#[test]
fn el_catalogo_publica_renombrar_quitar_etiquetas_y_borrar() {
    let respuesta = pedir_al_servidor("tools/list", serde_json::json!({}));
    let sincronizar = respuesta["result"]["tools"]
        .as_array()
        .expect("debería devolver una lista")
        .iter()
        .find(|h| h["name"] == "mmcelt_sync_ai_progress")
        .expect("la herramienta de sincronización debería estar en el catálogo")
        .clone();
    let campos = &sincronizar["inputSchema"]["properties"]["node_updates"]["items"]["properties"];

    for (campo, tipo) in [
        ("new_title", "string"),
        ("remove_tags", "array"),
        ("delete", "boolean"),
    ] {
        assert_eq!(campos[campo]["type"], tipo, "{campo}: {sincronizar}");
        assert!(
            campos[campo]["description"]
                .as_str()
                .is_some_and(|d| !d.trim().is_empty()),
            "«{campo}» no explica para qué sirve: {sincronizar}"
        );
    }
    assert_eq!(campos["remove_tags"]["items"]["type"], "string");
}
