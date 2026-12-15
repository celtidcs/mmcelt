//! Encolar un encargo en la conversación abierta de Codex con `codex queue`.
//!
//! `codex queue --thread <hilo> --message <texto> --resume` deja el mensaje en la cola de esa
//! conversación y la reanuda si no está cargada (referencia oficial de la orden:
//! <https://learn.chatgpt.com/docs/developer-commands?surface=cli>). Se lanza sin intérprete de
//! órdenes y sin ventana, con cada argumento aparte, y se lee su salida para saber si llegó.

use super::super::OrdenCli;
use std::io::Read;
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

/// Lo más que se espera a `codex queue` antes de darla por fallida.
///
/// Treinta segundos: una orden atascada no puede retener el envío para siempre, y es el tope con
/// el que la misma orden se usa en otra herramienta de este equipo sin que haya hecho falta más.
const ESPERA_MAXIMA_DE_LA_COLA: Duration = Duration::from_secs(30);

/// Cada cuánto se mira si `codex queue` ha terminado.
const CADENCIA_DE_LA_ESPERA: Duration = Duration::from_millis(200);

/// Palabras con que empieza una línea de advertencia o de error de Codex: con ellas, un código
/// cero no acredita la entrega, porque una reanudación fallida puede terminar con cero.
const PALABRAS_DE_FALLO: [&str; 5] = ["warning", "error", "failed", "unable", "advertencia"];

/// Comienzo de la línea con que `codex queue` confirma que el mensaje está en la cola.
const CONFIRMACION_DE_LA_COLA: &str = "queued message ";

/// Advertencia de `codex queue` cuando el mensaje queda en la cola pero no puede reanudar la
/// conversación. La conversación abierta lo recoge sola al terminar su turno.
const ADVERTENCIA_EN_LA_COLA_SIN_REANUDAR: &str =
    "warning: message was queued, but could not resume";

/// Qué pasó con el encargo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ResultadoDeLaCola {
    /// Codex lo aceptó.
    Aceptada,
    /// Está en la cola, pero Codex no pudo reanudar la conversación; la abierta lo recoge al
    /// terminar su turno.
    EnLaColaSinReanudar,
    /// No consta que llegara. Lleva el motivo para el registro.
    NoAcreditada(String),
}

/// Quien lanza `codex queue`. Las pruebas lo sustituyen para no ejecutar nada.
pub(crate) trait ColaDeCodex {
    /// Ejecuta `orden`, que ya lleva los argumentos de [`argumentos_de_la_cola`], y dice si el
    /// encargo llegó.
    fn encolar(&self, orden: &OrdenCli) -> ResultadoDeLaCola;
}

/// La cola de verdad: lanza el ejecutable de Codex confirmado por la persona.
pub(crate) struct ColaDelSistema;

impl ColaDeCodex for ColaDelSistema {
    fn encolar(&self, orden: &OrdenCli) -> ResultadoDeLaCola {
        if let Err(error) = super::super::verificar_ejecutable(&orden.ejecutable_confirmado) {
            return ResultadoDeLaCola::NoAcreditada(error.to_string());
        }
        let mut comando = std::process::Command::new(&orden.programa);
        super::super::ajustar_la_cuenta(orden, &mut comando);
        sin_ventana(&mut comando);
        let hijo = comando
            .args(&orden.argumentos)
            .current_dir(&orden.directorio)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        match hijo {
            Ok(hijo) => match esperar_la_salida(hijo, ESPERA_MAXIMA_DE_LA_COLA) {
                Ok((codigo, salida)) => interpretar_la_salida(codigo, &salida),
                Err(motivo) => ResultadoDeLaCola::NoAcreditada(motivo),
            },
            Err(error) => ResultadoDeLaCola::NoAcreditada(error.to_string()),
        }
    }
}

/// En Windows, que la orden no abra una ventana de consola vacía mientras dura.
#[cfg(windows)]
fn sin_ventana(comando: &mut std::process::Command) {
    use std::os::windows::process::CommandExt;

    /// Bandera de `CreateProcess` que crea el proceso sin ventana de consola.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    comando.creation_flags(CREATE_NO_WINDOW);
}

/// Fuera de Windows no hay ventana que evitar.
#[cfg(not(windows))]
fn sin_ventana(_comando: &mut std::process::Command) {}

