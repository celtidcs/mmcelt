//! Cobertura de pruebas: la visión paso a paso, desde la regla del vecindario hasta lo que hace
//! el clic en el lienzo con el modo encendido.

use crate::aplicacion::AplicacionMapaMental;
use crate::model::{
    desplegados_por_el_foco, linea_de_la_jerarquia_nitida, nodos_ocultos_por_plegado_salvo,
    vecindario_paso_a_paso, Proyecto, TipoRelacion,
};
use crate::ui::paso_a_paso;
use std::collections::HashSet;
use uuid::Uuid;

/// Mapa de prueba con dos niveles bajo la raíz y tres conexiones cruzadas.
///
/// raíz → A, B, C; A → A1, A2; A1 → A11; B → B1; C → C1.
/// Cruzadas: A → B1 (sale de A), C1 → A (llega a A) y B → C1 (no toca a A).
struct MapaDePrueba {
    proyecto: Proyecto,
    raiz: Uuid,
    a: Uuid,
    b: Uuid,
    c: Uuid,
    a1: Uuid,
    a2: Uuid,
    a11: Uuid,
    b1: Uuid,
    c1: Uuid,
}

fn mapa_de_prueba() -> MapaDePrueba {
    let mut proyecto = Proyecto::nuevo_vacio("Raíz");
    let raiz = proyecto.root_id;
    let a = proyecto.anadir_hijo(raiz, "A");
    let b = proyecto.anadir_hijo(raiz, "B");
    let c = proyecto.anadir_hijo(raiz, "C");
    let a1 = proyecto.anadir_hijo(a, "A1");
    let a2 = proyecto.anadir_hijo(a, "A2");
    let a11 = proyecto.anadir_hijo(a1, "A11");
    let b1 = proyecto.anadir_hijo(b, "B1");
    let c1 = proyecto.anadir_hijo(c, "C1");
    for (from, to) in [(a, b1), (c1, a), (b, c1)] {
        proyecto
            .anadir_conexion_cruzada(from, to, "", TipoRelacion::default())
            .expect("conexión de prueba");
    }
    MapaDePrueba {
        proyecto,
        raiz,
        a,
        b,
        c,
        a1,
        a2,
        a11,
        b1,
        c1,
    }
}

fn conjunto(ids: &[Uuid]) -> HashSet<Uuid> {
    ids.iter().copied().collect()
}

/// El vecindario es el foco, su padre, sus hermanos, sus hijos y los extremos de sus propias
/// conexiones cruzadas, en los dos sentidos; ni el nieto ni las cruzadas de los demás.
#[test]
fn el_vecindario_es_el_foco_su_familia_cercana_y_sus_cruzadas() {
    let m = mapa_de_prueba();
    assert_eq!(
        vecindario_paso_a_paso(&m.proyecto, m.a),
        conjunto(&[m.a, m.raiz, m.b, m.c, m.a1, m.a2, m.b1, m.c1]),
        "foco en A"
    );
    // Al avanzar a A1, la raíz (el abuelo) deja de verse nítida.
    assert_eq!(
        vecindario_paso_a_paso(&m.proyecto, m.a1),
        conjunto(&[m.a1, m.a, m.a2, m.a11]),
        "foco en A1"
    );
    // B tiene su propia cruzada hacia C1, pero no la de A hacia B1 (es de A, no de B).
    assert_eq!(
        vecindario_paso_a_paso(&m.proyecto, m.b),
        conjunto(&[m.b, m.raiz, m.a, m.c, m.b1, m.c1]),
        "foco en B"
    );
    assert!(
        vecindario_paso_a_paso(&m.proyecto, Uuid::new_v4()).is_empty(),
        "un foco que no existe no deja nada nítido"
    );
}

/// El modo da por desplegados el foco y sus ancestros, sin tocar el plegado del mapa.
#[test]
fn el_foco_despliega_su_rama_sin_cambiar_el_plegado_del_mapa() {
    let mut m = mapa_de_prueba();
    for id in [m.a, m.a1] {
        if let Some(nodo) = m.proyecto.nodes.get_mut(&id) {
            nodo.collapsed = true;
        }
    }
    assert_eq!(
        desplegados_por_el_foco(&m.proyecto, m.a1),
        conjunto(&[m.a1, m.a, m.raiz])
    );
    let sin_foco = nodos_ocultos_por_plegado_salvo(&m.proyecto, &HashSet::new());
    assert_eq!(sin_foco, m.proyecto.nodos_ocultos_por_plegado());
    assert!(sin_foco.contains(&m.a1) && sin_foco.contains(&m.a11));

    let con_foco_en_a =
        nodos_ocultos_por_plegado_salvo(&m.proyecto, &desplegados_por_el_foco(&m.proyecto, m.a));
    assert!(
        !con_foco_en_a.contains(&m.a1) && !con_foco_en_a.contains(&m.a2),
        "los hijos del foco plegado se ven"
    );
    assert!(
        con_foco_en_a.contains(&m.a11),
        "A1 sigue plegado: su hijo no se ve hasta pasar por A1"
    );
    assert!(
        m.proyecto.nodes[&m.a].collapsed && m.proyecto.nodes[&m.a1].collapsed,
        "el plegado del mapa no cambia"
    );
}

