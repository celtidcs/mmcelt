//! Cobertura de pruebas: lo que llega de fuera tiene tope y nada se descarta en silencio.
//!
//! Mapas y documentos que deja un agente o que se importan, el servidor MCP y la exportación a
//! Markdown para la IA.

use crate::ai_bridge::AvisoImportacionIa;

/// Construye un mapa de la IA desde su JSON, como lo recibe el servidor MCP.
fn construir(json: serde_json::Value) -> crate::ai_bridge::ImportacionIa {
    crate::ai_bridge::construir_proyecto_desde_json(
        serde_json::from_value(json).expect("el JSON de prueba debería deserializar"),
        crate::textos::Idioma::Espanol,
    )
    .expect("el mapa se construye")
}

/// El mapa que deja un agente, si pasa del tope, se rechaza sin leerlo.
#[test]
fn el_mapa_del_agente_mayor_que_el_tope_no_se_lee() {
    let carpeta = super::carpeta_temporal_contexto("t2a-mapa");
    let ruta = carpeta.join("mapa.mmcelt");
    super::archivo_mayor_que_un_mapa(&ruta);

    let leido = crate::storage::leer_bytes(&ruta);

    assert!(
        matches!(
            leido,
            Err(crate::error::AppError::EntradaDemasiadoGrande { .. })
        ),
        "se rechaza por tamaño"
    );
    std::fs::remove_dir_all(carpeta).expect("limpiar");
}

/// Una copia de recuperación mayor que el tope se da por dañada en lugar de leerse entera.
#[test]
fn la_copia_de_recuperacion_mayor_que_el_tope_se_da_por_danada() {
    let carpeta = super::carpeta_temporal_contexto("t2a-recuperacion");
    super::archivo_mayor_que_un_mapa(&crate::autoguardado::ruta_recuperacion_en(&carpeta));

    let estado = crate::autoguardado::evaluar_recuperacion_en(&carpeta);

    assert!(
        matches!(
            estado,
            crate::autoguardado::EstadoRecuperacion::Danada(
                crate::error::AppError::EntradaDemasiadoGrande { .. }
            )
        ),
        "se da por dañada por su tamaño: {estado:?}"
    );
    std::fs::remove_dir_all(carpeta).expect("limpiar");
}

/// El servidor MCP no lee entero un `.md` mayor que el tope.
#[test]
fn el_servidor_mcp_no_lee_un_markdown_mayor_que_el_tope() {
    let espacio = super::aislar_espacio_mcp("t2a-md");
    super::archivo_mayor_que_un_mapa(&espacio.carpeta.join("notas.md"));

    let respuesta = super::procesar_peticion(
        &serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": {
                "name": "mmcelt_read_mindmap",
                "arguments": { "file_path": "notas.md" }
            }
        })
        .to_string(),
    )
    .expect("el servidor responde");

    assert!(
        !respuesta.contains("\\\"success\\\""),
        "no se devuelve su contenido: {}",
        respuesta.chars().take(300).collect::<String>()
    );
}

/// Para reconocer un Markdown de MMCelt basta su cabecera: lo que venga después no se lee.
#[test]
fn reconocer_un_markdown_de_mmcelt_solo_lee_su_cabecera() {
    let espacio = super::aislar_espacio_mcp("t2a-cabecera");
    let mapa = crate::model::Proyecto::nuevo_vacio("Mapa");
    crate::storage::guardar_proyecto_en_archivo(&mapa, &espacio.carpeta.join("mapa.mmcelt"))
        .expect("guardar el mapa");
    // La firma va al principio y después hay bytes que no son texto: si se leyera entero, el
    // archivo no se reconocería y la exportación se negaría a sobrescribirlo.
    let mut documento = crate::textos::Texto::MdDocumentoDeMapaMental
        .en(crate::textos::Idioma::Espanol)
        .as_bytes()
        .to_vec();
    documento.extend([0xFF_u8; 16]);
    std::fs::write(espacio.carpeta.join("mapa.md"), documento).expect("escribir");

    let resultado = super::llamar_herramienta(
        "mmcelt_export_ai_markdown",
        serde_json::json!({
            "mmcelt_file_path": "mapa.mmcelt",
            "output_md_path": "mapa.md",
            "overwrite": true
        }),
    );

    assert_eq!(
        resultado["status"].as_str(),
        Some("success"),
        "se reconoce y se sobrescribe: {resultado}"
    );
}

