//! Pruebas de lo que escribe MMCelt en la configuración de cada agente al conectarlo.
//!
//! Cubren tres contratos: que volver a conectar Codex conserva lo que la persona o Codex
//! añadieron a la tabla de MMCelt, salvo los valores que MMCelt escribe; que la casilla de la
//! ventana de conexión decide si se aprueban las herramientas, y que sin ella no se escribe
//! ninguna aprobación y se retira la que escribió MMCelt; y que nada se repite al conectar varias
//! veces.
//!
//! Archivo de pruebas hijo de `audit_checks`. Se declara allí con
//! `#[path = "pruebas_conexion_de_agentes.rs"] mod pruebas_conexion_de_agentes;`.
//!
//! Las transformaciones se prueban como texto de entrada y texto de salida, sin tocar el disco.
//! Las pocas que recorren la conexión entera usan carpetas temporales propias.

use crate::conectores::permiso_de_las_herramientas::{
    ajustes_de_claude_con_las_herramientas_permitidas, clave_de_proyecto_para_codex,
    confiar_en_el_proyecto_toml,
};
use crate::conectores::{
    conectar_con_permiso, configuracion_toml_conectada, FormatoConfiguracion, IdAgente,
    PermisoDeLasHerramientas, Sistema,
};

/// Ruta del ejecutable con que se registran las pruebas, ya como la escribe MMCelt.
const EJECUTABLE: &str = "C:/Programas/MMCelt/mmcelt.exe";

/// Carpeta de trabajo con que se registran las pruebas, ya como la escribe MMCelt.
const ESPACIO: &str = "D:/Proyectos/Mis mapas";

/// La misma carpeta tal como la escribe Codex en Windows en su tabla de proyectos.
const PROYECTO: &str = r"d:\proyectos\mis mapas";

/// Línea con que MMCelt aprueba las herramientas en la tabla de Codex al marcar la casilla.
const LINEA_DE_LA_APROBACION_DE_MMCELT: &str = "default_tools_approval_mode = \"approve\"\n";

/// Aprobación de una herramienta concreta, escrita por la persona en el archivo de Codex.
const APROBACION_DE_UNA_HERRAMIENTA: &str = "[mcp_servers.mmcelt.tools.mmcelt_sync_ai_progress]\n\
                                             approval_mode = \"approve\"\n";

/// `config.toml` de una persona que ya había conectado MMCelt y retocado su tabla a mano.
fn configuracion_retocada_a_mano() -> String {
    format!(
        "model = \"gpt-5\"\n\n\
         # --- MMCelt: mapas mentales para dirigir modelos de IA ---\n\
         [mcp_servers.mmcelt]\n\
         command = \"C:/version-anterior/mmcelt.exe\"\n\
         args = [\"--mcp-server\"]\n\
         startup_timeout_sec = 30\n\
         default_tools_approval_mode = \"writes\"\n\n\
         [mcp_servers.mmcelt.env]\n\
         MMCELT_WORKSPACE = \"C:/carpeta-anterior\"\n\n\
         {APROBACION_DE_UNA_HERRAMIENTA}\n\
         [mcp_servers.otro]\n\
         command = \"servidor-ajeno\"\n"
    )
}

/// Conecta sobre `contenido` con el permiso indicado y las rutas de prueba, como en Windows,
/// que es el sistema de [`PROYECTO`].
fn conectar_codex(contenido: &str, permiso: PermisoDeLasHerramientas) -> String {
    configuracion_toml_conectada(
        contenido,
        EJECUTABLE,
        ESPACIO,
        permiso,
        PROYECTO,
        Sistema::Windows,
    )
    .expect("la configuración de prueba se puede conectar")
}

/// Confía en `carpeta` sobre `contenido` como en `sistema`, en un caso que debe poder hacerse.
fn confiar(contenido: &str, carpeta: &str, sistema: Sistema) -> String {
    confiar_en_el_proyecto_toml(contenido, carpeta, sistema)
        .expect("la carpeta de prueba se puede marcar como de confianza")
}

/// Interpreta el resultado como TOML real, que es lo que hará Codex al arrancar.
fn como_toml(texto: &str) -> toml::Value {
    toml::from_str(texto).unwrap_or_else(|error| panic!("TOML no válido ({error}):\n{texto}"))
}