/// Lienzo de prueba (raíz, A, B y A1) con la cámara colocada para verlo entero.
fn lienzo() -> (AplicacionMapaMental, egui::Context, Uuid, Uuid) {
    super::lienzo_preparado()
}

/// Un fotograma del lienzo con los eventos dados; devuelve lo pintado.
fn fotograma(
    app: &mut AplicacionMapaMental,
    ctx: &egui::Context,
    eventos: Vec<egui::Event>,
) -> Vec<egui::epaint::ClippedShape> {
    let entrada = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            super::PANTALLA_DE_PRUEBA_DE_ATAJOS,
        )),
        events: eventos,
        ..Default::default()
    };
    let mut salida = ctx.run_ui(entrada, |ui| crate::ui::canvas::dibujar_lienzo(app, ui));
    salida.textures_delta.clear();
    salida.shapes
}

fn boton(punto: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: punto,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    }
}

/// Clic izquierdo en `punto`, en los fotogramas que necesita `egui` para darlo por clic.
fn clic_izquierdo(app: &mut AplicacionMapaMental, ctx: &egui::Context, punto: egui::Pos2) {
    fotograma(app, ctx, vec![egui::Event::PointerMoved(punto)]);
    fotograma(app, ctx, Vec::new());
    fotograma(app, ctx, vec![boton(punto, true)]);
    fotograma(app, ctx, vec![boton(punto, false)]);
}

/// Un punto del lienzo de prueba sin ninguna tarjeta, con la cámara en cualquier tarjeta.
const PUNTO_DEL_FONDO: egui::Pos2 = egui::pos2(30.0, 1370.0);

/// Con el modo encendido, pulsar una tarjeta la elige como foco y centra la cámara en ella, sin
/// abrir su título; pulsar el fondo quita el foco.
///
/// Que la selección siga al foco lo comprueba `con_el_modo_la_seleccion_sigue_al_foco`.
#[test]
fn con_el_modo_el_clic_recorre_y_no_abre_el_titulo() {
    let (mut app, ctx, a, b) = lienzo();
    app.mapa.nodo_seleccionado = Some(b);
    paso_a_paso::activar(&mut app, true);

    let punto = super::centro_en_pantalla(&app, a);
    clic_izquierdo(&mut app, &ctx, punto);

    assert_eq!(
        app.lienzo.vista.foco_paso_a_paso,
        Some(a),
        "el clic no dio el foco"
    );
    let pos = app.mapa.proyecto.nodes[&a].pos;
    assert_eq!(
        app.lienzo.vista.desplazamiento,
        -egui::vec2(pos[0], pos[1]),
        "la cámara no se centró en el foco"
    );
    assert!(
        app.lienzo_mut().edicion().nodo.is_none(),
        "el clic abrió el título"
    );

    clic_izquierdo(&mut app, &ctx, PUNTO_DEL_FONDO);
    assert_eq!(
        app.lienzo.vista.foco_paso_a_paso, None,
        "el fondo no quitó el foco"
    );
    assert!(
        paso_a_paso::esta_activo(&app),
        "quitar el foco apagó el modo"
    );
}

/// Con el modo apagado, el clic sigue seleccionando como siempre y no da foco.
#[test]
fn sin_el_modo_el_clic_selecciona_como_siempre() {
    let (mut app, ctx, a, b) = lienzo();
    app.mapa.nodo_seleccionado = Some(b);
    let punto = super::centro_en_pantalla(&app, a);
    clic_izquierdo(&mut app, &ctx, punto);
    assert_eq!(app.mapa.nodo_seleccionado, Some(a));
    assert_eq!(app.lienzo.vista.foco_paso_a_paso, None);
}

/// Con el modo encendido, arrastrar una tarjeta no la mueve.
#[test]
fn con_el_modo_las_tarjetas_no_se_arrastran() {
    let (mut app, ctx, a, _b) = lienzo();
    paso_a_paso::activar(&mut app, true);
    let antes = app.mapa.proyecto.nodes[&a].pos;
    let punto = super::centro_en_pantalla(&app, a);
    let destino = punto + egui::vec2(150.0, 120.0);
    fotograma(&mut app, &ctx, vec![egui::Event::PointerMoved(punto)]);
    fotograma(&mut app, &ctx, Vec::new());
    fotograma(&mut app, &ctx, vec![boton(punto, true)]);
    fotograma(&mut app, &ctx, vec![egui::Event::PointerMoved(destino)]);
    fotograma(&mut app, &ctx, vec![boton(destino, false)]);
    assert_eq!(
        app.mapa.proyecto.nodes[&a].pos, antes,
        "la tarjeta se movió"
    );
}

/// Esc quita el foco, y con él la selección que lo sigue, y deja el modo encendido.
#[test]
fn esc_quita_el_foco() {
    let (mut app, ctx, a, _b) = lienzo();
    paso_a_paso::activar(&mut app, true);
    paso_a_paso::enfocar(&mut app, a);
    assert_eq!(app.lienzo.vista.foco_paso_a_paso, Some(a));
    super::fotograma_con_teclas(
        &mut app,
        &ctx,
        vec![super::pulsacion(egui::Key::Escape, egui::Modifiers::NONE)],
        egui::Modifiers::NONE,
    );
    assert_eq!(app.lienzo.vista.foco_paso_a_paso, None);
    assert_eq!(
        app.mapa.nodo_seleccionado, None,
        "Esc dejó la selección del foco"
    );
    assert!(paso_a_paso::esta_activo(&app));
}

