//! Cobertura de pruebas: fallos de la interfaz que no se veían en la pantalla de partida, desde
//! la detección de agentes del submenú «Enviar a…» hasta lo que hace Esc en el título.

use crate::aplicacion::AplicacionMapaMental;
use crate::conectores::{CuentaManual, IdAgente};
use crate::model::{ModoDisposicion, Proyecto};
use crate::textos::{Idioma, Texto};
use crate::ui::suelta_de_nodo::{explicacion_si_no_se_puede, OpcionDeSuelta};

/// «Enviar a…» busca los agentes una sola vez, con las cuentas dadas de alta a mano, y guarda
/// lo encontrado: el submenú se dibuja en cada fotograma y no puede recorrer el disco en cada
/// uno.
#[test]
fn enviar_a_detecta_una_vez_con_las_cuentas_manuales() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let carpeta = super::carpeta_temporal_contexto("t5a-cuenta-manual");
    app.presentacion_mut()
        .preferencias()
        .cuentas_de_agentes
        .push(CuentaManual {
            agente: IdAgente::CodexCli,
            carpeta: carpeta.clone(),
        });
    assert!(
        app.agentes.detectados.is_none(),
        "calibración: sin detección previa"
    );

    crate::ui::conexiones_modal::agentes_detectados(&mut app);
    super::pruebas_trabajos_de_los_agentes::esperar_la_busqueda(&mut app);
    let agentes = app.agentes.detectados.clone().unwrap_or_default();
    assert!(
        agentes
            .iter()
            .any(|agente| agente.cuenta.carpeta == carpeta),
        "la cuenta dada de alta a mano no salió en «Enviar a…»"
    );
    assert!(
        app.agentes.detectados.is_some(),
        "lo detectado no se guardó: se volvería a buscar en cada fotograma"
    );

    // Una cuenta nueva en las preferencias no se ve hasta volver a detectar: lo guardado vale.
    app.presentacion_mut()
        .preferencias()
        .cuentas_de_agentes
        .push(CuentaManual {
            agente: IdAgente::CodexCli,
            carpeta: carpeta.join("otra"),
        });
    let otra_vez = crate::ui::conexiones_modal::agentes_detectados(&mut app);
    assert_eq!(
        otra_vez.len(),
        agentes.len(),
        "el submenú volvió a detectar"
    );
    std::fs::remove_dir_all(carpeta).ok();
}

/// Un mapa con un nodo añadido después de que el historial tomara su referencia: deshacer lo
/// quitaría.
fn aplicacion_con_un_cambio_que_deshacer() -> (AplicacionMapaMental, egui::Context, uuid::Uuid) {
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let momento = std::time::Instant::now();
    app.mapa.historial.observar(&app.mapa.proyecto, momento);
    let raiz = app.mapa.proyecto.root_id;
    let nuevo = app.mapa.proyecto.anadir_hijo(raiz, "Paso que deshacer");
    app.mapa.historial.observar(
        &app.mapa.proyecto,
        momento + crate::historial::AGRUPACION * 2,
    );
    (app, ctx, nuevo)
}

/// Pulsa `Ctrl+Z` en un fotograma con el panel lateral y los atajos.
fn pulsar_ctrl_z(app: &mut AplicacionMapaMental, ctx: &egui::Context) {
    super::fotograma_con_teclas(
        app,
        ctx,
        vec![super::pulsacion(egui::Key::Z, egui::Modifiers::COMMAND)],
        egui::Modifiers::COMMAND,
    );
    super::fotograma_con_teclas(app, ctx, Vec::new(), egui::Modifiers::NONE);
}

/// Con el teclado libre, `Ctrl+Z` deshace el mapa.
#[test]
fn ctrl_z_con_el_teclado_libre_deshace_el_mapa() {
    let (mut app, ctx, nuevo) = aplicacion_con_un_cambio_que_deshacer();
    pulsar_ctrl_z(&mut app, &ctx);
    assert!(
        !app.mapa.proyecto.nodes.contains_key(&nuevo),
        "Ctrl+Z con el teclado libre no deshizo el mapa"
    );
}

