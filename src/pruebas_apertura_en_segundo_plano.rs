//! Pruebas de abrir, escanear e importar en segundo plano: no detienen la ventana, colocan el
//! mapa por la puerta común, informan de los errores, no se pisan dos aperturas, respetan el
//! bloqueo por un agente y siguen funcionando si no se puede crear el hilo.

use crate::apertura_en_segundo_plano::{
    abridor_con, trabajador_de_aperturas, Abridor, ClaseDeApertura, LectorDeMapas, MapaAbierto,
};
use crate::model::Proyecto;
use crate::textos::Texto;
use crate::ui::apertura_del_mapa::{pedir_apertura, procesar_aperturas, se_puede_abrir};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Lo que un abridor retenido espera a que la prueba lo suelte antes de seguir.
///
/// Es mucho más que el tope del hilo de la interfaz: si la apertura volviera a ese hilo, la
/// llamada tardaría esto y la prueba lo vería.
const PLAZO_DE_LA_LECTURA_RETENIDA: Duration = Duration::from_secs(2);

/// Lo más que puede tardar en volver el fotograma que pide la apertura.
const TOPE_DEL_HILO_DE_LA_INTERFAZ: Duration = Duration::from_secs(1);

/// Lo más que se espera a que el trabajador termine una apertura: la espera de cuelgue común de
/// los trabajos con disco. Con 5 s, una batería de Windows lenta daba un rojo que no era un fallo.
const ESPERA_DEL_TRABAJADOR: Duration = super::ESPERA_DE_UN_TRABAJO_CON_DISCO;

/// El título del mapa que devuelve el abridor retenido.
const TITULO_ABIERTO: &str = "Mapa abierto en segundo plano";

/// Un abridor que espera a que la prueba lo suelte, cuenta cuántas veces se le llamó y
/// devuelve un mapa con [`TITULO_ABIERTO`] y el archivo pedido.
fn abridor_retenido() -> (Abridor, Sender<()>, Arc<AtomicUsize>) {
    let (soltar, retenido) = channel::<()>();
    let retenido = Mutex::new(retenido);
    let llamadas = Arc::new(AtomicUsize::new(0));
    let contadas = llamadas.clone();
    let abridor: Abridor = Arc::new(move |peticion| {
        contadas.fetch_add(1, Ordering::SeqCst);
        let _ = retenido
            .lock()
            .expect("cerrojo del abridor")
            .recv_timeout(PLAZO_DE_LA_LECTURA_RETENIDA);
        MapaAbierto::Listo {
            proyecto: Box::new(Proyecto::nuevo_vacio(TITULO_ABIERTO)),
            archivo: Some(peticion.ruta.clone()),
            aviso: String::new(),
        }
    });
    (abridor, soltar, llamadas)
}

/// El abridor de verdad, que lee los mapas del disco.
fn abridor_en_disco() -> Abridor {
    let lector: LectorDeMapas =
        Arc::new(|ruta: &std::path::Path| crate::storage::cargar_proyecto_de_archivo(ruta));
    abridor_con(lector)
}

/// Una aplicación de prueba con su trabajador de aperturas puesto a `abridor`.
fn aplicacion_con_abridor(abridor: Abridor) -> crate::aplicacion::AplicacionMapaMental {
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.persistencia.apertura = trabajador_de_aperturas(ctx, abridor);
    app
}

