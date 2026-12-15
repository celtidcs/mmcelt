//! Pruebas de la carpeta de mapas que MMCelt propone por omisión cuando todavía no existe.
//!
//! Cubren un contrato: con un mapa sin guardar, la carpeta de trabajo es la que propone el
//! programa, y si falta, MMCelt la crea en el momento en que la necesita, tanto al abrir
//! «Proyecto e instrucciones para la IA» como al preparar un envío a un agente. Una carpeta que
//! eligió la persona y que no existe no se crea nunca: sigue rechazada con el aviso de siempre.
//! Si la carpeta por omisión no se puede crear, el error lo dice y explica por qué.
//!
//! Archivo de pruebas hijo de `audit_checks`. Se declara allí con
//! `#[path = "pruebas_carpeta_por_defecto.rs"] mod pruebas_carpeta_por_defecto;`.
//!
//! Ninguna toca la carpeta de documentos real: la carpeta por omisión se inyecta, siempre dentro
//! de una carpeta temporal propia de cada prueba. Ninguna usa la red ni un modelo.

use crate::error::MotivoCarpetaInvalida;
use crate::proyecto_trabajo::carpeta_por_defecto::{
    crear_la_carpeta_por_defecto_si_falta, decidir, DecisionSobreLaCarpeta,
};
use crate::proyecto_trabajo::RepositorioProyecto;
use crate::textos::{Idioma, Texto};
use std::path::PathBuf;

/// Nombre de la carpeta por omisión dentro de la carpeta temporal de cada prueba.
const CARPETA_POR_DEFECTO: &str = "MapasMentales";

/// Nombre de una carpeta que la persona habría elegido y que no existe.
const CARPETA_ELEGIDA: &str = "CarpetaElegidaQueFalta";

/// Una carpeta temporal propia y, dentro, la ruta de la carpeta por omisión, que aún no existe.
fn base_y_carpeta_por_defecto(nombre: &str) -> (PathBuf, PathBuf) {
    let base = super::carpeta_temporal_contexto(nombre);
    let por_defecto = base.join(CARPETA_POR_DEFECTO);
    assert!(
        !por_defecto.exists(),
        "la carpeta por omisión no existe antes de la prueba"
    );
    (base, por_defecto)
}

/// La carpeta por omisión que falta se crea y después vale como proyecto.
#[test]
fn la_carpeta_por_defecto_que_falta_se_crea_y_se_acepta() {
    let (base, por_defecto) = base_y_carpeta_por_defecto("por-defecto-se-crea");
    assert_eq!(
        decidir(&por_defecto, Some(por_defecto.as_path()), false),
        DecisionSobreLaCarpeta::CrearLaPorDefecto
    );
    assert_eq!(
        decidir(&por_defecto, Some(por_defecto.as_path()), true),
        DecisionSobreLaCarpeta::UsarTalCual,
        "si ya existe, no hay nada que crear"
    );

    crear_la_carpeta_por_defecto_si_falta(&por_defecto, Some(por_defecto.as_path()))
        .expect("crear la carpeta por omisión");

    assert!(por_defecto.is_dir(), "la carpeta por omisión queda creada");
    assert!(
        RepositorioProyecto::contexto_para_vista_previa(&por_defecto).is_ok(),
        "la carpeta recién creada vale como proyecto"
    );
    std::fs::remove_dir_all(base).expect("limpiar la prueba");
}

/// Una carpeta elegida por la persona que no existe no se crea y sigue rechazada.
#[test]
fn una_carpeta_elegida_que_falta_no_se_crea_y_sigue_rechazada() {
    let (base, por_defecto) = base_y_carpeta_por_defecto("elegida-no-se-crea");
    let elegida = base.join(CARPETA_ELEGIDA);
    assert_eq!(
        decidir(&elegida, Some(por_defecto.as_path()), false),
        DecisionSobreLaCarpeta::UsarTalCual
    );
    assert_eq!(
        decidir(&por_defecto, None, false),
        DecisionSobreLaCarpeta::UsarTalCual,
        "sin carpeta por omisión conocida no se crea nada"
    );

    crear_la_carpeta_por_defecto_si_falta(&elegida, Some(por_defecto.as_path()))
        .expect("con otra carpeta no hay nada que hacer");

    assert!(
        !elegida.exists(),
        "la carpeta elegida no se crea a escondidas"
    );
    assert!(
        !por_defecto.exists(),
        "tampoco se crea la carpeta por omisión si no es la que está en uso"
    );
    let rechazo = RepositorioProyecto::contexto_para_vista_previa(&elegida)
        .expect_err("la carpeta elegida que falta sigue rechazada");
    assert!(
        matches!(
            rechazo.carpeta_invalida(),
            Some((_, MotivoCarpetaInvalida::NoExisteONoSePuedeLeer))
        ),
        "la carpeta elegida que falta sigue dando el aviso de que no existe: {rechazo:?}"
    );
    std::fs::remove_dir_all(base).expect("limpiar la prueba");
}

