//! Pruebas del guardado del mapa en segundo plano: no detiene la interfaz, registra solo lo
//! que se escribió, informa de los errores, no cruza dos guardados, no confunde la vigilancia,
//! espera al cerrar y sigue guardando si no se puede crear el hilo. También las de la copia de
//! recuperación, que escribe el mismo trabajador, y las de lo que la interfaz ya no recalcula en
//! cada fotograma.

use crate::guardado_en_segundo_plano::{EscritorDeCopias, EscritorDeMapas, GuardadoEnSegundoPlano};
use crate::model::Proyecto;
use crate::textos::Texto;
use crate::ui::dialogo_de_cierre::responder_al_cierre;
use crate::ui::guardado_del_mapa::esperar_los_guardados;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Lo que un escritor retenido espera a que la prueba lo suelte antes de rendirse.
///
/// Es mucho más que el tope del hilo de la interfaz: si el guardado volviera a ese hilo,
/// la llamada tardaría esto y la prueba lo vería.
const PLAZO_DEL_DISCO_RETENIDO: Duration = Duration::from_secs(2);

/// Lo que puede tardar en volver una petición de guardado desde el hilo de la interfaz.
const TOPE_DEL_HILO_DE_LA_INTERFAZ: Duration = Duration::from_secs(1);

/// Lo que tarda el escritor lento de la prueba del cierre.
const ESCRITURA_LENTA: Duration = Duration::from_millis(200);

/// Margen para que el sistema avise al vigilante de una escritura.
const AVISO_DEL_VIGILANTE: Duration = Duration::from_millis(80);

/// Cuánto se atiende la vigilancia para ver que no hace nada.
const VIGILANCIA_ATENDIDA: Duration = Duration::from_millis(250);

/// Títulos que han llegado a escribirse, en el orden en que se escribieron.
type Escritos = Arc<Mutex<Vec<String>>>;

/// Un escritor que escribe el mapa de verdad y luego espera a que la prueba lo suelte.
///
/// # Devuelve
/// El escritor, el emisor con el que se suelta cada escritura y la lista de lo escrito.
fn escritor_retenido() -> (EscritorDeMapas, Sender<()>, Escritos) {
    let (soltar, retenido) = channel::<()>();
    let retenido = Mutex::new(retenido);
    let escritos: Escritos = Arc::default();
    let anotados = escritos.clone();
    let escritor: EscritorDeMapas = Arc::new(move |proyecto: &Proyecto, ruta: &std::path::Path| {
        crate::storage::guardar_proyecto_en_archivo(proyecto, ruta)?;
        let _ = retenido
            .lock()
            .expect("cerrojo del escritor")
            .recv_timeout(PLAZO_DEL_DISCO_RETENIDO);
        anotados
            .lock()
            .expect("cerrojo de lo escrito")
            .push(proyecto.title.clone());
        Ok(())
    });
    (escritor, soltar, escritos)
}

/// Un escritor que tarda [`ESCRITURA_LENTA`] y anota lo que escribe.
fn escritor_lento() -> (EscritorDeMapas, Escritos) {
    let escritos: Escritos = Arc::default();
    let anotados = escritos.clone();
    let escritor: EscritorDeMapas = Arc::new(move |proyecto: &Proyecto, ruta: &std::path::Path| {
        std::thread::sleep(ESCRITURA_LENTA);
        crate::storage::guardar_proyecto_en_archivo(proyecto, ruta)?;
        anotados
            .lock()
            .expect("cerrojo de lo escrito")
            .push(proyecto.title.clone());
        Ok(())
    });
    (escritor, escritos)
}

/// Un escritor que siempre falla, como un disco lleno.
fn escritor_que_falla() -> EscritorDeMapas {
    Arc::new(|_: &Proyecto, ruta: &std::path::Path| {
        Err(crate::error::AppError::escritura(
            ruta,
            std::io::Error::other("disco lleno simulado"),
        ))
    })
}

/// Una aplicación de prueba con un mapa ya asociado a un archivo y el escritor indicado.
fn aplicacion_con_escritor(
    nombre: &str,
    escritor: EscritorDeMapas,
) -> (
    crate::aplicacion::AplicacionMapaMental,
    egui::Context,
    PathBuf,
    super::GuardianDatos,
) {
    let datos = super::aislar_datos(nombre);
    let ruta = datos.carpeta.join("mapa.mmcelt");
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.persistencia.guardado = GuardadoEnSegundoPlano::nuevo(ctx.clone(), escritor);
    app.anotar_guardado(&ruta);
    (app, ctx, ruta, datos)
}

/// Lo que dice la barra de estado.
fn mensaje_de_estado(app: &crate::aplicacion::AplicacionMapaMental) -> String {
    app.presentacion
        .mensaje_de_estado
        .as_ref()
        .map(|(texto, _)| texto.clone())
        .unwrap_or_default()
}