/// Una conexión que nombra un título repetido no se engancha a ninguno de los dos.
#[test]
fn una_conexion_con_un_titulo_repetido_no_se_engancha() {
    let importado = construir(serde_json::json!({
        "root_node": { "title": "Raíz", "children": [
            { "title": "Repetido" },
            { "title": "Otro", "children": [{ "title": "Repetido" }] }
        ]},
        "cross_connections": [{ "from_title": "Raíz", "to_title": "Repetido" }]
    }));

    assert!(
        importado.proyecto.connections.is_empty(),
        "no se crea la conexión"
    );
    assert!(
        importado
            .avisos
            .contains(&AvisoImportacionIa::ConexionAmbigua {
                titulo: "Repetido".to_owned()
            }),
        "y se avisa: {:?}",
        importado.avisos
    );
}

/// Un nodo de la IA con solo título y, si los hay, hijos.
fn nodo_ia(
    titulo: &str,
    hijos: Option<Vec<crate::ai_bridge::AiJsonNode>>,
) -> crate::ai_bridge::AiJsonNode {
    crate::ai_bridge::AiJsonNode {
        title: titulo.to_owned(),
        notes: None,
        role: None,
        status: None,
        priority: None,
        tags: None,
        file_path: None,
        review_status: None,
        correction_feedback: None,
        children: hijos,
    }
}

/// Importar de la IA avisa de cada cosa que descarta o sustituye.
#[test]
fn la_importacion_de_la_ia_avisa_de_lo_que_descarta() {
    // La rama honda se monta de abajo arriba y sin JSON: anidado en JSON desbordaría la pila
    // del hilo de la prueba antes de llegar a la importación.
    let mut hondo = nodo_ia("Hoja", None);
    for nivel in 0..crate::model::PROFUNDIDAD_MAXIMA + 2 {
        hondo = nodo_ia(&format!("Nivel {nivel}"), Some(vec![hondo]));
    }
    let mut entrada: crate::ai_bridge::AiJsonProject = serde_json::from_value(serde_json::json!({
        "root_node": { "title": "Raíz", "children": [{ "title": "Hijo" }] },
        "cross_connections": [
            { "from_title": "Raíz", "to_title": "No existe" },
            { "from_title": "Raíz", "to_title": "Hijo", "relation_type": "Inventada" }
        ]
    }))
    .expect("el JSON de prueba debería deserializar");
    if let Some(hijos) = entrada
        .nodo_raiz
        .as_mut()
        .and_then(|raiz| raiz.children.as_mut())
    {
        hijos.push(hondo);
    }
    let importado =
        crate::ai_bridge::construir_proyecto_desde_json(entrada, crate::textos::Idioma::Espanol)
            .expect("se construye");

    let avisos = &importado.avisos;
    assert!(
        avisos
            .iter()
            .any(|aviso| matches!(aviso, AvisoImportacionIa::NodosDemasiadoHondos { cuantos } if *cuantos > 0)),
        "{avisos:?}"
    );
    assert!(
        avisos.contains(&AvisoImportacionIa::ConexionSinExtremo {
            titulo: "No existe".to_owned()
        }),
        "{avisos:?}"
    );
    assert!(
        avisos.contains(&AvisoImportacionIa::RelacionDesconocida {
            valor: "Inventada".to_owned()
        }),
        "{avisos:?}"
    );
    assert_eq!(
        importado.proyecto.connections.len(),
        1,
        "la conexión con tipo desconocido sí se crea, con el de por defecto"
    );
}

/// Un relation_type que se reconoce, o que falta, no deja aviso.
#[test]
fn un_tipo_de_relacion_conocido_o_ausente_no_deja_aviso() {
    let importado = construir(serde_json::json!({
        "root_node": { "title": "Raíz", "children": [{ "title": "A" }, { "title": "B" }] },
        "cross_connections": [
            { "from_title": "A", "to_title": "B", "relation_type": "Bloquea" },
            { "from_title": "B", "to_title": "A" }
        ]
    }));

    assert!(importado.avisos.is_empty(), "{:?}", importado.avisos);
    assert_eq!(importado.proyecto.connections.len(), 2);
}

