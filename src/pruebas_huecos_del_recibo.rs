//! Lo que no vigilaba ninguna prueba del recibo de entrega y del envío.
//!
//! - Un recibo ilegible llega al registro de errores.
//! - Un recibo dañado se registra una vez por cada contenido distinto, no en cada lectura,
//!   y otra vez si vuelve después de desaparecer o de un recibo bueno.
//! - Si el envío falla después de guardar, el mapa queda guardado, pero no cuenta como
//!   entregado al agente: no se espera su trabajo ni queda bloqueado.

use super::carpeta_temporal_contexto;
use super::pruebas_bloqueo::escribir_recibo;
use super::pruebas_vigilancia::encolar_envio_de_un_mapa_sin_archivo;
use crate::bloqueo_por_agente::{
    comprobar_el_fin, comprobar_el_fin_con, BloqueoPorAgente, INTERVALO_DE_LECTURA_DEL_RECIBO,
};
use crate::devolucion_agentes::{CONTEXTO_DEL_RECIBO, RUTA_DEL_RECIBO};
use crate::envio_agente::EstadoEnvio;
use crate::error::AppError;
use crate::model::Proyecto;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Cuántas veces se lee el mismo recibo dañado mientras dura el bloqueo.
const LECTURAS_DEL_MISMO_RECIBO: usize = 10;

/// Un recibo que no es JSON.
const RECIBO_DANADO: &str = "{ no es json";

/// Otro recibo que tampoco es JSON, con un contenido distinto del primero.
const OTRO_RECIBO_DANADO: &str = "[ tampoco es un recibo";

/// Tiempo máximo de espera del envío en segundo plano.
const ESPERA_MAXIMA: Duration = super::ESPERA_DE_UN_TRABAJO_CON_DISCO;

/// Crea una carpeta de proyecto con un mapa y lo bloquea, como al enviarlo a un agente.
/// Devuelve la carpeta, la ruta del mapa y el bloqueo.
fn un_mapa_bloqueado(nombre: &str) -> (PathBuf, PathBuf, BloqueoPorAgente) {
    let raiz = carpeta_temporal_contexto(nombre);
    let ruta = raiz.join("mapa.mmcelt");
    std::fs::write(&ruta, "mapa").expect("escribir el mapa");
    let mut bloqueo = BloqueoPorAgente::default();
    bloqueo.bloquear(&Proyecto::nuevo_vacio("Prueba"), &raiz, None);
    (raiz, ruta, bloqueo)
}

/// Deja en `raiz` un recibo con `contenido`, que no es un recibo válido.
fn estropear_el_recibo(raiz: &Path, contenido: &str) {
    let ruta = raiz.join(RUTA_DEL_RECIBO);
    if let Some(carpeta) = ruta.parent() {
        std::fs::create_dir_all(carpeta).expect("carpeta del recibo");
    }
    std::fs::write(ruta, contenido).expect("estropear el recibo");
}

/// Mira el recibo una vez, como el trabajador del fin del agente, registrando con `registrar`.
fn mirar_el_recibo(
    bloqueo: &mut BloqueoPorAgente,
    raiz: &Path,
    ruta: &Path,
    ahora: Instant,
    registrar: &dyn Fn(&AppError),
) {
    let peticion = bloqueo
        .pedir_comprobacion(raiz, ruta, ahora)
        .expect("toca mirar el recibo");
    assert!(
        !bloqueo.anotar_comprobacion(comprobar_el_fin_con(&peticion, registrar)),
        "un recibo dañado no da por terminado el trabajo"
    );
}