/// Apagar el modo, borrar la tarjeta del foco o abrir otro mapa quitan el foco.
#[test]
fn apagar_el_modo_borrar_el_foco_o_abrir_otro_mapa_lo_quitan() {
    let (mut app, _ctx, a, b) = lienzo();
    paso_a_paso::activar(&mut app, true);
    paso_a_paso::enfocar(&mut app, a);
    paso_a_paso::activar(&mut app, false);
    assert_eq!(app.lienzo.vista.foco_paso_a_paso, None, "apagar el modo");

    paso_a_paso::activar(&mut app, true);
    paso_a_paso::enfocar(&mut app, b);
    app.mapa.proyecto.eliminar_nodo(b);
    assert_eq!(paso_a_paso::foco_vigente(&mut app), None, "borrar el foco");
    assert_eq!(app.lienzo.vista.foco_paso_a_paso, None, "borrar el foco");

    paso_a_paso::enfocar(&mut app, a);
    app.sustituir_el_mapa_abierto(Proyecto::nuevo_vacio("Otro"), None, "Abierto");
    assert_eq!(app.lienzo.vista.foco_paso_a_paso, None, "abrir otro mapa");
}

/// El modo arranca apagado en cada sesión.
#[test]
fn el_modo_arranca_apagado() {
    let (app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    assert!(!paso_a_paso::esta_activo(&app));
    assert_eq!(app.lienzo.vista.foco_paso_a_paso, None);
}

/// Opacidad del título de la tarjeta `titulo`: la mayor de los vértices de sus letras, que es
/// donde `egui` deja el color al atenuar. La tarjeta pinta su título detrás del emoji del
/// estado y un espacio.
fn alfa_del_texto(formas: &[egui::epaint::ClippedShape], titulo: &str) -> Option<u8> {
    fn buscar(forma: &egui::Shape, titulo: &str) -> Option<u8> {
        match forma {
            egui::Shape::Text(t)
                if t.galley
                    .text()
                    .trim()
                    .split_once(' ')
                    .map(|(_, resto)| resto)
                    == Some(titulo) =>
            {
                t.galley
                    .rows
                    .iter()
                    .flat_map(|fila| fila.row.visuals.mesh.vertices.iter())
                    .map(|vertice| vertice.color.a())
                    .max()
            }
            egui::Shape::Vec(formas) => formas.iter().find_map(|f| buscar(f, titulo)),
            _ => None,
        }
    }
    formas.iter().find_map(|f| buscar(&f.shape, titulo))
}

/// Con foco, lo de fuera del vecindario se pinta atenuado y lo de dentro, nítido.
#[test]
fn con_foco_lo_de_fuera_se_atenua() {
    let (mut app, ctx, a, _b) = lienzo();
    let a1 = app.mapa.proyecto.nodes[&a].children[0];
    paso_a_paso::activar(&mut app, true);
    let sin_foco = fotograma(&mut app, &ctx, Vec::new());
    let opaco = alfa_del_texto(&sin_foco, "B").expect("se pinta B");
    assert_eq!(
        alfa_del_texto(&sin_foco, "A1"),
        Some(opaco),
        "sin foco, todo igual"
    );

    // Con el foco en A1, su tío B queda fuera; A1 y su padre A, dentro.
    paso_a_paso::enfocar(&mut app, a1);
    let con_foco = fotograma(&mut app, &ctx, Vec::new());
    assert_eq!(
        alfa_del_texto(&con_foco, "A1"),
        Some(opaco),
        "el foco se atenuó"
    );
    assert_eq!(
        alfa_del_texto(&con_foco, "A"),
        Some(opaco),
        "el padre se atenuó"
    );
    let atenuado = alfa_del_texto(&con_foco, "B").expect("se pinta B");
    assert!(
        atenuado < opaco,
        "B, fuera del vecindario, no se atenuó: {atenuado}"
    );
}

/// Pasar por una tarjeta plegada la despliega solo mientras se mira, sin cambiar el mapa.
#[test]
fn pasar_por_una_tarjeta_plegada_la_despliega_solo_mientras_se_mira() {
    let (mut app, ctx, a, _b) = lienzo();
    if let Some(nodo) = app.mapa.proyecto.nodes.get_mut(&a) {
        nodo.collapsed = true;
    }
    let revision = app.mapa.proyecto.revision();
    let se_ve_a1 = |formas: &[egui::epaint::ClippedShape]| alfa_del_texto(formas, "A1").is_some();
    paso_a_paso::activar(&mut app, true);
    assert!(
        !se_ve_a1(&fotograma(&mut app, &ctx, Vec::new())),
        "A1 se ve plegado"
    );

    paso_a_paso::enfocar(&mut app, a);
    assert!(
        se_ve_a1(&fotograma(&mut app, &ctx, Vec::new())),
        "el foco no se desplegó"
    );
    assert!(
        app.mapa.proyecto.nodes[&a].collapsed,
        "el modo cambió el plegado del mapa"
    );
    assert_eq!(
        app.mapa.proyecto.revision(),
        revision,
        "el modo modificó el mapa"
    );

    paso_a_paso::quitar_el_foco(&mut app);
    assert!(
        !se_ve_a1(&fotograma(&mut app, &ctx, Vec::new())),
        "al salir no se volvió a plegar"
    );
}

/// Con el mapa bloqueado por un agente se puede recorrer: el modo no edita.
#[test]
fn con_el_mapa_bloqueado_se_puede_recorrer() {
    let (mut app, ctx, a, _b) = lienzo();
    let raiz = super::carpeta_temporal_contexto("t4-paso-a-paso-bloqueado");
    app.agentes
        .bloqueo
        .bloquear(&app.mapa.proyecto, &raiz, None);
    paso_a_paso::activar(&mut app, true);
    let punto = super::centro_en_pantalla(&app, a);
    clic_izquierdo(&mut app, &ctx, punto);
    assert_eq!(app.lienzo.vista.foco_paso_a_paso, Some(a));
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// La opción del menú «Ver y Diseño» enciende y apaga el modo.
#[test]
fn la_opcion_del_menu_enciende_y_apaga_el_modo() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let rotulo = crate::textos::Texto::VerVisionPasoAPaso.en(app.idioma());
    let menu = |app: &mut AplicacionMapaMental, ui: &mut egui::Ui| {
        crate::ui::toolbar::menu_ver_y_diseno(app, ui);
    };
    assert!(crate::arnes_interfaz::hacer_clic_en_texto(
        &mut app, menu, rotulo
    ));
    assert!(
        paso_a_paso::esta_activo(&app),
        "la opción no encendió el modo"
    );
    assert!(crate::arnes_interfaz::hacer_clic_en_texto(
        &mut app, menu, rotulo
    ));
    assert!(
        !paso_a_paso::esta_activo(&app),
        "la opción no apagó el modo"
    );
}

/// La barra de estado avisa mientras el modo está encendido, y solo entonces.
#[test]
fn la_barra_de_estado_avisa_del_modo() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let aviso = crate::textos::Texto::BarraVisionPasoAPasoActiva.en(app.idioma());
    let barra = |app: &mut AplicacionMapaMental| {
        crate::arnes_interfaz::textos_de(app, |app, ui| app.dibujar_barra_de_estado(ui))
    };
    assert!(
        !barra(&mut app).iter().any(|t| t == aviso),
        "aviso con el modo apagado"
    );
    paso_a_paso::activar(&mut app, true);
    assert!(
        barra(&mut app).iter().any(|t| t == aviso),
        "sin aviso con el modo encendido"
    );
}