/// Pedir el guardado vuelve enseguida aunque el disco tarde: la escritura va en otro hilo.
#[test]
fn guardar_no_espera_a_que_el_disco_termine() {
    let (escritor, soltar, escritos) = escritor_retenido();
    let (mut app, _ctx, _ruta, _datos) = aplicacion_con_escritor("guardado_no_espera", escritor);

    let inicio = Instant::now();
    assert!(app.solicitar_guardar(), "el guardado queda pedido");
    let tardo = inicio.elapsed();
    assert!(
        app.persistencia.guardado.hay_guardados_en_curso(),
        "el guardado sigue en curso mientras el disco no termina"
    );

    let _ = soltar.send(());
    assert!(esperar_los_guardados(&mut app), "el guardado termina bien");
    assert!(
        tardo < TOPE_DEL_HILO_DE_LA_INTERFAZ,
        "pedir el guardado tardó {tardo:?}: se escribió en el hilo de la interfaz"
    );
    assert_eq!(
        escritos.lock().expect("cerrojo").len(),
        1,
        "se escribió una vez"
    );
}

/// Al terminar, cuenta como guardado lo que había al pedirlo; lo editado mientras se
/// escribía sigue como cambio sin guardar.
#[test]
fn lo_editado_mientras_se_guarda_sigue_sin_guardar() {
    let (escritor, soltar, _escritos) = escritor_retenido();
    let (mut app, _ctx, ruta, _datos) = aplicacion_con_escritor("guardado_y_edicion", escritor);

    let _ = soltar.send(());
    assert!(app.solicitar_guardar());
    assert!(esperar_los_guardados(&mut app));
    assert!(
        !app.hay_cambios_locales_sin_guardar(),
        "sin editar durante el guardado, el mapa queda guardado"
    );
    assert_eq!(
        app.persistencia.ruta_actual.as_deref(),
        Some(ruta.as_path())
    );

    let nodos_al_pedir = app.mapa.proyecto.nodes.len();
    assert!(app.solicitar_guardar());
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    let _ = soltar.send(());
    assert!(esperar_los_guardados(&mut app));

    assert!(
        app.hay_cambios_locales_sin_guardar(),
        "el hijo añadido mientras se escribía no está en el archivo"
    );
    let en_disco = super::cargar_proyecto_de_archivo(&ruta).expect("mapa legible");
    assert_eq!(
        en_disco.nodes.len(),
        nodos_al_pedir,
        "en el disco está la copia pedida"
    );
}

/// Un error al escribir se informa y el mapa no se da por guardado.
#[test]
fn un_error_al_guardar_se_informa_y_el_mapa_sigue_sin_guardar() {
    let (mut app, _ctx, _ruta, _datos) =
        aplicacion_con_escritor("guardado_con_error", escritor_que_falla());
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    let avisos_antes = app.presentacion.avisos_de_error.len();

    assert!(app.solicitar_guardar(), "el guardado se pide igual");
    assert!(
        !esperar_los_guardados(&mut app),
        "el guardado que falla no termina bien"
    );
    assert_eq!(
        app.presentacion.avisos_de_error.len(),
        avisos_antes + 1,
        "el error se le dice a la persona"
    );
    assert!(
        app.hay_cambios_locales_sin_guardar(),
        "lo que no se pudo escribir sigue sin guardar"
    );
}

/// Dos guardados seguidos se escriben de uno en uno y en orden: en el disco queda el último.
#[test]
fn dos_guardados_seguidos_no_se_cruzan_y_queda_el_ultimo() {
    let (escritor, soltar, escritos) = escritor_retenido();
    let (mut app, _ctx, ruta, _datos) = aplicacion_con_escritor("dos_guardados", escritor);

    app.mapa.proyecto.title = "Primero".to_string();
    assert!(app.solicitar_guardar());
    app.mapa.proyecto.title = "Segundo".to_string();
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    assert!(app.solicitar_guardar());

    let _ = soltar.send(());
    let _ = soltar.send(());
    assert!(esperar_los_guardados(&mut app));

    assert_eq!(
        *escritos.lock().expect("cerrojo"),
        vec!["Primero".to_string(), "Segundo".to_string()],
        "los dos guardados se escriben en el orden en que se pidieron"
    );
    let en_disco = super::cargar_proyecto_de_archivo(&ruta).expect("mapa legible");
    assert_eq!(en_disco.title, "Segundo", "en el disco queda el último");
    assert!(
        !app.hay_cambios_locales_sin_guardar(),
        "el último guardado recoge lo editado entre los dos"
    );
    assert!(!app.persistencia.guardado.hay_guardados_en_curso());
    assert!(
        app.persistencia.guardado.destino_pendiente().is_none(),
        "sin guardados en curso, no queda destino pendiente"
    );
}

/// Lo que escribe MMCelt mientras guarda no se toma por un cambio hecho desde fuera.
#[test]
fn la_vigilancia_no_toma_por_externo_lo_que_se_esta_guardando() {
    let datos = super::aislar_datos("guardado_y_vigilancia");
    let ruta = datos.carpeta.join("mapa.mmcelt");
    let inicial = Proyecto::nuevo_vacio("Mapa vigilado");
    crate::storage::guardar_proyecto_en_archivo(&inicial, &ruta).expect("mapa inicial");

    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.sustituir_el_mapa_abierto(inicial, Some(ruta.clone()), "Abierto");
    crate::vigilancia_mapa::iniciar_vigilancia(app.persistencia_mut(), &ctx, None)
        .expect("iniciar la vigilancia del mapa");
    let (escritor, soltar, _escritos) = escritor_retenido();
    app.persistencia.guardado = GuardadoEnSegundoPlano::nuevo(ctx.clone(), escritor);

    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    let nodos = app.mapa.proyecto.nodes.len();
    assert!(app.solicitar_guardar());
    std::thread::sleep(AVISO_DEL_VIGILANTE);
    super::atender_vigilancia_durante(&mut app, VIGILANCIA_ATENDIDA);
    assert!(
        !app.persistencia.cambio_externo_pendiente,
        "mientras se guarda, la escritura propia no es un cambio externo"
    );

    let _ = soltar.send(());
    assert!(esperar_los_guardados(&mut app));
    std::thread::sleep(AVISO_DEL_VIGILANTE);
    super::atender_vigilancia_durante(&mut app, VIGILANCIA_ATENDIDA);
    assert!(
        !app.persistencia.cambio_externo_pendiente,
        "terminado el guardado, la escritura propia tampoco es un cambio externo"
    );
    assert!(!app.hay_cambios_locales_sin_guardar());
    assert_eq!(
        app.mapa.proyecto.nodes.len(),
        nodos,
        "el mapa en pantalla no cambia"
    );
}