/// `mmcelt_create_mindmap` devuelve al agente los avisos, en el idioma de la interfaz.
#[test]
fn crear_un_mapa_por_mcp_devuelve_los_avisos() {
    let _espacio = super::aislar_espacio_mcp("t2c-avisos");

    let resultado = super::llamar_herramienta(
        "mmcelt_create_mindmap",
        serde_json::json!({
            "file_path": "avisos.mmcelt",
            "title": "Con avisos",
            "mindmap_data": {
                "root_node": { "title": "Raíz", "children": [{ "title": "Hijo" }] },
                "cross_connections": [{ "from_title": "Raíz", "to_title": "Fantasma" }]
            }
        }),
    );

    assert_eq!(resultado["status"].as_str(), Some("success"), "{resultado}");
    let esperado = AvisoImportacionIa::ConexionSinExtremo {
        titulo: "Fantasma".to_owned(),
    }
    .en(crate::mcp_server::idioma_del_usuario());
    let avisos: Vec<&str> = resultado["warnings"]
        .as_array()
        .map(|avisos| avisos.iter().filter_map(|a| a.as_str()).collect())
        .unwrap_or_default();
    assert_eq!(avisos, vec![esperado.as_str()], "{resultado}");
}

/// La ventana de pegado deja en la barra de estado lo que no se ha podido importar.
#[test]
fn la_ventana_de_pegado_muestra_los_avisos() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    *app.presentacion_mut().texto_para_importar() = serde_json::json!({
        "root_node": { "title": "Raíz" },
        "cross_connections": [{ "from_title": "Raíz", "to_title": "Fantasma" }]
    })
    .to_string();
    let boton = crate::textos::Texto::ModalSustituirElMapaPor
        .en(app.idioma())
        .to_owned();

    let pulsado = crate::arnes_interfaz::hacer_clic_en_texto(
        &mut app,
        crate::ui::ai_modal::contenido_del_modal_importar_para_prueba,
        &boton,
    );

    assert!(pulsado, "el botón se ve");
    let esperado = AvisoImportacionIa::ConexionSinExtremo {
        titulo: "Fantasma".to_owned(),
    }
    .en(app.idioma());
    let mensaje = app
        .presentacion
        .mensaje_de_estado
        .as_ref()
        .map(|(mensaje, _)| mensaje.clone())
        .unwrap_or_default();
    assert!(mensaje.contains(&esperado), "«{mensaje}»");
}