/// Opacidades de las curvas pintadas en un fotograma: las ramas y las conexiones cruzadas.
fn alfas_de_las_curvas(formas: &[egui::epaint::ClippedShape]) -> Vec<u8> {
    fn buscar(forma: &egui::Shape, alfas: &mut Vec<u8>) {
        match forma {
            egui::Shape::CubicBezier(curva) => {
                if let egui::epaint::ColorMode::Solid(color) = curva.stroke.color {
                    alfas.push(color.a());
                }
            }
            egui::Shape::Vec(formas) => formas.iter().for_each(|f| buscar(f, alfas)),
            _ => {}
        }
    }
    let mut alfas = Vec::new();
    formas.iter().for_each(|f| buscar(&f.shape, &mut alfas));
    alfas
}

/// Con el foco en `foco`, cuenta las curvas que se pintan nítidas y las que se pintan
/// atenuadas, tomando como nítida la opacidad de las curvas del mismo mapa sin foco.
fn curvas_nitidas_y_atenuadas(
    app: &mut AplicacionMapaMental,
    ctx: &egui::Context,
    foco: Uuid,
) -> (usize, usize) {
    let sin_foco = alfas_de_las_curvas(&fotograma(app, ctx, Vec::new()));
    let opaca = sin_foco.iter().copied().max().unwrap_or_default();
    paso_a_paso::enfocar(app, foco);
    let con_foco = alfas_de_las_curvas(&fotograma(app, ctx, Vec::new()));
    assert_eq!(
        con_foco.len(),
        sin_foco.len(),
        "el foco cambió las curvas pintadas"
    );
    let nitidas = con_foco.iter().filter(|alfa| **alfa == opaca).count();
    (nitidas, con_foco.len() - nitidas)
}

/// Una rama se ve nítida solo si sus dos extremos lo son, y una conexión cruzada, solo si
/// sale del foco o llega a él.
///
/// Con el foco en A1 se ven nítidos A1 y su padre A: de las ramas, solo A–A1 queda nítida, y
/// raíz–A y raíz–B, atenuadas aunque A sea nítida. De las cruzadas, B → A1 llega al foco y se
/// ve nítida; raíz → B no lo toca y se atenúa.
#[test]
fn con_foco_solo_se_ven_nitidas_las_lineas_del_vecindario() {
    let (mut app, ctx, a, b) = lienzo();
    let a1 = app.mapa.proyecto.nodes[&a].children[0];
    paso_a_paso::activar(&mut app, true);
    assert_eq!(
        curvas_nitidas_y_atenuadas(&mut app, &ctx, a1),
        (1, 2),
        "ramas con el foco en A1"
    );

    let raiz = app.mapa.proyecto.root_id;
    for (from, to) in [(b, a1), (raiz, b)] {
        app.mapa
            .proyecto
            .anadir_conexion_cruzada(from, to, "", TipoRelacion::default())
            .expect("conexión de prueba");
    }
    paso_a_paso::quitar_el_foco(&mut app);
    assert_eq!(
        curvas_nitidas_y_atenuadas(&mut app, &ctx, a1),
        (2, 3),
        "ramas y cruzadas con el foco en A1"
    );
}

