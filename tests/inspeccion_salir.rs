//! El proceso de inspección termina al pedirle salir aunque quien lo maneja no lea la
//! respuesta, como hace un guion que, tras su última petición, solo espera a que acabe.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Lo más que se espera a que el proceso termine tras pedirle salir. Arrancar y atender dos
/// peticiones tarda menos de un segundo; el resto es margen para una máquina cargada.
const ESPERA_DEL_FIN: Duration = Duration::from_secs(20);

/// Cada cuánto se mira si el proceso ha terminado.
const PAUSA_ENTRE_MIRADAS: Duration = Duration::from_millis(50);

/// La respuesta a «salir» tiene que caber en la tubería de salida aunque nadie la lea: si no
/// cabe, el proceso se queda esperando a terminar de escribirla. En Windows la tubería es de
/// pocos kilobytes, menos que el estado de la pantalla.
#[test]
fn el_proceso_termina_al_salir_aunque_nadie_lea_la_respuesta() {
    let nombre = format!("mmcelt_inspeccion_salir_{}", uuid::Uuid::new_v4());
    let carpeta = std::env::temp_dir().join(nombre);
    std::fs::create_dir_all(&carpeta).expect("crear la carpeta de prueba");
    let perfil = carpeta.join("perfil");
    let mut proceso = Command::new(env!("CARGO_BIN_EXE_mmcelt"))
        .args(["--inspeccion", "--carpeta"])
        .arg(&carpeta)
        .args(["--idioma", "es"])
        .env("MMCELT_DATOS", &perfil)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("arrancar la inspección");
    let mut entrada = proceso.stdin.take().expect("entrada");
    let mut salida = BufReader::new(proceso.stdout.take().expect("salida"));
    writeln!(entrada, "{{\"accion\":\"estado\"}}").expect("pedir el estado");
    entrada.flush().expect("vaciar la entrada");
    let mut respuesta = String::new();
    salida.read_line(&mut respuesta).expect("leer el estado");
    assert!(
        respuesta.contains("\"ok\":true"),
        "el estado falló: {respuesta}"
    );
    // La respuesta a salir ya no se lee, pero la salida se conserva: soltarla cerraría la
    // tubería y el proceso fallaría al escribir en lugar de quedarse esperando.
    writeln!(entrada, "{{\"accion\":\"salir\"}}").expect("pedir salir");
    entrada.flush().expect("vaciar la entrada");

    let limite = Instant::now() + ESPERA_DEL_FIN;
    let estado = loop {
        if let Some(estado) = proceso.try_wait().expect("mirar el proceso") {
            break Some(estado);
        }
        if Instant::now() >= limite {
            break None;
        }
        std::thread::sleep(PAUSA_ENTRE_MIRADAS);
    };
    if estado.is_none() {
        let _ = proceso.kill();
        let _ = proceso.wait();
    }
    drop(entrada);
    drop(salida);
    if let Err(error) = std::fs::remove_dir_all(&carpeta) {
        eprintln!("no se pudo retirar {}: {error}", carpeta.display());
    }
    let estado = estado.unwrap_or_else(|| {
        panic!(
            "el proceso sigue en marcha {} s después de pedirle salir",
            ESPERA_DEL_FIN.as_secs()
        )
    });
    assert!(estado.success(), "estado de salida: {estado:?}");
}
