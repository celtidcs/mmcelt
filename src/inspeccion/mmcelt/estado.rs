//! # Lo que solo MMCelt sabe de su pantalla
//!
//! Las tarjetas del lienzo se pintan a mano y no tienen nodo de accesibilidad, así que su lista
//! se calcula desde el estado de la aplicación: dónde cae cada una con la cámara del momento, si
//! está seleccionada, plegada u oculta, si es el foco de la visión paso a paso y con qué opacidad
//! se pintó su título. A eso se añade el estado del mapa: archivo, cambios sin guardar, bloqueo
//! por un agente, idioma y mensajes. Es composición pura a partir de la aplicación y del último
//! fotograma.

use crate::aplicacion::AplicacionMapaMental;
use egui::epaint::ClippedShape;
use inspeccion_egui::{pintado, rect_a_json, redondear, CarpetaConfinada, UltimoFotograma};
use serde_json::{json, Value};
use std::collections::HashSet;
use uuid::Uuid;

/// Tolerancia, en puntos, al reconocer el recorte del lienzo por su tamaño.
///
/// El lienzo anota su tamaño en coma flotante y `egui` redondea los recortes a medio punto; un
/// punto entero de margen absorbe los dos redondeos sin confundirlo con otro panel.
const TOLERANCIA_DEL_LIENZO: f32 = 1.0;

/// Compone el estado propio de MMCelt.
pub(crate) fn componer(
    app: &AplicacionMapaMental,
    carpeta: &CarpetaConfinada,
    ultimo: &UltimoFotograma,
) -> Value {
    let vista = app.lienzo().vista();
    let area = area_del_lienzo(ultimo.formas(), vista.tamano_visible);
    let ruta = app.persistencia().ruta_actual.as_deref().map(|ruta| {
        carpeta
            .relativa(ruta)
            .unwrap_or_else(|| ruta.display().to_string())
    });
    json!({
        "mapa": {
            "titulo": app.mapa().proyecto().title,
            "ruta": ruta,
            "cambios_sin_guardar": app.hay_cambios_locales_sin_guardar(),
            // La regla del bloqueo es la única que dice si un agente tiene el mapa.
            "bloqueado_por_agente": !crate::aplicacion::AccionSobreElMapa::Editar.se_permite_en(app),
            "seleccionada": app.mapa().nodo_seleccionado().map(|id| id.to_string()),
        },
        "lienzo": {
            "rect": area.map(rect_a_json),
            "zoom": redondear(vista.zoom),
            "paso_a_paso": vista.paso_a_paso,
            "foco": foco_vigente(app).map(|id| id.to_string()),
        },
        "tarjetas": tarjetas(app, area, ultimo.formas()),
        "idioma": format!("{:?}", app.idioma()),
        "mensaje_de_estado": crate::aplicacion::mensaje_de_estado(app),
        "avisos_de_error": crate::aplicacion::avisos_de_error(app),
    })
}

/// El recorte del lienzo en el último fotograma.
///
/// El lienzo pinta con un `Painter` recortado a su propio rectángulo y anota su tamaño en
/// `VistaDelLienzo::tamano_visible`; la primera forma cuyo recorte mide eso es del lienzo.
pub(crate) fn area_del_lienzo(formas: &[ClippedShape], tamano: egui::Vec2) -> Option<egui::Rect> {
    if tamano.x <= 0.0 || tamano.y <= 0.0 {
        return None;
    }
    formas.iter().map(|forma| forma.clip_rect).find(|recorte| {
        (recorte.width() - tamano.x).abs() <= TOLERANCIA_DEL_LIENZO
            && (recorte.height() - tamano.y).abs() <= TOLERANCIA_DEL_LIENZO
    })
}

/// El foco de la visión paso a paso, solo con el modo encendido y si la tarjeta sigue existiendo.
fn foco_vigente(app: &AplicacionMapaMental) -> Option<Uuid> {
    let vista = app.lienzo().vista();
    vista
        .foco_paso_a_paso
        .filter(|id| vista.paso_a_paso && app.mapa().proyecto().nodes.contains_key(id))
}

/// Las tarjetas del mapa, en el orden de sus identificadores para que la lista sea estable.
fn tarjetas(
    app: &AplicacionMapaMental,
    area: Option<egui::Rect>,
    formas: &[ClippedShape],
) -> Vec<Value> {
    let proyecto = app.mapa().proyecto();
    let vista = app.lienzo().vista();
    let foco = foco_vigente(app);
    let (nitidas, desplegados) = match foco {
        Some(foco) => (
            crate::model::vecindario_paso_a_paso(proyecto, foco),
            crate::model::desplegados_por_el_foco(proyecto, foco),
        ),
        None => (HashSet::new(), HashSet::new()),
    };
    let ocultas = crate::model::nodos_ocultos_por_plegado_salvo(proyecto, &desplegados);
    let textos: Vec<pintado::TextoPintado> = match area {
        Some(area) => pintado::textos_pintados(formas)
            .into_iter()
            .filter(|texto| texto.recorte == area)
            .collect(),
        None => Vec::new(),
    };

    let mut ids: Vec<&Uuid> = proyecto.nodes.keys().collect();
    ids.sort();
    ids.into_iter()
        .filter_map(|id| proyecto.nodes.get(id).map(|nodo| (*id, nodo)))
        .map(|(id, nodo)| {
            let rect = area.map(|area| {
                let (ancho, alto) = crate::layout::estimar_tamano_del_nodo(
                    &nodo.title,
                    nodo.tags.len(),
                    nodo.parent_id.is_none(),
                );
                // La misma conversión de mapa a pantalla que usa el lienzo al dibujar.
                let centro = area.center()
                    + (egui::vec2(nodo.pos[0], nodo.pos[1]) + vista.desplazamiento) * vista.zoom;
                egui::Rect::from_center_size(centro, egui::vec2(ancho, alto) * vista.zoom)
            });
            let oculta = ocultas.contains(&id);
            let en_pantalla =
                !oculta && matches!((rect, area), (Some(r), Some(a)) if r.intersects(a));
            json!({
                "id": id.to_string(),
                "titulo": nodo.title,
                "padre": nodo.parent_id.map(|padre| padre.to_string()),
                "rect": rect.map(rect_a_json),
                "en_pantalla": en_pantalla,
                // La parte de la tarjeta que se ve dentro del lienzo: donde pulsaría una persona
                // si la tarjeta asoma solo en parte por un borde.
                "visible": match (rect, area) {
                    (Some(r), Some(a)) if en_pantalla => Some(rect_a_json(r.intersect(a))),
                    _ => None,
                },
                "seleccionada": app.mapa().nodo_seleccionado() == Some(id),
                "foco": foco == Some(id),
                "nitida": foco.is_none() || nitidas.contains(&id),
                "plegada": nodo.collapsed,
                "oculta": oculta,
                "opacidad_del_titulo": opacidad_del_titulo(&textos, &nodo.title).map(redondear),
            })
        })
        .collect()
}

/// La opacidad con que se pintó el título de una tarjeta, buscándolo entre los textos del lienzo.
///
/// La tarjeta pinta el emoji de su estado, un espacio y el título; se compara lo que va detrás
/// del primer espacio.
fn opacidad_del_titulo(textos: &[pintado::TextoPintado], titulo: &str) -> Option<f32> {
    textos
        .iter()
        .find(|texto| texto.texto.split_once(' ').map(|(_, resto)| resto) == Some(titulo.trim()))
        .map(|texto| texto.opacidad)
}