/// Si al pasar el cursor por la tarjeta `id` se pinta el botón «+» que cuelga un hijo.
fn se_pinta_el_boton_de_anadir(
    app: &mut AplicacionMapaMental,
    ctx: &egui::Context,
    id: Uuid,
) -> bool {
    let punto = super::centro_en_pantalla(app, id);
    let formas = fotograma(app, ctx, vec![egui::Event::PointerMoved(punto)]);
    let mut textos = Vec::new();
    for forma in &formas {
        crate::arnes_interfaz::recoger_textos(&forma.shape, &mut textos);
    }
    textos.iter().any(|texto| texto == "+")
}

/// En el modo no se pinta el botón «+» de las tarjetas, que sin el modo aparece al pasar el
/// cursor por encima.
#[test]
fn con_el_modo_no_se_pinta_el_boton_de_anadir_hijo() {
    let (mut app, ctx, a, _b) = lienzo();
    assert!(
        se_pinta_el_boton_de_anadir(&mut app, &ctx, a),
        "sin el modo falta el «+»"
    );
    paso_a_paso::activar(&mut app, true);
    assert!(
        !se_pinta_el_boton_de_anadir(&mut app, &ctx, a),
        "en el modo se pinta el «+»"
    );
}

/// Pone la tarjeta `id` justo debajo del punto de pantalla `punto`, con la cámara como esté.
fn llevar_bajo_el_punto(app: &mut AplicacionMapaMental, id: Uuid, punto: egui::Pos2) {
    let ahora = super::centro_en_pantalla(app, id);
    let zoom = app.lienzo.vista.zoom;
    if let Some(nodo) = app.mapa.proyecto.nodes.get_mut(&id) {
        nodo.pos[0] += (punto.x - ahora.x) / zoom;
        nodo.pos[1] += (punto.y - ahora.y) / zoom;
    }
}

/// Enfocar centra la cámara y deja otra tarjeta bajo el puntero: un segundo clic en el mismo
/// punto, sin mover el puntero (como el segundo de un doble clic), no cambia el foco. Después
/// de mover el puntero, sí.
#[test]
fn un_segundo_clic_sin_mover_el_puntero_no_cambia_el_foco() {
    let (mut app, ctx, a, b) = lienzo();
    paso_a_paso::activar(&mut app, true);
    let punto = super::centro_en_pantalla(&app, a);
    clic_izquierdo(&mut app, &ctx, punto);
    assert_eq!(app.lienzo.vista.foco_paso_a_paso, Some(a), "primer clic");

    // La cámara se centró en A: ahora B queda debajo del puntero.
    llevar_bajo_el_punto(&mut app, b, punto);
    clic_izquierdo(&mut app, &ctx, punto);
    assert_eq!(
        app.lienzo.vista.foco_paso_a_paso,
        Some(a),
        "el segundo clic sin mover el puntero cambió el foco"
    );

    fotograma(
        &mut app,
        &ctx,
        vec![egui::Event::PointerMoved(punto + egui::vec2(200.0, 0.0))],
    );
    clic_izquierdo(&mut app, &ctx, punto);
    assert_eq!(
        app.lienzo.vista.foco_paso_a_paso,
        Some(b),
        "tras mover el puntero, el clic no enfocó"
    );
}

/// Tras enfocar una hoja, el segundo clic en el mismo punto cae en el fondo: tampoco quita el
/// foco mientras el puntero no se mueva.
#[test]
fn un_segundo_clic_en_el_fondo_sin_mover_el_puntero_no_quita_el_foco() {
    let (mut app, ctx, a, _b) = lienzo();
    let a1 = app.mapa.proyecto.nodes[&a].children[0];
    paso_a_paso::activar(&mut app, true);
    let punto = super::centro_en_pantalla(&app, a1);
    clic_izquierdo(&mut app, &ctx, punto);
    assert_eq!(app.lienzo.vista.foco_paso_a_paso, Some(a1));
    // Nada bajo el puntero tras centrar: se aparta todo lo que pudiera caer allí.
    let lejos = egui::pos2(-5000.0, -5000.0);
    for id in app.mapa.proyecto.nodes.keys().copied().collect::<Vec<_>>() {
        if super::centro_en_pantalla(&app, id).distance(punto) < 400.0 {
            llevar_bajo_el_punto(&mut app, id, lejos);
        }
    }
    clic_izquierdo(&mut app, &ctx, punto);
    assert_eq!(
        app.lienzo.vista.foco_paso_a_paso,
        Some(a1),
        "el segundo clic sin mover el puntero quitó el foco"
    );
}

