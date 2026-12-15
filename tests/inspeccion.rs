//! El modo de inspección del ejecutable real: se lanza con `--inspeccion`, se gobierna por JSON
//! y se comprueba lo que vería una persona.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

/// Directorio exclusivo de una prueba, retirado al terminar.
struct CarpetaDePrueba(PathBuf);

impl CarpetaDePrueba {
    fn nueva(nombre: &str) -> Self {
        let ruta = std::env::temp_dir().join(format!(
            "mmcelt_inspeccion_{nombre}_{}",
            uuid::Uuid::new_v4()
        ));
        std::fs::create_dir_all(&ruta).expect("crear la carpeta de prueba");
        Self(ruta)
    }
}

impl Drop for CarpetaDePrueba {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.0) {
            eprintln!("no se pudo retirar {}: {error}", self.0.display());
        }
    }
}

/// Un proceso de inspección en marcha, con su entrada y su salida.
struct Inspeccion {
    proceso: Child,
    entrada: ChildStdin,
    salida: BufReader<ChildStdout>,
}

impl Inspeccion {
    /// Lanza el ejecutable real con la carpeta de trabajo y un perfil de usuario simulado.
    fn lanzar(carpeta: &Path, perfil: &Path) -> Self {
        let mut proceso = Command::new(env!("CARGO_BIN_EXE_mmcelt"))
            .args(["--inspeccion", "--carpeta"])
            .arg(carpeta)
            .args(["--idioma", "es"])
            .env("MMCELT_DATOS", perfil)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("arrancar la inspección");
        let entrada = proceso.stdin.take().expect("entrada");
        let salida = BufReader::new(proceso.stdout.take().expect("salida"));
        Self {
            proceso,
            entrada,
            salida,
        }
    }

    /// Envía una petición y devuelve su respuesta, exigiendo que salga bien.
    fn pedir(&mut self, peticion: serde_json::Value) -> serde_json::Value {
        writeln!(self.entrada, "{peticion}").expect("enviar la petición");
        self.entrada.flush().expect("vaciar la entrada");
        let mut linea = String::new();
        self.salida
            .read_line(&mut linea)
            .expect("leer la respuesta");
        let respuesta: serde_json::Value =
            serde_json::from_str(&linea).unwrap_or_else(|error| panic!("{error}: {linea}"));
        assert_eq!(respuesta["ok"], true, "falló {peticion}: {respuesta}");
        respuesta
    }

    /// Pide salir y espera a que el proceso termine bien.
    fn terminar(mut self) {
        self.pedir(serde_json::json!({"accion":"salir"}));
        drop(self.entrada);
        let estado = self.proceso.wait().expect("esperar al proceso");
        assert!(estado.success(), "estado de salida: {estado:?}");
    }
}

/// Las tarjetas del estado.
fn tarjetas(respuesta: &serde_json::Value) -> Vec<serde_json::Value> {
    respuesta["estado"]["aplicacion"]["tarjetas"]
        .as_array()
        .expect("tarjetas")
        .clone()
}

/// El centro de la parte visible de una tarjeta, como petición de clic: si asoma solo en parte
/// por un borde del lienzo, se pulsa lo que se ve, como haría una persona.
fn clic_en(tarjeta: &serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "accion": "clic",
        "x": tarjeta["visible"]["centro"]["x"],
        "y": tarjeta["visible"]["centro"]["y"],
    })
}

/// El identificador del primer elemento de accesibilidad cuya etiqueta contiene el texto, si hay.
fn buscar_elemento(respuesta: &serde_json::Value, parte: &str) -> Option<u64> {
    respuesta["estado"]["accesibilidad"]["nodos"]
        .as_array()
        .expect("nodos")
        .iter()
        .find(|nodo| {
            nodo["etiqueta"]
                .as_str()
                .is_some_and(|etiqueta| etiqueta.contains(parte))
        })
        .and_then(|nodo| nodo["id"].as_u64())
}

