//! Pruebas de las acciones de la interfaz que antes estaban copiadas en varios sitios y ahora
//! tienen una sola implementación: confirmar el título de un nodo, reorganizar el mapa,
//! «Guardar como» hacia otra carpeta y conectar o desconectar un agente.

use crate::aplicacion::AplicacionMapaMental;
use crate::busqueda_de_agentes::{BusquedaDeAgentes, PeticionDeBusqueda};
use crate::conectores::{Agente, FormatoConfiguracion};
use crate::model::ModoDisposicion;
use crate::textos::Texto;
use std::collections::BTreeMap;
use std::sync::Arc;
use uuid::Uuid;

/// Cuánto se aparta a mano una tarjeta de su sitio para ver si una recolocación la devuelve.
///
/// Es mucho más que cualquier separación de la disposición automática: si el mapa se
/// recoloca, la tarjeta no puede quedarse aquí por casualidad.
const DESPLAZAMIENTO_A_MANO: f32 = 5000.0;

/// Una aplicación de prueba con una raíz, un hijo y un nieto, colocados por el programa.
///
/// Devuelve la aplicación y el nieto, que es el nodo con el que trabajan las pruebas.
fn aplicacion_con_tres_nodos() -> (AplicacionMapaMental, Uuid) {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.mapa.proyecto.layout_mode = ModoDisposicion::HorizontalTree;
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    let nieto = app
        .mapa
        .nodo_seleccionado
        .expect("el nodo recién añadido queda seleccionado");
    (app, nieto)
}

/// Aparta el nodo de su sitio, como si la persona lo hubiera arrastrado.
fn apartar(app: &mut AplicacionMapaMental, id: Uuid) {
    let nodo = app
        .mapa
        .proyecto
        .nodes
        .get_mut(&id)
        .expect("el nodo existe");
    nodo.pos[0] += DESPLAZAMIENTO_A_MANO;
    nodo.pos[1] += DESPLAZAMIENTO_A_MANO;
}

/// Dónde está cada tarjeta del mapa.
fn posiciones(app: &AplicacionMapaMental) -> BTreeMap<Uuid, [f32; 2]> {
    app.mapa
        .proyecto
        .nodes
        .iter()
        .map(|(id, nodo)| (*id, nodo.pos))
        .collect()
}

/// El título actual de un nodo.
fn titulo_de(app: &AplicacionMapaMental, id: Uuid) -> String {
    app.mapa
        .proyecto
        .nodes
        .get(&id)
        .map(|nodo| nodo.title.clone())
        .expect("el nodo existe")
}

/// Lo que dice la barra de estado.
fn mensaje_de_estado(app: &AplicacionMapaMental) -> String {
    app.presentacion
        .mensaje_de_estado
        .as_ref()
        .map(|(texto, _)| texto.clone())
        .unwrap_or_default()
}

/// Confirmar un título sin cambiarlo no mueve ninguna tarjeta ni da el mapa por modificado,
/// tanto por la puerta de la aplicación como por el final común que usa el campo del lienzo.
#[test]
fn confirmar_un_titulo_sin_cambiarlo_no_mueve_nada_ni_modifica_el_mapa() {
    let (mut app, nieto) = aplicacion_con_tres_nodos();
    apartar(&mut app, nieto);
    let antes = posiciones(&app);
    let revision = app.mapa.proyecto.revision();
    let titulo = titulo_de(&app, nieto);

    app.abrir_edicion_del_nodo(nieto, titulo.clone());
    app.confirmar_edicion_del_titulo();
    assert_eq!(
        posiciones(&app),
        antes,
        "confirmar el mismo título ha recolocado el mapa"
    );
    assert_eq!(
        app.mapa.proyecto.revision(),
        revision,
        "confirmar el mismo título ha dado el mapa por modificado"
    );

    app.aplicar_el_titulo_escrito(nieto, titulo);
    assert_eq!(
        posiciones(&app),
        antes,
        "el campo del lienzo ha recolocado el mapa con el mismo título"
    );
    assert_eq!(
        app.mapa.proyecto.revision(),
        revision,
        "el campo del lienzo ha dado el mapa por modificado con el mismo título"
    );
}

