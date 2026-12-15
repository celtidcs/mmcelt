//! Barreras contra la pérdida de trabajo: casos en los que el programa daba por guardado, o
//! sustituía, un mapa que la persona todavía no había puesto a salvo.

use crate::historial::AGRUPACION;
use std::path::Path;
use std::time::Instant;

/// Archivo que nunca se escribe: solo sirve para que el mapa tenga ruta y cuente como guardado.
const RUTA_SIN_ESCRIBIR: &str = "mapa-que-no-se-escribe.mmcelt";

/// Hace lo que hace la aplicación al final de cada fotograma: mirar si el mapa ha cambiado.
fn observar_el_fotograma(app: &mut crate::aplicacion::AplicacionMapaMental, ahora: Instant) {
    let revision = app.mapa.proyecto.revision();
    app.mapa
        .historial
        .observar_si_cambio(&app.mapa.proyecto, revision, ahora);
}

/// Deshacer devolvía la revisión antigua del mapa: tras guardar, deshacer y editar una vez, el
/// número volvía a coincidir con el guardado y el programa se cerraba sin preguntar.
#[test]
fn deshacer_y_volver_a_editar_no_da_por_guardado_lo_nuevo() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = app.mapa.proyecto.root_id;
    let momento = Instant::now();
    observar_el_fotograma(&mut app, momento);
    app.anotar_guardado(Path::new(RUTA_SIN_ESCRIBIR));

    app.mapa.proyecto.anadir_hijo(raiz, "Primera idea");
    observar_el_fotograma(&mut app, momento + AGRUPACION * 2);
    app.anotar_guardado(Path::new(RUTA_SIN_ESCRIBIR));
    assert!(
        !app.hay_cambios_locales_sin_guardar(),
        "recién guardado no hay nada pendiente"
    );

    app.deshacer();
    observar_el_fotograma(&mut app, momento + AGRUPACION * 4);
    app.mapa.proyecto.anadir_hijo(raiz, "Otra idea distinta");
    observar_el_fotograma(&mut app, momento + AGRUPACION * 6);

    assert!(
        app.hay_cambios_locales_sin_guardar(),
        "el mapa en pantalla no es el guardado: cerrar tiene que preguntar"
    );
}

/// Deshacer devuelve la revisión que el mapa tenía en ese momento, distinta de la del cambio
/// deshecho, y no cuenta como un cambio de la persona: si contara, el historial borraría lo
/// que se puede rehacer.
#[test]
fn deshacer_no_se_registra_como_cambio_y_deja_rehacer() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = app.mapa.proyecto.root_id;
    let nodos_iniciales = app.mapa.proyecto.nodes.len();
    let momento = Instant::now();
    observar_el_fotograma(&mut app, momento);

    app.mapa.proyecto.anadir_hijo(raiz, "Añadido");
    observar_el_fotograma(&mut app, momento + AGRUPACION * 2);
    let revision_con_el_hijo = app.mapa.proyecto.revision();

    app.deshacer();
    assert_ne!(
        app.mapa.proyecto.revision(),
        revision_con_el_hijo,
        "lo deshecho no comparte revisión con el mapa que tenía el hijo"
    );
    observar_el_fotograma(&mut app, momento + AGRUPACION * 4);
    assert!(
        app.mapa.historial.puede_rehacer(),
        "el propio deshacer no puede contar como cambio del usuario"
    );

    app.rehacer();
    assert_eq!(app.mapa.proyecto.nodes.len(), nodos_iniciales + 1);
    assert_eq!(
        app.mapa.proyecto.revision(),
        revision_con_el_hijo,
        "rehacer devuelve el mismo contenido y, con él, la misma revisión"
    );
}

/// Bloquea el mapa de `app` como lo hace un envío confirmado, con una carpeta temporal propia.
fn bloquear_como_un_envio(
    app: &mut crate::aplicacion::AplicacionMapaMental,
    nombre: &str,
) -> std::path::PathBuf {
    let raiz = super::carpeta_temporal_contexto(nombre);
    app.agentes
        .bloqueo
        .bloquear(&app.mapa.proyecto, &raiz, None);
    raiz
}