/// El identificador del primer elemento de accesibilidad cuya etiqueta contiene el texto.
fn elemento(respuesta: &serde_json::Value, parte: &str) -> u64 {
    buscar_elemento(respuesta, parte).unwrap_or_else(|| panic!("no hay ningún elemento «{parte}»"))
}

/// Crear una tarjeta con el teclado, encender la visión paso a paso desde su menú y pulsar la
/// tarjeta nueva: queda como foco y lo que está fuera de su vecindario se pinta más tenue.
#[test]
fn la_vision_paso_a_paso_atenua_lo_que_queda_fuera_del_foco() {
    let carpeta = CarpetaDePrueba::nueva("trabajo");
    let perfil = CarpetaDePrueba::nueva("perfil");
    let mut inspeccion = Inspeccion::lanzar(&carpeta.0, &perfil.0);

    let inicio = inspeccion.pedir(serde_json::json!({"accion":"estado"}));
    let iniciales = tarjetas(&inicio);
    let pilar = iniciales
        .iter()
        .find(|tarjeta| !tarjeta["padre"].is_null() && tarjeta["en_pantalla"] == true)
        .expect("un pilar del ejemplo a la vista")
        .clone();

    // Seleccionar el pilar y crearle un hijo con Tab.
    inspeccion.pedir(clic_en(&pilar));
    let creado = inspeccion.pedir(serde_json::json!({"accion":"tecla","tecla":"Tab"}));
    let con_hijo = tarjetas(&creado);
    assert_eq!(
        con_hijo.len(),
        iniciales.len() + 1,
        "Tab no creó la tarjeta"
    );
    let nueva = con_hijo
        .iter()
        .find(|tarjeta| tarjeta["padre"] == pilar["id"])
        .expect("la tarjeta nueva cuelga del pilar")
        .clone();

    // Encender la visión paso a paso desde «Ver y Diseño».
    let menu = elemento(&creado, "Ver y Diseño");
    let abierto = inspeccion.pedir(serde_json::json!({"accion":"clic","id":menu}));
    let opcion = elemento(&abierto, "Visión paso a paso");
    let mut encendido = inspeccion.pedir(serde_json::json!({"accion":"clic","id":opcion}));
    assert_eq!(
        encendido["estado"]["aplicacion"]["lienzo"]["paso_a_paso"],
        true
    );
    // Si el menú sigue abierto, se cierra pulsando otra vez su botón, como haría una persona,
    // para que el clic siguiente llegue al lienzo y no se gaste en cerrar el menú.
    if buscar_elemento(&encendido, "Visión paso a paso").is_some() {
        encendido = inspeccion.pedir(serde_json::json!({"accion":"clic","id":menu}));
    }

    // Pulsar la tarjeta nueva la deja como foco.
    let lista = tarjetas(&encendido);
    let nueva = lista
        .iter()
        .find(|tarjeta| tarjeta["id"] == nueva["id"])
        .expect("la tarjeta nueva sigue");
    assert_eq!(
        nueva["en_pantalla"], true,
        "la tarjeta nueva no se ve: {nueva}"
    );
    let enfocado = inspeccion.pedir(clic_en(nueva));
    let propio = &enfocado["estado"]["aplicacion"];
    assert_eq!(
        propio["lienzo"]["foco"],
        nueva["id"],
        "lienzo {}; mapa {}; menú abierto antes del clic {}, después {}; clic en {}",
        propio["lienzo"],
        propio["mapa"],
        buscar_elemento(&encendido, "Visión paso a paso").is_some(),
        buscar_elemento(&enfocado, "Visión paso a paso").is_some(),
        nueva["visible"]
    );

    let lista = tarjetas(&enfocado);
    let foco = lista
        .iter()
        .find(|tarjeta| tarjeta["foco"] == true)
        .expect("una tarjeta es el foco");
    let opacidad_del_foco = foco["opacidad_del_titulo"]
        .as_f64()
        .expect("el título del foco se pinta");
    let atenuadas: Vec<f64> = lista
        .iter()
        .filter(|tarjeta| tarjeta["nitida"] == false)
        .filter_map(|tarjeta| tarjeta["opacidad_del_titulo"].as_f64())
        .collect();
    assert!(
        !atenuadas.is_empty(),
        "ninguna tarjeta fuera del vecindario quedó pintada"
    );
    assert!(
        atenuadas
            .iter()
            .all(|opacidad| *opacidad < opacidad_del_foco),
        "fuera del vecindario {atenuadas:?}, foco {opacidad_del_foco}"
    );

    inspeccion.terminar();
}