/// Con un campo de texto con el foco, `Ctrl+Z` es del campo: el mapa no se deshace.
#[test]
fn ctrl_z_en_un_campo_de_texto_no_deshace_el_mapa() {
    let (mut app, ctx, nuevo) = aplicacion_con_un_cambio_que_deshacer();
    super::fotograma_con_teclas(
        &mut app,
        &ctx,
        vec![super::pulsacion(egui::Key::F, egui::Modifiers::COMMAND)],
        egui::Modifiers::COMMAND,
    );
    super::fotograma_con_teclas(&mut app, &ctx, Vec::new(), egui::Modifiers::NONE);
    super::fotograma_con_teclas(&mut app, &ctx, Vec::new(), egui::Modifiers::NONE);
    assert_eq!(
        ctx.memory(|m| m.focused()),
        Some(crate::ui::sidebar::id_del_buscador()),
        "calibración: el buscador tiene el foco"
    );

    pulsar_ctrl_z(&mut app, &ctx);
    assert!(
        app.mapa.proyecto.nodes.contains_key(&nuevo),
        "Ctrl+Z en el buscador deshizo también el mapa"
    );
}

/// Abre el título de la tarjeta A para editarlo y escribe `escrito` en él.
fn escribir_en_el_titulo_de(
    app: &mut AplicacionMapaMental,
    ctx: &egui::Context,
    id: uuid::Uuid,
    escrito: &str,
) {
    app.abrir_edicion_del_nodo(id, "A");
    super::fotograma_del_lienzo(app, ctx, Vec::new());
    super::fotograma_del_lienzo(app, ctx, Vec::new());
    super::fotograma_del_lienzo(app, ctx, vec![egui::Event::Text(escrito.to_string())]);
}

/// Pulsa una tecla sin modificadores en un fotograma del lienzo.
fn pulsar_en_el_lienzo(app: &mut AplicacionMapaMental, ctx: &egui::Context, tecla: egui::Key) {
    super::fotograma_del_lienzo(
        app,
        ctx,
        vec![super::pulsacion(tecla, egui::Modifiers::NONE)],
    );
    super::fotograma_del_lienzo(app, ctx, Vec::new());
}

/// Esc durante la edición del título la cancela: el título se queda como estaba y el mapa no
/// cambia.
#[test]
fn esc_cancela_la_edicion_del_titulo() {
    let (mut app, ctx, a, _b) = super::lienzo_preparado();
    let titulo = app.mapa.proyecto.nodes[&a].title.clone();
    escribir_en_el_titulo_de(&mut app, &ctx, a, " cambiado");
    let revision = app.mapa.proyecto.revision();

    pulsar_en_el_lienzo(&mut app, &ctx, egui::Key::Escape);
    assert!(
        app.lienzo.edicion().nodo.is_none(),
        "Esc no cerró la edición"
    );
    assert_eq!(
        app.mapa.proyecto.nodes[&a].title, titulo,
        "Esc confirmó lo tecleado"
    );
    assert_eq!(app.mapa.proyecto.revision(), revision, "Esc cambió el mapa");
}

/// Enter confirma lo tecleado en el título, como siempre.
#[test]
fn enter_confirma_la_edicion_del_titulo() {
    let (mut app, ctx, a, _b) = super::lienzo_preparado();
    escribir_en_el_titulo_de(&mut app, &ctx, a, " cambiado");
    pulsar_en_el_lienzo(&mut app, &ctx, egui::Key::Enter);
    assert!(
        app.lienzo.edicion().nodo.is_none(),
        "Enter no cerró la edición"
    );
    assert!(
        app.mapa.proyecto.nodes[&a].title.contains("cambiado"),
        "Enter no confirmó lo tecleado: {:?}",
        app.mapa.proyecto.nodes[&a].title
    );
}

/// El botón izquierdo del ratón, pulsado o soltado en `punto`.
fn boton_primario(punto: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: punto,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    }
}