/// «Guardar» en la ventana del cierre espera a que termine el guardado y solo cierra si
/// salió bien.
#[test]
fn guardar_al_cerrar_espera_al_guardado_y_no_cierra_si_falla() {
    let (mut app, ctx, _ruta, _datos) =
        aplicacion_con_escritor("cierre_con_error", escritor_que_falla());
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    responder_al_cierre(
        &mut app,
        &ctx,
        crate::cierre_con_cambios::RespuestaAlCerrar::Guardar,
    );
    assert!(
        !app.presentacion.cierre_confirmado,
        "si el guardado falla, la aplicación sigue abierta"
    );

    let (escritor, escritos) = escritor_lento();
    let (mut app, ctx, ruta, _datos) = aplicacion_con_escritor("cierre_lento", escritor);
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    responder_al_cierre(
        &mut app,
        &ctx,
        crate::cierre_con_cambios::RespuestaAlCerrar::Guardar,
    );
    assert!(
        app.presentacion.cierre_confirmado,
        "guardado bien, se cierra"
    );
    assert_eq!(
        escritos.lock().expect("cerrojo").len(),
        1,
        "al cerrar, el guardado ya ha terminado"
    );
    let en_disco = super::cargar_proyecto_de_archivo(&ruta).expect("mapa legible");
    assert_eq!(en_disco.nodes.len(), app.mapa.proyecto.nodes.len());
}

/// Mientras se guarda, la barra de estado lo dice; al terminar, dice dónde se guardó.
#[test]
fn mientras_se_guarda_la_barra_dice_guardando() {
    let (escritor, soltar, _escritos) = escritor_retenido();
    let (mut app, _ctx, ruta, _datos) = aplicacion_con_escritor("guardando_en_la_barra", escritor);
    let idioma = app.idioma();

    assert!(app.solicitar_guardar());
    assert_eq!(
        mensaje_de_estado(&app),
        Texto::EstadoGuardandoElMapa.en(idioma),
        "la barra dice que se está guardando"
    );

    let _ = soltar.send(());
    assert!(esperar_los_guardados(&mut app));
    assert_eq!(
        mensaje_de_estado(&app),
        Texto::ModalGuardadoEn
            .en(idioma)
            .replace("{}", &crate::ui::limpiar_ruta_para_interfaz(&ruta)),
        "al terminar, la barra dice dónde se guardó"
    );
}

/// Sin trabajador, porque no se pudo crear el hilo, el guardado se hace en el momento y se
/// registra por el mismo camino.
#[test]
fn sin_hilo_el_guardado_se_hace_en_el_momento() {
    let (escritor, escritos) = escritor_lento();
    let (mut app, _ctx, ruta, _datos) =
        aplicacion_con_escritor("guardado_sin_hilo", escritor.clone());
    app.persistencia.guardado = GuardadoEnSegundoPlano::sin_trabajador(escritor);
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();

    assert!(app.solicitar_guardar());
    assert_eq!(
        escritos.lock().expect("cerrojo").len(),
        1,
        "sin hilo, se escribe en el momento"
    );
    crate::ui::guardado_del_mapa::procesar_guardados(&mut app);
    assert!(!app.persistencia.guardado.hay_guardados_en_curso());
    assert!(
        !app.hay_cambios_locales_sin_guardar(),
        "el guardado hecho en el momento queda registrado"
    );
    assert_eq!(
        app.persistencia.ruta_actual.as_deref(),
        Some(ruta.as_path())
    );
}

/// Un Ctrl+S pulsado mientras el mapa se traslada a otra carpeta va al archivo nuevo, no al
/// que se deja.
#[test]
fn guardar_durante_un_traslado_va_al_archivo_nuevo() {
    let (escritor, soltar, _escritos) = escritor_retenido();
    let (mut app, _ctx, anterior, datos) = aplicacion_con_escritor("guardar_y_trasladar", escritor);
    crate::storage::guardar_proyecto_en_archivo(app.mapa().proyecto(), &anterior)
        .expect("archivo anterior");
    let nueva = datos.carpeta.join("nueva").join("mapa.mmcelt");
    std::fs::create_dir_all(nueva.parent().expect("carpeta nueva")).expect("crear");

    assert!(crate::guardado_como::ejecutar_guardado_como(
        &mut app,
        &nueva,
        crate::guardado_como::AccionGuardarComo::GuardarYTrabajarEnCarpetaNueva,
    ));
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    assert!(app.solicitar_guardar());
    for _ in 0..3 {
        let _ = soltar.send(());
    }
    assert!(esperar_los_guardados(&mut app));

    assert_eq!(
        app.persistencia.ruta_actual.as_deref(),
        Some(nueva.as_path()),
        "el mapa sigue en la carpeta nueva"
    );
    let en_disco = super::cargar_proyecto_de_archivo(&nueva).expect("mapa legible");
    assert_eq!(
        en_disco.nodes.len(),
        app.mapa.proyecto.nodes.len(),
        "el segundo guardado fue al archivo nuevo"
    );
    assert!(!app.hay_cambios_locales_sin_guardar());
}