/// Una línea de la jerarquía se ve nítida solo si sale del foco o de su padre: foco-hijo,
/// padre-foco y padre-hermano. Que sus dos extremos se vean nítidos por una cruzada del foco no
/// basta.
#[test]
fn una_linea_de_la_jerarquia_solo_es_nitida_si_sale_del_foco_o_de_su_padre() {
    let mut m = mapa_de_prueba();
    let a111 = m.proyecto.anadir_hijo(m.a11, "A111");
    for (from, to) in [(m.a1, a111), (m.a1, m.raiz)] {
        m.proyecto
            .anadir_conexion_cruzada(from, to, "", TipoRelacion::default())
            .expect("conexión de prueba");
    }
    let nitida = |padre: Uuid| linea_de_la_jerarquia_nitida(&m.proyecto, m.a1, padre);
    assert!(nitida(m.a1), "foco → hijo (A1 → A11)");
    assert!(
        nitida(m.a),
        "padre → foco y padre → hermano (A → A1, A → A2)"
    );
    assert!(
        !nitida(m.a11),
        "hijo → nieto (A11 → A111), aunque A111 sea nítido"
    );
    assert!(
        !nitida(m.raiz),
        "abuelo → padre (raíz → A), aunque la raíz sea nítida"
    );
    assert!(
        !linea_de_la_jerarquia_nitida(&m.proyecto, Uuid::new_v4(), m.a),
        "un foco que no existe no deja ninguna línea nítida"
    );
}

/// En el lienzo, con el foco en A1 y una cruzada de A1 a la raíz (su abuelo), la rama raíz → A
/// se atenúa aunque sus dos extremos se vean nítidos; A → A1 y la cruzada, nítidas.
#[test]
fn con_una_cruzada_al_abuelo_la_rama_del_abuelo_se_atenua() {
    let (mut app, ctx, a, _b) = lienzo();
    let a1 = app.mapa.proyecto.nodes[&a].children[0];
    let raiz = app.mapa.proyecto.root_id;
    app.mapa
        .proyecto
        .anadir_conexion_cruzada(a1, raiz, "", TipoRelacion::default())
        .expect("conexión de prueba");
    paso_a_paso::activar(&mut app, true);
    assert_eq!(
        curvas_nitidas_y_atenuadas(&mut app, &ctx, a1),
        (2, 2),
        "nítidas A → A1 y la cruzada; atenuadas raíz → A y raíz → B"
    );
}

/// Pulsa `tecla` sin modificadores en un fotograma completo de la aplicación.
fn pulsar(app: &mut AplicacionMapaMental, ctx: &egui::Context, tecla: egui::Key) {
    super::fotograma_con_teclas(
        app,
        ctx,
        vec![super::pulsacion(tecla, egui::Modifiers::NONE)],
        egui::Modifiers::NONE,
    );
}

/// Con el modo encendido, el teclado no edita: Tab, Insert, Intro, Supr y Retroceso no crean ni
/// borran tarjetas, y Espacio y F2 no abren el título.
#[test]
fn con_el_modo_el_teclado_no_edita() {
    let (mut app, ctx, a, _b) = lienzo();
    paso_a_paso::activar(&mut app, true);
    paso_a_paso::enfocar(&mut app, a);
    app.mapa.nodo_seleccionado = Some(a);
    let antes = app.mapa.proyecto.nodes.len();
    for tecla in [
        egui::Key::Tab,
        egui::Key::Insert,
        egui::Key::Enter,
        egui::Key::Delete,
        egui::Key::Backspace,
    ] {
        pulsar(&mut app, &ctx, tecla);
        assert_eq!(
            app.mapa.proyecto.nodes.len(),
            antes,
            "{tecla:?} cambió las tarjetas"
        );
    }
    for tecla in [egui::Key::Space, egui::Key::F2] {
        pulsar(&mut app, &ctx, tecla);
        assert!(
            app.lienzo_mut().edicion().nodo.is_none(),
            "{tecla:?} abrió el título"
        );
    }
}

/// Encender el modo con un título en edición lo cierra, dando por bueno lo escrito.
#[test]
fn encender_el_modo_cierra_el_titulo_en_edicion() {
    let (mut app, _ctx, a, _b) = lienzo();
    app.mapa.nodo_seleccionado = Some(a);
    app.abrir_el_titulo_en_edicion();
    assert_eq!(
        app.lienzo_mut().edicion().nodo,
        Some(a),
        "no se abrió el título"
    );
    paso_a_paso::activar(&mut app, true);
    assert!(
        app.lienzo_mut().edicion().nodo.is_none(),
        "el título siguió abierto con el modo encendido"
    );
}

/// Con el modo encendido, el doble clic sobre una tarjeta no abre su título.
#[test]
fn con_el_modo_el_doble_clic_no_abre_el_titulo() {
    let (mut app, ctx, a, _b) = lienzo();
    paso_a_paso::activar(&mut app, true);
    let punto = super::centro_en_pantalla(&app, a);
    fotograma(&mut app, &ctx, vec![egui::Event::PointerMoved(punto)]);
    fotograma(&mut app, &ctx, Vec::new());
    fotograma(
        &mut app,
        &ctx,
        vec![boton(punto, true), boton(punto, false)],
    );
    fotograma(
        &mut app,
        &ctx,
        vec![boton(punto, true), boton(punto, false)],
    );
    fotograma(&mut app, &ctx, Vec::new());
    assert!(
        app.lienzo_mut().edicion().nodo.is_none(),
        "el doble clic abrió el título"
    );
}

