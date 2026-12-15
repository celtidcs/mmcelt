//! Cómo se abre la consola de un agente, cómo se distingue cada cuenta en «Enviar a…» y qué
//! pasa si el agente tiene registrada otra copia de MMCelt.
//!
//! Que el agente escriba de verdad en su consola, y no en la salida de MMCelt, lo prueba el
//! ejecutable real en `tests/consola_del_agente.rs`. Aquí se prueba la orden que se compone y
//! el reconocimiento del modo intermedio.

use super::carpeta_temporal_contexto;
use crate::conectores::{self, IdAgente};
use crate::consola_del_agente::{
    agente_del_paso_intermedio, es_el_paso_intermedio, orden_del_paso_intermedio,
    ARGUMENTO_ABRIR_EN_CONSOLA,
};
use crate::textos::Idioma;
use std::ffi::{OsStr, OsString};
use std::path::Path;

/// Convierte textos en argumentos del proceso.
fn argumentos(textos: &[&str]) -> Vec<OsString> {
    textos.iter().map(OsString::from).collect()
}

/// El paso intermedio lanza el ejecutable de MMCelt con el programa del agente y sus
/// argumentos detrás, en orden y sin tocar ninguno, ni los que llevan espacios o comillas.
#[test]
fn la_orden_del_paso_intermedio_lleva_al_agente_intacto() {
    let propio = Path::new("/opt/mmcelt/mmcelt");
    let agente = Path::new("/usr/bin/claude");
    let suyos = vec![
        "--session-id".to_string(),
        "347df59a".to_string(),
        "Lee y sigue el expediente «inicio.md» \"ya\"".to_string(),
    ];

    let (programa, todos) = orden_del_paso_intermedio(propio, agente, &suyos);

    assert_eq!(programa, propio);
    let mut esperados = argumentos(&[ARGUMENTO_ABRIR_EN_CONSOLA]);
    esperados.push(agente.as_os_str().to_os_string());
    esperados.extend(suyos.iter().map(OsString::from));
    assert_eq!(todos, esperados);

    let mut proceso = vec![OsString::from("mmcelt")];
    proceso.extend(todos);
    let (leido, resto) = agente_del_paso_intermedio(&proceso).expect("es el paso intermedio");
    assert_eq!(leido, agente.as_os_str());
    assert_eq!(
        resto,
        argumentos(&suyos.iter().map(String::as_str).collect::<Vec<_>>())
    );
}

/// El modo intermedio solo se reconoce en la primera posición: los argumentos del agente que
/// coinciden con otros modos de MMCelt no lo activan ni lo confunden.
#[test]
fn el_paso_intermedio_solo_se_reconoce_en_la_primera_posicion() {
    let con_otros_modos = argumentos(&[
        "mmcelt",
        ARGUMENTO_ABRIR_EN_CONSOLA,
        "claude",
        "--version",
        "--mcp-server",
        "--inspeccion",
        "--esperar-encargo",
    ]);
    assert!(es_el_paso_intermedio(&con_otros_modos));
    let (programa, resto) = agente_del_paso_intermedio(&con_otros_modos).expect("paso intermedio");
    assert_eq!(programa, OsStr::new("claude"));
    assert_eq!(resto.len(), 4);

    let detras = argumentos(&[
        "mmcelt",
        "--inspeccion",
        ARGUMENTO_ABRIR_EN_CONSOLA,
        "claude",
    ]);
    assert!(!es_el_paso_intermedio(&detras));
    assert!(agente_del_paso_intermedio(&detras).is_none());

    let sin_programa = argumentos(&["mmcelt", ARGUMENTO_ABRIR_EN_CONSOLA]);
    assert!(es_el_paso_intermedio(&sin_programa));
    assert!(agente_del_paso_intermedio(&sin_programa).is_none());
    assert_eq!(crate::consola_del_agente::ejecutar(&sin_programa), 2);
}