/// Un escritor que escribe de verdad salvo la primera vez en `bloqueada`: entonces espera a
/// que la prueba lo suelte y falla, como un traslado a una carpeta en la que no se pudo
/// escribir. Las siguientes escrituras allí salen bien, para que la prueba vea si alguien
/// llega a escribir en esa carpeta después.
fn escritor_que_falla_en(bloqueada: PathBuf) -> (EscritorDeMapas, Sender<()>) {
    let (soltar, retenido) = channel::<()>();
    let retenido = Mutex::new(retenido);
    let ya_fallo = std::sync::atomic::AtomicBool::new(false);
    let escritor: EscritorDeMapas = Arc::new(move |proyecto: &Proyecto, ruta: &std::path::Path| {
        if ruta == bloqueada.as_path() && !ya_fallo.swap(true, std::sync::atomic::Ordering::SeqCst)
        {
            let _ = retenido
                .lock()
                .expect("cerrojo del escritor")
                .recv_timeout(PLAZO_DEL_DISCO_RETENIDO);
            return Err(crate::error::AppError::escritura(
                ruta,
                std::io::Error::other("carpeta sin permiso de escritura simulada"),
            ));
        }
        crate::storage::guardar_proyecto_en_archivo(proyecto, ruta)
    });
    (escritor, soltar)
}

/// Pide «Guardar y trabajar en la carpeta nueva» hacia `nueva`.
fn pedir_traslado(app: &mut crate::aplicacion::AplicacionMapaMental, nueva: &std::path::Path) {
    assert!(crate::guardado_como::ejecutar_guardado_como(
        app,
        nueva,
        crate::guardado_como::AccionGuardarComo::GuardarYTrabajarEnCarpetaNueva,
    ));
}

/// Un Ctrl+S pulsado mientras un traslado falla no lo completa: va al archivo que el mapa ya
/// tenía, y el mapa, los agentes y la carpeta nueva quedan como si no se hubiera trasladado.
#[test]
fn un_ctrl_s_durante_un_traslado_fallido_va_al_archivo_de_antes() {
    let datos = super::aislar_datos("traslado_fallido");
    let anterior = datos.carpeta.join("mapa.mmcelt");
    let nueva = datos.carpeta.join("nueva").join("mapa.mmcelt");
    std::fs::create_dir_all(nueva.parent().expect("carpeta nueva")).expect("crear");
    let (escritor, soltar) = escritor_que_falla_en(nueva.clone());
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.persistencia.guardado = GuardadoEnSegundoPlano::nuevo(ctx, escritor);
    crate::storage::guardar_proyecto_en_archivo(app.mapa().proyecto(), &anterior)
        .expect("archivo anterior");
    app.anotar_guardado(&anterior);
    let espacio = app.agentes().espacio_de_trabajo.clone();
    let avisos_antes = app.presentacion.avisos_de_error.len();

    pedir_traslado(&mut app, &nueva);
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    assert!(app.solicitar_guardar());
    // Un segundo Ctrl+S con el traslado aún en curso tampoco lo completa.
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    assert!(app.solicitar_guardar());
    let _ = soltar.send(());
    assert!(!esperar_los_guardados(&mut app), "el traslado no sale bien");

    assert_eq!(
        app.persistencia.ruta_actual.as_deref(),
        Some(anterior.as_path()),
        "el mapa sigue en su archivo de antes"
    );
    assert!(!nueva.exists(), "en la carpeta nueva no aparece nada");
    assert_eq!(
        app.agentes().espacio_de_trabajo,
        espacio,
        "los agentes siguen en la carpeta de antes"
    );
    assert_eq!(app.presentacion.avisos_de_error.len(), avisos_antes + 1);
    let en_disco = super::cargar_proyecto_de_archivo(&anterior).expect("mapa legible");
    assert_eq!(
        en_disco.nodes.len(),
        app.mapa.proyecto.nodes.len(),
        "el Ctrl+S puso al día el archivo de antes"
    );
    assert!(!app.hay_cambios_locales_sin_guardar());
}

/// Si el mapa no tenía archivo, un Ctrl+S pedido durante un traslado que falla no escribe en
/// la carpeta nueva: no hay otro archivo al que volver, y se dice.
#[test]
fn sin_archivo_de_antes_un_ctrl_s_tras_un_traslado_fallido_no_escribe() {
    let datos = super::aislar_datos("traslado_fallido_sin_archivo");
    let nueva = datos.carpeta.join("nueva").join("mapa.mmcelt");
    std::fs::create_dir_all(nueva.parent().expect("carpeta nueva")).expect("crear");
    let (escritor, soltar) = escritor_que_falla_en(nueva.clone());
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.persistencia.guardado = GuardadoEnSegundoPlano::nuevo(ctx, escritor);
    assert!(app.persistencia.ruta_actual.is_none());
    let avisos_antes = app.presentacion.avisos_de_error.len();

    pedir_traslado(&mut app, &nueva);
    assert!(app.solicitar_guardar());
    let _ = soltar.send(());
    assert!(!esperar_los_guardados(&mut app));

    assert!(!nueva.exists(), "en la carpeta nueva no aparece nada");
    assert!(
        app.persistencia.ruta_actual.is_none(),
        "el mapa sigue sin archivo"
    );
    assert!(
        app.presentacion.avisos_de_error.len() > avisos_antes,
        "se avisa de que no se hizo"
    );
}