/// Volver a conectar Codex conserva las aprobaciones de cada herramienta, byte a byte.
#[test]
fn reconectar_codex_conserva_las_aprobaciones_de_cada_herramienta() {
    let conectado = conectar_codex(
        &configuracion_retocada_a_mano(),
        PermisoDeLasHerramientas::Preguntar,
    );

    assert!(
        conectado.contains(APROBACION_DE_UNA_HERRAMIENTA),
        "se perdió la aprobación de la herramienta:\n{conectado}"
    );
    let documento = como_toml(&conectado);
    assert_eq!(
        documento["mcp_servers"]["mmcelt"]["tools"]["mmcelt_sync_ai_progress"]["approval_mode"]
            .as_str(),
        Some("approve")
    );
    assert_eq!(
        documento["mcp_servers"]["otro"]["command"].as_str(),
        Some("servidor-ajeno")
    );
}

/// Volver a conectar Codex conserva las claves de la tabla que MMCelt no escribe.
#[test]
fn reconectar_codex_conserva_las_claves_ajenas_de_su_tabla() {
    let conectado = conectar_codex(
        &configuracion_retocada_a_mano(),
        PermisoDeLasHerramientas::Preguntar,
    );

    assert!(
        conectado.contains("startup_timeout_sec = 30\n"),
        "{conectado}"
    );
    assert!(
        conectado.contains("default_tools_approval_mode = \"writes\"\n"),
        "sin la casilla no se cambia la aprobación que eligió la persona:\n{conectado}"
    );
    let documento = como_toml(&conectado);
    let tabla = &documento["mcp_servers"]["mmcelt"];
    assert_eq!(tabla["command"].as_str(), Some(EJECUTABLE));
    assert_eq!(tabla["env"]["MMCELT_WORKSPACE"].as_str(), Some(ESPACIO));
    assert!(
        !conectado.contains("[mcp_servers.mmcelt.env]"),
        "la subtabla env se sustituye por la que escribe MMCelt:\n{conectado}"
    );
    assert!(!conectado.contains("version-anterior"), "{conectado}");
    assert!(!conectado.contains("carpeta-anterior"), "{conectado}");
}

/// Una lista escrita en varias líneas se sustituye entera si es de MMCelt y se conserva si no.
#[test]
fn una_lista_en_varias_lineas_se_sustituye_entera_o_se_conserva_entera() {
    let contenido = "[mcp_servers.mmcelt]\n\
                     command = \"viejo\"\n\
                     args = [\n\
                     \x20 \"--argumento-viejo\",\n\
                     ]\n\
                     enabled_tools = [\n\
                     \x20 \"mmcelt_read_mindmap\",\n\
                     ]\n";

    let conectado = conectar_codex(contenido, PermisoDeLasHerramientas::Preguntar);

    assert!(!conectado.contains("--argumento-viejo"), "{conectado}");
    let documento = como_toml(&conectado);
    assert_eq!(
        documento["mcp_servers"]["mmcelt"]["enabled_tools"][0].as_str(),
        Some("mmcelt_read_mindmap")
    );
    assert_eq!(
        documento["mcp_servers"]["mmcelt"]["args"][0].as_str(),
        Some("--mcp-server")
    );
}

/// Sin la casilla, conectar Codex no escribe ninguna aprobación ni confianza.
#[test]
fn sin_la_casilla_codex_no_recibe_ninguna_aprobacion() {
    for contenido in ["", "model = \"gpt-5\"\n"] {
        let conectado = conectar_codex(contenido, PermisoDeLasHerramientas::Preguntar);

        assert!(
            !conectado.contains("default_tools_approval_mode"),
            "{conectado}"
        );
        assert!(!conectado.contains("[projects."), "{conectado}");
        assert!(!conectado.contains("trust_level"), "{conectado}");
        como_toml(&conectado);
    }
}

/// Con la casilla, Codex aprueba las herramientas de MMCelt y confía en la carpeta de trabajo.
#[test]
fn con_la_casilla_codex_aprueba_las_herramientas_y_confia_en_la_carpeta() {
    let conectado = conectar_codex("", PermisoDeLasHerramientas::SinPreguntar);

    assert!(
        conectado.contains(r"[projects.'d:\proyectos\mis mapas']"),
        "la carpeta se escribe como la escribe Codex:\n{conectado}"
    );
    let documento = como_toml(&conectado);
    assert_eq!(
        documento["mcp_servers"]["mmcelt"]["default_tools_approval_mode"].as_str(),
        Some("approve")
    );
    assert_eq!(
        documento["projects"][PROYECTO]["trust_level"].as_str(),
        Some("trusted")
    );
}

