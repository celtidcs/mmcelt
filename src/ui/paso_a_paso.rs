//! # Visión paso a paso en el lienzo (`ui/paso_a_paso.rs`)
//!
//! El modo con el que la persona recorre el mapa tarjeta a tarjeta.
//!
//! Se enciende y se apaga desde el menú «Ver y Diseño». Encendido, el clic izquierdo o derecho
//! sobre una tarjeta la elige como foco, y la selección la sigue; no abre su título, no la
//! arrastra, no abre el menú contextual y el teclado no edita. Elegir una tarjeta en la búsqueda
//! del panel también la enfoca. Alrededor del foco se ve nítido su vecindario
//! ([`crate::model::vecindario_paso_a_paso`]) y el resto, atenuado; el foco lleva su propio
//! anillo. Esc o un clic en el fondo quitan el foco.
//!
//! Nada de esto cambia el contenido del mapa: el foco y el modo viven en la vista del lienzo, no
//! se guardan y el modo arranca apagado en cada sesión. Por eso funciona también con el mapa
//! bloqueado por un agente, que solo deja mirar. Enfocar sí deja lo mismo que una selección: la
//! tarjeta queda vista y pierde el resalte de lo nuevo de la IA, que se guarda con el mapa.

use crate::aplicacion::AplicacionMapaMental;
use std::collections::HashSet;
use uuid::Uuid;

pub(crate) use crate::theme::OPACIDAD_FUERA_DEL_FOCO;

/// Lo que el lienzo necesita saber de la visión paso a paso para dibujar un fotograma.
pub(crate) struct FocoDelFotograma {
    /// La tarjeta elegida, si el modo está encendido y hay foco.
    pub foco: Option<Uuid>,
    /// Las tarjetas que se ven nítidas. Sin foco va vacío y todo se ve nítido.
    pub nitidas: HashSet<Uuid>,
    /// Los nodos que el modo da por desplegados aunque estén plegados en el mapa.
    pub desplegados: HashSet<Uuid>,
    /// Los nodos que no se dibujan por tener un ancestro plegado, contando lo desplegado.
    pub ocultos: HashSet<Uuid>,
}

/// Calcula, una vez por fotograma, qué se ve nítido, qué se despliega y qué queda oculto.
///
/// Con el modo apagado o sin foco, el resultado es el de siempre: nada desplegado de más y los
/// ocultos por el plegado del mapa.
pub(crate) fn foco_del_fotograma(app: &mut AplicacionMapaMental) -> FocoDelFotograma {
    let foco = foco_vigente(app);
    let proyecto = app.mapa().proyecto();
    let (nitidas, desplegados) = match foco {
        Some(foco) => (
            crate::model::vecindario_paso_a_paso(proyecto, foco),
            crate::model::desplegados_por_el_foco(proyecto, foco),
        ),
        None => (HashSet::new(), HashSet::new()),
    };
    let ocultos = crate::model::nodos_ocultos_por_plegado_salvo(proyecto, &desplegados);
    FocoDelFotograma {
        foco,
        nitidas,
        desplegados,
        ocultos,
    }
}

/// Dice si el modo está encendido.
pub(crate) fn esta_activo(app: &AplicacionMapaMental) -> bool {
    app.lienzo().vista().paso_a_paso
}

/// Enciende o apaga el modo. Tanto al encenderlo como al apagarlo se empieza sin foco: todo se
/// ve nítido hasta que la persona elige una tarjeta.
///
/// Al encenderlo se cierra el título que estuviera en edición, dando por bueno lo escrito: con
/// el modo encendido no se edita, y un campo abierto seguiría recibiendo el teclado.
pub(crate) fn activar(app: &mut AplicacionMapaMental, activo: bool) {
    if activo && app.lienzo_mut().edicion().nodo.is_some() {
        app.confirmar_edicion_del_titulo();
    }
    let vista = app.lienzo_mut().actualizar_vista();
    vista.paso_a_paso = activo;
    vista.foco_paso_a_paso = None;
    vista.enfoque_en_pantalla = None;
}

/// Lleva el foco a la tarjeta `id`, la selecciona y centra la cámara en ella. Si el nodo no
/// existe, no cambia nada.
///
/// La selección sigue al foco para que el inspector y los atajos de vista hablen de la tarjeta
/// que se está mirando.
pub(crate) fn enfocar(app: &mut AplicacionMapaMental, id: Uuid) {
    if !app.mapa().proyecto().nodes.contains_key(&id) {
        return;
    }
    app.lienzo_mut().actualizar_vista().foco_paso_a_paso = Some(id);
    app.mapa_mut().seleccionar_nodo(Some(id));
    app.centrar_en_el_nodo(id);
}

/// Quita el foco y la selección, que lo sigue: todo vuelve a verse nítido y el modo sigue
/// encendido.
pub(crate) fn quitar_el_foco(app: &mut AplicacionMapaMental) {
    let vista = app.lienzo_mut().actualizar_vista();
    vista.foco_paso_a_paso = None;
    vista.enfoque_en_pantalla = None;
    app.mapa_mut().seleccionar_nodo(None);
}

/// Elige la tarjeta `id` desde fuera del lienzo, como la búsqueda del panel: con el modo
/// encendido la enfoca; apagado, la selecciona y centra la cámara en ella, como siempre.
pub(crate) fn elegir_desde_fuera_del_lienzo(app: &mut AplicacionMapaMental, id: Uuid) {
    if esta_activo(app) {
        enfocar(app, id);
        app.lienzo_mut().actualizar_vista().enfoque_en_pantalla = None;
    } else {
        app.mapa_mut().seleccionar_nodo(Some(id));
        app.centrar_en_el_nodo(id);
    }
}

