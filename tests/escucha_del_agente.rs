//! Las órdenes con que el agente recibe los encargos siguientes, con el ejecutable real:
//! `--esperar-encargo` y `--anotar-hilo`.
//!
//! No abren ventanas ni necesitan red, cuenta ni modelo: solo leen y escriben en una carpeta de
//! proyecto temporal.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Cuánto se espera, como mucho, a que la orden haga algo que debe hacer. Holgado para una
/// máquina virtual lenta; la orden mira su bandeja cada segundo.
const PLAZO: Duration = Duration::from_secs(20);

/// Cada cuánto se mira si la orden ya ha hecho lo esperado.
const CADENCIA: Duration = Duration::from_millis(100);

/// Cuánto se deja la espera en marcha con solo el encargo viejo: tres vueltas de su bandeja,
/// que mira cada segundo.
const TIEMPO_CON_EL_ENCARGO_VIEJO: Duration = Duration::from_secs(3);

/// Código de salida de una orden con argumentos que no valen.
const SALIDA_ARGUMENTOS_NO_VALIDOS: i32 = 2;

/// La carpeta de las conversaciones de los agentes dentro del proyecto.
const CONVERSACIONES: &str = ".mmcelt/conversaciones";

/// Directorio exclusivo de una prueba, retirado al terminar.
struct CarpetaDePrueba(PathBuf);

impl CarpetaDePrueba {
    fn nueva(nombre: &str) -> Self {
        let ruta =
            std::env::temp_dir().join(format!("mmcelt_escucha_{nombre}_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(ruta.join(".mmcelt")).expect("crear la carpeta de prueba");
        std::fs::create_dir_all(ruta.join("perfil")).expect("crear el perfil de prueba");
        Self(ruta)
    }

    fn proyecto(&self) -> &Path {
        &self.0
    }

    fn perfil(&self) -> PathBuf {
        self.0.join("perfil")
    }
}

impl Drop for CarpetaDePrueba {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.0) {
            eprintln!("no se pudo retirar {}: {error}", self.0.display());
        }
    }
}

/// Una orden en marcha que se mata al soltarla si la prueba falla antes de que termine.
struct Proceso(Child);

impl Drop for Proceso {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(None)) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

/// Espera, como mucho [`PLAZO`], a que se cumpla `condicion`.
fn esperar_a(mut condicion: impl FnMut() -> bool) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < PLAZO {
        if condicion() {
            return true;
        }
        std::thread::sleep(CADENCIA);
    }
    condicion()
}

/// Escribe un encargo de forma que la espera nunca lo vea a medias: primero con otro nombre y
/// después renombrado.
fn dejar_un_encargo(bandeja: &Path, nombre: &str) -> PathBuf {
    std::fs::create_dir_all(bandeja).expect("crear la bandeja");
    let provisional = bandeja.join(format!(".{nombre}.provisional"));
    std::fs::write(&provisional, "Lee el encargo").expect("escribir el encargo");
    let ruta = bandeja.join(nombre);
    std::fs::rename(&provisional, &ruta).expect("publicar el encargo");
    ruta
}