/// Reorganizar sube la revisión del mapa cuando mueve algún nodo, y solo entonces.
#[test]
fn reorganizar_sube_la_revision_solo_si_mueve_algo() {
    let mut proyecto = Proyecto::nuevo_vacio("Reorganizar");
    let raiz = proyecto.root_id;
    for titulo in ["Uno", "Dos", "Tres"] {
        proyecto.anadir_hijo(raiz, titulo);
    }
    proyecto.layout_mode = ModoDisposicion::HorizontalTree;
    for nodo in proyecto.nodes.values_mut() {
        nodo.pos = [9_000.0, 9_000.0];
    }

    let antes = proyecto.revision();
    crate::layout::aplicar_disposicion_automatica(&mut proyecto);
    assert_ne!(
        proyecto.revision(),
        antes,
        "mover los nodos no subió la revisión"
    );

    let colocado = proyecto.revision();
    crate::layout::aplicar_disposicion_automatica(&mut proyecto);
    assert_eq!(
        proyecto.revision(),
        colocado,
        "sin nada que mover, la revisión subió"
    );

    // Un nodo que solo se ha movido en vertical también cuenta como movido.
    let raiz = proyecto.root_id;
    if let Some(nodo) = proyecto.nodes.get_mut(&raiz) {
        nodo.pos[1] += 37.0;
    }
    crate::layout::aplicar_disposicion_automatica(&mut proyecto);
    assert_ne!(
        proyecto.revision(),
        colocado,
        "mover un nodo solo en vertical no subió la revisión"
    );
    let colocado = proyecto.revision();

    proyecto.layout_mode = ModoDisposicion::FreeDrag;
    crate::layout::aplicar_disposicion_automatica(&mut proyecto);
    assert_eq!(
        proyecto.revision(),
        colocado,
        "en posición libre no se mueve nada"
    );
}

/// Tras reorganizar, la tarjeta se dibuja y responde al clic en su sitio nuevo: el índice del
/// lienzo se reconstruye con la revisión nueva.
///
/// La tarjeta A empieza muy lejos de la vista, de modo que el índice la apunta en una región
/// que no se mira. Reorganizar la trae al centro; con el índice viejo no se dibujaba.
#[test]
fn tras_reorganizar_la_tarjeta_se_ve_y_se_pulsa_en_su_sitio_nuevo() {
    let (mut app, ctx, a, b) = super::lienzo_preparado();
    if let Some(nodo) = app.mapa.proyecto.nodes.get_mut(&a) {
        nodo.pos = [50_000.0, 50_000.0];
    }
    // Mover a mano no avisa al índice: se le avisa aquí, para que apunte a A en su sitio
    // lejano. Sin esto seguía apuntando a A cerca, y la reorganización la devolvía justo ahí.
    app.lienzo_mut().invalidar_indice_espacial();
    let se_ve_a = |textos: &[String]| textos.iter().any(|texto| texto.ends_with(" A"));
    assert!(
        !se_ve_a(&super::fotograma_del_lienzo(&mut app, &ctx, Vec::new())),
        "calibración: A empieza fuera de la vista"
    );
    app.mapa.nodo_seleccionado = Some(b);

    {
        let proyecto = app.mapa_mut().proyecto_para_editar();
        proyecto.layout_mode = ModoDisposicion::HorizontalTree;
        crate::layout::aplicar_disposicion_automatica(proyecto);
    }
    app.centrar_en_la_raiz();
    assert!(
        se_ve_a(&super::fotograma_del_lienzo(&mut app, &ctx, Vec::new())),
        "la tarjeta reorganizada no se dibuja en su sitio nuevo"
    );

    let punto = super::centro_en_pantalla(&app, a);
    super::fotograma_del_lienzo(&mut app, &ctx, vec![egui::Event::PointerMoved(punto)]);
    super::fotograma_del_lienzo(&mut app, &ctx, Vec::new());
    super::fotograma_del_lienzo(&mut app, &ctx, vec![boton_primario(punto, true)]);
    super::fotograma_del_lienzo(&mut app, &ctx, vec![boton_primario(punto, false)]);
    assert_eq!(
        app.mapa.nodo_seleccionado,
        Some(a),
        "la tarjeta reorganizada no respondió al clic en su sitio nuevo"
    );
}

