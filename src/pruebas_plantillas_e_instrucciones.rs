//! Cobertura de pruebas: lo que las plantillas de encargo y la ventana de instrucciones dicen
//! al agente, y lo que esa ventana guarda al cerrarse.

use crate::ai_export::{subcarpeta_de_codigo, PlantillaEncargo, SUBCARPETA_DE_CODIGO_POR_DEFECTO};
use crate::model::Proyecto;
use crate::textos::{Idioma, Texto};
use crate::ui::proyecto_ia_modal::{
    aplicar_accion_para_prueba, cargar_editor_para_prueba, AccionProyectoIa,
    EstadoEditorProyectoIa, PestanaProyectoIa,
};
use std::path::Path;

/// Editor de la ventana de instrucciones sobre una carpeta de proyecto nueva.
fn editor_sobre(
    app: &mut crate::aplicacion::AplicacionMapaMental,
    raiz: &Path,
) -> EstadoEditorProyectoIa {
    crate::proyecto_trabajo::RepositorioProyecto::abrir_o_inicializar(raiz)
        .expect("iniciar el proyecto");
    app.agentes.espacio_de_trabajo = std::fs::canonicalize(raiz).expect("canonizar la raíz");
    cargar_editor_para_prueba(app).expect("abrir el editor")
}

/// Las plantillas que trabajan el mapa dicen al agente que trabaje solo sobre él, en todos los
/// idiomas. La de programar tiene su propia prueba.
#[test]
fn las_plantillas_de_encargo_piden_trabajar_solo_sobre_el_mapa() {
    for idioma in Idioma::TODOS {
        for plantilla in PlantillaEncargo::TODAS {
            if plantilla == PlantillaEncargo::Programar {
                continue;
            }
            let contenido = plantilla.contenido_para_titulo("Mapa", idioma);
            assert!(
                contenido.ends_with(Texto::MdAlcanceSoloElMapa.en(idioma)),
                "la plantilla {plantilla:?} en {idioma:?} no dice el alcance: {contenido}"
            );
        }
    }
    let correcciones =
        PlantillaEncargo::AplicarCorrecciones.contenido_para_titulo("Mapa", Idioma::Espanol);
    assert!(
        !correcciones.contains("continúa el desarrollo"),
        "la plantilla de correcciones pide desarrollar: {correcciones}"
    );
}

/// Las secciones 4 y 6, que citan las plantillas B y C, existen aunque el mapa no tenga
/// correcciones ni dudas: la cita nunca apunta a algo que falta.
#[test]
fn las_secciones_que_citan_las_plantillas_existen_siempre() {
    let vacio = Proyecto::nuevo_vacio("Mapa sin correcciones ni dudas");
    for idioma in Idioma::TODOS {
        for documento in [
            crate::ai_export::exportar_markdown_para_ia(&vacio, idioma),
            crate::ai_export::exportar_contexto_mapa_para_agente(&vacio, idioma),
        ] {
            for texto in [
                Texto::MdNControlYDirectivas,
                Texto::MdSinCorrecciones,
                Texto::MdPuntosDeDecisionDudas,
                Texto::MdSinDudas,
            ] {
                assert!(
                    documento.contains(texto.en(idioma)),
                    "en {idioma:?} falta {texto:?} en el documento de un mapa vacío"
                );
            }
        }
    }
}

/// El contrato dice el alcance del trabajo y presenta los valores canónicos en el idioma del
/// documento.
#[test]
fn el_contrato_dice_el_alcance_en_el_idioma_del_documento() {
    for idioma in Idioma::TODOS {
        let contrato = crate::ai_export::contrato_mmcelt_para_agente(idioma);
        assert!(
            contrato.contains(Texto::ContratoAlcance.en(idioma)),
            "el contrato en {idioma:?} no dice el alcance: {contrato}"
        );
        assert!(
            contrato.contains(Texto::ContratoValoresCanonicos.en(idioma)),
            "el contrato en {idioma:?} no presenta los valores canónicos en su idioma"
        );
        if idioma != Idioma::Espanol {
            assert!(
                !contrato.contains("Valores canónicos"),
                "el contrato en {idioma:?} lleva texto en castellano: {contrato}"
            );
        }
    }
}