/// Un encargo viejo no termina la espera; uno nuevo sí: lo recoge en `encargos/recogidos/`,
/// imprime su ruta y la presencia se retira.
#[test]
fn la_espera_termina_solo_con_un_encargo_nuevo_y_retira_su_presencia() {
    let carpeta = CarpetaDePrueba::nueva("espera");
    let del_agente = carpeta.proyecto().join(CONVERSACIONES).join("claude");
    let bandeja = del_agente.join("encargos");
    let presencia = del_agente.join("presencia.json");
    dejar_un_encargo(&bandeja, "encargo-viejo.md");

    let mut proceso = Proceso(
        Command::new(env!("CARGO_BIN_EXE_mmcelt"))
            .args(["--esperar-encargo", "--carpeta"])
            .arg(carpeta.proyecto())
            .args(["--agente", "claude"])
            .env("MMCELT_DATOS", carpeta.perfil())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("arrancar la espera"),
    );

    assert!(
        esperar_a(|| presencia.is_file()),
        "la espera no dejó su presencia"
    );
    std::thread::sleep(TIEMPO_CON_EL_ENCARGO_VIEJO);
    assert!(
        matches!(proceso.0.try_wait(), Ok(None)),
        "la espera terminó con un encargo que ya estaba"
    );

    dejar_un_encargo(&bandeja, "encargo-nuevo.md");
    assert!(
        esperar_a(|| !matches!(proceso.0.try_wait(), Ok(None))),
        "la espera no terminó con el encargo nuevo"
    );
    let estado = proceso.0.wait().expect("estado de la espera");
    let mut salida = String::new();
    proceso
        .0
        .stdout
        .take()
        .expect("salida de la espera")
        .read_to_string(&mut salida)
        .expect("leer la salida");

    assert!(estado.success(), "estado de salida: {estado:?}");
    assert!(
        salida.trim().ends_with("encargo-nuevo.md"),
        "la espera debía imprimir la ruta del encargo nuevo: {salida}"
    );
    assert!(!presencia.exists(), "la presencia sigue tras terminar");
    assert!(
        bandeja.join("recogidos").join("encargo-nuevo.md").is_file(),
        "la espera debía recoger el encargo nuevo en encargos/recogidos/"
    );
    assert!(
        !bandeja.join("encargo-nuevo.md").exists(),
        "el encargo recogido sigue en la bandeja"
    );
    assert!(
        bandeja.join("encargo-viejo.md").is_file(),
        "la espera no debía tocar el encargo que ya estaba"
    );
}

/// La espera sin agente, o fuera de un proyecto de MMCelt, no arranca.
#[test]
fn la_espera_rechaza_argumentos_que_no_valen() {
    let carpeta = CarpetaDePrueba::nueva("espera-mala");
    let sin_agente = Command::new(env!("CARGO_BIN_EXE_mmcelt"))
        .args(["--esperar-encargo", "--carpeta"])
        .arg(carpeta.proyecto())
        .env("MMCELT_DATOS", carpeta.perfil())
        .output()
        .expect("lanzar la espera sin agente");
    assert_eq!(sin_agente.status.code(), Some(SALIDA_ARGUMENTOS_NO_VALIDOS));

    let fuera = Command::new(env!("CARGO_BIN_EXE_mmcelt"))
        .args(["--esperar-encargo", "--carpeta"])
        .arg(carpeta.perfil())
        .args(["--agente", "claude"])
        .env("MMCELT_DATOS", carpeta.perfil())
        .output()
        .expect("lanzar la espera fuera de un proyecto");
    assert_eq!(fuera.status.code(), Some(SALIDA_ARGUMENTOS_NO_VALIDOS));
}

/// `--anotar-hilo` guarda el hilo de Codex que trae su variable, y sin ella no guarda nada.
#[test]
fn la_anotacion_guarda_el_hilo_de_codex() {
    const HILO: &str = "019a0000-0000-7000-8000-000000000002";
    let carpeta = CarpetaDePrueba::nueva("hilo");
    let conversacion = carpeta
        .proyecto()
        .join(CONVERSACIONES)
        .join("codex")
        .join("conversacion.json");

    let sin_variable = Command::new(env!("CARGO_BIN_EXE_mmcelt"))
        .args(["--anotar-hilo", "--carpeta"])
        .arg(carpeta.proyecto())
        .env("MMCELT_DATOS", carpeta.perfil())
        .env_remove("CODEX_THREAD_ID")
        .output()
        .expect("anotar sin variable");
    assert_eq!(
        sin_variable.status.code(),
        Some(SALIDA_ARGUMENTOS_NO_VALIDOS)
    );
    assert!(!conversacion.exists());

    let anotada = Command::new(env!("CARGO_BIN_EXE_mmcelt"))
        .args(["--anotar-hilo", "--carpeta"])
        .arg(carpeta.proyecto())
        .env("MMCELT_DATOS", carpeta.perfil())
        .env("CODEX_THREAD_ID", HILO)
        .output()
        .expect("anotar el hilo");
    assert!(anotada.status.success(), "{anotada:?}");
    let json: serde_json::Value = serde_json::from_slice(
        &std::fs::read(&conversacion).expect("leer la conversación anotada"),
    )
    .expect("conversación en JSON");
    assert_eq!(json["identificador"], HILO);
}
