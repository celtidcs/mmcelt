//! Pruebas de los arreglos que pidió la revisión de la documentación frente al código.
//!
//! Cubren cuatro contratos: que la casilla de las herramientas, al cambiarla, vuelve a conectar
//! los agentes ya conectados a la carpeta y que desmarcarla retira la aprobación que escribió
//! MMCelt; que un mapa con un nodo tocado por una persona ya no cuenta como solo de la IA; que el
//! historial de encargos fecha en hora local con su diferencia con UTC; y que el léame da la ruta
//! completa del archivo de preferencias y dice que las fechas van en hora local.
//!
//! Archivo de pruebas hijo de `audit_checks`. Se declara allí con
//! `#[path = "pruebas_revision_de_la_documentacion.rs"] mod pruebas_revision_de_la_documentacion;`.
//!
//! Ninguna usa la red, un modelo ni el reloj del sistema: los instantes y las zonas horarias se
//! inyectan, y las pocas que tocan el disco usan carpetas temporales propias.

use crate::conectores::permiso_de_las_herramientas::ajustes_de_claude_sin_las_herramientas_permitidas;
use crate::conectores::{
    conectar_con_permiso, configuracion_toml_conectada, FormatoConfiguracion,
    PermisoDeLasHerramientas, Sistema,
};
use crate::model::{EstadoRevision, Proyecto};
use crate::sesiones_agentes::carpeta_del_envio::fecha_del_historial;
use crate::textos::Idioma;
use jiff::tz::{offset, TimeZone};
use jiff::Timestamp;
use std::path::Path;

/// Regla con que MMCelt permite sus herramientas en los ajustes locales de Claude Code.
const REGLA_DE_MMCELT: &str = "mcp__mmcelt__*";

/// Regla de Claude Code escrita por la persona, que nunca se retira.
const REGLA_AJENA: &str = "Bash(git status:*)";

/// Ruta del ejecutable con que se registran las pruebas de Codex.
const EJECUTABLE: &str = "C:/Programas/MMCelt/mmcelt.exe";

/// Carpeta de trabajo con que se registran las pruebas de Codex.
const ESPACIO: &str = "D:/Proyectos/Mis mapas";

/// La misma carpeta tal como la escribe Codex en Windows en su tabla de proyectos.
const PROYECTO: &str = r"d:\proyectos\mis mapas";

/// Conecta Codex sobre `contenido` con el permiso indicado, como en Windows.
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

/// Interpreta el resultado como TOML real, que es lo que hará Codex al arrancar.
fn como_toml(texto: &str) -> toml::Value {
    toml::from_str(texto).unwrap_or_else(|error| panic!("TOML no válido ({error}):\n{texto}"))
}

/// Desmarcar la casilla y conectar Codex retira la aprobación que escribió MMCelt, pero deja la
/// confianza en la carpeta, que se quita a mano.
#[test]
fn sin_la_casilla_codex_pierde_la_aprobacion_de_mmcelt_y_conserva_la_confianza() {
    let con = conectar_codex(
        "model = \"gpt-5\"\n",
        PermisoDeLasHerramientas::SinPreguntar,
    );
    let sin = conectar_codex(&con, PermisoDeLasHerramientas::Preguntar);

    let documento = como_toml(&sin);
    assert!(
        documento["mcp_servers"]["mmcelt"]
            .get("default_tools_approval_mode")
            .is_none(),
        "{sin}"
    );
    assert_eq!(
        documento["projects"][PROYECTO]["trust_level"].as_str(),
        Some("trusted"),
        "la confianza en la carpeta se queda: {sin}"
    );
    assert_eq!(documento["model"].as_str(), Some("gpt-5"));
}

/// Un valor de aprobación que la persona escribió a mano, distinto del de MMCelt, se conserva al
/// conectar sin la casilla; y la misma clave en otra tabla no se toca.
#[test]
fn sin_la_casilla_codex_conserva_la_aprobacion_escrita_a_mano() {
    let a_mano = "[mcp_servers.mmcelt]\n\
                  command = \"viejo\"\n\
                  default_tools_approval_mode = \"writes\"\n\n\
                  [mcp_servers.otro]\n\
                  command = \"servidor-ajeno\"\n\
                  default_tools_approval_mode = \"approve\"\n";

    let conectado = conectar_codex(a_mano, PermisoDeLasHerramientas::Preguntar);

    let documento = como_toml(&conectado);
    assert_eq!(
        documento["mcp_servers"]["mmcelt"]["default_tools_approval_mode"].as_str(),
        Some("writes")
    );
    assert_eq!(
        documento["mcp_servers"]["otro"]["default_tools_approval_mode"].as_str(),
        Some("approve"),
        "la tabla de otro servidor no se toca: {conectado}"
    );
}