/// La carpeta temporal del sistema no tiene trato especial: con dos proyectos dentro, alberga
/// otros proyectos como cualquier otra.
#[test]
fn la_carpeta_temporal_no_tiene_excepcion() {
    let temporal = std::env::temp_dir();
    let mut creadas = Vec::new();
    for letra in ["a", "b"] {
        let carpeta = temporal.join(format!("mmcelt-t2d-{letra}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&carpeta).expect("carpeta");
        std::fs::write(carpeta.join("mapa.mmcelt"), b"{}").expect("mapa");
        creadas.push(carpeta);
    }

    let contiene = crate::conectores::carpeta_contiene_otros_proyectos(&temporal);

    for carpeta in creadas {
        std::fs::remove_dir_all(carpeta).expect("limpiar");
    }
    assert!(contiene, "alberga otros proyectos");
}

/// Una carpeta que todavía no existe no alberga ningún proyecto.
#[test]
fn una_carpeta_que_no_existe_no_alberga_otros_proyectos() {
    let carpeta = super::carpeta_temporal_contexto("t2d-inexistente");
    let no_existe = carpeta.join("no-existe");

    let contiene = crate::conectores::carpeta_contiene_otros_proyectos(&no_existe);

    std::fs::remove_dir_all(carpeta).expect("limpiar");
    assert!(!contiene);
}

/// Una carpeta que existe y no se puede leer no se da por apta.
#[cfg(unix)]
#[test]
fn una_carpeta_que_no_se_puede_leer_no_es_apta() {
    use std::os::unix::fs::PermissionsExt;
    /// Sin permiso de lectura ni de paso.
    const SIN_PERMISOS: u32 = 0o000;
    /// Para poder limpiarla.
    const ESCRITURA: u32 = 0o755;
    let carpeta = super::carpeta_temporal_contexto("t2d-cerrada-entera");
    let cerrada = carpeta.join("cerrada");
    std::fs::create_dir_all(&cerrada).expect("carpeta");
    std::fs::set_permissions(&cerrada, std::fs::Permissions::from_mode(SIN_PERMISOS))
        .expect("cerrarla");

    let contiene = crate::conectores::carpeta_contiene_otros_proyectos(&cerrada);

    std::fs::set_permissions(&cerrada, std::fs::Permissions::from_mode(ESCRITURA))
        .expect("abrirla");
    std::fs::remove_dir_all(carpeta).expect("limpiar");
    assert!(contiene, "no se da por apta");
}

/// Una subcarpeta que no se puede leer tampoco: no se sabe si guarda otro proyecto.
#[cfg(unix)]
#[test]
fn una_subcarpeta_que_no_se_puede_leer_no_es_apta() {
    use std::os::unix::fs::PermissionsExt;
    /// Sin permiso de lectura ni de paso.
    const SIN_PERMISOS: u32 = 0o000;
    /// Para poder limpiarla.
    const ESCRITURA: u32 = 0o755;
    let carpeta = super::carpeta_temporal_contexto("t2d-cerrada");
    let cerrada = carpeta.join("cerrada");
    std::fs::create_dir_all(&cerrada).expect("subcarpeta");
    std::fs::set_permissions(&cerrada, std::fs::Permissions::from_mode(SIN_PERMISOS))
        .expect("cerrarla");

    let contiene = crate::conectores::carpeta_contiene_otros_proyectos(&carpeta);

    std::fs::set_permissions(&cerrada, std::fs::Permissions::from_mode(ESCRITURA))
        .expect("abrirla");
    std::fs::remove_dir_all(carpeta).expect("limpiar");
    assert!(contiene, "no se da por apta");
}

/// Un mapa no válido que deja el agente se avisa una vez por versión y no cambia el abierto.
#[test]
fn un_mapa_no_valido_del_agente_se_avisa_una_vez() {
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let carpeta = super::carpeta_temporal_contexto("t2e-vigilado");
    let ruta = carpeta.join("mapa.mmcelt");
    crate::storage::guardar_proyecto_en_archivo(&app.mapa.proyecto, &ruta).expect("guardar");
    app.persistencia.ruta_actual = Some(ruta);
    crate::vigilancia_mapa::iniciar_vigilancia(&mut app.persistencia, &ctx, None).expect("vigilar");
    let vigilada = app
        .persistencia
        .vigilante
        .as_ref()
        .expect("hay vigilante")
        .ruta()
        .to_path_buf();
    let id_antes = app.mapa.proyecto.id;
    let no_valido = |huella| crate::carga_en_segundo_plano::ResultadoCargaExterna {
        ruta: vigilada.clone(),
        huella,
        proyecto: Err(crate::error::AppError::EntradaDemasiadoGrande {
            origen: "mapa.mmcelt".to_owned(),
            limite: 1,
        }),
    };

    let primera =
        crate::vigilancia_mapa::aplicar_carga_externa(&mut app.persistencia, no_valido(7), false);
    let repetida =
        crate::vigilancia_mapa::aplicar_carga_externa(&mut app.persistencia, no_valido(7), false);
    let otra =
        crate::vigilancia_mapa::aplicar_carga_externa(&mut app.persistencia, no_valido(8), false);

    assert!(matches!(
        primera,
        crate::vigilancia_mapa::AccionCargaExterna::Rechazar(_)
    ));
    assert!(matches!(
        repetida,
        crate::vigilancia_mapa::AccionCargaExterna::Ignorar
    ));
    assert!(matches!(
        otra,
        crate::vigilancia_mapa::AccionCargaExterna::Rechazar(_)
    ));
    app.presentar_accion_de_vigilancia(primera);
    let aviso = crate::textos::Texto::AvisoMapaDelAgenteNoValido.en(app.idioma());
    assert_eq!(
        app.presentacion
            .mensaje_de_estado
            .as_ref()
            .map(|(mensaje, _)| mensaje.as_str()),
        Some(aviso)
    );
    assert_eq!(app.mapa.proyecto.id, id_antes, "el mapa abierto no cambia");

    // Tras un mapa válido se olvida el rechazo: si vuelve el mismo inválido, se avisa otra vez.
    let valido = crate::carga_en_segundo_plano::ResultadoCargaExterna {
        ruta: vigilada.clone(),
        huella: 9,
        proyecto: Ok(app.mapa.proyecto.clone()),
    };
    crate::vigilancia_mapa::aplicar_carga_externa(&mut app.persistencia, valido, false);
    let de_nuevo =
        crate::vigilancia_mapa::aplicar_carga_externa(&mut app.persistencia, no_valido(8), false);
    assert!(matches!(
        de_nuevo,
        crate::vigilancia_mapa::AccionCargaExterna::Rechazar(_)
    ));
    drop(app);
    std::fs::remove_dir_all(carpeta).expect("limpiar");
}

/// Un OPML con varias raíces las conserva todas bajo una raíz nueva con el título del
/// documento.
#[test]
fn un_opml_con_varias_raices_no_pierde_ramas() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<opml version="2.0"><head><title>Documento</title></head><body>
<outline text="Primera"><outline text="Hija"/></outline>
<outline text="Segunda"/>
</body></opml>"#;

    let importado = crate::exportacion_opml::importar_desde_opml(xml).expect("se importa");

    let proyecto = &importado.proyecto;
    let raiz = proyecto.nodo_raiz().expect("raíz");
    assert_eq!(raiz.title, "Documento");
    let titulos: Vec<&str> = raiz
        .children
        .iter()
        .map(|id| proyecto.nodes[id].title.as_str())
        .collect();
    assert_eq!(titulos, ["Primera", "Segunda"]);
    assert_eq!(proyecto.nodes.len(), 4, "también la hija");
    assert_eq!(importado.raices_del_documento, 2);
    proyecto.validar_estructura().expect("el árbol es válido");
}

/// Un FreeMind con varias raíces también las conserva todas.
#[test]
fn un_freemind_con_varias_raices_no_pierde_ramas() {
    let xml = r#"<map version="1.0.1">
<node TEXT="Primera"><node TEXT="Hija"/></node>
<node TEXT="Segunda"/>
</map>"#;

    let importado = crate::exportacion_freemind::importar_desde_freemind(xml).expect("se importa");

    let proyecto = &importado.proyecto;
    let raiz = proyecto.nodo_raiz().expect("raíz");
    assert_eq!(raiz.children.len(), 2);
    assert_eq!(proyecto.nodes.len(), 4, "también la hija");
    assert_eq!(importado.raices_del_documento, 2);
    proyecto.validar_estructura().expect("el árbol es válido");
}

/// Tras importar un documento con varias raíces, el aviso lo dice.
#[test]
fn el_aviso_de_importar_dice_que_habia_varias_raices() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<opml version="2.0"><head><title>Documento</title></head><body>
<outline text="Primera"/><outline text="Segunda"/><outline text="Tercera"/>
</body></opml>"#;
    let carpeta = super::carpeta_temporal_contexto("t2f-aviso");
    let ruta = carpeta.join("varias.opml");
    std::fs::write(&ruta, xml).expect("escribir");
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();

    crate::exportacion_opml_comando::importar_desde_ruta(&mut app, &ruta);

    let esperado = crate::textos::Texto::AvisoImportacionVariasRaices
        .en(app.idioma())
        .replace("{}", "3");
    let mensaje = app
        .presentacion
        .mensaje_de_estado
        .as_ref()
        .map(|(mensaje, _)| mensaje.clone())
        .unwrap_or_default();
    assert!(mensaje.contains(&esperado), "«{mensaje}»");
    drop(app);
    std::fs::remove_dir_all(carpeta).expect("limpiar");
}