/// El encargo manda sobre las reglas del proyecto, y las cabeceras del encargo salen en el
/// idioma del documento.
#[test]
fn las_cabeceras_del_encargo_salen_en_su_idioma_y_el_encargo_manda_sobre_las_reglas() {
    for idioma in Idioma::TODOS {
        let mut borrador = super::borrador_de_sesion("REGLAS", "MAPA", "ENCARGO");
        borrador.cabeceras = crate::textos::cabeceras_del_encargo(idioma);
        let compuesto =
            crate::sesiones_agentes::componer_prompt_validado(&borrador).expect("componer");
        let texto = compuesto.texto();
        for cabecera in [
            Texto::PromptCabeceraContrato,
            Texto::PromptPrecedencia,
            Texto::PromptCabeceraReglas,
            Texto::PromptCabeceraContexto,
            Texto::PromptCabeceraEncargo,
        ] {
            assert!(
                texto.contains(cabecera.en(idioma)),
                "en {idioma:?} falta la cabecera {cabecera:?}: {texto}"
            );
        }
        if idioma != Idioma::Espanol {
            assert!(
                !texto.contains("ENCARGO DE ESTA SESIÓN"),
                "el encargo en {idioma:?} lleva cabeceras en castellano: {texto}"
            );
        }
    }
    let precedencia = Texto::PromptPrecedencia.en(Idioma::Espanol);
    assert!(
        precedencia.contains("> encargo > reglas del proyecto"),
        "el encargo debe mandar sobre las reglas: {precedencia}"
    );
}

/// Las reglas recomendadas valen para un encargo sobre el mapa: no piden ejecutar pruebas.
#[test]
fn las_reglas_recomendadas_no_dan_por_hecho_que_se_programa() {
    let palabras = [
        (Idioma::Espanol, "prueba"),
        (Idioma::Ingles, "test"),
        (Idioma::Frances, "test"),
        (Idioma::Aleman, "test"),
        (Idioma::Ruso, "тест"),
        (Idioma::ChinoSimplificado, "测试"),
    ];
    for (idioma, palabra) in palabras {
        let reglas = Texto::ProyectoIaPlantillaRecomendadaContenido
            .en(idioma)
            .to_lowercase();
        assert!(
            !reglas.contains(palabra),
            "las reglas recomendadas en {idioma:?} hablan de pruebas: {reglas}"
        );
    }
}

/// «Plantilla» queda para los encargos: el botón de las reglas no la usa.
#[test]
fn restaurar_las_reglas_no_se_confunde_con_las_plantillas() {
    let palabras = [
        (Idioma::Espanol, "plantilla"),
        (Idioma::Ingles, "template"),
        (Idioma::Frances, "modèle"),
        (Idioma::Aleman, "vorlage"),
        (Idioma::Ruso, "шаблон"),
        (Idioma::ChinoSimplificado, "模板"),
    ];
    for (idioma, palabra) in palabras {
        let rotulo = Texto::ProyectoIaRestaurarPlantilla
            .en(idioma)
            .to_lowercase();
        assert!(
            !rotulo.contains(palabra),
            "el botón de las reglas en {idioma:?} se llama como las plantillas: {rotulo}"
        );
    }
}