/// Con la casilla, la aprobación por omisión que hubiera se sustituye, sin repetir la clave.
#[test]
fn con_la_casilla_se_sustituye_la_aprobacion_que_hubiera() {
    let conectado = conectar_codex(
        &configuracion_retocada_a_mano(),
        PermisoDeLasHerramientas::SinPreguntar,
    );

    assert_eq!(
        conectado.matches("default_tools_approval_mode").count(),
        1,
        "{conectado}"
    );
    assert!(!conectado.contains("\"writes\""), "{conectado}");
    assert!(
        conectado.contains(APROBACION_DE_UNA_HERRAMIENTA),
        "{conectado}"
    );
    assert!(
        conectado.contains("startup_timeout_sec = 30\n"),
        "{conectado}"
    );
    let documento = como_toml(&conectado);
    assert_eq!(
        documento["mcp_servers"]["mmcelt"]["default_tools_approval_mode"].as_str(),
        Some("approve")
    );
}

/// Conectar varias veces con la casilla no repite nada, y conectar después sin ella solo retira
/// la aprobación de MMCelt: la confianza en la carpeta se queda.
#[test]
fn conectar_codex_varias_veces_no_repite_nada() {
    let una = conectar_codex(
        &configuracion_retocada_a_mano(),
        PermisoDeLasHerramientas::SinPreguntar,
    );
    let dos = conectar_codex(&una, PermisoDeLasHerramientas::SinPreguntar);
    let tres = conectar_codex(&dos, PermisoDeLasHerramientas::Preguntar);

    assert_eq!(una, dos, "la segunda conexión debe dejar el mismo texto");
    assert_eq!(
        tres,
        dos.replacen(LINEA_DE_LA_APROBACION_DE_MMCELT, "", 1),
        "conectar sin la casilla retira solo la aprobación que escribió MMCelt"
    );
    assert!(!tres.contains("default_tools_approval_mode"), "{tres}");
    assert_eq!(tres.matches("[mcp_servers.mmcelt]").count(), 1, "{tres}");
    assert_eq!(tres.matches("[projects.").count(), 1, "{tres}");
    assert_eq!(tres.matches("trust_level").count(), 1, "{tres}");
    como_toml(&tres);
}

/// Alternar la casilla al conectar no cambia el orden de ninguna otra línea.
///
/// Las claves que ya estaban se reescriben en su sitio. Conectar sin la casilla quita solo la
/// línea de la aprobación de MMCelt, y volver a marcarla la vuelve a poner sin mover las demás.
#[test]
fn alternar_la_casilla_al_conectar_codex_no_reordena_nada() {
    use crate::conectores::PermisoDeLasHerramientas::{Preguntar, SinPreguntar};
    let sin_la_aprobacion = |texto: &str| texto.replacen(LINEA_DE_LA_APROBACION_DE_MMCELT, "", 1);

    for inicial in [String::new(), configuracion_retocada_a_mano()] {
        let con = conectar_codex(&inicial, SinPreguntar);
        let sin = conectar_codex(&con, Preguntar);
        let con_otra_vez = conectar_codex(&sin, SinPreguntar);
        let sin_otra_vez = conectar_codex(&con_otra_vez, Preguntar);

        assert!(con.contains(LINEA_DE_LA_APROBACION_DE_MMCELT), "{con}");
        assert_eq!(
            sin,
            sin_la_aprobacion(&con),
            "conectar sin la casilla mueve líneas o no retira la aprobación"
        );
        assert!(
            con_otra_vez.contains(LINEA_DE_LA_APROBACION_DE_MMCELT),
            "{con_otra_vez}"
        );
        assert_eq!(
            sin_la_aprobacion(&con_otra_vez),
            sin,
            "volver a marcar la casilla mueve líneas"
        );
        assert_eq!(
            conectar_codex(&con_otra_vez, SinPreguntar),
            con_otra_vez,
            "conectar otra vez con la casilla mueve líneas"
        );
        if inicial.is_empty() {
            assert_eq!(con, con_otra_vez, "volver a marcar la casilla mueve líneas");
        }
        assert_eq!(sin, sin_otra_vez, "volver a quitarla mueve líneas");
        como_toml(&sin_otra_vez);

        let primero_sin = conectar_codex(&inicial, Preguntar);
        let despues_con = conectar_codex(&primero_sin, SinPreguntar);
        assert_eq!(
            conectar_codex(&despues_con, Preguntar),
            sin_la_aprobacion(&despues_con),
            "empezar sin la casilla tampoco puede mover líneas después"
        );
        assert_eq!(
            conectar_codex(&primero_sin, Preguntar),
            primero_sin,
            "{primero_sin}"
        );
    }
}