/// Exporta un mapa con una sola etiqueta en su raíz y devuelve el Markdown para la IA.
fn markdown_con_la_etiqueta(etiqueta: &str) -> String {
    let mut proyecto = crate::model::Proyecto::nuevo_vacio("Mapa");
    let raiz = proyecto.root_id;
    let hijo = proyecto.anadir_hijo(raiz, "Nodo etiquetado");
    if let Some(nodo) = proyecto.nodes.get_mut(&hijo) {
        nodo.tags = vec![etiqueta.to_owned()];
    }
    crate::ai_export::exportar_markdown_para_ia(&proyecto, crate::textos::Idioma::Espanol)
}

/// Las dudas se detectan por etiqueta entera: «metodología» no lo es y «TODO» sí.
#[test]
fn las_dudas_se_detectan_por_etiqueta_entera() {
    // La sección 6 se escribe siempre: sin dudas, dice que no las hay.
    let sin_dudas = crate::textos::Texto::MdSinDudas.en(crate::textos::Idioma::Espanol);

    assert!(
        markdown_con_la_etiqueta("metodología").contains(sin_dudas),
        "«metodología» no es una duda"
    );
    assert!(
        !markdown_con_la_etiqueta("TODO").contains(sin_dudas),
        "«TODO» sí lo es"
    );
}

