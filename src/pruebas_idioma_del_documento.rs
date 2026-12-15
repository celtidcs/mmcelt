//! Cobertura de pruebas: en qué idioma recibe el agente todo lo que le manda MMCelt.
//!
//! El idioma del documento para la IA sigue al de la interfaz mientras la persona no elija otro
//! en el desplegable; lo que se le envía al agente (el documento, el contrato, la orden de la
//! consola y el saludo del servidor MCP) va en ese idioma; y al cambiarlo, lo que puso MMCelt
//! sin que nadie lo tocara se traduce, y lo escrito por la persona no.

use crate::ai_export::{textos_al_cambiar_de_idioma, PlantillaEncargo};
use crate::configuracion_agente_proyecto::{
    cargar_configuracion, guardar_configuracion, ConfiguracionAgenteProyecto,
    RUTA_CONFIGURACION_AGENTE,
};
use crate::envio_agente::EstadoEnvio;
use crate::error::AppResult;
use crate::mcp_server::idioma::{
    elegir_idioma_del_servidor, idioma_del_proyecto_o_de_las_preferencias, idioma_guardado,
};
use crate::model::Proyecto;
use crate::preferencias::Preferencias;
use crate::proyecto_trabajo::RepositorioProyecto;
use crate::textos::{Idioma, Texto};
use crate::ui::proyecto_ia_modal::{
    aplicar_accion_para_prueba, cargar_editor_para_prueba, AccionProyectoIa, EstadoEditorProyectoIa,
};
use std::path::Path;
use std::time::Instant;

/// Configuración guardada por una versión anterior: con idioma y sin la marca de elegido.
const CONFIGURACION_SIN_MARCA: &str =
    r#"{"version_formato":1,"idioma_documento":"Frances","encargo":"","fuentes_aceptadas":{}}"#;

/// La misma configuración, con el idioma marcado como elegido.
const CONFIGURACION_CON_MARCA: &str = r#"{"version_formato":1,"idioma_documento":"Frances","idioma_documento_elegido":true,"encargo":"","fuentes_aceptadas":{}}"#;

/// Editor de la ventana de instrucciones sobre una carpeta de proyecto nueva.
fn editor_sobre(
    app: &mut crate::aplicacion::AplicacionMapaMental,
    raiz: &Path,
) -> EstadoEditorProyectoIa {
    RepositorioProyecto::abrir_o_inicializar(raiz).expect("iniciar el proyecto");
    app.agentes.espacio_de_trabajo = std::fs::canonicalize(raiz).expect("canonizar la raíz");
    cargar_editor_para_prueba(app).expect("abrir el editor")
}

/// Escribe tal cual la configuración de agentes del proyecto de `raiz`.
fn escribir_configuracion(raiz: &Path, contenido: &str) {
    let ruta = raiz.join(RUTA_CONFIGURACION_AGENTE);
    if let Some(carpeta) = ruta.parent() {
        std::fs::create_dir_all(carpeta).expect("crear la carpeta portable");
    }
    std::fs::write(ruta, contenido).expect("escribir la configuración");
}

/// Marca en disco `idioma` como el elegido para el documento del proyecto de `raiz`.
fn elegir_en_disco(raiz: &Path, idioma: Idioma) {
    let contexto = RepositorioProyecto::contexto_para_vista_previa(raiz).expect("contexto");
    let mut configuracion = cargar_configuracion(&contexto).expect("cargar la configuración");
    crate::configuracion_agente_proyecto::elegir_idioma_del_documento(&mut configuracion, idioma);
    guardar_configuracion(&contexto, &configuracion).expect("guardar la configuración");
}