/// Una clave de MMCelt que ya estaba se reescribe en la línea que ocupaba, y la que faltaba se
/// añade detrás de la última clave de la tabla.
#[test]
fn las_claves_de_mmcelt_se_reescriben_en_su_sitio() {
    let contenido = "[mcp_servers.mmcelt]\n\
                     startup_timeout_sec = 30\n\
                     command = \"viejo\"\n\
                     enabled = true\n\n\
                     [mcp_servers.otro]\n\
                     command = \"servidor-ajeno\"\n";

    let conectado = conectar_codex(contenido, PermisoDeLasHerramientas::Preguntar);

    assert_eq!(
        conectado,
        format!(
            "[mcp_servers.mmcelt]\n\
             startup_timeout_sec = 30\n\
             command = \"{EJECUTABLE}\"\n\
             enabled = true\n\
             args = [\"--mcp-server\"]\n\
             env = {{ MMCELT_WORKSPACE = \"{ESPACIO}\" }}\n\n\
             [mcp_servers.otro]\n\
             command = \"servidor-ajeno\"\n"
        )
    );
}

/// La tabla de la carpeta se reconoce aunque esté escrita con otras mayúsculas o barras.
#[test]
fn la_tabla_de_la_carpeta_se_reconoce_sin_distinguir_mayusculas_ni_barras() {
    let escritas = [
        "[projects.'D:/Proyectos/Mis Mapas/']",
        r#"[projects."d:\\proyectos\\mis mapas"]"#,
        r"[projects.'\\?\D:\Proyectos\Mis mapas']",
    ];

    for cabecera in escritas {
        let contenido = format!("{cabecera}\ntrust_level = \"untrusted\"\notra = 1\n");

        let confiado = confiar(&contenido, PROYECTO, Sistema::Windows);

        assert_eq!(confiado.matches("[projects.").count(), 1, "{confiado}");
        assert!(confiado.starts_with(cabecera), "{confiado}");
        assert!(
            confiado.contains("trust_level = \"trusted\"\n"),
            "{confiado}"
        );
        assert!(!confiado.contains("untrusted"), "{confiado}");
        assert!(confiado.contains("otra = 1\n"), "{confiado}");
        como_toml(&confiado);
    }
}

/// La tabla de otra carpeta no se toca y la de la carpeta de trabajo se añade aparte.
#[test]
fn la_tabla_de_otra_carpeta_no_se_toca() {
    let contenido = "[projects.'m:\\otra carpeta']\ntrust_level = \"untrusted\"\n";

    let confiado = confiar(contenido, PROYECTO, Sistema::Windows);

    assert!(confiado.starts_with(contenido), "{confiado}");
    let documento = como_toml(&confiado);
    assert_eq!(
        documento["projects"][r"m:\otra carpeta"]["trust_level"].as_str(),
        Some("untrusted")
    );
    assert_eq!(
        documento["projects"][PROYECTO]["trust_level"].as_str(),
        Some("trusted")
    );
}

/// Una carpeta con una comilla simple, que una cadena literal no admite, sigue siendo TOML válido.
#[test]
fn una_carpeta_con_comilla_simple_se_escribe_como_cadena_basica() {
    let carpeta = "/home/ana/l'atelier";

    let confiado = confiar("", carpeta, Sistema::Unix);

    let documento = como_toml(&confiado);
    assert_eq!(
        documento["projects"][carpeta]["trust_level"].as_str(),
        Some("trusted")
    );
    assert_eq!(confiar(&confiado, carpeta, Sistema::Unix), confiado);
}

/// Codex escribe las carpetas de Windows en minúsculas y con barras invertidas.
#[test]
fn la_carpeta_se_escribe_como_la_escribe_codex_en_cada_sistema() {
    assert_eq!(
        clave_de_proyecto_para_codex("D:/Proyectos/Mis Mapas", Sistema::Windows),
        r"d:\proyectos\mis mapas"
    );
    assert_eq!(
        clave_de_proyecto_para_codex("/home/Ana/Proyecto", Sistema::Unix),
        "/home/Ana/Proyecto"
    );
}

/// Los ajustes locales de Claude Code reciben la regla de MMCelt aunque no existieran.
#[test]
fn claude_code_recibe_la_regla_aunque_no_hubiera_ajustes() {
    let ajustes = ajustes_de_claude_con_las_herramientas_permitidas("").expect("ajustes nuevos");

    let valor: serde_json::Value = serde_json::from_str(&ajustes).expect("JSON válido");
    assert_eq!(
        valor["permissions"]["allow"],
        serde_json::json!(["mcp__mmcelt__*"])
    );
}