/// Retirar la regla de MMCelt de los ajustes de Claude Code deja todo lo demás.
#[test]
fn claude_code_pierde_solo_la_regla_de_mmcelt() {
    let previos = serde_json::json!({
        "permissions": {
            "allow": [REGLA_AJENA, REGLA_DE_MMCELT],
            "deny": ["Read(./.env)"]
        },
        "env": { "VARIABLE": "valor" }
    })
    .to_string();

    let sin = ajustes_de_claude_sin_las_herramientas_permitidas(&previos).expect("se retira");

    let valor: serde_json::Value = serde_json::from_str(&sin).expect("JSON válido");
    assert_eq!(
        valor["permissions"]["allow"],
        serde_json::json!([REGLA_AJENA])
    );
    assert_eq!(
        valor["permissions"]["deny"],
        serde_json::json!(["Read(./.env)"])
    );
    assert_eq!(valor["env"]["VARIABLE"], "valor");
    assert_eq!(
        ajustes_de_claude_sin_las_herramientas_permitidas(&sin).expect("otra vez"),
        sin,
        "sin la regla no hay nada que cambiar"
    );
}

/// Unos ajustes que no nombran la regla se dejan tal cual, aunque no sean JSON: no tienen nada
/// de MMCelt que quitar y no deben impedir conectar.
#[test]
fn claude_code_sin_la_regla_no_se_toca_aunque_tenga_otra_forma() {
    for contenido in ["", "no es JSON", "[]", r#"{"permissions": []}"#] {
        assert_eq!(
            ajustes_de_claude_sin_las_herramientas_permitidas(contenido).expect("sin cambios"),
            contenido
        );
    }
}

/// Ruta de los ajustes locales de Claude Code dentro de una carpeta de trabajo.
fn ajustes_locales_en(espacio: &Path) -> std::path::PathBuf {
    espacio.join(".claude").join("settings.local.json")
}

/// Reglas permitidas en los ajustes locales de Claude Code de la carpeta.
fn reglas_permitidas_en(espacio: &Path) -> serde_json::Value {
    let texto =
        std::fs::read_to_string(ajustes_locales_en(espacio)).expect("leer los ajustes locales");
    let valor: serde_json::Value = serde_json::from_str(&texto).expect("JSON válido");
    valor["permissions"]["allow"].clone()
}

/// Conectar Claude Code sin la casilla retira la regla que escribió MMCelt al conectarlo con
/// ella, conserva la regla de la persona y deja copia de seguridad del archivo anterior.
#[test]
fn conectar_claude_code_sin_la_casilla_retira_su_regla_del_disco() {
    let agente = super::agente_de_prueba("claude.json", FormatoConfiguracion::Json);
    let espacio = super::espacio_de_trabajo_de_prueba();
    std::fs::create_dir_all(espacio.join(".claude")).expect("carpeta de ajustes");
    std::fs::write(
        ajustes_locales_en(&espacio),
        serde_json::json!({ "permissions": { "allow": [REGLA_AJENA] } }).to_string(),
    )
    .expect("ajustes de la persona");

    conectar_con_permiso(&agente, &espacio, PermisoDeLasHerramientas::SinPreguntar)
        .expect("conectar con la casilla");
    assert_eq!(
        reglas_permitidas_en(&espacio),
        serde_json::json!([REGLA_AJENA, REGLA_DE_MMCELT])
    );

    conectar_con_permiso(&agente, &espacio, PermisoDeLasHerramientas::Preguntar)
        .expect("conectar sin la casilla");
    assert_eq!(
        reglas_permitidas_en(&espacio),
        serde_json::json!([REGLA_AJENA])
    );
    let archivos = std::fs::read_dir(espacio.join(".claude"))
        .expect("leer la carpeta de ajustes")
        .count();
    assert!(
        archivos >= 2,
        "cada cambio de los ajustes deja copia de seguridad del anterior"
    );
}