/// Una barra vertical o un salto de línea en un título no rompen la tabla de conexiones, y una
/// comilla invertida no rompe su código en línea.
#[test]
fn los_titulos_raros_no_rompen_la_tabla_de_conexiones() {
    let mut proyecto = crate::model::Proyecto::nuevo_vacio("Mapa");
    let raiz = proyecto.root_id;
    let origen = proyecto.anadir_hijo(raiz, "A | B\nC");
    let destino = proyecto.anadir_hijo(raiz, "con `comilla`");
    proyecto.anadir_conexion_cruzada(
        origen,
        destino,
        "una | etiqueta".to_owned(),
        crate::model::TipoRelacion::Bloquea,
    );

    let md = crate::ai_export::exportar_markdown_para_ia(&proyecto, crate::textos::Idioma::Espanol);

    let fila = md
        .lines()
        .find(|linea| linea.contains("A \\| B C"))
        .unwrap_or_else(|| panic!("la fila de la conexión sigue entera:\n{md}"));
    // Cuatro columnas: cinco barras sin escapar.
    let barras = fila.replace("\\|", "").matches('|').count();
    assert_eq!(barras, 5, "«{fila}»");
    assert!(fila.contains("`` con `comilla` ``"), "«{fila}»");
}

/// Un fallo del renombrado que no es de volumen no pasa a copiar.
#[test]
fn un_renombrado_denegado_no_copia_el_mapa() {
    let carpeta = super::carpeta_temporal_contexto("t2i-renombrado");
    let origen = carpeta.join("mapa.mmcelt");
    std::fs::write(&origen, b"mapa").expect("escribir");
    let destino = carpeta.join("destino.mmcelt");

    let resultado = crate::traslado::mover_archivo_con(&origen, &destino, |_, _| {
        Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied))
    });

    assert!(resultado.is_err(), "se rechaza");
    assert!(origen.exists() && !destino.exists(), "y no se copia");
    std::fs::remove_dir_all(carpeta).expect("limpiar");
}

/// Si el sistema dice que son volúmenes distintos, se copia y se borra el original.
#[test]
fn entre_volumenes_el_mapa_se_copia_y_se_borra() {
    let carpeta = super::carpeta_temporal_contexto("t2i-volumenes");
    let origen = carpeta.join("mapa.mmcelt");
    std::fs::write(&origen, b"mapa").expect("escribir");
    let destino = carpeta.join("destino.mmcelt");

    let resultado = crate::traslado::mover_archivo_con(&origen, &destino, |_, _| {
        Err(std::io::Error::from(std::io::ErrorKind::CrossesDevices))
    });

    assert!(resultado.is_ok(), "se mueve");
    assert!(
        !origen.exists() && destino.exists(),
        "solo queda en el destino"
    );
    assert_eq!(std::fs::read(&destino).expect("leer"), b"mapa");
    std::fs::remove_dir_all(carpeta).expect("limpiar");
}

/// Una ruta que es un archivo no es una carpeta apta.
#[test]
fn una_ruta_que_es_un_archivo_no_es_apta() {
    let carpeta = super::carpeta_temporal_contexto("t2b-archivo");
    let archivo = carpeta.join("no-es-carpeta.txt");
    std::fs::write(&archivo, b"texto").expect("escribir");

    let contiene = crate::conectores::carpeta_contiene_otros_proyectos(&archivo);

    std::fs::remove_dir_all(carpeta).expect("limpiar");
    assert!(contiene, "no se da por apta");
}

/// Al unir dos mapas exportados por MMCelt, cuyas raíces traen el rol de idea central en sus
/// metadatos, solo la raíz nueva queda como idea central.
#[test]
fn al_unir_mapas_de_mmcelt_queda_una_sola_idea_central() {
    let cuerpo = |titulo: &str| {
        let mut mapa = crate::model::Proyecto::nuevo_vacio(titulo);
        let raiz = mapa.root_id;
        mapa.anadir_hijo(raiz, "Rama");
        let xml = crate::exportacion_opml::exportar_a_opml(&mapa).expect("exportar el documento");
        let inicio = xml.find("<body>").expect("cuerpo") + "<body>".len();
        let fin = xml.find("</body>").expect("fin del cuerpo");
        xml[inicio..fin].to_owned()
    };
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><opml version=\"2.0\"><head><title>Dos</title></head><body>{}{}</body></opml>",
        cuerpo("Uno"),
        cuerpo("Otro")
    );

    let importado = crate::exportacion_opml::importar_desde_opml(&xml).expect("se importa");

    let proyecto = &importado.proyecto;
    assert!(
        importado.trae_metadatos_mmcelt,
        "trae los metadatos de MMCelt"
    );
    let centrales: Vec<&str> = proyecto
        .nodes
        .values()
        .filter(|n| n.role == crate::model::RolNodo::IdeaCentral)
        .map(|n| n.title.as_str())
        .collect();
    assert_eq!(centrales, ["Dos"], "solo la raíz nueva");
    proyecto.validar_estructura().expect("el árbol es válido");
}