/// Con el mapa bloqueado, la puerta común no sustituye el mapa ni su ruta: antes la ruta pasaba
/// al archivo nuevo mientras la protección del bloqueo reponía el anterior, y un Ctrl+S escribía
/// un mapa dentro de otro.
#[test]
fn con_el_mapa_bloqueado_no_se_sustituye_ni_cambia_la_ruta() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.anotar_guardado(Path::new(RUTA_SIN_ESCRIBIR));
    let raiz = bloquear_como_un_envio(&mut app, "t1b-sustituir");
    let id_antes = app.mapa.proyecto.id;

    let sustituido = app.sustituir_el_mapa_abierto(
        crate::model::Proyecto::nuevo_vacio("Otro mapa"),
        Some(std::path::PathBuf::from("otro-archivo.mmcelt")),
        "abierto",
    );

    assert!(
        !sustituido,
        "con el bloqueo activo la sustitución se rechaza"
    );
    assert_eq!(app.mapa.proyecto.id, id_antes, "sigue el mismo mapa");
    assert_eq!(
        app.persistencia.ruta_actual.as_deref(),
        Some(Path::new(RUTA_SIN_ESCRIBIR)),
        "y su ruta no cambia"
    );
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Las entradas del menú Archivo que sustituyen el mapa no responden con el bloqueo activo.
#[test]
fn con_el_mapa_bloqueado_el_menu_archivo_no_crea_un_mapa_nuevo() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = bloquear_como_un_envio(&mut app, "t1b-menu");
    let id_antes = app.mapa.proyecto.id;
    let rotulo = crate::textos::Texto::ArchivoNuevoMapa
        .en(app.idioma())
        .to_owned();

    let encontrado = crate::arnes_interfaz::hacer_clic_en_texto(
        &mut app,
        crate::ui::toolbar::menu_archivo,
        &rotulo,
    );
    assert!(encontrado, "la entrada se ve, aunque deshabilitada");

    assert_eq!(
        app.mapa.proyecto.id, id_antes,
        "«Nuevo mapa» está deshabilitado mientras el agente trabaja"
    );
    // Deshabilitada, el clic no llega a pedir la sustitución: si llegara, la puerta común la
    // rechazaría y dejaría su aviso, que es lo que la persona no debe tener que leer.
    let rechazo = crate::textos::Texto::AvisoBloqueoEdicionRechazada.en(app.idioma());
    assert!(
        app.presentacion
            .mensaje_de_estado
            .as_ref()
            .is_none_or(|(mensaje, _)| mensaje != rechazo),
        "la entrada no se puede pulsar"
    );
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Trasladar el mapa mueve el archivo tal como estaba guardado: lo editado después no puede
/// darse por guardado, porque no está en ese archivo.
#[test]
fn trasladar_el_mapa_no_da_por_guardadas_las_ediciones_pendientes() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let carpeta = super::carpeta_temporal_contexto("t1c-traslado");
    let origen = carpeta.join("origen");
    let destino = carpeta.join("destino");
    std::fs::create_dir_all(&origen).expect("carpeta de origen");
    std::fs::create_dir_all(&destino).expect("carpeta de destino");
    let ruta = origen.join("mapa.mmcelt");
    let proyecto = crate::model::Proyecto::nuevo_vacio("Mapa guardado");
    crate::storage::guardar_proyecto_en_archivo(&proyecto, &ruta).expect("guardar el origen");
    app.sustituir_el_mapa_abierto(proyecto, Some(ruta.clone()), "abierto");
    app.anotar_guardado(&ruta);

    let raiz = app.mapa.proyecto.root_id;
    app.mapa
        .proyecto
        .anadir_hijo(raiz, "Escrito después de guardar");
    assert!(app.hay_cambios_locales_sin_guardar());

    let movido = crate::traslado::ejecutar_traslado_de_mapa(&mut app, &ruta, &destino)
        .expect("el traslado se completa");

    assert_eq!(
        app.persistencia.ruta_actual.as_deref(),
        Some(movido.as_path())
    );
    assert!(
        app.hay_cambios_locales_sin_guardar(),
        "el hijo nuevo no está en el archivo movido: sigue pendiente de guardar"
    );
    drop(app);
    std::fs::remove_dir_all(carpeta).expect("limpiar");
}

/// Niveles de anidamiento de los documentos de prueba: por encima de la profundidad admitida.
const NIVELES_DEMASIADO_HONDOS: usize = crate::model::PROFUNDIDAD_MAXIMA + 8;

/// Un documento OPML ajeno con una sola rama de [`NIVELES_DEMASIADO_HONDOS`] niveles.
fn opml_demasiado_hondo() -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><opml version=\"2.0\"><head><title>Hondo</title></head><body>",
    );
    for nivel in 0..NIVELES_DEMASIADO_HONDOS {
        xml.push_str(&format!("<outline text=\"Nivel {nivel}\">"));
    }
    xml.push_str(&"</outline>".repeat(NIVELES_DEMASIADO_HONDOS));
    xml.push_str("</body></opml>");
    xml
}

/// Un documento FreeMind ajeno con una sola rama de [`NIVELES_DEMASIADO_HONDOS`] niveles.
fn freemind_demasiado_hondo() -> String {
    let mut xml = String::from("<map version=\"1.0.1\">");
    for nivel in 0..NIVELES_DEMASIADO_HONDOS {
        xml.push_str(&format!("<node TEXT=\"Nivel {nivel}\">"));
    }
    xml.push_str(&"</node>".repeat(NIVELES_DEMASIADO_HONDOS));
    xml.push_str("</map>");
    xml
}

/// Importar un documento cuyo mapa no superaría la validación lo rechaza sin tocar el mapa
/// abierto: antes se guardaba y después no se podía volver a abrir.
#[test]
fn importar_un_documento_que_no_es_un_mapa_valido_no_sustituye_el_mapa() {
    type Importador = fn(&mut crate::aplicacion::AplicacionMapaMental, &Path);
    let casos: [(&str, String, Importador); 2] = [
        (
            "hondo.opml",
            opml_demasiado_hondo(),
            crate::exportacion_opml_comando::importar_desde_ruta,
        ),
        (
            "hondo.mm",
            freemind_demasiado_hondo(),
            crate::exportacion_freemind_comando::importar_desde_ruta,
        ),
    ];
    let carpeta = super::carpeta_temporal_contexto("t1d-importar");
    for (nombre, documento, importar) in casos {
        let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
        let id_antes = app.mapa.proyecto.id;
        let ruta = carpeta.join(nombre);
        std::fs::write(&ruta, documento).expect("escribir el documento");

        importar(&mut app, &ruta);

        assert_eq!(
            app.mapa.proyecto.id, id_antes,
            "{nombre}: un mapa más hondo de lo admitido no puede sustituir al abierto"
        );
    }
    std::fs::remove_dir_all(carpeta).expect("limpiar");
}