/// La regla se añade sin perder ninguna otra clave ni regla, y no se repite.
#[test]
fn claude_code_conserva_sus_ajustes_y_no_repite_la_regla() {
    let previos = serde_json::json!({
        "permissions": {
            "allow": ["Bash(git status:*)"],
            "deny": ["Read(./.env)"],
            "defaultMode": "acceptEdits"
        },
        "env": { "VARIABLE": "valor" }
    })
    .to_string();

    let una = ajustes_de_claude_con_las_herramientas_permitidas(&previos).expect("primera vez");
    let dos = ajustes_de_claude_con_las_herramientas_permitidas(&una).expect("segunda vez");

    assert_eq!(una, dos, "la segunda vez no hay nada que cambiar");
    let valor: serde_json::Value = serde_json::from_str(&dos).expect("JSON válido");
    assert_eq!(
        valor["permissions"]["allow"],
        serde_json::json!(["Bash(git status:*)", "mcp__mmcelt__*"])
    );
    assert_eq!(
        valor["permissions"]["deny"],
        serde_json::json!(["Read(./.env)"])
    );
    assert_eq!(valor["permissions"]["defaultMode"], "acceptEdits");
    assert_eq!(valor["env"]["VARIABLE"], "valor");
}

/// Unos ajustes que no tienen la forma documentada se rechazan en lugar de sobrescribirse.
#[test]
fn claude_code_rechaza_unos_ajustes_con_otra_forma() {
    for contenido in [
        "no es JSON",
        "[]",
        r#"{"permissions": []}"#,
        r#"{"permissions": {"allow": "mcp__mmcelt__*"}}"#,
    ] {
        assert!(
            ajustes_de_claude_con_las_herramientas_permitidas(contenido).is_err(),
            "debería rechazarse: {contenido}"
        );
    }
}

/// La casilla nace desmarcada y unas preferencias anteriores a ella la dejan desmarcada.
#[test]
fn la_casilla_de_las_herramientas_nace_desmarcada() {
    use crate::preferencias::Preferencias;

    assert!(!Preferencias::default().permitir_herramientas_sin_preguntar);
    assert!(!Preferencias::desde_texto("{}").permitir_herramientas_sin_preguntar);
    assert!(
        Preferencias::desde_texto(r#"{"permitir_herramientas_sin_preguntar": true}"#)
            .permitir_herramientas_sin_preguntar
    );
    assert_eq!(
        PermisoDeLasHerramientas::segun_la_casilla(false),
        PermisoDeLasHerramientas::Preguntar
    );
    assert_eq!(
        PermisoDeLasHerramientas::segun_la_casilla(true),
        PermisoDeLasHerramientas::SinPreguntar
    );
}

/// Ruta de los ajustes locales de Claude Code dentro de una carpeta de trabajo.
fn ajustes_locales_en(espacio: &std::path::Path) -> std::path::PathBuf {
    espacio.join(".claude").join("settings.local.json")
}

/// Con la casilla, conectar Claude Code escribe sus ajustes locales una sola vez.
#[test]
fn con_la_casilla_claude_code_recibe_sus_ajustes_locales_una_vez() {
    let agente = super::agente_de_prueba("claude.json", FormatoConfiguracion::Json);
    let espacio = super::espacio_de_trabajo_de_prueba();

    conectar_con_permiso(&agente, &espacio, PermisoDeLasHerramientas::SinPreguntar)
        .expect("primera conexión");
    conectar_con_permiso(&agente, &espacio, PermisoDeLasHerramientas::SinPreguntar)
        .expect("segunda conexión");

    let ajustes =
        std::fs::read_to_string(ajustes_locales_en(&espacio)).expect("leer los ajustes locales");
    assert_eq!(ajustes.matches("mcp__mmcelt__*").count(), 1, "{ajustes}");
    let archivos = std::fs::read_dir(espacio.join(".claude"))
        .expect("leer la carpeta de ajustes")
        .count();
    assert_eq!(
        archivos, 1,
        "sin nada que cambiar no se reescribe ni se deja otra copia"
    );
}

/// Sin la casilla, o con un agente que no la necesita, no se crea ningún ajuste local.
#[test]
fn sin_la_casilla_o_con_agy_no_se_crean_ajustes_locales() {
    let mut agente = super::agente_de_prueba("agente.json", FormatoConfiguracion::Json);
    let espacio = super::espacio_de_trabajo_de_prueba();

    conectar_con_permiso(&agente, &espacio, PermisoDeLasHerramientas::Preguntar)
        .expect("conectar sin la casilla");
    assert!(!espacio.join(".claude").exists());

    agente.id = IdAgente::Agy;
    conectar_con_permiso(&agente, &espacio, PermisoDeLasHerramientas::SinPreguntar)
        .expect("conectar agy con la casilla");
    assert!(!espacio.join(".claude").exists());
}