/// Un OPML con una rama de PROFUNDIDAD_MAXIMA niveles más `de_mas`, y una hermana si se pide.
///
/// Con `de_mas` a cero la rama sola cabe justo; con una hermana, la raíz nueva la pasa del límite.
fn opml_con_una_rama_honda(de_mas: usize, con_hermana: bool) -> String {
    let mut rama = String::from("<outline text=\"Hoja\"/>");
    // La raíz está en el nivel cero: la rama entera ocupa hasta PROFUNDIDAD_MAXIMA.
    for nivel in 0..crate::model::PROFUNDIDAD_MAXIMA + de_mas {
        rama = format!("<outline text=\"N{nivel}\">{rama}</outline>");
    }
    let hermana = if con_hermana {
        "<outline text=\"Hermana\"/>"
    } else {
        ""
    };
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><opml version=\"2.0\"><head><title>Hondo</title></head><body>{rama}{hermana}</body></opml>"
    )
}

/// Si unir varias raíces pasa una rama del límite de niveles, el rechazo lo dice.
#[test]
fn unir_raices_que_pasan_del_limite_se_rechaza_diciendolo() {
    let sola = crate::exportacion_opml::importar_desde_opml(&opml_con_una_rama_honda(0, false))
        .expect("se importa");
    sola.proyecto
        .validar_estructura()
        .expect("con una sola raíz cabe en el límite");
    let carpeta = super::carpeta_temporal_contexto("t2b-limite");
    let ruta = carpeta.join("hondo.opml");
    std::fs::write(&ruta, opml_con_una_rama_honda(0, true)).expect("escribir");
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let id_antes = app.mapa.proyecto.id;

    crate::exportacion_opml_comando::importar_desde_ruta(&mut app, &ruta);

    let esperado = crate::textos::Texto::ContextoImportarOpmlVariasRaicesAlTope.en(app.idioma());
    let error = app
        .presentacion
        .avisos_de_error
        .back()
        .cloned()
        .unwrap_or_default();
    assert!(error.contains(esperado), "«{error}»");
    assert_eq!(app.mapa.proyecto.id, id_antes, "el mapa abierto no cambia");
    drop(app);
    std::fs::remove_dir_all(carpeta).expect("limpiar");
}

/// Lo mismo en FreeMind.
#[test]
fn unir_raices_de_freemind_que_pasan_del_limite_se_rechaza_diciendolo() {
    let mut rama = String::from("<node TEXT=\"Hoja\"/>");
    for nivel in 0..crate::model::PROFUNDIDAD_MAXIMA {
        rama = format!("<node TEXT=\"N{nivel}\">{rama}</node>");
    }
    let carpeta = super::carpeta_temporal_contexto("t2b-limite-freemind");
    let ruta = carpeta.join("hondo.mm");
    std::fs::write(
        &ruta,
        format!("<map version=\"1.0.1\">{rama}<node TEXT=\"Hermana\"/></map>"),
    )
    .expect("escribir");
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();

    crate::exportacion_freemind_comando::importar_desde_ruta(&mut app, &ruta);

    let esperado =
        crate::textos::Texto::ContextoImportarFreemindVariasRaicesAlTope.en(app.idioma());
    let error = app
        .presentacion
        .avisos_de_error
        .back()
        .cloned()
        .unwrap_or_default();
    assert!(error.contains(esperado), "«{error}»");
    drop(app);
    std::fs::remove_dir_all(carpeta).expect("limpiar");
}

/// La barra de estado muestra los primeros avisos y cuenta el resto; el agente los recibe todos.
#[test]
fn la_barra_muestra_pocos_avisos_y_cuenta_el_resto() {
    use crate::ai_bridge::AVISOS_MAXIMOS_EN_LA_BARRA;
    let total = AVISOS_MAXIMOS_EN_LA_BARRA + 2;
    let conexiones: Vec<serde_json::Value> = (0..total)
        .map(|i| serde_json::json!({ "from_title": "Raíz", "to_title": format!("Fantasma {i}") }))
        .collect();
    let importado = construir(serde_json::json!({
        "root_node": { "title": "Raíz" },
        "cross_connections": conexiones
    }));
    let idioma = crate::textos::Idioma::Espanol;

    let barra = importado.aviso_para_la_barra("Importado", idioma);

    assert_eq!(importado.avisos.len(), total, "se guardan todos");
    let ultimo_visible = format!("Fantasma {}", AVISOS_MAXIMOS_EN_LA_BARRA - 1);
    let primero_oculto = format!("Fantasma {}", AVISOS_MAXIMOS_EN_LA_BARRA);
    assert!(barra.contains(&ultimo_visible), "«{barra}»");
    assert!(!barra.contains(&primero_oculto), "«{barra}»");
    let resto = crate::textos::Texto::AvisoIaYMas
        .en(idioma)
        .replace("{}", "2");
    assert!(barra.ends_with(&resto), "«{barra}»");
}