/// Los argumentos de `codex queue` para dejar `mensaje` en el hilo `hilo`, con la raíz del
/// proyecto en `-C`.
pub(crate) fn argumentos_de_la_cola(hilo: &str, mensaje: String, raiz: String) -> Vec<String> {
    vec![
        "queue".to_owned(),
        "--thread".to_owned(),
        hilo.to_owned(),
        "--message".to_owned(),
        mensaje,
        "--resume".to_owned(),
        "-C".to_owned(),
        raiz,
    ]
}

/// Interpreta el código y la salida de `codex queue`.
pub(crate) fn interpretar_la_salida(codigo: Option<i32>, salida: &str) -> ResultadoDeLaCola {
    if codigo != Some(0) {
        return ResultadoDeLaCola::NoAcreditada(format!("código {codigo:?}: {}", salida.trim()));
    }
    let lineas: Vec<String> = salida
        .lines()
        .map(|linea| quitar_escapes(linea).trim().to_lowercase())
        .filter(|linea| !linea.is_empty())
        .collect();
    let es_de_fallo = |linea: &String| {
        PALABRAS_DE_FALLO
            .iter()
            .any(|palabra| linea.starts_with(palabra))
    };
    let sin_reanudar = |linea: &String| linea.starts_with(ADVERTENCIA_EN_LA_COLA_SIN_REANUDAR);
    let confirmada = lineas
        .iter()
        .any(|linea| linea.starts_with(CONFIRMACION_DE_LA_COLA));
    let otras_advertencias = lineas
        .iter()
        .any(|linea| es_de_fallo(linea) && !sin_reanudar(linea));
    if otras_advertencias {
        return ResultadoDeLaCola::NoAcreditada(salida.trim().to_owned());
    }
    if lineas.iter().any(sin_reanudar) {
        return if confirmada {
            ResultadoDeLaCola::EnLaColaSinReanudar
        } else {
            ResultadoDeLaCola::NoAcreditada(salida.trim().to_owned())
        };
    }
    ResultadoDeLaCola::Aceptada
}

/// Quita de una línea las secuencias de escape ANSI con que Codex colorea su salida.
fn quitar_escapes(linea: &str) -> String {
    let mut limpia = String::new();
    let mut caracteres = linea.chars().peekable();
    while let Some(caracter) = caracteres.next() {
        if caracter != '\u{1b}' {
            limpia.push(caracter);
            continue;
        }
        if caracteres.peek() == Some(&'[') {
            caracteres.next();
            for siguiente in caracteres.by_ref() {
                if ('@'..='~').contains(&siguiente) {
                    break;
                }
            }
        }
    }
    limpia
}

/// Espera a que `hijo` termine, como mucho `espera`, y devuelve su código y su salida, la normal
/// y la de error juntas.
///
/// Las dos se leen en hilos aparte mientras tanto: si nadie las vaciara, un hijo que escribe más
/// de lo que cabe en la tubería se quedaría bloqueado hasta agotar la espera.
fn esperar_la_salida(mut hijo: Child, espera: Duration) -> Result<(Option<i32>, String), String> {
    let lector_de_la_salida = hijo.stdout.take().map(leer_en_otro_hilo);
    let lector_de_los_errores = hijo.stderr.take().map(leer_en_otro_hilo);
    let inicio = Instant::now();
    let estado = loop {
        match hijo.try_wait() {
            Ok(Some(estado)) => break estado,
            Ok(None) if inicio.elapsed() < espera => std::thread::sleep(CADENCIA_DE_LA_ESPERA),
            Ok(None) => {
                // Si terminó entre la comprobación y la orden de parar, matarlo falla y da igual.
                let _ = hijo.kill();
                let _ = hijo.wait();
                return Err(format!("sin respuesta en {} s", espera.as_secs()));
            }
            Err(error) => return Err(error.to_string()),
        }
    };
    let salida = format!(
        "{}\n{}",
        recoger(lector_de_la_salida),
        recoger(lector_de_los_errores)
    );
    Ok((estado.code(), salida))
}

/// Lee una tubería entera en otro hilo.
fn leer_en_otro_hilo<R: Read + Send + 'static>(mut tuberia: R) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        // Un fallo de lectura deja lo leído hasta entonces: la salida solo sirve para
        // interpretar el resultado y anotarlo.
        let _ = tuberia.read_to_end(&mut bytes);
        bytes
    })
}

/// Lo que leyó un hilo de [`leer_en_otro_hilo`], como texto.
fn recoger(lector: Option<std::thread::JoinHandle<Vec<u8>>>) -> String {
    lector
        .and_then(|hilo| hilo.join().ok())
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default()
}