/// Un Ctrl+S pulsado mientras se escribe una copia en otro sitio va al archivo del mapa, no
/// al de la copia.
#[test]
fn guardar_durante_una_copia_va_al_archivo_del_mapa() {
    let (escritor, soltar, _escritos) = escritor_retenido();
    let (mut app, _ctx, ruta, datos) = aplicacion_con_escritor("guardar_y_copiar", escritor);
    let copia = datos.carpeta.join("copia").join("mapa.mmcelt");
    std::fs::create_dir_all(copia.parent().expect("carpeta de la copia")).expect("crear");
    let nodos_de_la_copia = app.mapa.proyecto.nodes.len();

    assert!(crate::guardado_como::ejecutar_guardado_como(
        &mut app,
        &copia,
        crate::guardado_como::AccionGuardarComo::GuardarCopiaEnDestino,
    ));
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    assert!(app.solicitar_guardar());
    let _ = soltar.send(());
    let _ = soltar.send(());
    assert!(esperar_los_guardados(&mut app));

    assert_eq!(
        app.persistencia.ruta_actual.as_deref(),
        Some(ruta.as_path()),
        "el mapa sigue en su archivo"
    );
    let en_el_mapa = super::cargar_proyecto_de_archivo(&ruta).expect("mapa legible");
    assert_eq!(en_el_mapa.nodes.len(), app.mapa.proyecto.nodes.len());
    let en_la_copia = super::cargar_proyecto_de_archivo(&copia).expect("copia legible");
    assert_eq!(
        en_la_copia.nodes.len(),
        nodos_de_la_copia,
        "la copia no se pisa"
    );
}

/// Cambiar de mapa con un guardado en curso lo registra antes, en el mapa que se va.
#[test]
fn cambiar_de_mapa_registra_antes_el_guardado_en_curso() {
    let (escritor, soltar, escritos) = escritor_retenido();
    let (mut app, _ctx, _ruta, _datos) = aplicacion_con_escritor("guardar_y_cambiar", escritor);
    let _ = soltar.send(());
    assert!(app.solicitar_guardar());

    app.sustituir_el_mapa_abierto(Proyecto::nuevo_vacio("Otro mapa"), None, "Abierto");

    assert!(
        !app.persistencia.guardado.hay_guardados_en_curso(),
        "el guardado del mapa anterior se recogió antes de cambiar"
    );
    assert_eq!(escritos.lock().expect("cerrojo").len(), 1);
    assert!(
        app.persistencia.ruta_actual.is_none(),
        "su archivo no se queda en el mapa nuevo"
    );
}

/// Preparar un envío a un agente espera antes al guardado en curso: el envío también escribe
/// el mapa, y las dos escrituras no se pueden cruzar.
#[test]
fn preparar_un_envio_espera_al_guardado_en_curso() {
    let (escritor, soltar, _escritos) = escritor_retenido();
    let (mut app, _ctx, _ruta, _datos) = aplicacion_con_escritor("guardar_y_enviar", escritor);
    let agente = super::agente_de_prueba(
        "guardado_y_envio.json",
        crate::conectores::FormatoConfiguracion::Json,
    );
    let _ = soltar.send(());
    assert!(app.solicitar_guardar());

    app.preparar_sesion_agente(&agente);

    assert!(
        !app.persistencia.guardado.hay_guardados_en_curso(),
        "el guardado terminó antes de preparar el envío"
    );
}

/// Soltar la aplicación con un guardado en curso no lo corta: llega entero al disco.
#[test]
fn soltar_la_aplicacion_termina_el_guardado_en_curso() {
    let (escritor, escritos) = escritor_lento();
    let (mut app, _ctx, ruta, _datos) = aplicacion_con_escritor("guardar_y_salir", escritor);
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    let nodos = app.mapa.proyecto.nodes.len();
    assert!(app.solicitar_guardar());

    drop(app);

    assert_eq!(escritos.lock().expect("cerrojo").len(), 1);
    let en_disco = super::cargar_proyecto_de_archivo(&ruta).expect("mapa legible");
    assert_eq!(en_disco.nodes.len(), nodos, "el mapa llegó entero al disco");
}