/// Un recibo ilegible deja el mapa bloqueado: tiene que quedar en `mmcelt-errores.log`.
#[test]
fn un_recibo_ilegible_llega_al_registro_de_errores() {
    let (raiz, ruta, mut bloqueo) = un_mapa_bloqueado("recibo-al-registro");
    estropear_el_recibo(&raiz, RECIBO_DANADO);

    let peticion = bloqueo
        .pedir_comprobacion(&raiz, &ruta, Instant::now())
        .expect("toca mirar el recibo");
    assert!(!bloqueo.anotar_comprobacion(comprobar_el_fin(&peticion)));

    let registro = crate::error::ruta_del_registro_de_errores().expect("hay archivo de registro");
    let contenido = std::fs::read(&registro).expect("leer el registro de errores");
    let contenido = String::from_utf8_lossy(&contenido);
    let carpeta = raiz
        .file_name()
        .and_then(|nombre| nombre.to_str())
        .expect("nombre de la carpeta");
    assert!(
        contenido
            .lines()
            .any(|linea| linea.contains(CONTEXTO_DEL_RECIBO) && linea.contains(carpeta)),
        "el recibo ilegible de {carpeta} no está en {}",
        registro.display()
    );
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Diez lecturas del mismo recibo dañado dejan una sola línea; un contenido distinto, otra.
#[test]
fn un_recibo_danado_se_registra_una_vez_por_contenido() {
    let (raiz, ruta, mut bloqueo) = un_mapa_bloqueado("recibo-danado-repetido");
    let registrados = RefCell::new(Vec::<String>::new());
    let registrar = |error: &AppError| registrados.borrow_mut().push(error.to_string());

    estropear_el_recibo(&raiz, RECIBO_DANADO);
    let mut ahora = Instant::now();
    for _ in 0..LECTURAS_DEL_MISMO_RECIBO {
        mirar_el_recibo(&mut bloqueo, &raiz, &ruta, ahora, &registrar);
        ahora += INTERVALO_DE_LECTURA_DEL_RECIBO;
    }
    assert_eq!(
        registrados.borrow().len(),
        1,
        "el mismo recibo dañado se registra una vez: {:?}",
        registrados.borrow()
    );

    estropear_el_recibo(&raiz, OTRO_RECIBO_DANADO);
    mirar_el_recibo(&mut bloqueo, &raiz, &ruta, ahora, &registrar);
    assert_eq!(
        registrados.borrow().len(),
        2,
        "un recibo dañado distinto se registra también: {:?}",
        registrados.borrow()
    );
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Lo que le pasa al recibo entre los dos dañados iguales.
type PasoIntermedio = dyn Fn(&Path);

/// Si entre dos recibos dañados iguales el recibo desaparece o el agente deja uno bueno, el
/// segundo es un fallo nuevo y se registra otra vez: la huella del último registrado se olvida
/// en cuanto no hay recibo dañado. El recibo bueno es una entrega parcial, que no termina el
/// bloqueo.
#[test]
fn un_recibo_danado_que_vuelve_tras_uno_bueno_o_ninguno_se_registra_otra_vez() {
    let borrarlo = |raiz: &Path| {
        std::fs::remove_file(raiz.join(RUTA_DEL_RECIBO)).expect("borrar el recibo");
    };
    let dejar_uno_bueno = |raiz: &Path| {
        escribir_recibo(raiz, "mapa.mmcelt", false);
    };
    let casos: [(&str, &PasoIntermedio); 2] = [
        ("recibo-danado-tras-ninguno", &borrarlo),
        ("recibo-danado-tras-uno-bueno", &dejar_uno_bueno),
    ];

    for (nombre, entre_medias) in casos {
        let (raiz, ruta, mut bloqueo) = un_mapa_bloqueado(nombre);
        let registrados = RefCell::new(Vec::<String>::new());
        let registrar = |error: &AppError| registrados.borrow_mut().push(error.to_string());
        let mut ahora = Instant::now();

        estropear_el_recibo(&raiz, RECIBO_DANADO);
        mirar_el_recibo(&mut bloqueo, &raiz, &ruta, ahora, &registrar);
        ahora += INTERVALO_DE_LECTURA_DEL_RECIBO;

        entre_medias(&raiz);
        mirar_el_recibo(&mut bloqueo, &raiz, &ruta, ahora, &registrar);
        ahora += INTERVALO_DE_LECTURA_DEL_RECIBO;
        assert_eq!(
            registrados.borrow().len(),
            1,
            "{nombre}: ni un recibo bueno ni su falta se registran: {:?}",
            registrados.borrow()
        );

        estropear_el_recibo(&raiz, RECIBO_DANADO);
        mirar_el_recibo(&mut bloqueo, &raiz, &ruta, ahora, &registrar);
        assert_eq!(
            registrados.borrow().len(),
            2,
            "{nombre}: el mismo recibo dañado, al volver, se registra otra vez: {:?}",
            registrados.borrow()
        );
        std::fs::remove_dir_all(raiz).expect("limpiar");
    }
}

/// El envío guarda el mapa y después falla al escribir el documento para el agente. Lo
/// guardado queda como guardado, pero el envío no cuenta como entregado: no queda preparado,
/// no se vigila el archivo a la espera del agente y el mapa no queda bloqueado.
#[test]
fn si_el_envio_falla_tras_guardar_no_cuenta_como_entregado() {
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = carpeta_temporal_contexto("envio-falla-tras-guardar");
    app.agentes.trabajador =
        crate::envio_agente::EnvioEnSegundoPlano::con_funcion(ctx.clone(), |trabajo| {
            crate::storage::guardar_proyecto_en_archivo(&trabajo.proyecto, &trabajo.ruta_mapa)
                .expect("guardar el mapa");
            crate::envio_agente::ResultadoTrabajoEnvio {
                instantanea: crate::envio_agente::instantanea_guardada(&trabajo.proyecto),
                huella_guardada: crate::proyectos::huella(&trabajo.ruta_mapa),
                mapa_guardado: true,
                resultado: Err(AppError::Escritura {
                    ruta: trabajo.ruta_mapa.with_extension("md"),
                    origen: std::io::Error::other("el disco rechaza el documento"),
                }),
                ruta_mapa: trabajo.ruta_mapa,
            }
        });
    let ruta = encolar_envio_de_un_mapa_sin_archivo(&mut app, &raiz);
    app.agentes
        .bloqueo
        .bloquear(&app.mapa.proyecto, &raiz, None);

    let limite = Instant::now() + ESPERA_MAXIMA;
    while app.agentes.envio == EstadoEnvio::Preparando {
        app.procesar_eventos_de_envio(&ctx);
        assert!(Instant::now() < limite, "el envío no terminó");
        std::thread::sleep(Duration::from_millis(2));
    }

    assert_eq!(app.agentes.envio, EstadoEnvio::Fallido);
    assert!(
        app.persistencia.vigilante.is_none(),
        "no se espera la entrega de un envío fallido"
    );
    assert!(!app.agentes.bloqueo.esta_bloqueado());
    assert_eq!(
        app.persistencia.ruta_actual.as_deref(),
        Some(ruta.as_path())
    );
    assert_eq!(
        app.persistencia.ultima_huella_guardada,
        crate::proyectos::huella(&ruta),
        "lo que se escribió cuenta como guardado"
    );
    assert!(!app.hay_cambios_locales_sin_guardar());
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}