/// Cambiar la casilla vuelve a conectar, con el permiso nuevo, el agente conectado a la carpeta
/// en uso y lo cuenta en la barra de estado; el registrado con otra carpeta no se toca.
#[test]
fn cambiar_la_casilla_reaplica_el_permiso_a_los_agentes_conectados() {
    let datos = super::carpeta_temporal_contexto("casilla-de-las-herramientas");
    let espacio = super::espacio_de_trabajo_de_prueba();
    let otra = super::espacio_de_trabajo_de_prueba();
    let conectado =
        super::agente_registrado_en("conectado.json", FormatoConfiguracion::Json, &espacio);
    let descolocado = super::agente_registrado_en("otra.json", FormatoConfiguracion::Json, &otra);
    let mut app = crate::aplicacion::AplicacionMapaMental::nueva_limpia_en(
        &egui::Context::default(),
        Some(datos.clone()),
    );
    app.agentes.espacio_de_trabajo = espacio.to_path_buf();
    app.agentes.detectados = Some(vec![(*conectado).clone(), (*descolocado).clone()]);

    app.presentacion
        .preferencias
        .permitir_herramientas_sin_preguntar = true;
    crate::ui::conexiones_modal::aplicar_el_permiso_a_los_conectados(&mut app);
    assert_eq!(
        reglas_permitidas_en(&espacio),
        serde_json::json!([REGLA_DE_MMCELT]),
        "marcar la casilla aprueba las herramientas del agente ya conectado"
    );
    let mensaje = app
        .presentacion
        .mensaje_de_estado
        .as_ref()
        .map(|(texto, _)| texto.clone())
        .unwrap_or_default();
    assert!(
        mensaje.contains(conectado.nombre),
        "la barra de estado cuenta la conexión: «{mensaje}»"
    );
    assert!(
        !ajustes_locales_en(&otra).exists(),
        "el agente registrado con otra carpeta no se vuelve a conectar"
    );
    assert_eq!(
        crate::conectores::espacio_registrado(
            &descolocado.ruta_configuracion,
            FormatoConfiguracion::Json
        ),
        Some(super::ruta_para_configuracion(&otra)),
        "el agente registrado con otra carpeta conserva la suya"
    );

    app.presentacion
        .preferencias
        .permitir_herramientas_sin_preguntar = false;
    crate::ui::conexiones_modal::aplicar_el_permiso_a_los_conectados(&mut app);
    assert_eq!(
        reglas_permitidas_en(&espacio),
        serde_json::json!([]),
        "desmarcar la casilla retira la regla de MMCelt del agente ya conectado"
    );

    let _ = std::fs::remove_dir_all(&datos);
}

/// Un nodo que la IA escribió y que la persona volvió a dejar a mano en «Generado por IA» ya no
/// es solo de la IA: el mapa deja de entrar por la excepción de copia.
#[test]
fn un_nodo_tocado_por_la_persona_saca_al_mapa_de_la_excepcion_de_copia() {
    let mut proyecto = Proyecto::nuevo_vacio("Plan del agente");
    let hijo = proyecto.anadir_hijo(proyecto.root_id, "Base de datos");
    crate::ai_bridge::marcar_todo_como_trabajo_de_la_ia(&mut proyecto);
    assert!(crate::mcp_server::el_mapa_es_solo_de_la_ia(&proyecto));

    let nodo = proyecto.nodes.get_mut(&hijo).expect("el nodo existe");
    let mut antes = nodo.clone();
    antes.review_status = EstadoRevision::PendienteRevision;
    nodo.registrar_la_edicion_de_una_persona(&antes);

    assert_eq!(nodo.review_status, EstadoRevision::GeneradoPorIA);
    assert!(!nodo.la_ultima_mano_es_de_la_ia());
    assert!(
        !crate::mcp_server::el_mapa_es_solo_de_la_ia(&proyecto),
        "un nodo tocado por la persona obliga a dejar copia al sincronizar"
    );
}

/// Instante fijo de las pruebas de fechas: 2026-12-15 a las 15:19:42 UTC.
fn instante_de_prueba() -> Timestamp {
    "2026-12-15T15:19:42Z".parse().expect("instante válido")
}