/// Confirmar un título distinto lo cambia, da el mapa por modificado y lo recoloca, por las
/// dos salidas de la edición.
#[test]
fn confirmar_un_titulo_cambiado_lo_cambia_y_recoloca() {
    let (mut app, nieto) = aplicacion_con_tres_nodos();
    let colocado = posiciones(&app);

    apartar(&mut app, nieto);
    let revision = app.mapa.proyecto.revision();
    app.abrir_edicion_del_nodo(nieto, "Título escrito en el editor");
    app.confirmar_edicion_del_titulo();
    assert_eq!(titulo_de(&app, nieto), "Título escrito en el editor");
    assert_ne!(
        app.mapa.proyecto.revision(),
        revision,
        "un título nuevo tiene que dar el mapa por modificado"
    );
    assert_ne!(
        posiciones(&app)[&nieto],
        [
            colocado[&nieto][0] + DESPLAZAMIENTO_A_MANO,
            colocado[&nieto][1] + DESPLAZAMIENTO_A_MANO
        ],
        "un título nuevo tiene que recolocar el mapa"
    );

    let revision = app.mapa.proyecto.revision();
    app.aplicar_el_titulo_escrito(nieto, "Título escrito en el lienzo".to_string());
    assert_eq!(titulo_de(&app, nieto), "Título escrito en el lienzo");
    assert_ne!(
        app.mapa.proyecto.revision(),
        revision,
        "el campo del lienzo tiene que dar el mapa por modificado"
    );
}

/// «Guardar como» hacia otra carpeta abre el aviso y no dice que haya guardado: todavía no se
/// ha pedido nada. Hacia la misma carpeta, en cambio, sí se guarda.
#[test]
fn guardar_como_en_otra_carpeta_abre_el_aviso_y_no_informa_de_guardado() {
    let datos = super::aislar_datos("guardar_como_otra_carpeta");
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.persistencia.ruta_actual = Some(datos.carpeta().join("mapa.mmcelt"));

    let en_otra_carpeta = datos.carpeta().join("otra").join("copia.mmcelt");
    assert!(
        !app.solicitar_guardar_como_en(en_otra_carpeta.clone()),
        "con el aviso de otra carpeta abierto no se ha guardado nada todavía"
    );
    assert!(
        app.presentacion.aviso_guardar_como_otra_carpeta.is_some(),
        "el destino en otra carpeta tiene que abrir el aviso"
    );
    assert!(
        !app.persistencia.guardado.hay_guardados_en_curso(),
        "no se puede pedir el guardado antes de que la persona responda al aviso"
    );
    assert!(!en_otra_carpeta.exists());

    let en_la_misma = datos.carpeta().join("mismo_sitio.mmcelt");
    assert!(
        app.solicitar_guardar_como_en(en_la_misma.clone()),
        "en la misma carpeta no hay nada que preguntar: el guardado queda pedido"
    );
    assert!(app.presentacion.aviso_guardar_como_otra_carpeta.is_none());
    assert!(crate::ui::guardado_del_mapa::esperar_los_guardados(
        &mut app
    ));
    assert!(en_la_misma.exists(), "el mapa se ha escrito en su destino");
}

/// Mientras el diálogo de «Guardar como» está abierto, un agente puede tomar el mapa: la
/// decisión vuelve a mirarlo y no guarda nada.
#[test]
fn guardar_como_no_guarda_si_un_agente_tomo_el_mapa_mientras_tanto() {
    let datos = super::aislar_datos("guardar_como_con_agente");
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.persistencia.ruta_actual = Some(datos.carpeta().join("mapa.mmcelt"));
    let raiz = datos.carpeta().to_path_buf();
    app.agentes
        .bloqueo
        .bloquear(&app.mapa.proyecto, &raiz, None);

    let destino = datos.carpeta().join("copia.mmcelt");
    assert!(
        !app.solicitar_guardar_como_en(destino.clone()),
        "con el mapa en manos de un agente no se puede guardar"
    );
    assert!(app.presentacion.aviso_guardar_como_otra_carpeta.is_none());
    assert!(!app.persistencia.guardado.hay_guardados_en_curso());
    assert!(!destino.exists());
}