/// La vista previa del documento para la IA se recompone al cambiar el idioma, aunque el mapa
/// no cambie y no haya pasado el intervalo entre comprobaciones.
#[test]
fn la_vista_previa_se_recompone_al_cambiar_el_idioma() {
    use crate::ui::ai_modal::tomar_documento_al_dia;

    let proyecto = Proyecto::nuevo_vacio("Mapa");
    let mut almacen = None;
    let ahora = std::time::Instant::now();
    let componer = |idioma: Idioma| move |_: &Proyecto| format!("{idioma:?}");

    let documento = tomar_documento_al_dia(
        &proyecto,
        &mut almacen,
        componer(Idioma::Espanol),
        Idioma::Espanol,
        ahora,
    );
    almacen = Some(documento);
    let documento = tomar_documento_al_dia(
        &proyecto,
        &mut almacen,
        componer(Idioma::Ingles),
        Idioma::Ingles,
        ahora,
    );
    assert_eq!(
        documento.texto,
        format!("{:?}", Idioma::Ingles),
        "al cambiar el idioma, la vista previa siguió en el anterior"
    );
}

/// Si «Mover aquí sin tapar» no se puede hacer, el motivo es el suyo y no el de «Hacer hijo».
#[test]
fn mover_sin_tapar_tiene_su_propio_motivo() {
    assert_eq!(
        explicacion_si_no_se_puede(OpcionDeSuelta::MoverSinTapar),
        Some(Texto::SueltaNoSePuedeMover)
    );
    for idioma in Idioma::TODOS {
        assert_ne!(
            Texto::SueltaNoSePuedeMover.en(idioma),
            Texto::SueltaNoSePuedeHacerHijo.en(idioma),
            "{idioma:?}"
        );
    }
}

/// Con dos tarjetas solapadas, el punto elige la que se dibuja encima: la última del mapa.
#[test]
fn con_tarjetas_solapadas_el_punto_elige_la_de_encima() {
    let mut proyecto = Proyecto::nuevo_vacio("Solapadas");
    let raiz = proyecto.root_id;
    let una = proyecto.anadir_hijo(raiz, "Una");
    let otra = proyecto.anadir_hijo(raiz, "Otra");
    for id in [una, otra] {
        if let Some(nodo) = proyecto.nodes.get_mut(&id) {
            nodo.pos = [1_000.0, 1_000.0];
        }
    }
    let encima = una.max(otra);
    assert_eq!(
        crate::layout::nodo_en_el_punto(&proyecto, [1_000.0, 1_000.0], None),
        Some(encima)
    );
}

/// Con dos tarjetas solapadas, el clic izquierdo y el derecho eligen la misma.
#[test]
fn con_tarjetas_solapadas_los_dos_clics_eligen_la_misma() {
    let (mut app, ctx, a, b) = super::lienzo_preparado();
    let pos_de_a = app.mapa.proyecto.nodes[&a].pos;
    if let Some(nodo) = app.mapa.proyecto.nodes.get_mut(&b) {
        nodo.pos = pos_de_a;
    }
    app.lienzo_mut().invalidar_indice_espacial();
    let punto = super::centro_en_pantalla(&app, a);
    app.mapa.nodo_seleccionado = None;

    super::fotograma_del_lienzo(&mut app, &ctx, vec![egui::Event::PointerMoved(punto)]);
    super::fotograma_del_lienzo(&mut app, &ctx, Vec::new());
    super::fotograma_del_lienzo(&mut app, &ctx, vec![boton_primario(punto, true)]);
    super::fotograma_del_lienzo(&mut app, &ctx, vec![boton_primario(punto, false)]);
    let con_el_izquierdo = app.mapa.nodo_seleccionado;
    assert!(
        con_el_izquierdo.is_some(),
        "calibración: el clic izquierdo elige una"
    );

    super::clic_derecho(&mut app, &ctx, punto, punto);
    let con_el_derecho = app
        .lienzo
        .vista
        .menu_contextual
        .as_ref()
        .map(|menu| menu.nodo);
    assert_eq!(
        con_el_derecho, con_el_izquierdo,
        "el clic derecho abrió el menú de otra tarjeta"
    );
}

/// Un fotograma del lienzo con los eventos dados; devuelve lo pintado.
fn formas_del_lienzo(
    app: &mut AplicacionMapaMental,
    ctx: &egui::Context,
) -> Vec<egui::epaint::ClippedShape> {
    let entrada = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            super::PANTALLA_DE_PRUEBA_DE_ATAJOS,
        )),
        ..Default::default()
    };
    let mut salida = ctx.run_ui(entrada, |ui| crate::ui::canvas::dibujar_lienzo(app, ui));
    salida.textures_delta.clear();
    salida.shapes
}