/// Un traslado que falló no desvía después el Ctrl+S de otro mapa que está en esa carpeta: el
/// guardado va a su archivo y el archivo anterior no se toca.
#[test]
fn un_traslado_fallido_no_desvia_despues_el_ctrl_s_de_otro_mapa() {
    let datos = super::aislar_datos("traslado_fallido_y_otro_mapa");
    let anterior = datos.carpeta.join("mapa.mmcelt");
    let nueva = datos.carpeta.join("nueva").join("mapa.mmcelt");
    std::fs::create_dir_all(nueva.parent().expect("carpeta nueva")).expect("crear");
    let (escritor, soltar) = escritor_que_falla_en(nueva.clone());
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.persistencia.guardado = GuardadoEnSegundoPlano::nuevo(ctx, escritor);
    crate::storage::guardar_proyecto_en_archivo(app.mapa().proyecto(), &anterior)
        .expect("archivo anterior");
    app.anotar_guardado(&anterior);
    pedir_traslado(&mut app, &nueva);
    let _ = soltar.send(());
    assert!(!esperar_los_guardados(&mut app), "el traslado no sale bien");
    let anterior_tras_el_fallo = std::fs::read(&anterior).expect("leer el anterior");

    let otro = Proyecto::nuevo_vacio("Mapa B de la carpeta nueva");
    crate::storage::guardar_proyecto_en_archivo(&otro, &nueva).expect("mapa B");
    app.sustituir_el_mapa_abierto(otro, Some(nueva.clone()), "Abierto");
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    assert!(app.solicitar_guardar());
    // Un segundo Ctrl+S antes de que termine el primero va también a B.
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    assert!(app.solicitar_guardar());
    assert!(esperar_los_guardados(&mut app));

    assert_eq!(
        app.persistencia.ruta_actual.as_deref(),
        Some(nueva.as_path()),
        "el mapa B sigue en su archivo"
    );
    assert_eq!(
        std::fs::read(&anterior).expect("leer el anterior"),
        anterior_tras_el_fallo,
        "el archivo del otro mapa no se toca"
    );
    let en_disco = super::cargar_proyecto_de_archivo(&nueva).expect("mapa B legible");
    assert_eq!(en_disco.nodes.len(), app.mapa.proyecto.nodes.len());
}

/// Un traslado nuevo a la misma carpeta, que sí sale bien, olvida el que falló antes: el
/// Ctrl+S pulsado mientras se hace va a la carpeta nueva.
#[test]
fn un_traslado_nuevo_olvida_el_que_fallo() {
    let datos = super::aislar_datos("traslado_repetido");
    let anterior = datos.carpeta.join("mapa.mmcelt");
    let nueva = datos.carpeta.join("nueva").join("mapa.mmcelt");
    std::fs::create_dir_all(nueva.parent().expect("carpeta nueva")).expect("crear");
    let (escritor, soltar) = escritor_que_falla_en(nueva.clone());
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.persistencia.guardado = GuardadoEnSegundoPlano::nuevo(ctx, escritor);
    crate::storage::guardar_proyecto_en_archivo(app.mapa().proyecto(), &anterior)
        .expect("archivo anterior");
    app.anotar_guardado(&anterior);
    pedir_traslado(&mut app, &nueva);
    let _ = soltar.send(());
    assert!(
        !esperar_los_guardados(&mut app),
        "el primer traslado no sale bien"
    );

    pedir_traslado(&mut app, &nueva);
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    assert!(app.solicitar_guardar());
    assert!(
        esperar_los_guardados(&mut app),
        "el segundo traslado sale bien"
    );

    assert_eq!(
        app.persistencia.ruta_actual.as_deref(),
        Some(nueva.as_path()),
        "el mapa quedó en la carpeta nueva"
    );
    let en_disco = super::cargar_proyecto_de_archivo(&nueva).expect("mapa legible");
    assert_eq!(
        en_disco.nodes.len(),
        app.mapa.proyecto.nodes.len(),
        "el Ctrl+S llegó a la carpeta nueva"
    );
}

/// Una copia en otro sitio, una vez escrita, no cambia el archivo del mapa abierto.
#[test]
fn una_copia_no_cambia_el_archivo_del_mapa() {
    let (escritor, _escritos) = escritor_lento();
    let (mut app, _ctx, ruta, datos) = aplicacion_con_escritor("solo_una_copia", escritor);
    let copia = datos.carpeta.join("copia").join("mapa.mmcelt");
    std::fs::create_dir_all(copia.parent().expect("carpeta de la copia")).expect("crear");

    assert!(crate::guardado_como::ejecutar_guardado_como(
        &mut app,
        &copia,
        crate::guardado_como::AccionGuardarComo::GuardarCopiaEnDestino,
    ));
    assert!(esperar_los_guardados(&mut app));

    assert!(copia.exists(), "la copia se escribió");
    assert_eq!(
        app.persistencia.ruta_actual.as_deref(),
        Some(ruta.as_path()),
        "el mapa sigue en su archivo"
    );
}

/// Una copia de recuperación que espera a que la prueba la suelte y después se escribe de
/// verdad.
fn copias_retenidas() -> (EscritorDeCopias, Sender<()>) {
    let (soltar, retenido) = channel::<()>();
    let retenido = Mutex::new(retenido);
    let copias: EscritorDeCopias = Arc::new(
        move |carpeta: &std::path::Path,
              proyecto: &Proyecto,
              original: Option<&std::path::Path>| {
            let _ = retenido
                .lock()
                .expect("cerrojo de la copia")
                .recv_timeout(PLAZO_DEL_DISCO_RETENIDO);
            crate::autoguardado::escribir_recuperacion_en(carpeta, proyecto, original)
        },
    );
    (copias, soltar)
}

/// Una copia de recuperación que siempre falla, como una carpeta de datos sin permiso.
fn copias_que_fallan() -> EscritorDeCopias {
    Arc::new(
        |carpeta: &std::path::Path, _: &Proyecto, _: Option<&std::path::Path>| {
            Err(crate::error::AppError::escritura(
                carpeta,
                std::io::Error::other("carpeta de datos sin permiso simulada"),
            ))
        },
    )
}

