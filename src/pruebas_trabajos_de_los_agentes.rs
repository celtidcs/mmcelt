//! Pruebas de la búsqueda de agentes y de la preparación del envío en segundo plano: no detienen
//! la ventana, no se pierde lo pedido mientras tanto, siguen funcionando si no se puede crear el
//! hilo, y al confirmar se comprueba en el hilo del envío que las instrucciones no cambiaron.

use crate::busqueda_de_agentes::{BusquedaDeAgentes, PeticionDeBusqueda};
use crate::conectores::{Agente, CuentaManual, IdAgente};
use crate::textos::Texto;
use crate::trabajador_unico::Tarea;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Lo que una búsqueda retenida espera a que la prueba la suelte. Es mucho más que el tope del
/// hilo de la interfaz: si la búsqueda volviera a ese hilo, la llamada tardaría esto.
const PLAZO_DE_LA_BUSQUEDA_RETENIDA: Duration = Duration::from_secs(2);

/// Lo más que puede tardar el fotograma que pide la búsqueda.
const TOPE_DEL_HILO_DE_LA_INTERFAZ: Duration = Duration::from_secs(1);

/// Lo más que se espera a que el trabajador termine una búsqueda.
const ESPERA_DEL_TRABAJADOR: Duration = super::ESPERA_DE_UN_TRABAJO_CON_DISCO;