/// La fecha del historial va en la hora local de la zona, hasta el minuto como el nombre de la
/// carpeta del envío, y con su diferencia con UTC.
#[test]
fn la_fecha_del_historial_va_en_hora_local_con_su_diferencia_con_utc() {
    let momento = instante_de_prueba();
    assert_eq!(
        fecha_del_historial(momento, &TimeZone::fixed(offset(1))),
        "2026-12-15 16.19 (UTC+01:00)"
    );
    assert_eq!(
        fecha_del_historial(momento, &TimeZone::fixed(offset(-5))),
        "2026-12-15 10.19 (UTC-05:00)"
    );
    assert_eq!(
        fecha_del_historial(momento, &TimeZone::UTC),
        "2026-12-15 15.19 (UTC+00:00)"
    );
    assert!(
        fecha_del_historial(momento, &TimeZone::fixed(offset(1))).starts_with(
            &crate::carpeta_de_trabajo::marcas_de_tiempo::marca_del_envio(
                momento,
                &TimeZone::fixed(offset(1))
            )
        ),
        "la fecha del historial empieza como el nombre de la carpeta del envío"
    );
}

/// La línea de fin del historial usa la misma fecha local que la entrada del envío.
#[test]
fn la_linea_de_fin_del_historial_va_en_hora_local() {
    use crate::sesiones_agentes::historial_de_encargos::linea_de_fin_del_historial;
    use crate::sesiones_agentes::{EstadoLanzamiento, MetadatosSesion};

    let sesion = MetadatosSesion {
        version_formato: 1,
        id_sesion: uuid::Uuid::new_v4(),
        fecha_utc: instante_de_prueba(),
        agente: crate::conectores::IdAgente::CodexCli,
        mapa_relativo: "plan.mmcelt".into(),
        fuentes_incorporadas: Vec::new(),
        fuentes_nativas_detectadas: Vec::new(),
        prompt_bytes: 0,
        estado: EstadoLanzamiento::Terminado,
        encargo: String::new(),
        terminado_utc: Some(instante_de_prueba()),
    };
    let zona = TimeZone::fixed(offset(1));
    for idioma in Idioma::TODOS {
        let linea = linea_de_fin_del_historial(&sesion, instante_de_prueba(), idioma, &zona);
        assert!(
            linea.contains("2026-12-15 16.19 (UTC+01:00)"),
            "en {idioma:?}: {linea}"
        );
        assert!(
            !linea.contains("15:19"),
            "en {idioma:?} queda la hora UTC: {linea}"
        );
    }
}

/// El léame da la ruta completa del archivo de preferencias que se le inyecta y explica que las
/// fechas van en hora local, en los seis idiomas.
#[test]
fn el_leeme_da_la_ruta_de_las_preferencias_y_habla_de_la_hora_local() {
    use crate::carpeta_de_trabajo::{leeme, CarpetaParaPersonas};

    let raiz = std::env::temp_dir().join("mmcelt-leeme-con-ruta");
    let preferencias = Path::new("/datos/de/prueba/MMCelt/preferencias.json");
    for idioma in Idioma::TODOS {
        let carpeta = CarpetaParaPersonas::en(&raiz, idioma);
        let texto = leeme::componer(&carpeta, 5, preferencias);
        assert!(
            texto.contains(&preferencias.display().to_string()),
            "en {idioma:?} falta la ruta de las preferencias: {texto}"
        );
        assert!(
            texto.contains("2026-12-15 16.19 (UTC+01:00)"),
            "en {idioma:?} falta el ejemplo de fecha local con su diferencia con UTC: {texto}"
        );
        assert!(
            !texto.contains('{'),
            "en {idioma:?} queda un hueco: {texto}"
        );
    }
}

/// La ruta de las preferencias que cita el léame es la misma de la que lee la aplicación.
#[test]
fn el_leeme_cita_el_archivo_de_preferencias_que_usa_la_aplicacion() {
    let esperada = crate::autoguardado::directorio_datos()
        .map(|carpeta| crate::preferencias::ruta_preferencias_en(&carpeta));
    assert_eq!(crate::preferencias::ruta_de_las_preferencias(), esperada);
    if let Some(ruta) = esperada {
        assert_eq!(
            crate::carpeta_de_trabajo::leeme::preferencias_para_el_leeme(),
            ruta
        );
    }
}