/// Recoge aperturas hasta que no quede ninguna en curso, o falla si tarda demasiado.
fn esperar_la_apertura(app: &mut crate::aplicacion::AplicacionMapaMental) {
    let limite = Instant::now() + ESPERA_DEL_TRABAJADOR;
    while !se_puede_abrir(app) {
        assert!(Instant::now() < limite, "la apertura no terminó a tiempo");
        procesar_aperturas(app);
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Lo que dice la barra de estado.
fn mensaje_de_estado(app: &crate::aplicacion::AplicacionMapaMental) -> String {
    app.presentacion
        .mensaje_de_estado
        .as_ref()
        .map(|(texto, _)| texto.clone())
        .unwrap_or_default()
}

/// Abrir un mapa no detiene la ventana aunque el disco tarde, y la barra lo dice.
#[test]
fn abrir_no_espera_a_que_el_disco_termine() {
    let (abridor, soltar, _llamadas) = abridor_retenido();
    let mut app = aplicacion_con_abridor(abridor);
    let ruta = PathBuf::from("mapa_lento.mmcelt");

    let inicio = Instant::now();
    pedir_apertura(&mut app, ClaseDeApertura::Abrir, ruta.clone());
    let tardanza = inicio.elapsed();
    let barra = mensaje_de_estado(&app);
    let _ = soltar.send(());
    esperar_la_apertura(&mut app);

    assert!(
        tardanza < TOPE_DEL_HILO_DE_LA_INTERFAZ,
        "pedir la apertura tardó {tardanza:?}"
    );
    assert_eq!(barra, Texto::EstadoAbriendoElMapa.en(app.idioma()));
    assert_eq!(app.mapa.proyecto.title, TITULO_ABIERTO);
    assert_eq!(
        app.persistencia.ruta_actual.as_deref(),
        Some(ruta.as_path())
    );
}

/// El mapa abierto entra por la puerta común: el que había deja su copia de recuperación y el
/// abierto pasa a tener su archivo.
#[test]
fn lo_abierto_entra_por_la_puerta_comun() {
    let datos = super::aislar_datos("abrir_por_la_puerta_comun");
    let ruta = datos.carpeta.join("otro.mmcelt");
    let otro = Proyecto::nuevo_vacio("Otro mapa del disco");
    crate::storage::guardar_proyecto_en_archivo(&otro, &ruta).expect("otro mapa");
    let mut app = aplicacion_con_abridor(abridor_en_disco());
    let carpeta_datos = datos.carpeta.join("datos");
    app.persistencia.carpeta_datos = Some(carpeta_datos.clone());
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    let nodos_del_anterior = app.mapa.proyecto.nodes.len();

    pedir_apertura(&mut app, ClaseDeApertura::Abrir, ruta.clone());
    esperar_la_apertura(&mut app);

    assert_eq!(app.mapa.proyecto.title, "Otro mapa del disco");
    assert_eq!(
        app.persistencia.ruta_actual.as_deref(),
        Some(ruta.as_path())
    );
    let copia = crate::autoguardado::ruta_recuperacion_en(&carpeta_datos);
    let texto = std::fs::read_to_string(&copia).expect("copia del mapa anterior");
    let recuperacion: crate::autoguardado::Recuperacion =
        serde_json::from_str(&texto).expect("copia legible");
    assert_eq!(
        recuperacion.proyecto.nodes.len(),
        nodos_del_anterior,
        "lo editado antes de abrir queda en la copia"
    );
}

/// Importar un OPML en segundo plano coloca el mapa del documento, sin archivo.
#[test]
fn importar_un_opml_coloca_su_mapa_sin_archivo() {
    let datos = super::aislar_datos("importar_opml_en_segundo_plano");
    let ruta = datos.carpeta.join("documento.opml");
    let mut documento = Proyecto::nuevo_vacio("Documento OPML");
    let raiz = documento.root_id;
    documento.anadir_hijo(raiz, "Hijo del documento");
    std::fs::write(
        &ruta,
        crate::exportacion_opml::exportar_a_opml(&documento).expect("exportar el documento"),
    )
    .expect("escribir el OPML");
    let mut app = aplicacion_con_abridor(abridor_en_disco());
    app.anotar_guardado(&datos.carpeta.join("mapa.mmcelt"));

    pedir_apertura(&mut app, ClaseDeApertura::ImportarOpml, ruta);
    esperar_la_apertura(&mut app);

    assert_eq!(
        app.mapa.proyecto.nodes.len(),
        2,
        "llega el mapa del documento"
    );
    assert!(
        app.persistencia.ruta_actual.is_none(),
        "un mapa importado no tiene archivo"
    );
}

/// Un error al abrir se informa como antes, con su contexto, y el mapa abierto no cambia.
#[test]
fn un_error_al_abrir_se_informa_y_el_mapa_no_cambia() {
    let datos = super::aislar_datos("abrir_lo_que_no_existe");
    let mut app = aplicacion_con_abridor(abridor_en_disco());
    let titulo = app.mapa.proyecto.title.clone();
    let avisos_antes = app.presentacion.avisos_de_error.len();

    pedir_apertura(
        &mut app,
        ClaseDeApertura::Abrir,
        datos.carpeta.join("no_existe.mmcelt"),
    );
    esperar_la_apertura(&mut app);

    assert_eq!(app.presentacion.avisos_de_error.len(), avisos_antes + 1);
    assert_eq!(app.mapa.proyecto.title, titulo);
}

/// Con una apertura en curso no se pide otra: los botones se desactivan y la segunda
/// petición se descarta.
#[test]
fn con_una_apertura_en_curso_no_se_pide_otra() {
    let (abridor, soltar, llamadas) = abridor_retenido();
    let mut app = aplicacion_con_abridor(abridor);

    pedir_apertura(
        &mut app,
        ClaseDeApertura::Abrir,
        PathBuf::from("primero.mmcelt"),
    );
    let se_podia_abrir = se_puede_abrir(&app);
    pedir_apertura(
        &mut app,
        ClaseDeApertura::Abrir,
        PathBuf::from("segundo.mmcelt"),
    );
    let _ = soltar.send(());
    esperar_la_apertura(&mut app);

    assert!(!se_podia_abrir, "con una en curso no se puede abrir otra");
    assert_eq!(llamadas.load(Ordering::SeqCst), 1, "la segunda no se pidió");
    assert_eq!(
        app.persistencia.ruta_actual.as_deref(),
        Some(std::path::Path::new("primero.mmcelt"))
    );
    assert!(se_puede_abrir(&app), "terminada, se puede abrir otra");
}

/// Si el mapa queda bloqueado por un agente mientras se abre otro, el abierto no lo sustituye
/// y se avisa.
#[test]
fn con_el_mapa_bloqueado_lo_abierto_no_lo_sustituye() {
    let datos = super::aislar_datos("abrir_con_el_mapa_bloqueado");
    let (abridor, soltar, _llamadas) = abridor_retenido();
    let mut app = aplicacion_con_abridor(abridor);
    let titulo = app.mapa.proyecto.title.clone();

    pedir_apertura(
        &mut app,
        ClaseDeApertura::Abrir,
        PathBuf::from("otro.mmcelt"),
    );
    app.agentes
        .bloqueo
        .bloquear(&app.mapa.proyecto, &datos.carpeta, None);
    let _ = soltar.send(());
    esperar_la_apertura(&mut app);

    assert_eq!(app.mapa.proyecto.title, titulo, "el mapa bloqueado sigue");
    assert_eq!(
        mensaje_de_estado(&app),
        Texto::AvisoBloqueoEdicionRechazada.en(app.idioma())
    );
}

/// Sin hilo, la apertura se hace en el momento y se coloca en el siguiente fotograma.
#[test]
fn sin_hilo_se_abre_en_el_momento() {
    let datos = super::aislar_datos("abrir_sin_hilo");
    let ruta = datos.carpeta.join("otro.mmcelt");
    crate::storage::guardar_proyecto_en_archivo(&Proyecto::nuevo_vacio("Sin hilo"), &ruta)
        .expect("otro mapa");
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    app.persistencia.apertura =
        crate::trabajador_unico::TrabajadorUnico::sin_hilo(abridor_en_disco());

    pedir_apertura(&mut app, ClaseDeApertura::Abrir, ruta);
    procesar_aperturas(&mut app);

    assert_eq!(app.mapa.proyecto.title, "Sin hilo");
}

/// Reabrir el mapa con un guardado en curso trae lo guardado: lo leído antes de que el guardado
/// terminara se vuelve a leer.
#[test]
fn reabrir_el_mapa_mientras_se_guarda_trae_lo_guardado() {
    let datos = super::aislar_datos("reabrir_mientras_se_guarda");
    let ruta = datos.carpeta.join("mapa.mmcelt");
    let (soltar, retenido) = channel::<()>();
    let retenido = Mutex::new(retenido);
    let escritor: crate::guardado_en_segundo_plano::EscritorDeMapas =
        Arc::new(move |proyecto: &Proyecto, destino: &std::path::Path| {
            let _ = retenido
                .lock()
                .expect("cerrojo del escritor")
                .recv_timeout(PLAZO_DE_LA_LECTURA_RETENIDA);
            crate::storage::guardar_proyecto_en_archivo(proyecto, destino)
        });
    let mut app = aplicacion_con_abridor(abridor_en_disco());
    app.persistencia.guardado = crate::guardado_en_segundo_plano::GuardadoEnSegundoPlano::nuevo(
        egui::Context::default(),
        escritor,
    );
    crate::storage::guardar_proyecto_en_archivo(app.mapa().proyecto(), &ruta).expect("mapa");
    app.anotar_guardado(&ruta);
    app.anadir_hijo_al_seleccionado();
    app.confirmar_edicion_del_titulo();
    let nodos_guardados = app.mapa.proyecto.nodes.len();
    assert!(app.solicitar_guardar());

    pedir_apertura(&mut app, ClaseDeApertura::Abrir, ruta.clone());
    std::thread::sleep(Duration::from_millis(300));
    let _ = soltar.send(());
    esperar_la_apertura(&mut app);

    assert_eq!(
        app.mapa.proyecto.nodes.len(),
        nodos_guardados,
        "lo abierto es lo que quedó guardado"
    );
}

/// Escanear una carpeta coloca su mapa sin archivo: guardarlo después no pisa el mapa de antes.
#[test]
fn escanear_una_carpeta_coloca_su_mapa_sin_archivo() {
    let datos = super::aislar_datos("escanear_en_segundo_plano");
    let carpeta = datos.carpeta.join("repositorio");
    std::fs::create_dir_all(&carpeta).expect("carpeta que escanear");
    std::fs::write(carpeta.join("leeme.txt"), "texto").expect("archivo de la carpeta");
    let mut app = aplicacion_con_abridor(abridor_en_disco());
    app.anotar_guardado(&datos.carpeta.join("mapa.mmcelt"));

    pedir_apertura(&mut app, ClaseDeApertura::Escanear, carpeta);
    esperar_la_apertura(&mut app);

    assert!(
        app.persistencia.ruta_actual.is_none(),
        "un mapa escaneado no tiene archivo"
    );
}

/// Con una apertura en curso no se empieza otro mapa, tampoco con Ctrl+N: el que se abre lo
/// taparía al llegar.
#[test]
fn con_una_apertura_en_curso_no_se_empieza_otro_mapa() {
    let (abridor, soltar, _llamadas) = abridor_retenido();
    let mut app = aplicacion_con_abridor(abridor);
    pedir_apertura(
        &mut app,
        ClaseDeApertura::Abrir,
        PathBuf::from("lento.mmcelt"),
    );
    let titulo = app.mapa.proyecto.title.clone();

    crate::aplicacion::abrir_un_mapa_nuevo(&mut app);
    let titulo_tras_nuevo = app.mapa.proyecto.title.clone();
    let _ = soltar.send(());
    esperar_la_apertura(&mut app);

    assert_eq!(titulo_tras_nuevo, titulo, "no se empezó otro mapa");
    assert_eq!(app.mapa.proyecto.title, TITULO_ABIERTO);
}

/// Un escritor de mapas que espera a que la prueba lo suelte antes de escribir.
fn escritor_retenido() -> (
    crate::guardado_en_segundo_plano::EscritorDeMapas,
    Sender<()>,
) {
    let (soltar, retenido) = channel::<()>();
    let retenido = Mutex::new(retenido);
    let escritor: crate::guardado_en_segundo_plano::EscritorDeMapas =
        Arc::new(move |proyecto: &Proyecto, destino: &std::path::Path| {
            let _ = retenido
                .lock()
                .expect("cerrojo del escritor")
                .recv_timeout(PLAZO_DE_LA_LECTURA_RETENIDA);
            crate::storage::guardar_proyecto_en_archivo(proyecto, destino)
        });
    (escritor, soltar)
}

/// Una aplicación con un mapa de dos ramas guardado en su archivo, una copia vieja en `copia` y
/// el guardado retenido; devuelve cuántos nodos tiene el mapa.
fn aplicacion_con_copia_vieja(
    carpeta: &std::path::Path,
    copia: &std::path::Path,
) -> (crate::aplicacion::AplicacionMapaMental, Sender<()>, usize) {
    std::fs::create_dir_all(copia.parent().expect("carpeta de la copia")).expect("crear");
    crate::storage::guardar_proyecto_en_archivo(&Proyecto::nuevo_vacio("Viejo"), copia)
        .expect("copia vieja");
    let (escritor, soltar) = escritor_retenido();
    let mut app = aplicacion_con_abridor(abridor_en_disco());
    app.persistencia.guardado = crate::guardado_en_segundo_plano::GuardadoEnSegundoPlano::nuevo(
        egui::Context::default(),
        escritor,
    );
    let ruta = carpeta.join("mapa.mmcelt");
    crate::storage::guardar_proyecto_en_archivo(app.mapa().proyecto(), &ruta).expect("mapa");
    app.anotar_guardado(&ruta);
    for _ in 0..2 {
        app.anadir_hijo_al_seleccionado();
        app.confirmar_edicion_del_titulo();
    }
    let nodos = app.mapa.proyecto.nodes.len();
    (app, soltar, nodos)
}

/// Abrir un archivo mientras se escribe en él una copia del mapa trae la copia: no se empieza a
/// leer hasta que termina.
#[test]
fn abrir_la_copia_mientras_se_escribe_trae_la_copia() {
    let datos = super::aislar_datos("abrir_copia_escribiendose");
    let copia = datos.carpeta.join("otra").join("copia.mmcelt");
    let (mut app, soltar, nodos) = aplicacion_con_copia_vieja(&datos.carpeta, &copia);
    assert!(crate::guardado_como::ejecutar_guardado_como(
        &mut app,
        &copia,
        crate::guardado_como::AccionGuardarComo::GuardarCopiaEnDestino,
    ));

    pedir_apertura(&mut app, ClaseDeApertura::Abrir, copia.clone());
    std::thread::sleep(Duration::from_millis(300));
    let _ = soltar.send(());
    esperar_la_apertura(&mut app);

    assert_eq!(
        app.mapa.proyecto.nodes.len(),
        nodos,
        "lo abierto es la copia"
    );
}

/// Si se escribe una copia en el archivo que se está abriendo después de empezar a leerlo, se
/// vuelve a leer al terminar la copia.
#[test]
fn una_copia_pedida_mientras_se_lee_hace_volver_a_leer() {
    let datos = super::aislar_datos("copia_mientras_se_lee");
    let copia = datos.carpeta.join("otra").join("copia.mmcelt");
    let (mut app, soltar, nodos) = aplicacion_con_copia_vieja(&datos.carpeta, &copia);

    pedir_apertura(&mut app, ClaseDeApertura::Abrir, copia.clone());
    std::thread::sleep(Duration::from_millis(300));
    assert!(crate::guardado_como::ejecutar_guardado_como(
        &mut app,
        &copia,
        crate::guardado_como::AccionGuardarComo::GuardarCopiaEnDestino,
    ));
    std::thread::sleep(Duration::from_millis(100));
    let _ = soltar.send(());
    esperar_la_apertura(&mut app);

    assert_eq!(
        app.mapa.proyecto.nodes.len(),
        nodos,
        "lo abierto es la copia"
    );
}