/// Con el modo encendido, la selección sigue al foco: enfocar selecciona y quitar el foco
/// deselecciona.
#[test]
fn con_el_modo_la_seleccion_sigue_al_foco() {
    let (mut app, ctx, a, b) = lienzo();
    app.mapa.nodo_seleccionado = Some(b);
    paso_a_paso::activar(&mut app, true);
    let sobre_a = super::centro_en_pantalla(&app, a);
    clic_izquierdo(&mut app, &ctx, sobre_a);
    assert_eq!(app.lienzo.vista.foco_paso_a_paso, Some(a));
    assert_eq!(
        app.mapa.nodo_seleccionado,
        Some(a),
        "la selección no siguió al foco"
    );
    fotograma(
        &mut app,
        &ctx,
        vec![egui::Event::PointerMoved(PUNTO_DEL_FONDO)],
    );
    clic_izquierdo(&mut app, &ctx, PUNTO_DEL_FONDO);
    assert_eq!(app.lienzo.vista.foco_paso_a_paso, None);
    assert_eq!(
        app.mapa.nodo_seleccionado, None,
        "quitar el foco dejó la selección"
    );
}

/// Con el modo encendido, elegir un resultado de la búsqueda del panel lo enfoca.
#[test]
fn con_el_modo_la_busqueda_enfoca_lo_elegido() {
    let (mut app, _ctx, a, _b) = lienzo();
    let a1 = app.mapa.proyecto.nodes[&a].children[0];
    paso_a_paso::activar(&mut app, true);
    // Se busca «1» y no «A1»: el campo de búsqueda también muestra lo escrito, y el clic iría
    // a él en vez de al resultado. Solo A1 lleva un 1 en el título.
    app.presentacion_mut().filtro_de_busqueda().texto = "1".to_string();
    assert!(crate::arnes_interfaz::hacer_clic_en_texto(
        &mut app,
        crate::ui::sidebar::dibujar_buscador_de_nodos,
        "A1"
    ));
    assert_eq!(
        app.lienzo.vista.foco_paso_a_paso,
        Some(a1),
        "la búsqueda no enfocó"
    );
    assert_eq!(app.mapa.nodo_seleccionado, Some(a1));
}

/// Con el modo encendido, el clic derecho sobre una tarjeta la enfoca y no abre el menú.
#[test]
fn con_el_modo_el_clic_derecho_enfoca_y_no_abre_el_menu() {
    let (mut app, ctx, a, _b) = lienzo();
    paso_a_paso::activar(&mut app, true);
    let sobre_a = super::centro_en_pantalla(&app, a);
    super::clic_derecho(&mut app, &ctx, sobre_a, sobre_a);
    assert_eq!(
        app.lienzo.vista.foco_paso_a_paso,
        Some(a),
        "el clic derecho no enfocó"
    );
    assert!(
        app.lienzo.vista.menu_contextual.is_none(),
        "el clic derecho abrió el menú contextual"
    );
}

/// Con el mapa bloqueado por un agente, el clic derecho del modo también enfoca: el modo solo
/// mira, y el menú contextual sigue sin abrirse.
#[test]
fn con_el_mapa_bloqueado_el_clic_derecho_del_modo_tambien_enfoca() {
    let (mut app, ctx, a, _b) = lienzo();
    let raiz = super::carpeta_temporal_contexto("t4-paso-a-paso-clic-derecho-bloqueado");
    app.agentes
        .bloqueo
        .bloquear(&app.mapa.proyecto, &raiz, None);
    paso_a_paso::activar(&mut app, true);
    let sobre_a = super::centro_en_pantalla(&app, a);
    super::clic_derecho(&mut app, &ctx, sobre_a, sobre_a);
    let foco = app.lienzo.vista.foco_paso_a_paso;
    let menu_abierto = app.lienzo.vista.menu_contextual.is_some();
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
    assert_eq!(
        foco,
        Some(a),
        "con el mapa bloqueado el clic derecho no enfocó"
    );
    assert!(
        !menu_abierto,
        "con el mapa bloqueado se abrió el menú contextual"
    );
}

/// Enfocar una tarjeta es mirarla, como seleccionarla fuera del modo: si era nueva de la IA
/// pierde el resalte, y eso queda pendiente de guardar.
#[test]
fn enfocar_una_tarjeta_nueva_de_la_ia_le_quita_el_resalte() {
    let (mut app, _ctx, a, _b) = lienzo();
    app.mapa
        .proyecto
        .nodes
        .get_mut(&a)
        .expect("A en el mapa")
        .nuevo_de_la_ia = true;
    assert!(
        !app.mapa.hay_vistos_sin_guardar(),
        "el mapa de prueba ya tenía vistos"
    );
    paso_a_paso::activar(&mut app, true);
    paso_a_paso::enfocar(&mut app, a);
    assert!(
        !app.mapa.proyecto.nodes[&a].nuevo_de_la_ia,
        "la tarjeta enfocada sigue resaltada como nueva de la IA"
    );
    assert!(
        app.mapa.hay_vistos_sin_guardar(),
        "quitar el resalte no quedó pendiente de guardar"
    );
}