/// La inspección no crea ni cambia el archivo de preferencias del perfil de la persona: las
/// suyas van a la carpeta de trabajo.
#[test]
fn la_inspeccion_no_toca_las_preferencias_del_usuario() {
    /// Contenido con el que se deja el archivo del perfil simulado.
    const PREFERENCIAS_DEL_PERFIL: &str = "{\"idioma\":\"Ingles\"}";

    let carpeta = CarpetaDePrueba::nueva("trabajo");
    let perfil = CarpetaDePrueba::nueva("perfil");
    let archivo_del_perfil = perfil.0.join("preferencias.json");
    std::fs::write(&archivo_del_perfil, PREFERENCIAS_DEL_PERFIL).expect("preparar el perfil");

    let mut inspeccion = Inspeccion::lanzar(&carpeta.0, &perfil.0);
    let estado = inspeccion.pedir(serde_json::json!({"accion":"estado"}));
    assert_eq!(estado["estado"]["aplicacion"]["idioma"], "Espanol");
    inspeccion.pedir(serde_json::json!({"accion":"tecla","tecla":"Tab"}));
    inspeccion.pedir(serde_json::json!({"accion":"guardar_mapa","ruta":"mapa.mmcelt"}));
    inspeccion.terminar();

    assert_eq!(
        std::fs::read_to_string(&archivo_del_perfil).expect("leer el perfil"),
        PREFERENCIAS_DEL_PERFIL,
        "la inspección cambió las preferencias del perfil"
    );
    let en_el_perfil: Vec<_> = std::fs::read_dir(&perfil.0)
        .expect("leer el perfil")
        .map(|entrada| entrada.expect("entrada").file_name())
        .collect();
    assert_eq!(
        en_el_perfil.len(),
        1,
        "la inspección escribió en el perfil: {en_el_perfil:?}"
    );
    assert!(
        carpeta
            .0
            .join(".mmcelt-inspeccion")
            .join("preferencias.json")
            .is_file(),
        "las preferencias de la inspección no están en su carpeta"
    );
    assert!(
        carpeta.0.join("mapa.mmcelt").is_file(),
        "no se guardó el mapa"
    );
}

/// Una petición mal formada recibe su fallo y el proceso sigue atendiendo.
#[test]
fn una_peticion_mal_formada_no_termina_el_proceso() {
    let carpeta = CarpetaDePrueba::nueva("trabajo");
    let perfil = CarpetaDePrueba::nueva("perfil");
    let mut inspeccion = Inspeccion::lanzar(&carpeta.0, &perfil.0);
    writeln!(inspeccion.entrada, "esto no es json").expect("enviar");
    inspeccion.entrada.flush().expect("vaciar");
    let mut linea = String::new();
    inspeccion.salida.read_line(&mut linea).expect("leer");
    let fallo: serde_json::Value = serde_json::from_str(&linea).expect("respuesta JSON");
    assert_eq!(fallo["ok"], false);
    assert_eq!(fallo["error"]["codigo"], "peticion_mal_formada");
    inspeccion.pedir(serde_json::json!({"accion":"estado"}));
    inspeccion.terminar();
}