/// Una aplicación con un mapa guardado en su archivo, una carpeta de datos, el autoguardado
/// a punto de comprobar y un cambio sin copiar. El mapa se escribe en el disco de verdad y la
/// copia de recuperación con `copias`.
fn aplicacion_para_copiar(
    nombre: &str,
    escritor: EscritorDeMapas,
    copias: EscritorDeCopias,
) -> (
    crate::aplicacion::AplicacionMapaMental,
    PathBuf,
    PathBuf,
    super::GuardianDatos,
) {
    let datos = super::aislar_datos(nombre);
    let ruta = datos.carpeta.join("mapa.mmcelt");
    let carpeta_datos = datos.carpeta.join("datos");
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.persistencia.guardado = GuardadoEnSegundoPlano::con_escritores(ctx, escritor, copias);
    crate::storage::guardar_proyecto_en_archivo(app.mapa().proyecto(), &ruta).expect("mapa");
    app.anotar_guardado(&ruta);
    app.persistencia.carpeta_datos = Some(carpeta_datos.clone());
    app.persistencia.autoguardado.intervalo = Duration::ZERO;
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    (app, ruta, carpeta_datos, datos)
}

/// Escribe el mapa en el disco de verdad.
fn escritor_en_disco() -> EscritorDeMapas {
    Arc::new(|proyecto: &Proyecto, ruta: &std::path::Path| {
        crate::storage::guardar_proyecto_en_archivo(proyecto, ruta)
    })
}

/// La copia de recuperación periódica no detiene la interfaz aunque el disco tarde.
#[test]
fn la_copia_de_recuperacion_no_espera_al_disco() {
    let (copias, soltar) = copias_retenidas();
    let (mut app, _ruta, carpeta_datos, _datos) =
        aplicacion_para_copiar("copia_sin_esperar", escritor_en_disco(), copias);

    let inicio = Instant::now();
    app.procesar_autoguardado();
    let tardanza = inicio.elapsed();
    let _ = soltar.send(());
    assert!(esperar_los_guardados(&mut app));

    assert!(
        tardanza < TOPE_DEL_HILO_DE_LA_INTERFAZ,
        "pedir la copia tardó {tardanza:?}"
    );
    assert!(crate::autoguardado::ruta_recuperacion_en(&carpeta_datos).exists());
    assert!(!app
        .persistencia
        .autoguardado
        .ha_cambiado_desde_la_copia(&app.mapa.proyecto));
    assert_eq!(
        mensaje_de_estado(&app),
        Texto::AvisoAutoguardadoOk.en(app.idioma())
    );
}

/// Una copia pedida antes de guardar se escribe antes que el guardado, y el guardado la
/// descarta: no queda en el disco una copia de lo que ya está en el archivo.
#[test]
fn una_copia_pedida_antes_de_guardar_no_queda_tras_el_guardado() {
    let (copias, soltar) = copias_retenidas();
    let (mut app, _ruta, carpeta_datos, _datos) =
        aplicacion_para_copiar("copia_y_guardado", escritor_en_disco(), copias);

    app.procesar_autoguardado();
    assert!(app.solicitar_guardar());
    let _ = soltar.send(());
    assert!(esperar_los_guardados(&mut app));

    assert!(
        !crate::autoguardado::ruta_recuperacion_en(&carpeta_datos).exists(),
        "la copia ya escrita se descartó al registrar el guardado"
    );
    assert!(!app.hay_cambios_locales_sin_guardar());
}

/// Con un guardado en curso no se pide copia. Si se pidiera detrás de él, con lo editado
/// después de pedir el guardado, el guardado la descartaría al registrarse y la copia se daría
/// por hecha: lo editado no estaría ni en el archivo ni en la copia, ni pendiente de copiar.
#[test]
fn con_un_guardado_en_curso_no_se_pide_copia() {
    let (escritor, soltar, _escritos) = escritor_retenido();
    let (mut app, _ruta, carpeta_datos, _datos) =
        aplicacion_para_copiar("guardado_y_copia", escritor, copias_retenidas().0);

    assert!(app.solicitar_guardar());
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    app.procesar_autoguardado();
    let _ = soltar.send(());
    assert!(esperar_los_guardados(&mut app));

    let hay_copia = crate::autoguardado::ruta_recuperacion_en(&carpeta_datos).exists();
    let pendiente = app
        .persistencia
        .autoguardado
        .ha_cambiado_desde_la_copia(&app.mapa.proyecto);
    assert!(
        pendiente && !hay_copia,
        "lo editado durante el guardado sigue pendiente de copiar (copia en disco: {hay_copia}, pendiente: {pendiente})"
    );
}

/// Solo se da por copiada la revisión que se escribió: lo editado mientras se escribía la
/// copia sigue pendiente de copiar.
#[test]
fn lo_editado_mientras_se_copia_se_vuelve_a_copiar() {
    let (copias, soltar) = copias_retenidas();
    let (mut app, _ruta, _carpeta_datos, _datos) =
        aplicacion_para_copiar("editar_mientras_se_copia", escritor_en_disco(), copias);

    app.procesar_autoguardado();
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    let _ = soltar.send(());
    assert!(esperar_los_guardados(&mut app));

    assert!(
        app.persistencia
            .autoguardado
            .ha_cambiado_desde_la_copia(&app.mapa.proyecto),
        "lo editado durante la copia no se da por copiado"
    );
}