/// El botón de guardar las reglas solo sale en la pestaña donde se editan.
#[test]
fn guardar_las_reglas_solo_sale_en_la_pestana_instrucciones() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = super::carpeta_temporal_contexto("t3-boton-reglas");
    let mut editor = editor_sobre(&mut app, &raiz);
    let boton = Texto::SesionAgenteGuardarReglas.en(Idioma::Espanol);
    for pestana in PestanaProyectoIa::TODAS {
        editor.pestana = pestana;
        let textos = crate::arnes_interfaz::textos_de(&mut app, |app, ui| {
            crate::ui::proyecto_ia_modal::dibujar_contenido_para_prueba(
                app,
                &mut editor,
                Idioma::Espanol,
                ui,
            );
        });
        assert_eq!(
            textos.iter().any(|texto| texto == boton),
            pestana == PestanaProyectoIa::Instrucciones,
            "pestaña {pestana:?}: {textos:?}"
        );
    }
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Cerrar la ventana no guarda el mapa: lo editado en «Proyecto» queda como cambio sin guardar.
#[test]
fn cerrar_la_ventana_no_guarda_el_mapa_y_deja_el_cambio_pendiente() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = super::carpeta_temporal_contexto("t3-cerrar-sin-guardar");
    let mut editor = editor_sobre(&mut app, &raiz);
    let ruta_mapa = raiz.join("mapa.mmcelt");
    crate::storage::guardar_proyecto_en_archivo(app.mapa().proyecto(), &ruta_mapa)
        .expect("guardar el mapa");
    app.persistencia.ruta_actual = Some(ruta_mapa.clone());
    let vision_guardada = app.mapa().proyecto().creator_vision.clone();
    editor.pestana = PestanaProyectoIa::Proyecto;
    let proyecto = app.mapa_mut().proyecto_para_editar();
    proyecto.creator_vision = "Visión cambiada en la pestaña Proyecto".to_owned();
    proyecto.marcar_modificado();

    let conservar = aplicar_accion_para_prueba(
        &mut app,
        &mut editor,
        AccionProyectoIa::Cerrar,
        Idioma::Espanol,
    );

    assert!(!conservar, "la ventana se cierra");
    // El mapa se guarda en otro hilo: si cerrar hubiera pedido un guardado, se espera a que
    // termine antes de mirar el disco.
    assert!(crate::ui::guardado_del_mapa::esperar_los_guardados(
        &mut app
    ));
    let en_disco = crate::storage::cargar_proyecto_de_archivo(&ruta_mapa).expect("leer el mapa");
    assert_eq!(
        en_disco.creator_vision, vision_guardada,
        "cerrar guardó el mapa"
    );
    assert!(
        app.hay_cambios_locales_sin_guardar(),
        "el cambio de la pestaña Proyecto debe quedar pendiente de guardar"
    );
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Cerrar sin cambios no reescribe la configuración ni las reglas.
#[test]
fn cerrar_sin_cambios_no_reescribe_la_configuracion_ni_las_reglas() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = super::carpeta_temporal_contexto("t3-cerrar-sin-cambios");
    let mut editor = editor_sobre(&mut app, &raiz);
    editor.encargo = "Encargo ya guardado".to_owned();
    editor.reglas = "Reglas ya guardadas".to_owned();
    let primero = aplicar_accion_para_prueba(
        &mut app,
        &mut editor,
        AccionProyectoIa::Cerrar,
        Idioma::Espanol,
    );
    assert!(!primero, "el primer cierre guarda y cierra");

    let antigua = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
    let archivos = [
        raiz.join(crate::configuracion_agente_proyecto::RUTA_CONFIGURACION_AGENTE),
        raiz.join(crate::sesiones_agentes::RUTA_REGLAS_COMUNES),
    ];
    for archivo in &archivos {
        std::fs::File::options()
            .write(true)
            .open(archivo)
            .and_then(|abierto| abierto.set_modified(antigua))
            .expect("fechar el archivo");
    }

    let segundo = aplicar_accion_para_prueba(
        &mut app,
        &mut editor,
        AccionProyectoIa::Cerrar,
        Idioma::Espanol,
    );

    assert!(!segundo, "el segundo cierre también cierra");
    for archivo in &archivos {
        let fecha = std::fs::metadata(archivo)
            .and_then(|datos| datos.modified())
            .expect("leer la fecha");
        assert_eq!(
            fecha,
            antigua,
            "{} se reescribió sin cambios",
            archivo.display()
        );
    }
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Sin carpeta de datos, guardar el encargo como plantilla no es un error: queda en memoria.
#[test]
fn guardar_una_plantilla_sin_carpeta_de_datos_no_falla() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    assert!(
        app.persistencia.carpeta_datos.is_none(),
        "la aplicación de prueba no tiene carpeta de datos"
    );
    let raiz = super::carpeta_temporal_contexto("t3-plantilla-sin-carpeta");
    let mut editor = editor_sobre(&mut app, &raiz);
    editor.encargo = "Encargo para reutilizar".to_owned();
    editor.nombre_nueva_plantilla = "Mía".to_owned();

    let conservar = aplicar_accion_para_prueba(
        &mut app,
        &mut editor,
        AccionProyectoIa::GuardarComoPlantilla("Mía".to_owned()),
        Idioma::Espanol,
    );

    assert!(conservar, "la ventana sigue abierta");
    assert!(
        editor.nombre_nueva_plantilla.is_empty(),
        "la plantilla no se guardó: el nombre sigue escrito"
    );
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// La plantilla de programar guía a la persona por lo que necesita antes de escribir código, y
/// limita el trabajo a una subcarpeta con el nombre del mapa.
#[test]
fn la_plantilla_de_programar_guia_a_la_persona_y_trabaja_en_su_subcarpeta() {
    let titulo = "Gestor de recetas";
    for idioma in Idioma::TODOS {
        let contenido = PlantillaEncargo::Programar.contenido_para_titulo(titulo, idioma);
        assert!(
            !contenido.contains(Texto::MdAlcanceSoloElMapa.en(idioma)),
            "la plantilla de programar en {idioma:?} prohíbe escribir código: {contenido}"
        );
        assert!(
            !contenido.contains("{}"),
            "la plantilla de programar en {idioma:?} deja un hueco sin rellenar: {contenido}"
        );
        for palabra in [titulo, "Windows", "Linux", "Android", "MCP"] {
            assert!(
                contenido.contains(palabra),
                "la plantilla de programar en {idioma:?} no cita {palabra}: {contenido}"
            );
        }
    }
    let contenido = PlantillaEncargo::Programar.contenido_para_titulo(titulo, Idioma::Espanol);
    for frase in [
        "subcarpeta «Gestor de recetas»",
        "no me preguntes lo que ya dice",
        "una pregunta cada vez",
        "la opción que recomiendas",
        "sin conexión",
        "qué datos guarda",
        "quién lo mantendrá",
        "qué límites hay",
        "No me preguntes por la tecnología",
        "propón tú el lenguaje y el framework",
        "una alternativa",
        "anota cada decisión en el mapa",
        "pídeme permiso antes de instalar nada",
        "sin ejecutar sus pruebas",
        "cómo se arranca el programa",
    ] {
        assert!(
            contenido.contains(frase),
            "a la plantilla de programar le falta «{frase}»: {contenido}"
        );
    }
    let peligroso = "../../etc";
    let contenido = PlantillaEncargo::Programar.contenido_para_titulo(peligroso, Idioma::Espanol);
    assert!(
        contenido.contains(&format!("subcarpeta «{}»", subcarpeta_de_codigo(peligroso))),
        "la subcarpeta citada no es la saneada: {contenido}"
    );
}