/// Abrir y cerrar la ventana con la interfaz en castellano no fija el idioma: al pasar la
/// interfaz a inglés, el editor y la sesión de envío salen en inglés.
#[test]
fn abrir_y_cerrar_la_ventana_no_fija_el_idioma_del_documento() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.presentacion.preferencias.idioma = Idioma::Espanol;
    let raiz = super::carpeta_temporal_contexto("idioma-sigue-a-la-interfaz");
    let mut editor = editor_sobre(&mut app, &raiz);
    assert_eq!(editor.idioma_documento, Idioma::Espanol);
    // Con un encargo escrito, cerrar guarda la configuración: es cuando antes se colaba el idioma.
    editor.encargo = "Encargo escrito por la persona".to_owned();

    let conservar = aplicar_accion_para_prueba(
        &mut app,
        &mut editor,
        AccionProyectoIa::Cerrar,
        Idioma::Espanol,
    );
    assert!(!conservar, "la ventana se cierra");

    app.presentacion.preferencias.idioma = Idioma::Ingles;
    let reabierto = cargar_editor_para_prueba(&app).expect("reabrir el editor");
    assert_eq!(
        reabierto.idioma_documento,
        Idioma::Ingles,
        "el idioma del documento debe seguir a la interfaz"
    );

    let ejecutable = std::env::current_exe().expect("localizar el ejecutable de pruebas");
    let agente = super::agente_cli_para_vista_previa(ejecutable);
    super::preparar_envio_para_prueba(&mut app, &agente).expect("preparar el envío");
    let sesion = app
        .agentes
        .editor_sesion
        .as_ref()
        .expect("sesión preparada");
    assert_eq!(sesion.idioma_documento, Idioma::Ingles);
    assert!(
        sesion
            .borrador
            .contrato_mmcelt
            .contains(Texto::ContratoIdioma.en(Idioma::Ingles)),
        "el contrato del envío no está en inglés: {}",
        sesion.borrador.contrato_mmcelt
    );
    drop(agente);
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Un idioma guardado sin la marca de elegido sigue a la interfaz; con la marca, manda el
/// guardado. Vale para la configuración, para el editor y para la preparación del envío.
#[test]
fn un_idioma_guardado_sin_la_marca_de_elegido_sigue_a_la_interfaz() {
    let sin_marca: ConfiguracionAgenteProyecto =
        serde_json::from_str(CONFIGURACION_SIN_MARCA).expect("leer sin marca");
    assert!(!sin_marca.idioma_documento_elegido);
    assert_eq!(
        crate::configuracion_agente_proyecto::idioma_del_documento(&sin_marca, Idioma::Ingles),
        Idioma::Ingles
    );
    let con_marca: ConfiguracionAgenteProyecto =
        serde_json::from_str(CONFIGURACION_CON_MARCA).expect("leer con marca");
    assert_eq!(
        crate::configuracion_agente_proyecto::idioma_del_documento(&con_marca, Idioma::Ingles),
        Idioma::Frances
    );
    let mut elegida = ConfiguracionAgenteProyecto::default();
    assert_eq!(
        crate::configuracion_agente_proyecto::idioma_del_documento(&elegida, Idioma::Ruso),
        Idioma::Ruso
    );
    crate::configuracion_agente_proyecto::elegir_idioma_del_documento(&mut elegida, Idioma::Aleman);
    assert_eq!(
        crate::configuracion_agente_proyecto::idioma_del_documento(&elegida, Idioma::Ruso),
        Idioma::Aleman
    );

    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.presentacion.preferencias.idioma = Idioma::Ingles;
    let raiz = super::carpeta_temporal_contexto("idioma-sin-marca");
    RepositorioProyecto::abrir_o_inicializar(&raiz).expect("iniciar el proyecto");
    escribir_configuracion(&raiz, CONFIGURACION_SIN_MARCA);
    let editor = editor_sobre(&mut app, &raiz);
    assert_eq!(
        editor.idioma_documento,
        Idioma::Ingles,
        "un idioma sin marca no cuenta como elegido"
    );
    let ejecutable = std::env::current_exe().expect("localizar el ejecutable de pruebas");
    let agente = super::agente_cli_para_vista_previa(ejecutable);
    super::preparar_envio_para_prueba(&mut app, &agente).expect("preparar el envío");
    assert_eq!(
        app.agentes
            .editor_sesion
            .as_ref()
            .expect("sesión preparada")
            .idioma_documento,
        Idioma::Ingles
    );

    escribir_configuracion(&raiz, CONFIGURACION_CON_MARCA);
    let editor = cargar_editor_para_prueba(&app).expect("reabrir el editor");
    assert_eq!(editor.idioma_documento, Idioma::Frances);
    super::preparar_envio_para_prueba(&mut app, &agente).expect("preparar el envío");
    assert_eq!(
        app.agentes
            .editor_sesion
            .as_ref()
            .expect("sesión preparada")
            .idioma_documento,
        Idioma::Frances
    );
    drop(agente);
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// La decisión de qué se traduce al cambiar el idioma: lo puesto por MMCelt sin tocar, sí; lo
/// escrito por la persona, no, y se avisa; lo vacío, ni se traduce ni se avisa.
#[test]
fn al_cambiar_el_idioma_solo_se_traduce_lo_que_nadie_ha_editado() {
    let proyecto = Proyecto::nuevo_vacio("Mapa de recetas");
    let recomendadas = Texto::ProyectoIaPlantillaRecomendadaContenido;
    for (posicion, origen) in Idioma::TODOS.iter().enumerate() {
        let nuevo = Idioma::TODOS[(posicion + 1) % Idioma::TODOS.len()];
        for plantilla in PlantillaEncargo::TODAS {
            let cambio = textos_al_cambiar_de_idioma(
                recomendadas.en(*origen),
                &plantilla.contenido(&proyecto, *origen),
                &proyecto,
                nuevo,
            );
            assert_eq!(
                cambio.reglas.as_deref(),
                Some(recomendadas.en(nuevo)),
                "{origen:?} → {nuevo:?}"
            );
            assert_eq!(
                cambio.encargo,
                Some(plantilla.contenido(&proyecto, nuevo)),
                "{plantilla:?}: {origen:?} → {nuevo:?}"
            );
            assert!(!cambio.queda_texto_propio, "{plantilla:?}: {origen:?}");
        }
    }

    let plantilla = PlantillaEncargo::DesarrolloEstrategico.contenido(&proyecto, Idioma::Espanol);
    let solo_reglas_propias =
        textos_al_cambiar_de_idioma("Mis reglas", &plantilla, &proyecto, Idioma::Ingles);
    assert_eq!(solo_reglas_propias.reglas, None);
    assert!(solo_reglas_propias.encargo.is_some());
    assert!(solo_reglas_propias.queda_texto_propio);

    let encargo_editado = format!("{plantilla} Y además, revisa los costes.");
    let solo_encargo_propio = textos_al_cambiar_de_idioma(
        recomendadas.en(Idioma::Espanol),
        &encargo_editado,
        &proyecto,
        Idioma::Ingles,
    );
    assert!(solo_encargo_propio.reglas.is_some());
    assert_eq!(solo_encargo_propio.encargo, None);
    assert!(solo_encargo_propio.queda_texto_propio);

    let vacio = textos_al_cambiar_de_idioma("", "  ", &proyecto, Idioma::Ingles);
    assert_eq!((vacio.reglas, vacio.encargo), (None, None));
    assert!(!vacio.queda_texto_propio, "lo vacío no se avisa");
}

/// Cambiar el idioma en la ventana traduce las reglas recomendadas y la plantilla sin editar, lo
/// guarda al cerrar, y no toca lo editado, que se avisa en la barra de estado.
#[test]
fn cambiar_el_idioma_en_la_ventana_traduce_lo_no_editado_y_avisa_de_lo_propio() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.presentacion.preferencias.idioma = Idioma::Espanol;
    let raiz = super::carpeta_temporal_contexto("idioma-traduce-lo-no-editado");
    let mut editor = editor_sobre(&mut app, &raiz);
    let plantilla = PlantillaEncargo::ResolverDudas;
    editor.reglas = Texto::ProyectoIaPlantillaRecomendadaContenido
        .en(Idioma::Espanol)
        .to_owned();
    editor.encargo = plantilla.contenido(app.mapa().proyecto(), Idioma::Espanol);
    app.presentacion.mensaje_de_estado = None;

    let conservar = aplicar_accion_para_prueba(
        &mut app,
        &mut editor,
        AccionProyectoIa::CambiarIdiomaDocumento(Idioma::Ingles),
        Idioma::Espanol,
    );

    assert!(conservar, "la ventana sigue abierta");
    assert_eq!(editor.idioma_documento, Idioma::Ingles);
    assert_eq!(
        editor.reglas,
        Texto::ProyectoIaPlantillaRecomendadaContenido.en(Idioma::Ingles)
    );
    assert_eq!(
        editor.encargo,
        plantilla.contenido(app.mapa().proyecto(), Idioma::Ingles)
    );
    assert!(
        app.presentacion.mensaje_de_estado.is_none(),
        "sin texto propio no hay nada que avisar"
    );
    let contexto =
        RepositorioProyecto::contexto_para_vista_previa(&editor.raiz_proyecto).expect("contexto");
    let guardada = cargar_configuracion(&contexto).expect("cargar la configuración");
    assert!(guardada.idioma_documento_elegido, "el idioma queda elegido");
    assert_eq!(
        crate::configuracion_agente_proyecto::idioma_del_documento(&guardada, Idioma::Espanol),
        Idioma::Ingles
    );

    let encargo_traducido = editor.encargo.clone();
    let conservar = aplicar_accion_para_prueba(
        &mut app,
        &mut editor,
        AccionProyectoIa::Cerrar,
        Idioma::Espanol,
    );
    assert!(!conservar, "la ventana se cierra");
    assert_eq!(
        crate::sesiones_agentes::cargar_reglas_comunes(&contexto).expect("leer las reglas"),
        Texto::ProyectoIaPlantillaRecomendadaContenido.en(Idioma::Ingles),
        "las reglas traducidas se guardan al cerrar"
    );
    assert_eq!(
        cargar_configuracion(&contexto)
            .expect("cargar la configuración")
            .encargo,
        encargo_traducido,
        "el encargo traducido se guarda al cerrar"
    );

    let mut editor = cargar_editor_para_prueba(&app).expect("reabrir el editor");
    editor.reglas = "Reglas escritas a mano".to_owned();
    editor.encargo = "Encargo escrito a mano".to_owned();
    let conservar = aplicar_accion_para_prueba(
        &mut app,
        &mut editor,
        AccionProyectoIa::CambiarIdiomaDocumento(Idioma::Frances),
        Idioma::Espanol,
    );
    assert!(conservar, "la ventana sigue abierta");
    assert_eq!(editor.reglas, "Reglas escritas a mano");
    assert_eq!(editor.encargo, "Encargo escrito a mano");
    assert_eq!(
        app.presentacion
            .mensaje_de_estado
            .as_ref()
            .map(|(mensaje, _)| mensaje.as_str()),
        Some(Texto::ProyectoIaTextosPropiosSinTraducir.en(Idioma::Espanol)),
        "hay que avisar de que lo escrito no se traduce"
    );
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// El trabajo de envío lleva el idioma del documento aunque la interfaz esté en otro: el
/// documento que lee el agente sale en ese idioma.
#[test]
fn el_envio_lleva_el_idioma_del_documento_aunque_la_interfaz_este_en_otro() {
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.presentacion.preferencias.idioma = Idioma::Espanol;
    let raiz = super::carpeta_temporal_contexto("idioma-del-envio");
    RepositorioProyecto::abrir_o_inicializar(&raiz).expect("identificar el proyecto");
    elegir_en_disco(&raiz, Idioma::Frances);
    let ruta = raiz.join("mapa.mmcelt");
    app.agentes.espacio_de_trabajo = raiz.clone();
    let mut agente = super::agente_cli_para_vista_previa(raiz.join("no-debe-usarse.exe"));
    agente.id = crate::conectores::IdAgente::Agy;
    agente.cli = None;
    agente.conectado = true;
    agente.espacio_registrado = Some(raiz.display().to_string().replace('\\', "/"));
    super::preparar_envio_para_prueba(&mut app, &agente).expect("preparar el envío");
    assert_eq!(
        crate::envio_agente_comando::idioma_del_envio(&app.agentes, Idioma::Espanol),
        Idioma::Frances,
        "el envío debe ir en el idioma del documento"
    );

    let iniciado = crate::envio_agente_comando::iniciar_envio_confirmado(
        &mut app.agentes,
        &app.mapa.proyecto,
        Some(&ruta),
        None,
        Idioma::Espanol,
        &ctx,
    )
    .expect("iniciar el envío");
    assert!(iniciado, "el envío empieza");
    let limite = Instant::now() + super::ESPERA_DE_UN_TRABAJO_CON_DISCO;
    while app.agentes.envio == EstadoEnvio::Preparando {
        app.procesar_eventos_de_envio(&ctx);
        assert!(Instant::now() < limite, "el envío no terminó");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert_eq!(
        app.agentes.envio,
        EstadoEnvio::Preparado,
        "el envío termina bien"
    );

    let documento = std::fs::read_to_string(crate::model::ruta_del_documento_para_ia(&ruta))
        .expect("leer el documento para la IA");
    assert!(
        documento.contains(Texto::ContratoIdioma.en(Idioma::Frances).trim_end()),
        "el documento no está en francés:\n{documento}"
    );
    assert!(
        !documento.contains(Texto::ContratoIdioma.en(Idioma::Espanol).trim_end()),
        "el documento salió en el idioma de la interfaz:\n{documento}"
    );
    drop(agente);
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// El contrato y el saludo del servidor MCP le dicen al agente en qué idioma responder y
/// escribir en el mapa, nombrando ese idioma, en los seis idiomas.
#[test]
fn el_contrato_y_el_saludo_ordenan_responder_en_el_idioma_del_documento() {
    let nombres = [
        (Idioma::Espanol, "español"),
        (Idioma::Ingles, "English"),
        (Idioma::Frances, "français"),
        (Idioma::Aleman, "Deutsch"),
        (Idioma::Ruso, "русском"),
        (Idioma::ChinoSimplificado, "简体中文"),
    ];
    let proyecto = Proyecto::nuevo_vacio("Mapa en varios idiomas");
    for (idioma, nombre) in nombres {
        let orden = Texto::ContratoIdioma.en(idioma);
        assert!(
            orden.contains(nombre),
            "la orden en {idioma:?} no nombra su idioma: {orden}"
        );
        for documento in [
            crate::ai_export::contrato_mmcelt_para_agente(idioma),
            crate::ai_export::exportar_markdown_para_ia(&proyecto, idioma),
        ] {
            assert!(
                documento.contains(orden),
                "en {idioma:?} falta la orden de idioma: {documento}"
            );
            for otro in Idioma::TODOS.iter().filter(|otro| **otro != idioma) {
                assert!(
                    !documento.contains(Texto::ContratoIdioma.en(*otro)),
                    "en {idioma:?} sale la orden de idioma de {otro:?}"
                );
            }
        }
    }

    let _espacio = super::espacio_mcp_con_archivos("saludo_idioma", &[]);
    let respuesta = super::pedir_al_servidor("initialize", serde_json::json!({}));
    let instrucciones = respuesta["result"]["instructions"]
        .as_str()
        .expect("el saludo trae instrucciones");
    let idioma = crate::mcp_server::idioma_del_usuario();
    assert!(
        instrucciones.contains(Texto::ContratoIdioma.en(idioma).trim_end()),
        "el saludo no dice en qué idioma responder: {instrucciones}"
    );
}

/// La decisión del idioma del servidor MCP: el inyectado manda y evita leer el disco; si no lo
/// hay, el del documento del proyecto, y si el proyecto no eligió ninguno, el de las
/// preferencias.
#[test]
fn el_servidor_habla_el_idioma_inyectado_o_el_del_documento_del_proyecto() {
    let inyectado = elegir_idioma_del_servidor(Some(Idioma::Ruso), || {
        panic!("con un idioma inyectado no se lee el disco")
    });
    assert_eq!(inyectado, Idioma::Ruso);
    assert_eq!(
        elegir_idioma_del_servidor(None, || Idioma::Aleman),
        Idioma::Aleman
    );

    assert_eq!(
        idioma_del_proyecto_o_de_las_preferencias(None, Idioma::Frances),
        Idioma::Frances,
        "sin proyecto, el de las preferencias"
    );
    let sin_elegir = ConfiguracionAgenteProyecto::default();
    assert_eq!(
        idioma_del_proyecto_o_de_las_preferencias(Some(&sin_elegir), Idioma::Frances),
        Idioma::Frances
    );
    let sin_marca: ConfiguracionAgenteProyecto =
        serde_json::from_str(CONFIGURACION_SIN_MARCA).expect("leer sin marca");
    assert_eq!(
        idioma_del_proyecto_o_de_las_preferencias(Some(&sin_marca), Idioma::Ingles),
        Idioma::Ingles
    );
    let mut elegida = ConfiguracionAgenteProyecto::default();
    crate::configuracion_agente_proyecto::elegir_idioma_del_documento(&mut elegida, Idioma::Ingles);
    assert_eq!(
        idioma_del_proyecto_o_de_las_preferencias(Some(&elegida), Idioma::Frances),
        Idioma::Ingles,
        "el elegido para el proyecto manda sobre las preferencias"
    );
}

/// Preferencias falsas para las pruebas del idioma guardado: no leen el disco de quien ejecuta.
fn preferencias_en_ruso() -> AppResult<Preferencias> {
    Ok(Preferencias {
        idioma: Idioma::Ruso,
        ..Preferencias::default()
    })
}

/// Con el servidor ya en marcha, un cambio del idioma del documento se nota en la llamada
/// siguiente, sin reiniciarlo.
#[test]
fn el_servidor_nota_un_cambio_de_idioma_sin_reiniciarse() {
    let raiz = super::carpeta_temporal_contexto("idioma-del-servidor");
    RepositorioProyecto::abrir_o_inicializar(&raiz).expect("identificar el proyecto");
    assert_eq!(
        idioma_guardado(Some(raiz.clone()), preferencias_en_ruso),
        Idioma::Ruso,
        "sin idioma elegido, el de las preferencias"
    );
    // «Frances» y «Aleman» tienen distinta longitud: el cambio se nota aunque el sistema de
    // archivos guarde la fecha con poca precisión.
    elegir_en_disco(&raiz, Idioma::Frances);
    assert_eq!(
        idioma_guardado(Some(raiz.clone()), preferencias_en_ruso),
        Idioma::Frances
    );
    elegir_en_disco(&raiz, Idioma::Aleman);
    assert_eq!(
        idioma_guardado(Some(raiz.clone()), preferencias_en_ruso),
        Idioma::Aleman
    );
    std::fs::remove_dir_all(raiz).expect("limpiar");
}