/// Un fallo al escribir la copia se dice en la barra de estado sin interrumpir, no impide
/// cerrar y deja la revisión pendiente de copiar.
#[test]
fn un_fallo_de_la_copia_se_registra_sin_interrumpir() {
    let (mut app, _ruta, _carpeta_datos, _datos) =
        aplicacion_para_copiar("copia_que_falla", escritor_en_disco(), copias_que_fallan());
    let avisos_antes = app.presentacion.avisos_de_error.len();

    app.procesar_autoguardado();
    assert!(
        esperar_los_guardados(&mut app),
        "un fallo de la copia no cuenta como fallo del guardado"
    );

    assert_eq!(app.presentacion.avisos_de_error.len(), avisos_antes);
    assert_eq!(
        mensaje_de_estado(&app),
        Texto::AvisoAutoguardadoError.en(app.idioma())
    );
    assert!(app
        .persistencia
        .autoguardado
        .ha_cambiado_desde_la_copia(&app.mapa.proyecto));
}

/// Sin hilo, la copia de recuperación se escribe en el momento.
#[test]
fn sin_hilo_la_copia_se_escribe_en_el_momento() {
    let (mut app, _ruta, carpeta_datos, _datos) =
        aplicacion_para_copiar("copia_sin_hilo", escritor_en_disco(), copias_que_fallan());
    app.persistencia.guardado = GuardadoEnSegundoPlano::sin_trabajador(escritor_en_disco());

    app.procesar_autoguardado();

    assert!(crate::autoguardado::ruta_recuperacion_en(&carpeta_datos).exists());
    crate::ui::guardado_del_mapa::procesar_guardados(&mut app);
    assert!(!app
        .persistencia
        .autoguardado
        .ha_cambiado_desde_la_copia(&app.mapa.proyecto));
}

/// Con la ventana de conexiones abierta, el espacio de trabajo solo se vuelve a calcular si
/// cambia el archivo del mapa o la preferencia.
#[test]
fn el_espacio_de_trabajo_solo_se_calcula_si_cambia_el_mapa() {
    let datos = super::aislar_datos("espacio_calculado");
    let primera = datos.carpeta.join("una");
    let segunda = datos.carpeta.join("otra");
    std::fs::create_dir_all(&primera).expect("crear");
    std::fs::create_dir_all(&segunda).expect("crear");
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.persistencia.ruta_actual = Some(primera.join("mapa.mmcelt"));
    let marca = PathBuf::from("sin calcular otra vez");

    crate::ui::conexiones_modal::sincronizar_el_espacio_si_cambio(&mut app);
    app.agentes_mut().espacio_de_trabajo = marca.clone();
    crate::ui::conexiones_modal::sincronizar_el_espacio_si_cambio(&mut app);
    assert_eq!(
        app.agentes().espacio_de_trabajo,
        marca,
        "con lo mismo, no se vuelve a calcular"
    );

    app.persistencia.ruta_actual = Some(segunda.join("mapa.mmcelt"));
    crate::ui::conexiones_modal::sincronizar_el_espacio_si_cambio(&mut app);
    assert_ne!(
        app.agentes().espacio_de_trabajo,
        marca,
        "con otro archivo, se calcula de nuevo"
    );
}

/// Al cerrar la ventana de conexiones se olvida con qué se calculó el espacio de trabajo: al
/// volver a abrirla se calcula de nuevo, porque entretanto la carpeta pudo crearse o moverse.
#[test]
fn cerrar_la_ventana_de_conexiones_olvida_el_espacio_calculado() {
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.agentes_mut().espacio_calculado_para = Some((String::new(), None));
    app.presentacion_mut().ventanas().modal_conexiones = false;

    crate::ui::conexiones_modal::dibujar_modal_conexiones(&mut app, &ctx);

    assert!(app.agentes().espacio_calculado_para.is_none());
}

/// La vista previa del prompt solo se compone cuando cambia el borrador.
#[test]
fn la_vista_previa_solo_se_compone_si_cambia_el_borrador() {
    use crate::ui::sesion_agente_modal::{componer_vista_previa, vista_previa_al_dia};
    let (raiz, _contexto, borrador) = super::datos_de_expediente("vista_previa_al_dia");
    let mut otro = borrador.clone();
    otro.encargo.push_str(" y algo más");
    let de_borrador = componer_vista_previa(&borrador).expect("vista del borrador");
    let de_otro = componer_vista_previa(&otro).expect("vista del otro");
    assert_ne!(de_borrador, de_otro);

    let mut compuesta = Some((borrador.clone(), Ok(de_otro.clone())));
    assert_eq!(
        vista_previa_al_dia(&mut compuesta, &borrador).as_ref().ok(),
        Some(&de_otro),
        "con el mismo borrador se usa la ya compuesta"
    );
    let mut compuesta = Some((otro.clone(), Ok(de_otro.clone())));
    assert_eq!(
        vista_previa_al_dia(&mut compuesta, &borrador).as_ref().ok(),
        Some(&de_borrador),
        "con otro borrador se compone de nuevo y se ve el texto nuevo"
    );
    let mut vacia = None;
    assert_eq!(
        vista_previa_al_dia(&mut vacia, &borrador).as_ref().ok(),
        Some(&de_borrador)
    );
    std::fs::remove_dir_all(raiz).expect("limpiar el expediente");
}
