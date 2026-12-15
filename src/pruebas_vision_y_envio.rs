//! Pruebas de la carpeta de trabajo tras el primer guardado y de la vuelta a la ventana de envío.
//!
//! Cubren dos contratos. El primero: al guardar por primera vez un mapa nuevo, su carpeta pasa a
//! ser la de trabajo, igual que al abrirlo, y «Editar Visión» lee de ella; volver a guardarlo no
//! la cambia. El segundo: si la persona deja la ventana de envío para configurar el encargo, al
//! cerrar «Proyecto e instrucciones» vuelve a esa ventana con el mismo agente y el encargo nuevo;
//! si abrió «Proyecto e instrucciones» por otro camino, al cerrarla no se abre ningún envío.
//!
//! Archivo de pruebas hijo de `audit_checks`. Se declara allí con
//! `#[path = "pruebas_vision_y_envio.rs"] mod pruebas_vision_y_envio;`.
//!
//! Ninguna abre una consola, usa la red ni un modelo. La preparación del envío se hace sin hilo
//! para recogerla en el acto.

use crate::guardado_en_segundo_plano::ModoDelGuardado;
use crate::proyecto_trabajo::RepositorioProyecto;
use crate::textos::Texto;
use crate::ui::proyecto_ia_modal::{AccionProyectoIa, PestanaProyectoIa};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Nombre del archivo con que se guarda el mapa nuevo.
const ARCHIVO_DEL_MAPA: &str = "plan.mmcelt";

/// Encargo que la persona escribe en «Proyecto e instrucciones» antes de cerrarla.
const ENCARGO_NUEVO: &str = "Revisa las tarjetas pendientes y resume lo que falta";

/// Una carpeta temporal con su proyecto identificado, como la que la persona elegiría.
fn carpeta_de_proyecto(nombre: &str) -> PathBuf {
    let carpeta = super::carpeta_temporal_contexto(nombre);
    RepositorioProyecto::abrir_o_inicializar(&carpeta).expect("identificar el proyecto");
    carpeta
}

/// La ruta resuelta de `ruta`, para comparar carpetas sin depender de cómo se escribieron.
fn resuelta(ruta: &Path) -> PathBuf {
    std::fs::canonicalize(ruta).expect("resolver la carpeta")
}

/// Hace que la preparación del envío se lea en el momento, sin hilo, para recogerla enseguida.
fn preparar_sin_hilo(app: &mut crate::aplicacion::AplicacionMapaMental) {
    app.agentes.preparacion = crate::trabajador_unico::TrabajadorUnico::sin_hilo(Arc::new(
        crate::preparacion_del_envio::leer_para_el_envio,
    ));
}

/// Solo el primer guardado en su propio archivo da carpeta al mapa: ni volver a guardarlo, ni
/// una copia, ni un traslado, que ya lleva a los agentes por su cuenta.
#[test]
fn solo_el_primer_guardado_en_su_archivo_lleva_a_la_carpeta_del_mapa() {
    let previo = Path::new(ARCHIVO_DEL_MAPA);
    let traslado = ModoDelGuardado::Traslado {
        antes: None,
        registrado: None,
    };

    assert!(crate::guardado_como::el_primer_guardado_lleva_a_su_carpeta(
        None,
        &ModoDelGuardado::Archivo
    ));
    assert!(
        !crate::guardado_como::el_primer_guardado_lleva_a_su_carpeta(
            Some(previo),
            &ModoDelGuardado::Archivo
        )
    );
    assert!(
        !crate::guardado_como::el_primer_guardado_lleva_a_su_carpeta(None, &ModoDelGuardado::Copia)
    );
    assert!(!crate::guardado_como::el_primer_guardado_lleva_a_su_carpeta(None, &traslado));
}

/// Guardar por primera vez un mapa nuevo en otra carpeta lleva allí la carpeta de trabajo, y
/// «Editar Visión» lee después de esa carpeta, no de la propuesta al arrancar.
#[test]
fn el_primer_guardado_de_un_mapa_nuevo_lleva_la_carpeta_de_trabajo_a_la_suya() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let de_arranque = carpeta_de_proyecto("vision-carpeta-de-arranque");
    let nueva = carpeta_de_proyecto("vision-carpeta-del-mapa");
    app.agentes.espacio_de_trabajo = de_arranque.clone();
    assert!(
        app.persistencia.ruta_actual.is_none(),
        "el mapa de partida no tiene archivo"
    );

    assert!(
        app.solicitar_guardar_como_en(nueva.join(ARCHIVO_DEL_MAPA)),
        "el primer guardado se pide sin preguntar por la carpeta"
    );
    assert!(
        crate::ui::guardado_del_mapa::esperar_los_guardados(&mut app),
        "el guardado termina bien"
    );

    assert_eq!(
        resuelta(&app.agentes.espacio_de_trabajo),
        resuelta(&nueva),
        "tras el primer guardado, los agentes trabajan en la carpeta del mapa"
    );
    app.abrir_proyecto_ia_en_pestana(PestanaProyectoIa::Proyecto);
    let editor = app
        .presentacion
        .editor_proyecto_ia()
        .as_ref()
        .expect("«Editar Visión» abre su ventana");
    assert_eq!(
        resuelta(&editor.raiz_proyecto),
        resuelta(&nueva),
        "«Editar Visión» lee de la carpeta del mapa recién guardado"
    );

    std::fs::remove_dir_all(de_arranque).expect("limpiar la carpeta de arranque");
    std::fs::remove_dir_all(nueva).expect("limpiar la carpeta del mapa");
}