/// En el borde: con un aviso de más se cuenta ese uno, y con los que caben no se añade nada.
#[test]
fn la_barra_cuenta_hasta_un_solo_aviso_de_mas() {
    use crate::ai_bridge::AVISOS_MAXIMOS_EN_LA_BARRA;
    let idioma = crate::textos::Idioma::Espanol;
    let barra_con = |total: usize| {
        let conexiones: Vec<serde_json::Value> = (0..total)
            .map(|i| serde_json::json!({ "from_title": "Raíz", "to_title": format!("Fantasma {i}") }))
            .collect();
        construir(serde_json::json!({
            "root_node": { "title": "Raíz" },
            "cross_connections": conexiones
        }))
        .aviso_para_la_barra("Importado", idioma)
    };
    let plantilla = crate::textos::Texto::AvisoIaYMas.en(idioma);
    let sin_numero = plantilla.replace("{}", "");

    let uno_de_mas = barra_con(AVISOS_MAXIMOS_EN_LA_BARRA + 1);
    let justos = barra_con(AVISOS_MAXIMOS_EN_LA_BARRA);

    assert!(
        uno_de_mas.ends_with(&plantilla.replace("{}", "1")),
        "«{uno_de_mas}»"
    );
    assert!(!justos.contains(sin_numero.trim()), "«{justos}»");
}

/// Con la hermana delante de la rama honda, la profundidad se mide igual: es la del nivel más
/// hondo, no la del último nodo que se recorre.
#[test]
fn la_union_se_culpa_tambien_con_la_hermana_delante() {
    let hermana = "<outline text=\"Hermana\"/>";
    let xml = opml_con_una_rama_honda(0, true)
        .replacen(hermana, "", 1)
        .replacen("<body>", &format!("<body>{hermana}"), 1);
    let importado = crate::exportacion_opml::importar_desde_opml(&xml).expect("se importa");
    let primera = importado.proyecto.nodo_raiz().expect("raíz").children[0];
    assert_eq!(importado.proyecto.nodes[&primera].title, "Hermana");
    let error = importado
        .proyecto
        .validar_estructura()
        .expect_err("pasa del límite");

    assert!(crate::model::la_union_de_raices_paso_del_limite(
        &importado.proyecto,
        importado.raices_del_documento,
        &error,
    ));
}

/// El mensaje de la unión solo sale cuando la unión es la causa: varias raíces, fallo de
/// profundidad y una rama que sin la raíz nueva cabía.
#[test]
fn la_union_solo_se_culpa_cuando_sin_ella_cabia() {
    let importar = |de_mas: usize, con_hermana: bool| {
        let importado = crate::exportacion_opml::importar_desde_opml(&opml_con_una_rama_honda(
            de_mas,
            con_hermana,
        ))
        .expect("se importa");
        let error = importado
            .proyecto
            .validar_estructura()
            .expect_err("pasa del límite");
        (importado, error)
    };
    let culpa = |importado: &crate::exportacion_opml::ProyectoImportado, error| {
        crate::model::la_union_de_raices_paso_del_limite(
            &importado.proyecto,
            importado.raices_del_documento,
            error,
        )
    };

    let (al_limite, error) = importar(0, true);
    assert!(culpa(&al_limite, &error), "sin la raíz nueva cabía");

    let (demasiado_honda, error) = importar(5, true);
    assert!(!culpa(&demasiado_honda, &error), "la rama ya no cabía sola");

    let (sola, error) = importar(1, false);
    assert!(!culpa(&sola, &error), "con una sola raíz no hay unión");

    let otro_fallo =
        crate::error::AppError::estructura(crate::error::FalloEstructural::RaizInexistente {
            root_id: "inexistente".to_owned(),
        });
    assert!(
        !culpa(&al_limite, &otro_fallo),
        "un fallo que no es de niveles no es culpa de la unión"
    );
}