/// Conectar y desconectar un agente detectado escriben y quitan de verdad el registro en su
/// configuración, y la barra de estado dice cuál de las dos cosas ha pasado.
#[test]
fn conectar_y_desconectar_un_agente_cambian_su_configuracion() {
    let datos = super::aislar_datos("conectar_y_desconectar");
    let agente = super::soporte_pruebas_conectores::AgenteTemporal::nuevo(
        "configuracion.json",
        FormatoConfiguracion::Json,
    );
    let detectado = Agente::clone(&agente);
    let para_la_busqueda = detectado.clone();

    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let idioma = app.idioma();
    // Volver a detectar tras el cambio no puede recorrer el disco buscando agentes reales.
    app.agentes.busqueda = BusquedaDeAgentes::sin_hilo(Arc::new(move |_: &PeticionDeBusqueda| {
        vec![para_la_busqueda.clone()]
    }));
    app.agentes.detectados = Some(vec![detectado]);
    let espacio = datos.carpeta().join("espacio");
    app.agentes.espacio_de_trabajo = espacio.clone();

    crate::ui::conexiones_modal::conectar_agente(&mut app, 0);
    assert!(
        crate::conectores::esta_conectado(&agente.ruta_configuracion, FormatoConfiguracion::Json),
        "conectar tiene que registrar MMCelt en la configuración del agente"
    );
    assert_eq!(
        crate::conectores::espacio_registrado(
            &agente.ruta_configuracion,
            FormatoConfiguracion::Json
        ),
        // La configuración guarda la ruta con barras normales en todos los sistemas.
        Some(espacio.display().to_string().replace('\\', "/")),
        "el registro tiene que autorizar la carpeta de trabajo de la ventana"
    );
    assert!(
        mensaje_de_estado(&app).contains(Texto::ModalConectadoCon.en(idioma)),
        "la barra tiene que decir que se ha conectado: {}",
        mensaje_de_estado(&app)
    );

    crate::ui::conexiones_modal::desconectar_agente(&mut app, 0);
    assert!(
        !crate::conectores::esta_conectado(&agente.ruta_configuracion, FormatoConfiguracion::Json),
        "desconectar tiene que quitar el registro de la configuración del agente"
    );
    assert!(
        mensaje_de_estado(&app).contains(Texto::ModalDesconectadoDe.en(idioma)),
        "la barra tiene que decir que se ha desconectado: {}",
        mensaje_de_estado(&app)
    );
}

/// «Reorganizar» reparte el mapa y lo dice; en «Posición Libre Manual» no toca nada y explica
/// por qué. Es la acción común del menú y del panel lateral.
#[test]
fn reorganizar_reparte_el_mapa_salvo_en_posicion_libre_y_lo_dice() {
    let (mut app, nieto) = aplicacion_con_tres_nodos();
    let idioma = app.idioma();

    app.mapa.proyecto.layout_mode = ModoDisposicion::FreeDrag;
    apartar(&mut app, nieto);
    let apartadas = posiciones(&app);
    app.reorganizar_los_nodos();
    assert_eq!(
        posiciones(&app),
        apartadas,
        "en Posición Libre Manual las tarjetas se quedan donde las dejó la persona"
    );
    assert_eq!(
        mensaje_de_estado(&app),
        Texto::AvisoReorganizarNoAplica.en(idioma)
    );

    app.mapa.proyecto.layout_mode = ModoDisposicion::HorizontalTree;
    app.reorganizar_los_nodos();
    assert_ne!(
        posiciones(&app)[&nieto],
        apartadas[&nieto],
        "fuera de Posición Libre Manual, reorganizar devuelve la tarjeta a su sitio"
    );
    assert_eq!(
        mensaje_de_estado(&app),
        Texto::AvisoNodosReorganizados.en(idioma)
    );
}