/// Un clic que no cae en una tarjeta ni en el fondo, lejos del clic que enfocó, olvida dónde
/// cayó aquel; cerca de él, o sin saber dónde está el puntero, no cambia nada.
#[test]
fn un_clic_lejos_del_que_enfoco_olvida_donde_cayo() {
    let previo = Some(egui::pos2(100.0, 100.0));
    let lejos = Some(egui::pos2(200.0, 100.0));
    let cerca = Some(egui::pos2(101.0, 100.0));
    assert_eq!(
        paso_a_paso::efecto_del_clic(None, false, lejos, previo, 6.0),
        paso_a_paso::EfectoDelClic::OlvidarElEnfoque
    );
    assert_eq!(
        paso_a_paso::efecto_del_clic(None, false, cerca, previo, 6.0),
        paso_a_paso::EfectoDelClic::Nada
    );
    assert_eq!(
        paso_a_paso::efecto_del_clic(None, false, None, previo, 6.0),
        paso_a_paso::EfectoDelClic::Nada
    );
    assert_eq!(
        paso_a_paso::efecto_del_clic(None, false, lejos, None, 6.0),
        paso_a_paso::EfectoDelClic::Nada
    );
}

/// Rectángulos pintados sin relleno y con borde del color `color`: el anillo del foco.
fn anillos_de_color(formas: &[egui::epaint::ClippedShape], color: egui::Color32) -> usize {
    fn contar(forma: &egui::Shape, color: egui::Color32) -> usize {
        match forma {
            egui::Shape::Rect(r)
                if r.fill == egui::Color32::TRANSPARENT && r.stroke.color == color =>
            {
                1
            }
            egui::Shape::Vec(formas) => formas.iter().map(|f| contar(f, color)).sum(),
            _ => 0,
        }
    }
    formas.iter().map(|f| contar(&f.shape, color)).sum()
}

/// El foco se pinta con un anillo propio, del color de acento del tema; sin foco no hay anillo.
#[test]
fn el_foco_se_pinta_con_su_anillo() {
    let (mut app, ctx, a, _b) = lienzo();
    let acento = app.presentacion().tema().acento;
    paso_a_paso::activar(&mut app, true);
    assert_eq!(
        anillos_de_color(&fotograma(&mut app, &ctx, Vec::new()), acento),
        0,
        "sin foco hay anillo"
    );
    paso_a_paso::enfocar(&mut app, a);
    assert_eq!(
        anillos_de_color(&fotograma(&mut app, &ctx, Vec::new()), acento),
        1,
        "el foco no tiene su anillo"
    );
}

/// Opacidad del relleno de la tarjeta que pinta su título `titulo`: la del rectángulo con
/// relleno que contiene el texto.
fn alfa_del_fondo(formas: &[egui::epaint::ClippedShape], titulo: &str) -> Option<u8> {
    let mut rectangulos = Vec::new();
    let mut texto = None;
    fn recorrer(
        forma: &egui::Shape,
        titulo: &str,
        rectangulos: &mut Vec<(egui::Rect, u8)>,
        texto: &mut Option<egui::Pos2>,
    ) {
        match forma {
            egui::Shape::Rect(r) if r.fill != egui::Color32::TRANSPARENT => {
                rectangulos.push((r.rect, r.fill.a()));
            }
            egui::Shape::Text(t)
                if t.galley.text().trim().split_once(' ').map(|(_, r)| r) == Some(titulo) =>
            {
                *texto = Some(t.pos);
            }
            egui::Shape::Vec(formas) => formas
                .iter()
                .for_each(|f| recorrer(f, titulo, rectangulos, texto)),
            _ => {}
        }
    }
    formas
        .iter()
        .for_each(|f| recorrer(&f.shape, titulo, &mut rectangulos, &mut texto));
    let texto = texto?;
    rectangulos
        .iter()
        .filter(|(caja, _)| caja.contains(texto))
        .map(|(_, alfa)| *alfa)
        .min()
}

/// Con el foco en A1, el título del abuelo (la raíz) y el fondo de la tarjeta del tío (B) se
/// pintan atenuados.
#[test]
fn con_foco_el_abuelo_y_el_fondo_de_lo_de_fuera_se_atenuan() {
    let (mut app, ctx, a, _b) = lienzo();
    let a1 = app.mapa.proyecto.nodes[&a].children[0];
    let titulo_de_la_raiz = app.mapa.proyecto.nodes[&app.mapa.proyecto.root_id]
        .title
        .clone();
    paso_a_paso::activar(&mut app, true);
    let sin_foco = fotograma(&mut app, &ctx, Vec::new());
    let raiz_opaca = alfa_del_texto(&sin_foco, &titulo_de_la_raiz).expect("se pinta la raíz");
    let fondo_opaco = alfa_del_fondo(&sin_foco, "B").expect("se pinta el fondo de B");
    paso_a_paso::enfocar(&mut app, a1);
    let con_foco = fotograma(&mut app, &ctx, Vec::new());
    let raiz = alfa_del_texto(&con_foco, &titulo_de_la_raiz).expect("se pinta la raíz");
    let fondo = alfa_del_fondo(&con_foco, "B").expect("se pinta el fondo de B");
    assert!(
        raiz < raiz_opaca,
        "el título del abuelo no se atenuó: {raiz}"
    );
    assert!(fondo < fondo_opaco, "el fondo de B no se atenuó: {fondo}");
}