/// Las dos cuentas de Claude Code (la de por defecto y «.claude2») de una carpeta personal de
/// prueba, cargadas con el mismo código que usa la aplicación. Devuelve también la carpeta,
/// que borra quien llama.
fn dos_cuentas_de_claude(nombre: &str) -> (std::path::PathBuf, Vec<conectores::Agente>) {
    let personal = carpeta_temporal_contexto(nombre);
    for carpeta in [".claude", ".claude2"] {
        std::fs::create_dir_all(personal.join(carpeta)).expect("crear la cuenta");
        std::fs::write(personal.join(carpeta).join("settings.json"), "{}").expect("ajustes");
    }
    std::fs::write(personal.join(".claude.json"), "{}").expect("configuración por defecto");
    std::fs::write(personal.join(".claude2").join(".claude.json"), "{}").expect("cuenta 2");

    let cuentas = deteccion_agentes::buscar_cuentas(&personal, |_| None);
    let entorno = conectores::EntornoDeBusqueda {
        personal: &personal,
        datos_locales: None,
        path: OsStr::new(""),
        pathext: OsStr::new(""),
        sistema: conectores::sistema_actual(),
    };
    let agentes = conectores::agentes_de_las_cuentas(&entorno, &Default::default(), &cuentas);
    let claude: Vec<_> = agentes
        .into_iter()
        .filter(|agente| agente.id == IdAgente::ClaudeCode)
        .collect();
    assert_eq!(claude.len(), 2, "una entrada por cuenta");
    (personal, claude)
}

/// Con dos cuentas de Claude Code, «Enviar a…» da a cada una un rótulo distinto: la de por
/// defecto, solo con el nombre; la otra, con su cuenta.
#[test]
fn enviar_a_distingue_las_cuentas_de_una_misma_herramienta() {
    let (personal, claude) = dos_cuentas_de_claude("ag-consola-cuentas");
    for idioma in Idioma::TODOS {
        let rotulos: Vec<String> = claude
            .iter()
            .map(|agente| crate::ui::conexiones_modal::etiqueta_del_agente("🖥", agente, idioma))
            .collect();
        assert_eq!(rotulos[0], "🖥 Claude Code", "{idioma:?}");
        assert!(rotulos[1].starts_with("🖥 Claude Code"), "{idioma:?}");
        assert!(
            rotulos[1].contains(".claude2"),
            "{idioma:?}: {}",
            rotulos[1]
        );
        assert_ne!(rotulos[0], rotulos[1], "{idioma:?}");
    }
    let _ = std::fs::remove_dir_all(&personal);
}