/// Un documento que no es UTF-8 se rechaza en vez de entrar con los acentos cambiados.
#[test]
fn un_documento_externo_que_no_es_utf8_se_rechaza() {
    let carpeta = super::carpeta_temporal_contexto("t1d-utf8");
    let ruta = carpeta.join("latin1.opml");
    // «Café» en ISO-8859-1: la é es el byte 0xE9, que no es UTF-8 válido.
    std::fs::write(
        &ruta,
        b"<opml><body><outline text=\"Caf\xE9\"/></body></opml>",
    )
    .expect("escribir el documento");

    assert!(crate::storage::leer_documento_de_texto(&ruta).is_err());
    std::fs::remove_dir_all(carpeta).expect("limpiar");
}

/// «Guardar y trabajar en carpeta nueva» no pisa el archivo anterior si un agente lo reescribió
/// y la persona todavía no ha visto ese cambio.
#[test]
fn guardar_en_carpeta_nueva_no_pisa_el_cambio_del_agente() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let carpeta = super::carpeta_temporal_contexto("t1e-externo");
    let anterior = carpeta.join("anterior.mmcelt");
    let del_agente = crate::model::Proyecto::nuevo_vacio("Escrito por el agente");
    crate::storage::guardar_proyecto_en_archivo(&del_agente, &anterior).expect("escribir");
    let bytes_del_agente = std::fs::read(&anterior).expect("leer");
    app.persistencia_mut().ruta_actual = Some(anterior.clone());
    app.persistencia_mut().cambio_externo_pendiente = true;
    let nueva = carpeta.join("nueva").join("mapa.mmcelt");
    std::fs::create_dir_all(nueva.parent().expect("carpeta")).expect("crear");

    assert!(
        crate::guardado_como::ejecutar_guardado_como(
            &mut app,
            &nueva,
            crate::guardado_como::AccionGuardarComo::GuardarYTrabajarEnCarpetaNueva,
        ),
        "guardar en la carpeta nueva"
    );
    assert!(
        crate::ui::guardado_del_mapa::esperar_los_guardados(&mut app),
        "guardar en la carpeta nueva"
    );

    assert_eq!(
        std::fs::read(&anterior).expect("releer"),
        bytes_del_agente,
        "el archivo con el trabajo del agente queda intacto"
    );
    drop(app);
    std::fs::remove_dir_all(carpeta).expect("limpiar");
}

/// Si el archivo anterior no se puede escribir, el error llega a la persona en vez de callarse.
#[test]
fn guardar_en_carpeta_nueva_informa_si_no_puede_escribir_el_anterior() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let carpeta = super::carpeta_temporal_contexto("t1e-error");
    // Una carpeta con nombre de mapa: existe, pero no se puede escribir como archivo.
    let anterior = carpeta.join("anterior.mmcelt");
    std::fs::create_dir_all(&anterior).expect("crear");
    app.persistencia_mut().ruta_actual = Some(anterior);
    let nueva = carpeta.join("mapa.mmcelt");

    let avisos_antes = app.presentacion.avisos_de_error.len();
    assert!(crate::guardado_como::ejecutar_guardado_como(
        &mut app,
        &nueva,
        crate::guardado_como::AccionGuardarComo::GuardarYTrabajarEnCarpetaNueva,
    ));

    assert!(
        !crate::ui::guardado_del_mapa::esperar_los_guardados(&mut app),
        "el fallo al escribir el anterior no se da por bueno"
    );
    assert_eq!(
        app.presentacion.avisos_de_error.len(),
        avisos_antes + 1,
        "el fallo al escribir el anterior llega a la persona"
    );
    assert!(!nueva.exists(), "sin el anterior al día, no se traslada");
    drop(app);
    std::fs::remove_dir_all(carpeta).expect("limpiar");
}

/// Editor de la ventana de instrucciones sobre `raiz`, abierto en la pestaña indicada.
fn editor_de_instrucciones(
    raiz: &Path,
    pestana: crate::ui::proyecto_ia_modal::PestanaProyectoIa,
) -> crate::ui::proyecto_ia_modal::EstadoEditorProyectoIa {
    crate::proyecto_trabajo::RepositorioProyecto::abrir_o_inicializar(raiz)
        .expect("iniciar el proyecto");
    crate::ui::proyecto_ia_modal::EstadoEditorProyectoIa {
        raiz_proyecto: std::fs::canonicalize(raiz).expect("canonizar raíz"),
        pestana,
        reglas: "Reglas que la persona acaba de escribir".to_owned(),
        encargo: "Encargo que la persona acaba de escribir".to_owned(),
        idioma_documento: crate::textos::Idioma::Espanol,
        fuentes: Vec::new(),
        indice_plantilla_seleccionada: 0,
        nombre_nueva_plantilla: String::new(),
    }
}

