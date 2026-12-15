//! El paso intermedio con que se abre la consola de un agente, con el ejecutable real.
//!
//! Solo en Windows: allí un proceso hijo recibe la entrada y la salida de quien lo crea aunque
//! tenga consola propia, y por eso el agente se quedaba en negro cuando MMCelt las tenía
//! redirigidas. En Linux la consola la abre una terminal con su propia pseudoterminal.
#![cfg(windows)]

use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Crea el proceso sin consola, como lo lanza MMCelt.
const DETACHED_PROCESS: u32 = 0x0000_0008;

/// Cuánto se espera, como mucho, a que el programa lanzado termine. PowerShell tarda en
/// arrancar en una máquina virtual lenta.
const PLAZO: Duration = Duration::from_secs(90);

/// Cada cuánto se mira si ya ha terminado.
const CADENCIA: Duration = Duration::from_millis(200);

/// Código con que el paso intermedio sale si no recibe el programa del agente.
const SALIDA_ORDEN_INCOMPLETA: i32 = 2;

/// Archivo exclusivo de una prueba, retirado al terminar.
struct ArchivoDePrueba(PathBuf);

impl Drop for ArchivoDePrueba {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Con la entrada y la salida de quien lo lanza en tuberías, el agente que abre el paso
/// intermedio no las hereda: su entrada y su salida son las de su consola.
#[test]
fn el_agente_lee_y_escribe_en_su_consola_y_no_en_la_salida_de_mmcelt() {
    let informe = ArchivoDePrueba(
        std::env::temp_dir().join(format!("mmcelt_consola_{}.txt", uuid::Uuid::new_v4())),
    );
    // Solo comillas simples: el guion pasa como un argumento y no necesita escapes.
    let guion = format!(
        "([string][Console]::IsInputRedirected + ' ' + [string][Console]::IsOutputRedirected) \
         | Out-File -Encoding ascii -LiteralPath '{}'",
        informe.0.display()
    );
    let mut proceso = Command::new(env!("CARGO_BIN_EXE_mmcelt"))
        .args([
            "--abrir-en-consola",
            "powershell.exe",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &guion,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(DETACHED_PROCESS)
        .spawn()
        .expect("lanzar el paso intermedio");

    let inicio = Instant::now();
    let estado = loop {
        if let Some(estado) = proceso.try_wait().expect("mirar el paso intermedio") {
            break estado;
        }
        if inicio.elapsed() > PLAZO {
            let _ = proceso.kill();
            panic!("el paso intermedio no terminó en {PLAZO:?}");
        }
        std::thread::sleep(CADENCIA);
    };

    assert_eq!(
        estado.code(),
        Some(0),
        "el paso intermedio devuelve el código del agente"
    );
    let leido = std::fs::read_to_string(&informe.0).expect("el agente dejó su informe");
    assert_eq!(
        leido.trim(),
        "False False",
        "entrada y salida redirigidas del agente (deben ser las de su consola)"
    );
}

/// Sin el programa del agente, el paso intermedio sale sin abrir nada.
#[test]
fn sin_programa_el_paso_intermedio_no_abre_nada() {
    let salida = Command::new(env!("CARGO_BIN_EXE_mmcelt"))
        .arg("--abrir-en-consola")
        .stdin(Stdio::null())
        .output()
        .expect("lanzar el paso intermedio");
    assert_eq!(salida.status.code(), Some(SALIDA_ORDEN_INCOMPLETA));
}