/// En la ventana de conexiones, el botón «Conectar» de cada cuenta dice en accesibilidad de
/// qué agente es: sin eso, un lector de pantalla oye dos «Conectar» iguales.
#[test]
fn los_botones_de_conexion_nombran_a_su_agente_en_accesibilidad() {
    let (personal, claude) = dos_cuentas_de_claude("ag-conexion-accesible");
    let (mut app, ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    ctx.enable_accesskit();
    for idioma in Idioma::TODOS {
        app.presentacion.preferencias.idioma = idioma;
        let mut salida = ctx.run_ui(egui::RawInput::default(), |ui| {
            for (indice, agente) in claude.iter().enumerate() {
                ui.push_id(indice, |ui| {
                    crate::ui::conexiones_modal::botones_del_agente(
                        ui,
                        &app,
                        agente,
                        conectores::EstadoDeLaConexion::SinConectar,
                        indice,
                        &mut None,
                        &mut None,
                    );
                });
            }
        });
        // Sin pintor que las aplique, las texturas del fotograma se descartan a propósito.
        salida.textures_delta.clear();
        let arbol = salida
            .platform_output
            .accesskit_update
            .expect("el árbol de accesibilidad");
        let botones: Vec<String> = arbol
            .nodes
            .iter()
            .filter(|(_, nodo)| nodo.role() == egui::accesskit::Role::Button)
            .filter_map(|(_, nodo)| egui::accesskit::Node::label(nodo).map(str::to_string))
            .collect();
        assert_eq!(botones.len(), 2, "{idioma:?}: {botones:?}");
        assert_ne!(botones[0], botones[1], "{idioma:?}: {botones:?}");
        assert!(
            botones.iter().any(|boton| boton.contains(".claude2")),
            "{idioma:?}: {botones:?}"
        );
        assert!(
            botones.iter().all(|boton| boton.contains("Claude Code")),
            "{idioma:?}: {botones:?}"
        );
    }
    drop(app);
    let _ = std::fs::remove_dir_all(&personal);
}

/// Una entrada «mmcelt» de otra copia de MMCelt no cuenta como «sin conectar»: el agente la
/// cargaría igual y trabajaría con la carpeta que ella diga. Pide volver a conectar, en JSON
/// (Claude Code) y en TOML (Codex). Sin entrada, sigue «sin conectar».
///
/// Los agentes se cargan con el mismo código que usa la aplicación, desde una carpeta personal
/// de prueba: así se prueba la detección de verdad, no una copia de ella.
#[test]
fn una_entrada_de_otra_copia_pide_volver_a_conectar() {
    use crate::conectores::{estado_de_la_conexion, EstadoDeLaConexion};

    let personal = carpeta_temporal_contexto("ag-consola-otra-copia");
    let claude = personal.join(".claude2").join(".claude.json");
    let codex = personal.join(".codex").join("config.toml");
    std::fs::create_dir_all(personal.join(".claude2")).expect("cuenta de Claude Code");
    std::fs::write(personal.join(".claude2").join("settings.json"), "{}").expect("ajustes");
    std::fs::create_dir_all(personal.join(".codex")).expect("cuenta de Codex");
    let casos = [
        (
            IdAgente::ClaudeCode,
            &claude,
            r#"{"mcpServers":{"mmcelt":{"command":"C:/otra/copia/mmcelt.exe","args":["--mcp-server"],"env":{"MMCELT_WORKSPACE":"C:/otra/carpeta"}}}}"#,
            r#"{"mcpServers":{"otro":{"command":"otro.exe"}}}"#,
        ),
        (
            IdAgente::CodexCli,
            &codex,
            "[mcp_servers.mmcelt]\ncommand = \"C:/otra/copia/mmcelt.exe\"\nargs = [\"--mcp-server\"]\n",
            "[mcp_servers.otro]\ncommand = \"otro.exe\"\n",
        ),
    ];
    let en_uso = Path::new("C:/carpeta/en/uso");
    for indice in 0..2 {
        for (_, ruta, con_entrada, sin_entrada) in &casos {
            let contenido = if indice == 0 {
                con_entrada
            } else {
                sin_entrada
            };
            std::fs::write(ruta, contenido).expect("escribir configuración");
        }
        let cuentas = deteccion_agentes::buscar_cuentas(&personal, |_| None);
        let entorno = conectores::EntornoDeBusqueda {
            personal: &personal,
            datos_locales: None,
            path: OsStr::new(""),
            pathext: OsStr::new(""),
            sistema: conectores::sistema_actual(),
        };
        let agentes = conectores::agentes_de_las_cuentas(&entorno, &Default::default(), &cuentas);
        let esperado = if indice == 0 {
            EstadoDeLaConexion::RegistradoPorOtraCopia
        } else {
            EstadoDeLaConexion::SinConectar
        };
        for (id, ruta, _, _) in &casos {
            let agente = agentes
                .iter()
                .find(|agente| {
                    agente.id == *id
                        && ruta
                            .strip_prefix(&personal)
                            .is_ok_and(|propia| agente.ruta_configuracion.ends_with(propia))
                })
                .unwrap_or_else(|| panic!("no se cargó {id:?} con {}", ruta.display()));
            assert_eq!(
                estado_de_la_conexion(agente, en_uso),
                esperado,
                "{id:?}: {}",
                std::fs::read_to_string(ruta).unwrap_or_default()
            );
        }
    }
    let _ = std::fs::remove_dir_all(&personal);
}

/// Con otra copia de MMCelt registrada, «Enviar a…» no prepara la sesión: abre la ventana de
/// conexiones para volver a conectar, como cuando el agente apunta a otra carpeta.
#[test]
fn con_otra_copia_registrada_el_envio_se_para_y_abre_las_conexiones() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = carpeta_temporal_contexto("consola-otra-copia");
    crate::proyecto_trabajo::RepositorioProyecto::abrir_o_inicializar(&raiz)
        .expect("identificar proyecto");
    let ejecutable = std::env::current_exe().expect("localizar ejecutable de pruebas");
    app.agentes.espacio_de_trabajo = raiz.clone();
    let mut agente = super::agente_cli_para_vista_previa(ejecutable);
    agente.conectado = false;
    agente.registrado_por_otra_copia = true;

    app.preparar_sesion_agente(&agente);

    assert!(
        app.agentes.editor_sesion.is_none(),
        "no se prepara la sesión"
    );
    assert!(
        app.presentacion.ventanas.modal_conexiones,
        "se abre la ventana de conexiones para volver a conectar"
    );
    let resultado = crate::envio_agente_comando::preparar_envio(
        &mut app.agentes,
        &agente,
        &app.mapa.proyecto,
        Idioma::Espanol,
        false,
        None,
    );
    // Se mira el motivo en la descripción del error para no construir el error a mano otra vez:
    // el trinquete de duplicación limita los sitios que lo escriben.
    let Err(error) = resultado else {
        panic!("el envío debía pararse");
    };
    let descripcion = format!("{error:?}");
    assert!(
        descripcion.contains("CarpetaProyectoInvalida")
            && descripcion.contains("AgenteRegistradoPorOtraCopia"),
        "{descripcion}"
    );
    let _ = std::fs::remove_dir_all(&raiz);
}