/// Si no se pueden guardar las reglas y el encargo, la ventana no se cierra: cerrarla tiraba lo
/// que la persona acababa de escribir.
#[test]
fn la_ventana_de_instrucciones_sigue_abierta_si_no_puede_guardar() {
    use crate::ui::proyecto_ia_modal::{aplicar_accion_para_prueba, AccionProyectoIa};
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = super::carpeta_temporal_contexto("t1f-error");
    let mut editor = editor_de_instrucciones(
        &raiz,
        crate::ui::proyecto_ia_modal::PestanaProyectoIa::Instrucciones,
    );
    // Una configuración dañada hace fallar la carga y, con ella, el guardado del cierre.
    std::fs::write(
        raiz.join(crate::configuracion_agente_proyecto::RUTA_CONFIGURACION_AGENTE),
        b"esto no es json",
    )
    .expect("escribir la configuración dañada");

    let conservar = aplicar_accion_para_prueba(
        &mut app,
        &mut editor,
        AccionProyectoIa::Cerrar,
        crate::textos::Idioma::Espanol,
    );

    assert!(conservar, "con el guardado fallido la ventana se conserva");
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Cerrar la ventana estando en la pestaña «Proyecto» sin haber cambiado nada no reescribe el
/// archivo del mapa.
#[test]
fn cerrar_la_pestana_proyecto_sin_cambios_no_guarda_el_mapa() {
    use crate::ui::proyecto_ia_modal::{aplicar_accion_para_prueba, AccionProyectoIa};
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = super::carpeta_temporal_contexto("t1f-sin-cambios");
    let mapa = raiz.join("mapa.mmcelt");
    app.persistencia_mut().ruta_actual = Some(mapa.clone());
    let mut editor = editor_de_instrucciones(
        &raiz,
        crate::ui::proyecto_ia_modal::PestanaProyectoIa::Proyecto,
    );

    aplicar_accion_para_prueba(
        &mut app,
        &mut editor,
        AccionProyectoIa::Cerrar,
        crate::textos::Idioma::Espanol,
    );

    assert!(
        !mapa.exists(),
        "sin cambios en «Proyecto» no se escribe el mapa"
    );
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Aceptar una fuente nativa que haría crecer la configuración por encima de lo que se puede
/// leer se rechaza antes de escribir: antes se guardaba y el proyecto ya no cargaba nunca más.
#[test]
fn aceptar_una_fuente_enorme_no_deja_la_configuracion_ilegible() {
    let raiz = super::carpeta_temporal_contexto("t1h-fuente");
    let contexto = crate::proyecto_trabajo::ContextoProyecto::nuevo(
        crate::proyecto_trabajo::IdProyecto::nuevo(),
        "prueba",
        &raiz,
    )
    .expect("contexto de prueba");
    // Cabe en el límite por sí sola, pero la configuración la guarda junto a su huella y al
    // resto del JSON: el archivo resultante lo supera.
    let limite = crate::configuracion_agente_proyecto::BYTES_MAXIMOS_CONFIGURACION as usize;
    let casi_el_limite = "x".repeat(limite - 16);
    std::fs::write(raiz.join("AGENTS.md"), casi_el_limite).expect("escribir la fuente");

    let aceptada = crate::configuracion_agente_proyecto::aceptar_fuente(&contexto, "AGENTS.md");

    assert!(aceptada.is_err(), "la configuración resultante no cabría");
    assert!(
        crate::configuracion_agente_proyecto::cargar_configuracion(&contexto).is_ok(),
        "y la que había sigue cargando"
    );
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Ningún guardado, copia de recuperación o borrado de un mapa descarta su error en silencio:
/// cada uno se propaga o queda en el registro.
#[test]
fn los_fallos_al_guardar_o_mover_un_mapa_no_se_callan() {
    const FUENTES: [(&str, &str); 4] = [
        ("aplicacion.rs", include_str!("aplicacion.rs")),
        ("envio_agente.rs", include_str!("envio_agente.rs")),
        ("guardado_como.rs", include_str!("guardado_como.rs")),
        ("traslado.rs", include_str!("traslado.rs")),
    ];
    const DESCARTES: [&str; 5] = [
        "let _ = self.guardar_",
        "let _ = crate::storage::guardar_",
        "let _ = std::fs::remove_file",
        "let _ = self.sesiones.actualizar",
        "let _ = app.guardar_",
    ];
    for (nombre, fuente) in FUENTES {
        for descarte in DESCARTES {
            assert!(
                !fuente.contains(descarte),
                "{nombre}: «{descarte}» tira el error de una escritura que la persona da por hecha"
            );
        }
    }
    // La copia de recuperación se mira llamada por llamada: cada una propaga su error, lo
    // registra o decide con él. Un `let _ =` no es la única forma de tirarlo.
    const COPIA: &str = "self.guardar_copia_de_recuperacion()";
    const QUIEN_LA_MIRA: [&str; 2] = ["if let Err(error) = ", "let copia_guardada = "];
    let aplicacion = include_str!("aplicacion.rs");
    for (posicion, _) in aplicacion.match_indices(COPIA) {
        let antes = &aplicacion[..posicion];
        assert!(
            QUIEN_LA_MIRA.iter().any(|forma| antes.ends_with(forma)),
            "aplicacion.rs: una copia de recuperación no mira su error: «…{}»",
            &antes[antes.len().saturating_sub(60)..]
        );
        // Mirar el error no basta: hay que dejarlo en el registro, en la línea siguiente.
        if antes.ends_with(QUIEN_LA_MIRA[0]) {
            const REGISTRO: &str = "crate::error::registrar(&error";
            let siguiente = aplicacion[posicion..].lines().nth(1).unwrap_or_default();
            assert!(
                siguiente.trim_start().starts_with(REGISTRO),
                "aplicacion.rs: una copia de recuperación mira su error y no lo registra: «{}»",
                siguiente.trim()
            );
        }
    }
}

/// Si el mapa no se puede mover (aquí, su carpeta es de solo lectura), el traslado falla sin
/// dejar una copia en el destino: antes se copiaba, el borrado del original fallaba en silencio
/// y quedaban dos mapas.
#[cfg(unix)]
#[test]
fn un_traslado_imposible_no_deja_el_mapa_duplicado() {
    use std::os::unix::fs::PermissionsExt;
    /// Permisos de una carpeta que se puede leer y recorrer, pero no modificar.
    const SOLO_LECTURA: u32 = 0o555;
    /// Permisos para poder limpiarla al terminar.
    const ESCRITURA: u32 = 0o755;
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let carpeta = super::carpeta_temporal_contexto("t1c-duplicado");
    let origen = carpeta.join("origen");
    let destino = carpeta.join("destino");
    std::fs::create_dir_all(&origen).expect("carpeta de origen");
    std::fs::create_dir_all(&destino).expect("carpeta de destino");
    let ruta = origen.join("mapa.mmcelt");
    let proyecto = crate::model::Proyecto::nuevo_vacio("Mapa");
    crate::storage::guardar_proyecto_en_archivo(&proyecto, &ruta).expect("guardar el origen");
    app.sustituir_el_mapa_abierto(proyecto, Some(ruta.clone()), "abierto");
    std::fs::set_permissions(&origen, std::fs::Permissions::from_mode(SOLO_LECTURA))
        .expect("carpeta de solo lectura");

    let resultado = crate::traslado::ejecutar_traslado_de_mapa(&mut app, &ruta, &destino);

    std::fs::set_permissions(&origen, std::fs::Permissions::from_mode(ESCRITURA))
        .expect("devolver los permisos");
    assert!(resultado.is_err(), "el mapa no se pudo mover");
    assert!(ruta.exists(), "el original sigue en su sitio");
    assert!(
        std::fs::read_dir(&destino)
            .expect("listar")
            .next()
            .is_none(),
        "y no queda una copia en el destino"
    );
    drop(app);
    std::fs::remove_dir_all(carpeta).expect("limpiar");
}

/// Con el mapa bloqueado, aplicar la recuperación no la consume: queda pendiente para cuando el
/// agente termine. Antes se sacaba y la puerta común la rechazaba después, y se perdía.
#[test]
fn con_el_mapa_bloqueado_la_recuperacion_sigue_pendiente() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = bloquear_como_un_envio(&mut app, "t1b-recuperacion");
    app.persistencia.recuperacion = Some(crate::autoguardado::Recuperacion {
        proyecto: crate::model::Proyecto::nuevo_vacio("Trabajo sin guardar"),
        ruta_original: None,
        momento: jiff::Timestamp::now(),
    });

    app.aplicar_recuperacion_pendiente();

    assert!(
        app.persistencia.recuperacion.is_some(),
        "la copia de recuperación no se ha gastado"
    );
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Con un agente trabajando, deshacer no hace nada: antes gastaba un paso del historial y la
/// protección del bloqueo reponía el mapa, así que el paso se perdía sin haber cambiado nada.
#[test]
fn con_el_mapa_bloqueado_deshacer_no_gasta_el_historial() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz_del_mapa = app.mapa.proyecto.root_id;
    let momento = Instant::now();
    observar_el_fotograma(&mut app, momento);
    app.mapa
        .proyecto
        .anadir_hijo(raiz_del_mapa, "Paso que se puede deshacer");
    observar_el_fotograma(&mut app, momento + AGRUPACION * 2);
    assert!(app.mapa.puede_deshacer());
    let raiz = bloquear_como_un_envio(&mut app, "regla-deshacer");
    let nodos_antes = app.mapa.proyecto.nodes.len();

    app.deshacer();

    assert_eq!(
        app.mapa.proyecto.nodes.len(),
        nodos_antes,
        "el mapa no cambia"
    );
    assert!(app.mapa.puede_deshacer(), "y el paso sigue en el historial");
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Con un agente trabajando, guardar no escribe: el archivo es del agente hasta que entregue.
#[test]
fn con_el_mapa_bloqueado_guardar_no_escribe_el_archivo() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = bloquear_como_un_envio(&mut app, "regla-guardar");
    let mapa = raiz.join("mapa.mmcelt");
    app.persistencia.ruta_actual = Some(mapa.clone());

    assert!(!app.solicitar_guardar(), "el guardado se rechaza");
    assert!(!mapa.exists(), "y no se ha escrito nada");
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Con un agente trabajando, la ventana no se cierra: se anula el cierre y se dice por qué.
#[test]
fn con_el_mapa_bloqueado_la_aplicacion_no_se_cierra() {
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = bloquear_como_un_envio(&mut app, "regla-cerrar");
    let mut ventana = egui::ViewportInfo::default();
    ventana.events.push(egui::ViewportEvent::Close);
    let mut entrada = egui::RawInput::default();
    entrada.viewports.insert(egui::ViewportId::ROOT, ventana);

    let mut salida = ctx.run_ui(entrada, |ui| {
        crate::ui::dialogo_de_cierre::atender_peticion_de_cierre(&mut app, ui.ctx());
    });
    salida.textures_delta.clear();

    let ordenes = salida
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .map(|ventana| ventana.commands.clone())
        .unwrap_or_default();
    assert!(
        ordenes.contains(&egui::ViewportCommand::CancelClose),
        "el cierre se anula: {ordenes:?}"
    );
    let espera = crate::textos::Texto::AvisoBloqueoCierreEnEspera.en(app.idioma());
    assert!(
        app.presentacion
            .mensaje_de_estado
            .as_ref()
            .is_some_and(|(mensaje, _)| mensaje == espera),
        "y la persona sabe que hay que esperar al agente"
    );
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// «Recuperar el control» solo aparece cuando hay un bloqueo de verdad.
#[test]
fn recuperar_el_control_solo_se_ofrece_con_el_mapa_bloqueado() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let rotulo = crate::textos::Texto::BloqueoRecuperarControl
        .en(app.idioma())
        .to_owned();
    let aparece = |app: &mut crate::aplicacion::AplicacionMapaMental| {
        crate::arnes_interfaz::textos_de(app, |app, ui| app.dibujar_barra_de_estado(ui))
            .iter()
            .any(|texto| texto.contains(&rotulo))
    };

    assert!(!aparece(&mut app), "sin agente trabajando no se ofrece");
    let raiz = bloquear_como_un_envio(&mut app, "regla-recuperar");
    assert!(aparece(&mut app), "con el mapa bloqueado sí");
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Solo la regla del bloqueo decide qué se puede hacer con un agente trabajando: ninguna
/// pantalla vuelve a consultar el bloqueo por su cuenta, que es como antes quedaban puertas
/// sin cerrar.
#[test]
fn solo_la_regla_del_bloqueo_consulta_si_un_agente_trabaja() {
    /// Archivos que pueden mirar el bloqueo directamente, con el motivo.
    const PERMITIDOS: [(&str, &str); 2] = [
        ("regla_del_bloqueo.rs", "es la regla"),
        (
            "aplicacion.rs",
            "la barra de estado muestra el bloqueo y su «Recuperar el control»",
        ),
    ];
    // Cualquier receptor cuenta: `bloqueo.`, `app.agentes().bloqueo.` o un alias.
    const CONSULTA: &str = "esta_bloqueado()";
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut pendientes = vec![src.clone()];
    while let Some(carpeta) = pendientes.pop() {
        for entrada in std::fs::read_dir(&carpeta).expect("listar src") {
            let ruta = entrada.expect("entrada").path();
            if ruta.is_dir() {
                pendientes.push(ruta);
                continue;
            }
            let nombre = ruta
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_owned();
            let es_de_pruebas = nombre.starts_with("pruebas_")
                || nombre.starts_with("soporte_pruebas")
                || nombre == "audit_checks.rs";
            if !nombre.ends_with(".rs") || es_de_pruebas {
                continue;
            }
            let fuente = std::fs::read_to_string(&ruta).expect("leer fuente");
            let veces = fuente.matches(CONSULTA).count();
            let permitido = PERMITIDOS.iter().any(|(archivo, _)| *archivo == nombre);
            assert!(
                veces == 0 || (permitido && veces == 1),
                "{nombre}: consulta el bloqueo {veces} veces; pregunta a \
                 crate::aplicacion::permite con la acción que vas a hacer"
            );
        }
    }
}

/// Con un agente trabajando, «Guardar y trabajar en carpeta nueva» no escribe nada ni cambia la
/// ruta: pisaba el archivo del agente y se iba a otra carpeta.
#[test]
fn con_el_mapa_bloqueado_guardar_en_otra_carpeta_no_escribe_nada() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = bloquear_como_un_envio(&mut app, "regla-guardar-como");
    let del_agente = raiz.join("mapa.mmcelt");
    std::fs::write(&del_agente, b"lo que escribe el agente").expect("escribir");
    app.persistencia.ruta_actual = Some(del_agente.clone());
    let nueva = raiz.join("otra").join("mapa.mmcelt");

    for accion in [
        crate::guardado_como::AccionGuardarComo::GuardarYTrabajarEnCarpetaNueva,
        crate::guardado_como::AccionGuardarComo::GuardarCopiaEnDestino,
    ] {
        let escrito = crate::guardado_como::ejecutar_guardado_como(&mut app, &nueva, accion);
        assert!(
            !escrito,
            "{accion:?}: no se escribe con el agente trabajando"
        );
    }
    assert_eq!(
        std::fs::read(&del_agente).expect("releer"),
        b"lo que escribe el agente",
        "el archivo del agente queda intacto"
    );
    assert!(!nueva.exists(), "y no aparece otro mapa");
    assert_eq!(
        app.persistencia.ruta_actual.as_deref(),
        Some(del_agente.as_path())
    );
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Con un agente trabajando, rehacer tampoco gasta el historial.
#[test]
fn con_el_mapa_bloqueado_rehacer_no_gasta_el_historial() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz_del_mapa = app.mapa.proyecto.root_id;
    let momento = Instant::now();
    observar_el_fotograma(&mut app, momento);
    app.mapa
        .proyecto
        .anadir_hijo(raiz_del_mapa, "Paso que se puede rehacer");
    observar_el_fotograma(&mut app, momento + AGRUPACION * 2);
    app.deshacer();
    observar_el_fotograma(&mut app, momento + AGRUPACION * 4);
    assert!(app.mapa.historial.puede_rehacer());
    let raiz = bloquear_como_un_envio(&mut app, "regla-rehacer");
    let nodos_antes = app.mapa.proyecto.nodes.len();

    app.rehacer();

    assert_eq!(
        app.mapa.proyecto.nodes.len(),
        nodos_antes,
        "el mapa no cambia"
    );
    assert!(
        app.mapa.historial.puede_rehacer(),
        "y el paso sigue para rehacerlo"
    );
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Con un agente trabajando, ni siquiera un cierre ya confirmado cierra la ventana.
#[test]
fn con_el_mapa_bloqueado_ni_un_cierre_confirmado_cierra() {
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = bloquear_como_un_envio(&mut app, "regla-cierre-confirmado");
    app.presentacion.cierre_confirmado = true;
    let mut ventana = egui::ViewportInfo::default();
    ventana.events.push(egui::ViewportEvent::Close);
    let mut entrada = egui::RawInput::default();
    entrada.viewports.insert(egui::ViewportId::ROOT, ventana);

    let mut salida = ctx.run_ui(entrada, |ui| {
        crate::ui::dialogo_de_cierre::atender_peticion_de_cierre(&mut app, ui.ctx());
    });
    salida.textures_delta.clear();

    let ordenes = salida
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .map(|ventana| ventana.commands.clone())
        .unwrap_or_default();
    assert!(
        ordenes.contains(&egui::ViewportCommand::CancelClose),
        "el cierre se anula: {ordenes:?}"
    );
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Con un agente trabajando, los datos de la pestaña «Proyecto» no admiten escritura.
#[test]
fn con_el_mapa_bloqueado_la_pestana_proyecto_no_se_puede_escribir() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = bloquear_como_un_envio(&mut app, "regla-pestana-proyecto");
    app.mapa.proyecto.creator_vision = "VISION_QUE_NO_SE_TOCA".to_owned();
    let mut editor = editor_de_instrucciones(
        &raiz,
        crate::ui::proyecto_ia_modal::PestanaProyectoIa::Proyecto,
    );

    let (encontrado, foco) = crate::arnes_interfaz::intentar_escribir_en_texto_visible(
        &mut app,
        |app, ui| {
            crate::ui::proyecto_ia_modal::dibujar_contenido_para_prueba(
                app,
                &mut editor,
                crate::textos::Idioma::Espanol,
                ui,
            );
        },
        "VISION_QUE_NO_SE_TOCA",
        " ESCRITO",
    );

    assert!(encontrado, "la visión se ve");
    assert!(!foco, "pero no admite foco");
    assert_eq!(app.mapa.proyecto.creator_vision, "VISION_QUE_NO_SE_TOCA");
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Con un agente trabajando, las notas del inspector no admiten escritura.
#[test]
fn con_el_mapa_bloqueado_el_inspector_no_se_puede_escribir() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz_del_mapa = app.mapa.proyecto.root_id;
    if let Some(nodo) = app.mapa.proyecto.nodes.get_mut(&raiz_del_mapa) {
        nodo.notes = "NOTA_QUE_NO_SE_TOCA".to_owned();
    }
    app.mapa.nodo_seleccionado = Some(raiz_del_mapa);
    let raiz = bloquear_como_un_envio(&mut app, "regla-inspector");

    let (encontrado, foco) = crate::arnes_interfaz::intentar_escribir_en_texto_visible(
        &mut app,
        crate::ui::sidebar::dibujar_panel_lateral,
        "NOTA_QUE_NO_SE_TOCA",
        " ESCRITO",
    );

    assert!(encontrado, "la nota se ve");
    assert!(!foco, "pero no admite foco");
    assert_eq!(
        app.mapa.proyecto.nodes[&raiz_del_mapa].notes,
        "NOTA_QUE_NO_SE_TOCA"
    );
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Con un agente trabajando, arrastrar un nodo en el lienzo no lo mueve.
#[test]
fn con_el_mapa_bloqueado_el_lienzo_no_mueve_nodos() {
    let (mut app, ctx, nodo, _) = super::lienzo_preparado();
    let raiz = bloquear_como_un_envio(&mut app, "regla-lienzo");
    let original = app.mapa.proyecto.nodes[&nodo].pos;
    let inicio = super::centro_en_pantalla(&app, nodo);
    let destino = inicio + egui::vec2(50.0, -180.0);
    let boton = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };

    super::fotograma_del_lienzo(
        &mut app,
        &ctx,
        vec![egui::Event::PointerMoved(inicio), boton(inicio, true)],
    );
    super::fotograma_del_lienzo(&mut app, &ctx, vec![egui::Event::PointerMoved(destino)]);
    super::fotograma_del_lienzo(&mut app, &ctx, vec![boton(destino, false)]);

    assert_eq!(
        app.mapa.proyecto.nodes[&nodo].pos, original,
        "el nodo no se mueve"
    );
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Con un agente trabajando, Tab, Intro, Supr y Espacio no tocan el mapa ni la selección.
#[test]
fn con_el_mapa_bloqueado_los_atajos_de_estructura_no_actuan() {
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz_del_mapa = app.mapa.proyecto.root_id;
    let hijo = app.mapa.proyecto.anadir_hijo(raiz_del_mapa, "Hijo");
    app.mapa.nodo_seleccionado = Some(hijo);
    let raiz = bloquear_como_un_envio(&mut app, "regla-atajos");
    let nodos_antes = app.mapa.proyecto.nodes.len();

    for tecla in [
        egui::Key::Tab,
        egui::Key::Enter,
        egui::Key::Delete,
        egui::Key::Space,
    ] {
        let entrada = egui::RawInput {
            events: vec![egui::Event::Key {
                key: tecla,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let mut salida = ctx.run_ui(entrada, |ui| app.atender_atajos_de_teclado(ui.ctx()));
        salida.textures_delta.clear();

        assert_eq!(
            app.mapa.proyecto.nodes.len(),
            nodos_antes,
            "{tecla:?} no cambia el mapa"
        );
        assert_eq!(
            app.mapa.nodo_seleccionado,
            Some(hijo),
            "{tecla:?} no mueve la selección"
        );
        assert!(
            app.lienzo.edicion().nodo.is_none(),
            "{tecla:?} no abre el título"
        );
    }
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Con un agente trabajando, el traslado se rechaza sin mover nada.
#[test]
fn con_el_mapa_bloqueado_el_traslado_no_mueve_el_archivo() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = bloquear_como_un_envio(&mut app, "regla-traslado");
    let origen = raiz.join("mapa.mmcelt");
    std::fs::write(&origen, b"mapa del agente").expect("escribir");
    let destino = raiz.join("destino");
    std::fs::create_dir_all(&destino).expect("carpeta");

    let resultado = crate::traslado::ejecutar_traslado_de_mapa(&mut app, &origen, &destino);

    assert!(resultado.is_err(), "el traslado se rechaza");
    assert!(origen.exists(), "el archivo sigue donde estaba");
    assert!(
        std::fs::read_dir(&destino)
            .expect("listar")
            .next()
            .is_none(),
        "y no hay copia en el destino"
    );
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Un documento externo mayor que el tope de verdad se rechaza sin leerlo: el archivo es
/// disperso, así que no ocupa disco ni se tarda en crearlo.
#[test]
fn un_documento_externo_mayor_que_el_tope_se_rechaza() {
    let carpeta = super::carpeta_temporal_contexto("t1d-tope");
    let ruta = carpeta.join("grande.opml");
    super::archivo_mayor_que_un_mapa(&ruta);

    let leido = crate::storage::leer_documento_de_texto(&ruta);

    assert!(
        matches!(
            leido,
            Err(crate::error::AppError::EntradaDemasiadoGrande { .. })
        ),
        "se rechaza por tamaño: {leido:?}"
    );
    std::fs::remove_dir_all(carpeta).expect("limpiar");
}

/// Importar un documento con más nodos de los admitidos no sustituye el mapa.
#[test]
fn importar_un_documento_con_demasiados_nodos_no_sustituye_el_mapa() {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><opml version=\"2.0\"><head><title>Ancho</title></head><body><outline text=\"Raiz\">",
    );
    for nodo in 0..crate::model::NODOS_MAXIMOS {
        xml.push_str(&format!("<outline text=\"N{nodo}\"/>"));
    }
    xml.push_str("</outline></body></opml>");
    let carpeta = super::carpeta_temporal_contexto("t1d-nodos");
    let ruta = carpeta.join("ancho.opml");
    std::fs::write(&ruta, xml).expect("escribir");
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let id_antes = app.mapa.proyecto.id;

    crate::exportacion_opml_comando::importar_desde_ruta(&mut app, &ruta);

    assert_eq!(app.mapa.proyecto.id, id_antes, "el mapa abierto no cambia");
    drop(app);
    std::fs::remove_dir_all(carpeta).expect("limpiar");
}

/// Dispositivo en el que está una ruta, para saber si dos rutas están en volúmenes distintos.
#[cfg(target_os = "linux")]
fn dispositivo(ruta: &Path) -> u64 {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(ruta).expect("metadatos").dev()
}

/// Carpeta en la memoria compartida de Linux, que es otro volumen que la carpeta temporal.
#[cfg(target_os = "linux")]
fn carpeta_en_otro_volumen(nombre: &str) -> std::path::PathBuf {
    /// Sistema de archivos en memoria que trae todo Linux.
    const MEMORIA_COMPARTIDA: &str = "/dev/shm";
    let carpeta =
        Path::new(MEMORIA_COMPARTIDA).join(format!("mmcelt-{nombre}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&carpeta).expect("carpeta en otro volumen");
    carpeta
}

/// Entre volúmenes distintos el mapa se mueve copiándolo y borrando el original.
#[cfg(target_os = "linux")]
#[test]
fn trasladar_entre_volumenes_mueve_el_mapa() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let origen = carpeta_en_otro_volumen("traslado");
    let destino = super::carpeta_temporal_contexto("t1c-volumenes");
    assert_ne!(
        dispositivo(&origen),
        dispositivo(&destino),
        "deben ser volúmenes distintos"
    );
    let ruta = origen.join("mapa.mmcelt");
    let proyecto = crate::model::Proyecto::nuevo_vacio("Mapa");
    crate::storage::guardar_proyecto_en_archivo(&proyecto, &ruta).expect("guardar");
    app.sustituir_el_mapa_abierto(proyecto, Some(ruta.clone()), "abierto");

    let movido = crate::traslado::ejecutar_traslado_de_mapa(&mut app, &ruta, &destino)
        .expect("el traslado entre volúmenes se completa");

    assert!(
        movido.exists() && !ruta.exists(),
        "el mapa está solo en el destino"
    );
    drop(app);
    std::fs::remove_dir_all(origen).expect("limpiar origen");
    std::fs::remove_dir_all(destino).expect("limpiar destino");
}

/// Entre volúmenes, si el original no se puede borrar se retira la copia: no quedan dos mapas.
#[cfg(target_os = "linux")]
#[test]
fn trasladar_entre_volumenes_sin_poder_borrar_no_deja_duplicado() {
    use std::os::unix::fs::PermissionsExt;
    /// Permisos de una carpeta que se puede leer y recorrer, pero no modificar.
    const SOLO_LECTURA: u32 = 0o555;
    /// Permisos para poder limpiarla al terminar.
    const ESCRITURA: u32 = 0o755;
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let origen = carpeta_en_otro_volumen("imborrable");
    let destino = super::carpeta_temporal_contexto("t1c-imborrable");
    let ruta = origen.join("mapa.mmcelt");
    let proyecto = crate::model::Proyecto::nuevo_vacio("Mapa");
    crate::storage::guardar_proyecto_en_archivo(&proyecto, &ruta).expect("guardar");
    app.sustituir_el_mapa_abierto(proyecto, Some(ruta.clone()), "abierto");
    std::fs::set_permissions(&origen, std::fs::Permissions::from_mode(SOLO_LECTURA))
        .expect("solo lectura");

    let resultado = crate::traslado::ejecutar_traslado_de_mapa(&mut app, &ruta, &destino);

    std::fs::set_permissions(&origen, std::fs::Permissions::from_mode(ESCRITURA))
        .expect("devolver los permisos");
    assert!(resultado.is_err(), "el traslado no se completa");
    assert!(ruta.exists(), "el original sigue");
    assert!(
        std::fs::read_dir(&destino)
            .expect("listar")
            .next()
            .is_none(),
        "y la copia se ha retirado"
    );
    drop(app);
    std::fs::remove_dir_all(origen).expect("limpiar origen");
    std::fs::remove_dir_all(destino).expect("limpiar destino");
}