/// Volver a guardar un mapa que ya tiene archivo no toca la carpeta de trabajo, aunque la
/// persona la haya llevado a otro sitio después del primer guardado.
#[test]
fn volver_a_guardar_un_mapa_con_archivo_no_cambia_la_carpeta_de_trabajo() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let del_mapa = carpeta_de_proyecto("vision-guardado-repetido");
    let elegida = carpeta_de_proyecto("vision-carpeta-elegida");
    assert!(app.solicitar_guardar_como_en(del_mapa.join(ARCHIVO_DEL_MAPA)));
    assert!(crate::ui::guardado_del_mapa::esperar_los_guardados(
        &mut app
    ));
    app.agentes.espacio_de_trabajo = elegida.clone();

    assert!(app.solicitar_guardar(), "el segundo guardado se pide");
    assert!(crate::ui::guardado_del_mapa::esperar_los_guardados(
        &mut app
    ));

    assert_eq!(
        app.agentes.espacio_de_trabajo, elegida,
        "guardar otra vez en el mismo archivo deja la carpeta de trabajo como estaba"
    );

    std::fs::remove_dir_all(del_mapa).expect("limpiar la carpeta del mapa");
    std::fs::remove_dir_all(elegida).expect("limpiar la carpeta elegida");
}

/// Desde la ventana de envío con el encargo vacío, «Configurar encargo...» lleva a la pestaña
/// de plantillas; al cerrar esa ventana, guardando o con «Cerrar», vuelve la ventana de envío
/// del mismo agente con el encargo que se acaba de escribir.
#[test]
fn cerrar_la_configuracion_del_encargo_vuelve_al_envio_del_mismo_agente() {
    for accion in [AccionProyectoIa::GuardarProyecto, AccionProyectoIa::Cerrar] {
        let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
        let raiz = carpeta_de_proyecto("vuelta-al-envio");
        app.agentes.espacio_de_trabajo = raiz.clone();
        preparar_sin_hilo(&mut app);
        let ejecutable = std::env::current_exe().expect("localizar ejecutable de pruebas");
        let agente = super::agente_cli_para_vista_previa(ejecutable);
        super::preparar_envio_para_prueba(&mut app, &agente)
            .expect("preparar la ventana de envío con el encargo vacío");
        let idioma = app.idioma();

        assert!(
            crate::arnes_interfaz::hacer_clic_en_texto(
                &mut app,
                crate::ui::sesion_agente_modal::dibujar_contenido_para_prueba,
                Texto::SesionAgenteBotonConfigurarEncargo.en(idioma),
            ),
            "se puede pulsar «Configurar encargo...»"
        );
        assert!(
            app.agentes.editor_sesion.is_none(),
            "mientras se configura el encargo, la ventana de envío no está"
        );
        let mut editor = app
            .presentacion
            .editor_proyecto_ia()
            .take()
            .expect("se abre «Proyecto e instrucciones»");
        assert_eq!(editor.pestana, PestanaProyectoIa::Plantillas);
        editor.encargo = ENCARGO_NUEVO.to_owned();

        crate::ui::proyecto_ia_modal::concluir_la_accion_para_prueba(
            &mut app, editor, accion, idioma,
        );
        crate::aplicacion::recoger_la_preparacion(&mut app);

        assert!(
            !app.presentacion.ventanas.modal_datos_del_proyecto,
            "«Proyecto e instrucciones» queda cerrada"
        );
        let sesion = app
            .agentes
            .editor_sesion
            .as_ref()
            .expect("al cerrar la configuración vuelve la ventana de envío");
        assert_eq!(
            sesion.agente.id, agente.id,
            "vuelve el envío del mismo agente"
        );
        assert_eq!(sesion.agente.nombre, agente.nombre);
        assert_eq!(
            sesion.borrador.encargo, ENCARGO_NUEVO,
            "la ventana de envío trae el encargo recién escrito"
        );

        std::fs::remove_dir_all(raiz).expect("limpiar la prueba");
    }
}

/// Si «Proyecto e instrucciones» se abrió desde el menú, al cerrarla no se abre ningún envío,
/// tampoco después de una vuelta ya atendida.
#[test]
fn cerrar_proyecto_e_instrucciones_abierta_desde_el_menu_no_abre_el_envio() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = carpeta_de_proyecto("sin-vuelta-al-envio");
    app.agentes.espacio_de_trabajo = raiz.clone();
    preparar_sin_hilo(&mut app);
    let idioma = app.idioma();

    for pestana in [PestanaProyectoIa::Proyecto, PestanaProyectoIa::Plantillas] {
        app.abrir_proyecto_ia_en_pestana(pestana);
        let editor = app
            .presentacion
            .editor_proyecto_ia()
            .take()
            .expect("se abre «Proyecto e instrucciones»");

        crate::ui::proyecto_ia_modal::concluir_la_accion_para_prueba(
            &mut app,
            editor,
            AccionProyectoIa::Cerrar,
            idioma,
        );
        crate::aplicacion::recoger_la_preparacion(&mut app);

        assert!(!app.presentacion.ventanas.modal_datos_del_proyecto);
        assert!(
            app.agentes.editor_sesion.is_none(),
            "cerrar la ventana abierta desde el menú no abre la ventana de envío"
        );
        assert!(
            !app.agentes.preparacion.hay_uno_en_curso(),
            "ni deja pedida la preparación de un envío"
        );
    }

    std::fs::remove_dir_all(raiz).expect("limpiar la prueba");
}