/// Si la carpeta por omisión no se puede crear, el error es el suyo, nombra la carpeta y dice
/// por qué.
#[test]
fn si_la_carpeta_por_defecto_no_se_puede_crear_el_error_lo_dice() {
    let base = super::carpeta_temporal_contexto("por-defecto-no-se-crea");
    // Un archivo donde debería ir una carpeta: nada puede crearse debajo de él.
    let archivo = base.join("no-es-una-carpeta.txt");
    std::fs::write(&archivo, "contenido").expect("crear el archivo que estorba");
    let por_defecto = archivo.join(CARPETA_POR_DEFECTO);

    let error = crear_la_carpeta_por_defecto_si_falta(&por_defecto, Some(por_defecto.as_path()))
        .expect_err("debajo de un archivo no se puede crear la carpeta");

    let Some((ruta, MotivoCarpetaInvalida::NoSePudoCrearLaCarpetaPorDefecto { causa })) =
        error.carpeta_invalida()
    else {
        panic!("se esperaba el error de no poder crear la carpeta por omisión: {error:?}");
    };
    assert_eq!(
        ruta,
        por_defecto.as_path(),
        "el error nombra la carpeta que falló"
    );
    assert!(
        !causa.trim().is_empty(),
        "el error lleva la explicación del sistema"
    );
    for idioma in Idioma::TODOS {
        let mensaje = error.mensaje_usuario().en(idioma);
        assert!(
            mensaje.contains(Texto::MotivoNoSePudoCrearLaCarpetaPorDefecto.en(idioma)),
            "el mensaje en {idioma:?} dice que no se pudo crear la carpeta: {mensaje}"
        );
        assert!(
            mensaje.contains(causa.as_str()),
            "el mensaje en {idioma:?} dice por qué: {mensaje}"
        );
    }
    std::fs::remove_dir_all(base).expect("limpiar la prueba");
}

/// Con la carpeta por omisión sin crear, «Editar Visión y Objetivos» abre la ventana sin aviso
/// de error; con una carpeta elegida que falta, sigue sin abrirla y no la crea.
#[test]
fn editar_vision_abre_la_ventana_aunque_falte_la_carpeta_por_defecto() {
    let (base, por_defecto) = base_y_carpeta_por_defecto("por-defecto-vision");
    let elegida = base.join(CARPETA_ELEGIDA);

    for (en_uso, se_abre) in [(por_defecto.clone(), true), (elegida, false)] {
        let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
        app.agentes.espacio_de_trabajo = en_uso.clone();
        app.agentes.carpeta_por_defecto = Some(por_defecto.clone());
        let idioma = app.idioma();

        assert!(
            crate::arnes_interfaz::hacer_clic_en_texto(
                &mut app,
                crate::ui::sidebar::dibujar_resumen_del_proyecto,
                Texto::FichaProyectoEditarVisionYObjetivos.en(idioma),
            ),
            "se puede pulsar «Editar Visión y Objetivos»"
        );

        assert_eq!(
            app.presentacion.ventanas.modal_datos_del_proyecto,
            se_abre,
            "la ventana se abre solo con la carpeta por omisión: {}",
            en_uso.display()
        );
        assert_eq!(app.presentacion.editor_proyecto_ia().is_some(), se_abre);
        assert_eq!(
            app.presentacion.aviso_error_proyecto_ia.is_none(),
            se_abre,
            "el aviso de carpeta no disponible sale solo con la carpeta elegida"
        );
        assert_eq!(
            en_uso.is_dir(),
            se_abre,
            "solo se crea la carpeta por omisión"
        );
    }
    std::fs::remove_dir_all(base).expect("limpiar la prueba");
}

/// Preparar un envío a un agente con la carpeta por omisión sin crear la crea y abre la ventana
/// de la sesión.
#[test]
fn preparar_un_envio_con_la_carpeta_por_defecto_que_falta_la_crea() {
    let (base, por_defecto) = base_y_carpeta_por_defecto("por-defecto-envio");
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.agentes.espacio_de_trabajo = por_defecto.clone();
    app.agentes.carpeta_por_defecto = Some(por_defecto.clone());
    let ejecutable = std::env::current_exe().expect("localizar ejecutable de pruebas");
    let agente = super::agente_cli_para_vista_previa(ejecutable);

    super::preparar_envio_para_prueba(&mut app, &agente)
        .expect("preparar el envío con la carpeta por omisión");

    assert!(por_defecto.is_dir(), "la carpeta por omisión queda creada");
    assert!(
        app.agentes.editor_sesion.is_some(),
        "se abre la ventana de la sesión con el agente"
    );
    std::fs::remove_dir_all(base).expect("limpiar la prueba");
}
