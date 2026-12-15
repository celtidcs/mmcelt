//! Pruebas del adaptador de MMCelt para la inspección: los argumentos, el estado propio, las
//! acciones propias y los casos mínimos de la integración con la aplicación de verdad. Las de la
//! sesión genérica viven con la biblioteca de inspección.

use super::mmcelt::{argumentos, AdaptadorMmcelt, CARPETA_DE_DATOS};
use inspeccion_egui::{CodigoDeFallo, Sesion};
use serde_json::{json, Value};

/// Pantalla de las sesiones de prueba, en puntos.
const PANTALLA: egui::Vec2 = egui::vec2(800.0, 600.0);

/// Lo más que ocupa la respuesta a salir: una línea corta, sin el estado.
const TOPE_DE_LA_RESPUESTA_A_SALIR: usize = 512;

/// Atiende una petición y exige que salga bien.
fn pedir(sesion: &mut Sesion<AdaptadorMmcelt>, peticion: Value) -> Value {
    let respuesta = sesion.atender(&peticion.to_string());
    assert_eq!(respuesta["ok"], true, "falló {peticion}: {respuesta}");
    respuesta
}

/// El código de fallo de una respuesta.
fn codigo(respuesta: &Value) -> &str {
    respuesta["error"]["codigo"]
        .as_str()
        .unwrap_or("sin código")
}

/// Carpeta temporal propia de una prueba, retirada al terminar.
struct CarpetaDePrueba(std::path::PathBuf);