/// El nombre propuesto para la subcarpeta de código es un único componente de ruta válido en
/// Windows y en Linux, y cae en el nombre por defecto cuando el título no deja ninguno.
#[test]
fn el_nombre_de_la_subcarpeta_de_codigo_vale_en_windows_y_en_linux() {
    let casos = [
        ("Gestor de recetas", "Gestor de recetas"),
        ("../../etc/passwd", "etc passwd"),
        ("a\\b:c*d?e|f<g>h\"i", "a b c d e f g h i"),
        ("  Mi   app.  ", "Mi app"),
        ("a..b", "a.b"),
        ("fin\u{7}de", "fin de"),
        ("Línea\nnueva", "Línea nueva"),
        ("Mapa 日本", "Mapa 日本"),
        ("CONSOLA", "CONSOLA"),
        ("CON", SUBCARPETA_DE_CODIGO_POR_DEFECTO),
        ("con.txt", SUBCARPETA_DE_CODIGO_POR_DEFECTO),
        ("Lpt9", SUBCARPETA_DE_CODIGO_POR_DEFECTO),
        ("COM¹", SUBCARPETA_DE_CODIGO_POR_DEFECTO),
        ("lpt³.txt", SUBCARPETA_DE_CODIGO_POR_DEFECTO),
        ("", SUBCARPETA_DE_CODIGO_POR_DEFECTO),
        ("...", SUBCARPETA_DE_CODIGO_POR_DEFECTO),
        ("///", SUBCARPETA_DE_CODIGO_POR_DEFECTO),
    ];
    for (titulo, esperado) in casos {
        assert_eq!(subcarpeta_de_codigo(titulo), esperado, "título {titulo:?}");
    }
    let largo = subcarpeta_de_codigo(&"x".repeat(200));
    assert_eq!(largo.chars().count(), 64, "el nombre largo no se recorta");
    // Cada emoji ocupa cuatro bytes: caben 63 en los 255 bytes de un nombre en Linux.
    let emoji = subcarpeta_de_codigo(&"😀".repeat(70));
    assert!(emoji.len() <= 255, "el nombre ocupa {} bytes", emoji.len());
    assert_eq!(
        emoji.chars().count(),
        63,
        "el recorte en bytes corta de más"
    );
}

/// La plantilla de programar es una más del catálogo: sale en la pestaña de plantillas y en la
/// sección de encargos sugeridos del documento.
#[test]
fn la_plantilla_de_programar_sale_en_la_pestana_y_en_el_documento() {
    let posicion = PlantillaEncargo::TODAS
        .iter()
        .position(|plantilla| *plantilla == PlantillaEncargo::Programar)
        .expect("la plantilla de programar está en el catálogo");
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = super::carpeta_temporal_contexto("t3-plantilla-programar");
    let mut editor = editor_sobre(&mut app, &raiz);
    editor.pestana = PestanaProyectoIa::Plantillas;
    editor.indice_plantilla_seleccionada = posicion;
    let textos = crate::arnes_interfaz::textos_de(&mut app, |app, ui| {
        crate::ui::proyecto_ia_modal::dibujar_contenido_para_prueba(
            app,
            &mut editor,
            Idioma::Espanol,
            ui,
        );
    });
    let titulo = Texto::PlantillaEncargoOpcionD.en(Idioma::Espanol);
    assert!(
        textos.iter().any(|texto| texto == titulo),
        "la pestaña de plantillas no ofrece la de programar: {textos:?}"
    );
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");

    let proyecto = Proyecto::nuevo_vacio("Mapa para programar");
    for idioma in Idioma::TODOS {
        let documento = crate::ai_export::exportar_markdown_para_ia(&proyecto, idioma);
        let contenido = PlantillaEncargo::Programar.contenido(&proyecto, idioma);
        assert!(
            documento.contains(Texto::MdOpcionDProgramar.en(idioma))
                && documento.contains(&contenido),
            "el documento en {idioma:?} no trae la plantilla de programar"
        );
    }
}