/// El rectángulo en pantalla del texto pintado que termina en `final_del_texto`.
fn caja_del_texto(
    formas: &[egui::epaint::ClippedShape],
    final_del_texto: &str,
) -> Option<egui::Rect> {
    fn buscar(forma: &egui::Shape, final_del_texto: &str) -> Option<egui::Rect> {
        match forma {
            egui::Shape::Text(texto) if texto.galley.text().ends_with(final_del_texto) => {
                Some(texto.galley.rect.translate(texto.pos.to_vec2()))
            }
            egui::Shape::Vec(formas) => formas.iter().find_map(|f| buscar(f, final_del_texto)),
            _ => None,
        }
    }
    formas
        .iter()
        .find_map(|f| buscar(&f.shape, final_del_texto))
}

/// Títulos largos de los que se salían de la tarjeta: minúsculas, letra ancha, mayúsculas
/// anchas separadas, mayúsculas corrientes, chino y ruso.
fn titulos_largos() -> Vec<String> {
    vec![
        "Un título muy largo ".repeat(6).trim_end().to_string(),
        "W".repeat(119),
        "MMMMMMMMMM ".repeat(11).trim_end().to_string(),
        "ABCDEFGHJK".repeat(24),
        "思维导图中的一个很长的标题".repeat(5),
        "Очень длинный заголовок узла карты, который занимает несколько строк в карточке и не должен из неё выходить"
            .to_string(),
    ]
}

/// Un título largo cabe dentro de su tarjeta, en un nodo normal y en la raíz, que lleva la
/// letra mayor, sea de minúsculas, de letra ancha o en chino.
#[test]
fn un_titulo_largo_cabe_en_su_tarjeta() {
    let (mut app, ctx, a, _b) = super::lienzo_preparado();
    let raiz = app.mapa.proyecto.root_id;
    app.lienzo.vista.zoom = 1.0;
    for largo in titulos_largos() {
        for id in [a, raiz] {
            if let Some(nodo) = app.mapa.proyecto.nodes.get_mut(&id) {
                nodo.title = largo.clone();
            }
            app.lienzo_mut().invalidar_indice_espacial();

            let formas = formas_del_lienzo(&mut app, &ctx);
            let texto = caja_del_texto(&formas, &largo).expect("se pinta el título largo");
            let (ancho, alto) = crate::layout::estimar_tamano_del_nodo(&largo, 0, id == raiz);
            let tarjeta = egui::Rect::from_center_size(
                super::centro_en_pantalla(&app, id),
                egui::vec2(ancho, alto) * app.lienzo.vista.zoom,
            );
            assert!(
                tarjeta.expand(0.5).contains_rect(texto),
                "«{largo}» se sale de la tarjeta (raíz: {}): tarjeta {tarjeta:?}, texto {texto:?}",
                id == raiz
            );
            if let Some(nodo) = app.mapa.proyecto.nodes.get_mut(&id) {
                nodo.title = "Corto".to_string();
            }
        }
    }
}

/// La estimación reserva a la derecha del título lo que ocupan los indicadores cuando la
/// tarjeta lleva todos los posibles.
#[test]
fn la_estimacion_reserva_el_hueco_de_todos_los_indicadores() {
    use crate::model::{EstadoRevision, PrioridadNodo};
    let mut como_mucho = 0;
    for prioridad in [
        PrioridadNodo::Baja,
        PrioridadNodo::Media,
        PrioridadNodo::Alta,
        PrioridadNodo::Critica,
    ] {
        for revision in [
            EstadoRevision::GeneradoPorIA,
            EstadoRevision::PendienteRevision,
            EstadoRevision::AprobadoPorHumano,
            EstadoRevision::RequiereCorreccion,
        ] {
            como_mucho = como_mucho
                .max(crate::ui::canvas::calcular_indicadores_del_nodo(prioridad, revision).len());
        }
    }
    assert_eq!(
        crate::ui::canvas::reserva_horizontal_de_indicadores(como_mucho, 1.0),
        crate::layout::RESERVA_MAXIMA_DE_INDICADORES
    );
}