/// Recoge búsquedas hasta que no quede ninguna en curso, o falla si tarda demasiado.
pub(super) fn esperar_la_busqueda(app: &mut crate::aplicacion::AplicacionMapaMental) {
    let limite = Instant::now() + ESPERA_DEL_TRABAJADOR;
    loop {
        crate::ui::conexiones_modal::recoger_la_busqueda(app);
        if !crate::ui::conexiones_modal::se_estan_buscando_agentes(app) {
            return;
        }
        assert!(Instant::now() < limite, "la búsqueda no terminó a tiempo");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Una búsqueda que espera a que la prueba la suelte y no encuentra ningún agente.
fn busqueda_retenida() -> (Tarea<PeticionDeBusqueda, Vec<Agente>>, Sender<()>) {
    let (soltar, retenida) = channel::<()>();
    let retenida = Mutex::new(retenida);
    let tarea: Tarea<PeticionDeBusqueda, Vec<Agente>> = Arc::new(move |_peticion| {
        let _ = retenida
            .lock()
            .expect("cerrojo de la búsqueda")
            .recv_timeout(PLAZO_DE_LA_BUSQUEDA_RETENIDA);
        Vec::new()
    });
    (tarea, soltar)
}

/// Una petición con `cuentas` cuentas manuales.
fn peticion_con(cuentas: usize) -> PeticionDeBusqueda {
    PeticionDeBusqueda {
        rutas: Default::default(),
        manuales: (0..cuentas)
            .map(|_| CuentaManual {
                agente: IdAgente::CodexCli,
                carpeta: std::env::temp_dir(),
            })
            .collect(),
    }
}

/// Buscar los agentes no detiene la ventana aunque el disco tarde, y el submenú dice que se
/// están buscando.
#[test]
fn buscar_los_agentes_no_espera_al_disco() {
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let (tarea, soltar) = busqueda_retenida();
    app.agentes.busqueda = BusquedaDeAgentes::con(ctx, tarea);

    let inicio = Instant::now();
    let agentes = crate::ui::conexiones_modal::agentes_detectados(&mut app);
    let tardanza = inicio.elapsed();
    let buscando = crate::ui::conexiones_modal::se_estan_buscando_agentes(&app);
    let _ = soltar.send(());
    esperar_la_busqueda(&mut app);

    assert!(
        tardanza < TOPE_DEL_HILO_DE_LA_INTERFAZ,
        "pedir la búsqueda tardó {tardanza:?}"
    );
    assert!(agentes.is_empty(), "mientras se busca no hay lista");
    assert!(buscando, "se dice que se están buscando");
    assert!(
        app.agentes.detectados.is_some(),
        "al terminar queda la lista"
    );
}

/// Una búsqueda pedida mientras otra sigue en curso se repite al terminar, y la persona que la
/// pidió sabe cuándo ha terminado.
#[test]
fn una_busqueda_pedida_durante_otra_se_repite() {
    let (_app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let (tarea, soltar) = busqueda_retenida();
    let mut busqueda = BusquedaDeAgentes::con(ctx, tarea);

    busqueda.pedir(peticion_con(1), false);
    busqueda.pedir(peticion_con(2), true);
    let _ = soltar.send(());
    let limite = Instant::now() + ESPERA_DEL_TRABAJADOR;
    let recogida = loop {
        if let Some(recogida) = busqueda.recoger() {
            break recogida;
        }
        assert!(Instant::now() < limite, "la búsqueda no terminó a tiempo");
        std::thread::sleep(Duration::from_millis(5));
    };
    assert!(recogida.repetir, "la segunda petición no se perdió");
    assert!(
        !recogida.avisar,
        "aún no ha terminado la que pidió la persona"
    );

    busqueda.pedir(peticion_con(2), false);
    let _ = soltar.send(());
    let limite = Instant::now() + ESPERA_DEL_TRABAJADOR;
    let repetida = loop {
        if let Some(recogida) = busqueda.recoger() {
            break recogida;
        }
        assert!(Instant::now() < limite, "la repetición no terminó a tiempo");
        std::thread::sleep(Duration::from_millis(5));
    };
    assert!(!repetida.repetir);
    assert!(repetida.avisar, "terminada la repetición, se avisa");
}

/// Volver a buscar a mano avisa en la barra al terminar, no antes.
#[test]
fn volver_a_buscar_avisa_al_terminar() {
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let (tarea, soltar) = busqueda_retenida();
    app.agentes.busqueda = BusquedaDeAgentes::con(ctx, tarea);
    app.agentes.busqueda.pedir(peticion_con(1), true);
    crate::ui::conexiones_modal::recoger_la_busqueda(&mut app);
    let antes = app
        .presentacion
        .mensaje_de_estado
        .as_ref()
        .map(|(texto, _)| texto.clone());

    let _ = soltar.send(());
    esperar_la_busqueda(&mut app);

    let actualizada = Texto::ModalBusquedaDeAgentesActualizada.en(app.idioma());
    assert_ne!(antes.as_deref(), Some(actualizada));
    assert_eq!(
        app.presentacion
            .mensaje_de_estado
            .as_ref()
            .map(|(texto, _)| texto.as_str()),
        Some(actualizada)
    );
}

/// Sin hilo, la búsqueda se hace en el momento y se recoge enseguida.
#[test]
fn sin_hilo_se_busca_en_el_momento() {
    let tarea: Tarea<PeticionDeBusqueda, Vec<Agente>> = Arc::new(|_peticion| Vec::new());
    let mut busqueda = BusquedaDeAgentes::sin_hilo(tarea);

    busqueda.pedir(peticion_con(0), false);

    assert!(busqueda.recoger().is_some());
}

/// Recoge la preparación de la sesión hasta que no quede ninguna en curso, o falla si tarda
/// demasiado.
fn esperar_la_preparacion(app: &mut crate::aplicacion::AplicacionMapaMental) {
    let limite = Instant::now() + ESPERA_DEL_TRABAJADOR;
    loop {
        crate::aplicacion::recoger_la_preparacion(app);
        if !app.agentes.preparacion.hay_uno_en_curso() {
            return;
        }
        assert!(
            Instant::now() < limite,
            "la preparación no terminó a tiempo"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Una aplicación con un proyecto identificado en su carpeta de trabajo y un agente con consola
/// que puede prepararse.
fn aplicacion_para_enviar(
    nombre: &str,
) -> (
    crate::aplicacion::AplicacionMapaMental,
    egui::Context,
    std::path::PathBuf,
    super::soporte_pruebas_conectores::AgenteTemporal,
) {
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = super::carpeta_temporal_contexto(nombre);
    crate::proyecto_trabajo::RepositorioProyecto::abrir_o_inicializar(&raiz)
        .expect("identificar proyecto");
    app.agentes.espacio_de_trabajo = raiz.clone();
    let ejecutable = std::env::current_exe().expect("localizar ejecutable de pruebas");
    let agente = super::agente_cli_para_vista_previa(ejecutable);
    (app, ctx, raiz, agente)
}

/// Preparar la sesión con un agente no detiene la ventana aunque el disco tarde: la barra lo
/// dice y la ventana de la sesión se abre al terminar la lectura.
#[test]
fn preparar_la_sesion_no_espera_al_disco() {
    let (mut app, ctx, raiz, agente) = aplicacion_para_enviar("t5f-preparar-lento");
    let (soltar, retenida) = channel::<()>();
    let retenida = Mutex::new(retenida);
    app.agentes.preparacion = crate::preparacion_del_envio::trabajador_de_preparacion_con(
        ctx,
        Arc::new(move |peticion| {
            let _ = retenida
                .lock()
                .expect("cerrojo de la preparación")
                .recv_timeout(PLAZO_DE_LA_BUSQUEDA_RETENIDA);
            crate::preparacion_del_envio::leer_para_el_envio(peticion)
        }),
    );

    let inicio = Instant::now();
    app.preparar_sesion_agente(&agente);
    let tardanza = inicio.elapsed();
    let barra = app
        .presentacion
        .mensaje_de_estado
        .as_ref()
        .map(|(texto, _)| texto.clone());
    let abierta_antes = app.agentes.editor_sesion.is_some();
    let _ = soltar.send(());
    esperar_la_preparacion(&mut app);

    assert!(
        tardanza < TOPE_DEL_HILO_DE_LA_INTERFAZ,
        "preparar la sesión tardó {tardanza:?}"
    );
    assert_eq!(
        barra.as_deref(),
        Some(Texto::EstadoPreparandoLaSesion.en(app.idioma()))
    );
    assert!(!abierta_antes, "la ventana no se abre antes de leer");
    assert!(
        app.agentes.editor_sesion.is_some(),
        "al terminar se abre la sesión"
    );
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// La sesión se abre con el mapa que hay al terminar la lectura, no con el de cuando se pidió.
#[test]
fn la_sesion_se_abre_con_el_mapa_de_ese_momento() {
    let (mut app, _ctx, raiz, agente) = aplicacion_para_enviar("t5f-mapa-de-ahora");
    app.agentes.preparacion = crate::trabajador_unico::TrabajadorUnico::sin_hilo(Arc::new(
        crate::preparacion_del_envio::leer_para_el_envio,
    ));

    app.preparar_sesion_agente(&agente);
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    esperar_la_preparacion(&mut app);

    let editor = app.agentes.editor_sesion.as_ref().expect("sesión abierta");
    assert_eq!(editor.revision_mapa, app.mapa.proyecto.revision());
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Si las reglas del proyecto cambian en el disco después de revisar la vista, el envío no
/// escribe nada y se dice que la confirmación caducó.
#[test]
fn unas_reglas_cambiadas_al_confirmar_caducan_sin_escribir_nada() {
    let (mut app, ctx, raiz, agente) = aplicacion_para_enviar("t5f-reglas-cambiadas");
    super::preparar_envio_para_prueba(&mut app, &agente).expect("preparar vista previa");
    let ruta = raiz.join("plan.mmcelt");
    app.persistencia.ruta_actual = Some(ruta.clone());
    std::fs::create_dir_all(raiz.join(".mmcelt")).expect("carpeta de las reglas");
    std::fs::write(
        raiz.join(crate::sesiones_agentes::RUTA_REGLAS_COMUNES),
        "Reglas cambiadas después de revisar",
    )
    .expect("cambiar las reglas");

    let resultado =
        super::iniciar_envio_confirmado_con_para_prueba(&mut app, &ctx, &EjecutorQueNoSeUsa);

    assert!(matches!(
        resultado,
        Err(crate::error::AppError::ConfirmacionCaducada)
    ));
    assert!(!ruta.exists(), "no se escribió el mapa");
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Si el mapa cambia después de revisar la vista, la confirmación caduca antes de pedir nada al
/// hilo del envío.
#[test]
fn un_mapa_cambiado_al_confirmar_caduca() {
    let (mut app, ctx, raiz, agente) = aplicacion_para_enviar("t5f-mapa-cambiado");
    super::preparar_envio_para_prueba(&mut app, &agente).expect("preparar vista previa");
    app.persistencia.ruta_actual = Some(raiz.join("plan.mmcelt"));
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();

    let resultado =
        super::iniciar_envio_confirmado_con_para_prueba(&mut app, &ctx, &EjecutorQueNoSeUsa);

    assert!(matches!(
        resultado,
        Err(crate::error::AppError::ConfirmacionCaducada)
    ));
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Una consola que no debe llegar a abrirse.
struct EjecutorQueNoSeUsa;

impl crate::lanzador_agentes::EjecutorDeConsola for EjecutorQueNoSeUsa {
    fn abrir(
        &self,
        _orden: &crate::lanzador_agentes::OrdenCli,
    ) -> crate::error::AppResult<crate::lanzador_agentes::ResultadoLanzamiento> {
        Err(crate::error::AppError::escritura(
            "consola de prueba",
            std::io::Error::other("no debía abrirse"),
        ))
    }
}

/// El hilo del envío que usa la aplicación vuelve a comprobar las reglas del disco: si cambiaron
/// después de revisar la vista, no escribe el mapa y dice que la confirmación caducó.
#[test]
fn el_hilo_del_envio_comprueba_las_reglas_antes_de_escribir() {
    let (mut app, ctx, raiz, agente) = aplicacion_para_enviar("t5f-hilo-reglas-cambiadas");
    super::preparar_envio_para_prueba(&mut app, &agente).expect("preparar vista previa");
    let ruta = raiz.join("plan.mmcelt");
    std::fs::create_dir_all(raiz.join(".mmcelt")).expect("carpeta de las reglas");
    std::fs::write(
        raiz.join(crate::sesiones_agentes::RUTA_REGLAS_COMUNES),
        "Reglas cambiadas después de revisar",
    )
    .expect("cambiar las reglas");

    let idioma = app.idioma();
    let pedido = crate::envio_agente_comando::iniciar_envio_confirmado(
        &mut app.agentes,
        &app.mapa.proyecto,
        Some(&ruta),
        None,
        idioma,
        &ctx,
    )
    .expect("pedir el envío");
    assert!(pedido, "el envío se entregó al hilo");
    let limite = Instant::now() + ESPERA_DEL_TRABAJADOR;
    let terminado = loop {
        if let Some(terminado) = app.agentes.trabajador.intentar_recibir() {
            break terminado;
        }
        assert!(Instant::now() < limite, "el envío no terminó a tiempo");
        std::thread::sleep(Duration::from_millis(5));
    };

    assert!(matches!(
        terminado.resultado,
        Err(crate::error::AppError::ConfirmacionCaducada)
    ));
    assert!(!ruta.exists(), "no se escribió el mapa");
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// El trabajador único no admite otro encargo mientras hace uno, y entrega el que hizo.
#[test]
fn el_trabajador_no_admite_otro_encargo_mientras_hace_uno() {
    let (_app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let (soltar, retenido) = channel::<()>();
    let retenido = Mutex::new(retenido);
    let tarea: Tarea<u32, u32> = Arc::new(move |numero: &u32| {
        let _ = retenido
            .lock()
            .expect("cerrojo de la tarea")
            .recv_timeout(PLAZO_DE_LA_BUSQUEDA_RETENIDA);
        *numero
    });
    let mut trabajador =
        crate::trabajador_unico::TrabajadorUnico::nuevo(ctx, "mmcelt-prueba-unico", tarea);

    assert!(trabajador.solicitar(1));
    assert!(
        !trabajador.solicitar(2),
        "con uno en curso no se admite otro"
    );
    let _ = soltar.send(());
    let limite = Instant::now() + ESPERA_DEL_TRABAJADOR;
    let hecho = loop {
        if let Some(hecho) = trabajador.intentar_recibir() {
            break hecho;
        }
        assert!(Instant::now() < limite, "el encargo no terminó a tiempo");
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(hecho, 1);
}