/// Lo que hace un clic izquierdo en el lienzo con el modo encendido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EfectoDelClic {
    /// Lleva el foco a esta tarjeta.
    Enfocar(Uuid),
    /// Quita el foco: el clic cayó en el fondo.
    QuitarElFoco,
    /// Olvida dónde cayó el clic que enfocó: el puntero se ha movido desde entonces y el clic no
    /// cayó en ninguna tarjeta ni en el fondo.
    OlvidarElEnfoque,
    /// No cambia nada.
    Nada,
}

/// Decide qué hace un clic izquierdo del lienzo con el modo encendido.
///
/// Enfocar centra la cámara, así que bajo el puntero queda otra tarjeta, o el fondo. Un segundo
/// clic en el mismo sitio, como el segundo de un doble clic, enfocaría lo que ha quedado debajo
/// sin que la persona lo haya elegido. Por eso, mientras el puntero siga donde se hizo el clic
/// que enfocó, otro clic no cambia nada.
///
/// # Parámetros
/// - `tarjeta`: la tarjeta pulsada en este fotograma, si la hay.
/// - `clic_en_el_fondo`: si el clic cayó en el fondo del lienzo.
/// - `puntero`: dónde está el puntero en pantalla.
/// - `enfoque_previo`: dónde cayó en pantalla el clic que enfocó, si el puntero no se ha movido
///   desde entonces.
/// - `tolerancia`: lo que el puntero se puede mover sin dejar de estar en el mismo sitio, en
///   puntos de pantalla.
pub(crate) fn efecto_del_clic(
    tarjeta: Option<Uuid>,
    clic_en_el_fondo: bool,
    puntero: Option<egui::Pos2>,
    enfoque_previo: Option<egui::Pos2>,
    tolerancia: f32,
) -> EfectoDelClic {
    if let (Some(puntero), Some(previo)) = (puntero, enfoque_previo) {
        if puntero.distance(previo) <= tolerancia {
            return EfectoDelClic::Nada;
        }
    }
    match tarjeta {
        Some(id) => EfectoDelClic::Enfocar(id),
        None if clic_en_el_fondo => EfectoDelClic::QuitarElFoco,
        // Aquí el puntero, si lo hay, ya está lejos del clic que enfocó.
        None if puntero.is_some() && enfoque_previo.is_some() => EfectoDelClic::OlvidarElEnfoque,
        None => EfectoDelClic::Nada,
    }
}

/// Devuelve el foco si el modo está encendido y el nodo sigue en el mapa.
///
/// El mapa puede cambiar debajo del foco sin pasar por aquí: al borrar la tarjeta, al deshacer,
/// al recargar lo que escribió un agente o al abrir otro mapa. En todos esos casos el foco que
/// ya no existe se quita en lugar de dejar el lienzo atenuado alrededor de nada.
pub(crate) fn foco_vigente(app: &mut AplicacionMapaMental) -> Option<Uuid> {
    if !esta_activo(app) {
        return None;
    }
    let foco = app.lienzo().vista().foco_paso_a_paso?;
    if app.mapa().proyecto().nodes.contains_key(&foco) {
        Some(foco)
    } else {
        quitar_el_foco(app);
        None
    }
}

/// Atiende el puntero del lienzo en un fotograma con el modo encendido: el clic solo recorre.
///
/// Se llama en cada fotograma, haya clic o no: además de enfocar o quitar el foco, olvida dónde
/// cayó el clic que enfocó en cuanto el puntero se aleja de allí ([`efecto_del_clic`]).
///
/// # Parámetros
/// - `tarjeta`: la tarjeta pulsada, si el clic cayó sobre una.
/// - `clic_en_el_fondo`: si el clic cayó en el fondo del lienzo, fuera de toda tarjeta.
/// - `puntero`: dónde está el puntero en pantalla.
/// - `tolerancia`: lo que el puntero se puede mover sin dejar de estar en el mismo sitio.
pub(crate) fn atender_el_clic(
    app: &mut AplicacionMapaMental,
    tarjeta: Option<Uuid>,
    clic_en_el_fondo: bool,
    puntero: Option<egui::Pos2>,
    tolerancia: f32,
) {
    let previo = app.lienzo().vista().enfoque_en_pantalla;
    match efecto_del_clic(tarjeta, clic_en_el_fondo, puntero, previo, tolerancia) {
        EfectoDelClic::Enfocar(id) => {
            enfocar(app, id);
            app.lienzo_mut().actualizar_vista().enfoque_en_pantalla = puntero;
        }
        EfectoDelClic::QuitarElFoco => quitar_el_foco(app),
        EfectoDelClic::OlvidarElEnfoque => {
            app.lienzo_mut().actualizar_vista().enfoque_en_pantalla = None;
        }
        EfectoDelClic::Nada => {}
    }
}

/// Atiende un clic derecho del lienzo con el modo encendido: enfoca la tarjeta que hay debajo,
/// si la hay, y no abre el menú contextual, que casi todo lo que ofrece es editar.
///
/// # Parámetros
/// - `tarjeta`: la tarjeta bajo el clic, que busca el lienzo; `None` si cayó en el fondo.
pub(crate) fn atender_el_clic_derecho(app: &mut AplicacionMapaMental, tarjeta: Option<Uuid>) {
    let Some(id) = tarjeta else {
        return;
    };
    enfocar(app, id);
    app.lienzo_mut().actualizar_vista().enfoque_en_pantalla = None;
}

/// Dice si el teclado puede editar el mapa: no con el modo encendido, que solo recorre.
pub(crate) fn el_teclado_puede_editar(app: &AplicacionMapaMental) -> bool {
    !esta_activo(app)
}