impl CarpetaDePrueba {
    fn nueva() -> Self {
        let ruta = std::env::temp_dir().join(format!("mmcelt_inspeccion_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&ruta).expect("crear la carpeta de prueba");
        Self(ruta)
    }
}

impl Drop for CarpetaDePrueba {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Una sesión de MMCelt en castellano dentro de una carpeta de prueba.
fn sesion_de_mmcelt(carpeta: &CarpetaDePrueba) -> Sesion<AdaptadorMmcelt> {
    let argumentos: Vec<String> = [
        "mmcelt",
        "--inspeccion",
        "--carpeta",
        &carpeta.0.display().to_string(),
        "--idioma",
        "es",
    ]
    .iter()
    .map(|texto| texto.to_string())
    .collect();
    let opciones = argumentos::leer(&argumentos).expect("argumentos válidos");
    let ctx = egui::Context::default();
    let adaptador = AdaptadorMmcelt::nuevo(&ctx, &opciones).expect("adaptador");
    Sesion::nueva(ctx, adaptador, PANTALLA, Some(opciones.carpeta))
}

/// El primer nodo de accesibilidad con ese rol.
fn nodo_con_rol<'a>(respuesta: &'a Value, rol: &str) -> &'a Value {
    respuesta["estado"]["accesibilidad"]["nodos"]
        .as_array()
        .expect("nodos")
        .iter()
        .find(|nodo| nodo["rol"] == rol)
        .unwrap_or_else(|| panic!("ningún nodo con el rol {rol}"))
}

/// Los argumentos exigen la carpeta y rechazan lo desconocido.
#[test]
fn los_argumentos_exigen_la_carpeta() {
    let leer = |lista: &[&str]| {
        let lista: Vec<String> = lista.iter().map(|texto| texto.to_string()).collect();
        argumentos::interpretar(&lista)
    };
    let sin_carpeta = leer(&["mmcelt", "--inspeccion"]).expect_err("sin carpeta");
    assert_eq!(sin_carpeta.codigo(), CodigoDeFallo::ArgumentosNoValidos);
    let extrano =
        leer(&["mmcelt", "--inspeccion", "--carpeta", "x", "--otro"]).expect_err("extraño");
    assert_eq!(extrano.codigo(), CodigoDeFallo::ArgumentosNoValidos);
    let (carpeta, idioma) = leer(&[
        "mmcelt",
        "--inspeccion",
        "--carpeta",
        "x",
        "--idioma",
        "en-GB",
    ])
    .expect("válidos");
    assert_eq!(carpeta, std::path::PathBuf::from("x"));
    assert_eq!(idioma, crate::textos::Idioma::Ingles);
}

/// El estado de MMCelt describe las tarjetas del mapa de ejemplo, el lienzo y la ventana.
#[test]
fn el_estado_de_mmcelt_describe_las_tarjetas() {
    let carpeta = CarpetaDePrueba::nueva();
    let mut sesion = sesion_de_mmcelt(&carpeta);
    let respuesta = pedir(&mut sesion, json!({"accion":"estado"}));
    let estado = &respuesta["estado"];
    let propio = &estado["aplicacion"];
    let tarjetas = propio["tarjetas"].as_array().expect("tarjetas");
    assert_eq!(
        tarjetas.len(),
        sesion.app().app().mapa().proyecto().nodes.len()
    );
    assert!(
        propio["lienzo"]["rect"].is_object(),
        "no se encontró el lienzo"
    );
    let raiz = sesion.app().app().mapa().proyecto().root_id.to_string();
    let tarjeta_raiz = tarjetas
        .iter()
        .find(|tarjeta| tarjeta["id"] == raiz.as_str())
        .expect("la raíz");
    assert_eq!(tarjeta_raiz["seleccionada"], true);
    assert_eq!(tarjeta_raiz["en_pantalla"], true);
    assert_eq!(tarjeta_raiz["opacidad_del_titulo"], 1.0);
    assert_eq!(propio["lienzo"]["paso_a_paso"], false);
    assert_eq!(propio["idioma"], "Espanol");
    assert!(estado["titulo_de_la_ventana"]
        .as_str()
        .is_some_and(|titulo| titulo.contains(crate::version::VERSION)));
}

/// Un clic por etiqueta abre el menú «Ver y Diseño» y otro enciende la visión paso a paso.
#[test]
fn un_clic_por_etiqueta_enciende_la_vision_paso_a_paso() {
    let carpeta = CarpetaDePrueba::nueva();
    let mut sesion = sesion_de_mmcelt(&carpeta);
    pedir(
        &mut sesion,
        json!({"accion":"clic","etiqueta_contiene":"Ver y Diseño"}),
    );
    let encendido = pedir(
        &mut sesion,
        json!({"accion":"clic","etiqueta":"Visión paso a paso"}),
    );
    assert_eq!(
        encendido["estado"]["aplicacion"]["lienzo"]["paso_a_paso"],
        true
    );
}

/// Tras pulsar el buscador de la barra lateral, lo escrito queda en el campo.
#[test]
fn escribir_tras_pulsar_el_buscador_lo_rellena() {
    let carpeta = CarpetaDePrueba::nueva();
    let mut sesion = sesion_de_mmcelt(&carpeta);
    let inicio = pedir(&mut sesion, json!({"accion":"estado"}));
    let centro = &nodo_con_rol(&inicio, "TextInput")["rect"]["centro"];
    pedir(
        &mut sesion,
        json!({"accion":"clic","x":centro["x"],"y":centro["y"]}),
    );
    let escrito = pedir(&mut sesion, json!({"accion":"escribir","texto":"Pilar"}));
    assert_eq!(nodo_con_rol(&escrito, "TextInput")["valor"], "Pilar");
}

/// La captura de la aplicación se escribe dentro de la carpeta, y una ruta que sale de ella se
/// rechaza.
#[test]
fn la_captura_de_mmcelt_queda_dentro_de_la_carpeta() {
    let carpeta = CarpetaDePrueba::nueva();
    let mut sesion = sesion_de_mmcelt(&carpeta);
    pedir(
        &mut sesion,
        json!({"accion":"captura","archivo":"pantalla.png"}),
    );
    assert!(carpeta.0.join("pantalla.png").is_file());
    let fuera = sesion.atender(&json!({"accion":"captura","archivo":"../fuera.png"}).to_string());
    assert_eq!(codigo(&fuera), "ruta_no_permitida");
}

/// Salir con MMCelt responde con una línea corta, sin el estado, y termina la sesión.
#[test]
fn salir_de_mmcelt_responde_corto() {
    let carpeta = CarpetaDePrueba::nueva();
    let mut sesion = sesion_de_mmcelt(&carpeta);
    let respuesta = pedir(&mut sesion, json!({"accion":"salir"}));
    assert!(respuesta.get("estado").is_none(), "{respuesta}");
    assert!(respuesta.to_string().len() <= TOPE_DE_LA_RESPUESTA_A_SALIR);
    assert!(sesion.terminada());
}

/// Las preferencias de la aplicación inspeccionada van a su carpeta de datos, dentro de la
/// carpeta autorizada.
#[test]
fn las_preferencias_van_a_la_carpeta_de_la_inspeccion() {
    let carpeta = CarpetaDePrueba::nueva();
    let _sesion = sesion_de_mmcelt(&carpeta);
    let preferencias = crate::preferencias::ruta_preferencias_en(&carpeta.0.join(CARPETA_DE_DATOS));
    assert!(
        preferencias.is_file(),
        "no se escribió {}",
        preferencias.display()
    );
}

/// Guardar y abrir trabajan dentro de la carpeta y rechazan lo que sale de ella.
#[test]
fn guardar_y_abrir_un_mapa_dentro_de_la_carpeta() {
    let carpeta = CarpetaDePrueba::nueva();
    let mut sesion = sesion_de_mmcelt(&carpeta);
    let guardado = pedir(
        &mut sesion,
        json!({"accion":"guardar_mapa","ruta":"copia.mmcelt"}),
    );
    assert_eq!(guardado["resultado"]["correcto"], true, "{guardado}");
    assert!(carpeta.0.join("copia.mmcelt").is_file());
    assert_eq!(
        guardado["estado"]["aplicacion"]["mapa"]["ruta"],
        "copia.mmcelt"
    );

    let fuera =
        sesion.atender(&json!({"accion":"guardar_mapa","ruta":"../fuera.mmcelt"}).to_string());
    assert_eq!(codigo(&fuera), "ruta_no_permitida");
    let inexistente =
        sesion.atender(&json!({"accion":"abrir_mapa","ruta":"no_existe.mmcelt"}).to_string());
    assert_eq!(codigo(&inexistente), "ruta_inexistente");

    let abierto = pedir(
        &mut sesion,
        json!({"accion":"abrir_mapa","ruta":"copia.mmcelt"}),
    );
    assert_eq!(
        abierto["estado"]["aplicacion"]["mapa"]["ruta"],
        "copia.mmcelt"
    );
    assert_eq!(abierto["estado"]["trabajos_pendientes"], false);
    let desconocida = sesion.atender(&json!({"accion":"no_existe"}).to_string());
    assert_eq!(codigo(&desconocida), "accion_desconocida");
}

/// Con los diálogos nativos desactivados, el módulo de diálogos lo sabe.
#[test]
fn la_inspeccion_desactiva_los_dialogos_nativos() {
    crate::ui::dialogos::desactivar_los_dialogos_nativos();
    assert!(crate::ui::dialogos::dialogos_desactivados());
}