/// Cambiar solo el idioma del documento y cerrar la ventana lo deja guardado.
#[test]
fn cerrar_tras_cambiar_solo_el_idioma_lo_guarda() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = super::carpeta_temporal_contexto("t3-cerrar-solo-idioma");
    let mut editor = editor_sobre(&mut app, &raiz);
    let otro = if editor.idioma_documento == Idioma::Ingles {
        Idioma::Frances
    } else {
        Idioma::Ingles
    };
    editor.idioma_documento = otro;

    let conservar = aplicar_accion_para_prueba(
        &mut app,
        &mut editor,
        AccionProyectoIa::Cerrar,
        Idioma::Espanol,
    );

    assert!(!conservar, "la ventana se cierra");
    let contexto = crate::proyecto_trabajo::RepositorioProyecto::contexto_para_vista_previa(
        &editor.raiz_proyecto,
    )
    .expect("contexto");
    let guardado = crate::configuracion_agente_proyecto::cargar_configuracion(&contexto)
        .expect("cargar la configuración")
        .idioma_documento;
    assert_eq!(guardado, Some(otro), "el idioma elegido no se guardó");
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// «Guardar metadatos» sí guarda el mapa, a diferencia de cerrar la ventana.
#[test]
fn guardar_metadatos_guarda_el_mapa() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = super::carpeta_temporal_contexto("t3-guardar-metadatos");
    let mut editor = editor_sobre(&mut app, &raiz);
    let ruta_mapa = raiz.join("mapa.mmcelt");
    crate::storage::guardar_proyecto_en_archivo(app.mapa().proyecto(), &ruta_mapa)
        .expect("guardar el mapa");
    app.persistencia.ruta_actual = Some(ruta_mapa.clone());
    editor.pestana = PestanaProyectoIa::Proyecto;
    let vision = "Visión guardada con «Guardar metadatos»";
    let proyecto = app.mapa_mut().proyecto_para_editar();
    proyecto.creator_vision = vision.to_owned();
    proyecto.marcar_modificado();

    let conservar = aplicar_accion_para_prueba(
        &mut app,
        &mut editor,
        AccionProyectoIa::GuardarProyecto,
        Idioma::Espanol,
    );

    assert!(!conservar, "la ventana se cierra");
    assert!(
        crate::ui::guardado_del_mapa::esperar_los_guardados(&mut app),
        "el guardado termina bien"
    );

    let en_disco = crate::storage::cargar_proyecto_de_archivo(&ruta_mapa).expect("leer el mapa");
    assert_eq!(en_disco.creator_vision, vision, "el mapa no se guardó");
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Si no se pueden guardar las preferencias, guardar la plantilla avisa del error.
#[test]
fn guardar_una_plantilla_con_la_carpeta_de_datos_rota_avisa() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = super::carpeta_temporal_contexto("t3-plantilla-carpeta-rota");
    let archivo = raiz.join("no-es-carpeta");
    std::fs::write(&archivo, "x").expect("escribir el archivo");
    app.persistencia.carpeta_datos = Some(archivo.join("datos"));
    let mut editor = editor_sobre(&mut app, &raiz);
    editor.encargo = "Encargo para reutilizar".to_owned();
    editor.nombre_nueva_plantilla = "Mía".to_owned();
    let errores_antes = app.presentacion.avisos_de_error.len();

    let conservar = aplicar_accion_para_prueba(
        &mut app,
        &mut editor,
        AccionProyectoIa::GuardarComoPlantilla("Mía".to_owned()),
        Idioma::Espanol,
    );

    assert!(conservar, "la ventana sigue abierta");
    assert!(
        app.presentacion.avisos_de_error.len() > errores_antes,
        "el fallo al guardar las preferencias no se avisa"
    );
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}
