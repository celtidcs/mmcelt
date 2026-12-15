//! Pruebas de que lo que escribe fuera de la aplicación no entra en pánico: la exportación a
//! OPML y FreeMind y la versión devuelven el error de su destino, y conectar un agente completa
//! una configuración aunque traiga un «mcpServers» que no es un objeto. Y de que los errores
//! de los agentes, las sesiones y el escaneo dicen su causa con una variante propia.

/// Un destino que rechaza todo lo que se le escribe, como una salida cerrada.
struct DestinoQueFalla;

impl std::io::Write for DestinoQueFalla {
    fn write(&mut self, _datos: &[u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("destino cerrado"))
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Err(std::io::Error::other("destino cerrado"))
    }
}

/// Un mapa con la raíz y una rama, para exportarlo.
fn mapa_de_prueba() -> crate::model::Proyecto {
    let mut proyecto = crate::model::Proyecto::nuevo_vacio("Mapa que exportar");
    let raiz = proyecto.root_id;
    proyecto.anadir_hijo(raiz, "Rama");
    proyecto
}

/// Exportar a OPML sobre un destino que falla devuelve el error, sin pánico.
#[test]
fn exportar_a_opml_sobre_un_destino_que_falla_da_error() {
    let resultado = crate::exportacion_opml::escribir_opml(&mapa_de_prueba(), DestinoQueFalla);
    assert!(matches!(
        resultado,
        Err(crate::error::AppError::Escritura { .. })
    ));
}

/// Exportar a FreeMind sobre un destino que falla devuelve el error, sin pánico.
#[test]
fn exportar_a_freemind_sobre_un_destino_que_falla_da_error() {
    let resultado =
        crate::exportacion_freemind::escribir_freemind(&mapa_de_prueba(), DestinoQueFalla);
    assert!(matches!(
        resultado,
        Err(crate::error::AppError::Escritura { .. })
    ));
}

/// La versión se escribe con su salto de línea, y con la salida cerrada devuelve el error.
#[test]
fn la_version_con_la_salida_cerrada_da_error() {
    let mut escrito = Vec::new();
    crate::version::escribir_version(&mut escrito).expect("escribir en memoria");
    assert_eq!(
        String::from_utf8(escrito).expect("texto"),
        format!("{}\n", crate::version::detalle_completo())
    );
    assert!(crate::version::escribir_version(&mut DestinoQueFalla).is_err());
}

/// Un «mcpServers» que no es un objeto se sustituye por uno con MMCelt, y el resto del archivo
/// se conserva.
#[test]
fn un_mcp_servers_que_no_es_un_objeto_se_sustituye() {
    use crate::conectores::{conectar, FormatoConfiguracion};

    let agente = super::agente_de_prueba("servidores_no_objeto.json", FormatoConfiguracion::Json);
    std::fs::write(
        &agente.ruta_configuracion,
        r#"{"theme":"dark","mcpServers":[1,2]}"#,
    )
    .expect("escribir la configuración");

    let espacio = super::espacio_de_trabajo_de_prueba();
    conectar(&agente, &espacio).expect("conectar");

    let contenido = std::fs::read_to_string(&agente.ruta_configuracion).expect("leer");
    let json: serde_json::Value = serde_json::from_str(&contenido).expect("JSON");
    assert_eq!(json["theme"].as_str(), Some("dark"), "se perdió «theme»");
    assert!(
        json["mcpServers"]["mmcelt"].is_object(),
        "no se añadió MMCelt"
    );
    let _ = std::fs::remove_file(&agente.ruta_configuracion);
}

/// Un agente sin consola no se puede confirmar, y el error lo dice con su motivo.
#[test]
fn confirmar_un_agente_sin_consola_dice_que_no_la_tiene() {
    let ejecutable = std::env::current_exe().expect("localizar ejecutable de pruebas");
    let mut agente = super::agente_cli_para_vista_previa(ejecutable);
    agente.cli = None;
    let carpeta = std::env::temp_dir();

    let error = crate::lanzador_agentes::confirmar_ejecutable(&agente, &carpeta)
        .expect_err("sin consola no se confirma");

    assert!(matches!(
        error,
        crate::error::AppError::AgenteNoDisponible {
            motivo: crate::error::MotivoAgenteNoDisponible::SinConsola
        }
    ));
}

/// Un agente sin consola ni MCP no puede enviarse, con su motivo.
#[test]
fn sin_consola_ni_mcp_no_hay_envio() {
    assert!(crate::envio_agente::exigir_consola_o_mcp(true, false).is_ok());
    assert!(crate::envio_agente::exigir_consola_o_mcp(false, true).is_ok());
    assert!(matches!(
        crate::envio_agente::exigir_consola_o_mcp(false, false),
        Err(crate::error::AppError::AgenteNoDisponible {
            motivo: crate::error::MotivoAgenteNoDisponible::SinConsolaNiMcp
        })
    ));
}

/// Un expediente que es el de otra sesión se rechaza como sesión alterada, no como una ruta
/// fuera del proyecto.
#[test]
fn el_expediente_de_otra_sesion_es_una_sesion_alterada() {
    let (raiz, contexto, borrador) = super::datos_de_expediente("t6b-otra-sesion");
    let prompt = super::prompt_de_sesion(&borrador);
    let mapa = std::path::Path::new("mapa.mmcelt");
    let mut primera = crate::sesiones_agentes::preparar_sesion(&contexto, mapa, &prompt)
        .expect("preparar primera sesión");
    let segunda = crate::sesiones_agentes::preparar_sesion(&contexto, mapa, &prompt)
        .expect("preparar segunda sesión");
    primera.carpeta = segunda.carpeta.clone();
    primera.ruta_inicio = segunda.ruta_inicio.clone();
    primera.ruta_metadatos = segunda.ruta_metadatos.clone();

    let resultado = crate::sesiones_agentes::actualizar_estado(
        &contexto,
        &mut primera,
        crate::sesiones_agentes::EstadoLanzamiento::Iniciado,
    );

    assert!(
        matches!(
            resultado,
            Err(crate::error::AppError::SesionInvalida {
                motivo: crate::error::MotivoSesionInvalida::ExpedienteAlterado,
                ..
            })
        ),
        "{resultado:?}"
    );
    std::fs::remove_dir_all(raiz).expect("limpiar expediente");
}

/// Escanear una carpeta que no existe da un error de lectura, no un mapa vacío.
#[test]
fn escanear_una_carpeta_que_no_existe_da_error() {
    let carpeta = std::env::temp_dir().join("mmcelt-t6b-carpeta-que-no-existe");
    let _ = std::fs::remove_dir_all(&carpeta);

    let resultado =
        crate::escaner_repositorio::escanear_carpeta(&carpeta, crate::textos::Idioma::Espanol);

    assert!(matches!(
        resultado,
        Err(crate::error::AppError::Lectura { .. })
    ));
}

/// El aviso de un escaneo con carpetas sin leer dice cuántas.
#[test]
fn el_aviso_del_escaneo_dice_cuanto_no_se_leyo() {
    let idioma = crate::textos::Idioma::Espanol;
    let completo = crate::apertura_en_segundo_plano::aviso_del_escaneo("repo", 0, idioma);
    let con_omisiones = crate::apertura_en_segundo_plano::aviso_del_escaneo("repo", 3, idioma);

    assert!(completo.contains("repo"));
    assert!(con_omisiones.contains("repo") && con_omisiones.contains('3'));
    assert_ne!(completo, con_omisiones);

    let una = crate::apertura_en_segundo_plano::aviso_del_escaneo("repo", 1, idioma);
    assert_ne!(completo, una, "una sola carpeta sin leer también se dice");
    assert!(una.contains('1'), "{una}");
}

/// Una subcarpeta sin permiso de lectura se cuenta como no leída y el resto se mapea.
#[cfg(unix)]
#[test]
fn una_subcarpeta_ilegible_se_cuenta() {
    use std::os::unix::fs::PermissionsExt;
    let raiz = std::env::temp_dir().join("mmcelt-t6b-subcarpeta-ilegible");
    let _ = std::fs::remove_dir_all(&raiz);
    let cerrada = raiz.join("cerrada");
    std::fs::create_dir_all(&cerrada).expect("crear subcarpeta");
    std::fs::write(raiz.join("principal.rs"), "fn main() {}").expect("archivo de código");
    std::fs::set_permissions(&cerrada, std::fs::Permissions::from_mode(0o000))
        .expect("quitar permisos");

    let resultado =
        crate::escaner_repositorio::escanear_carpeta(&raiz, crate::textos::Idioma::Espanol);

    std::fs::set_permissions(&cerrada, std::fs::Permissions::from_mode(0o755))
        .expect("devolver permisos");
    std::fs::remove_dir_all(&raiz).expect("limpiar");
    let escaneada = resultado.expect("el resto se escanea");
    assert_eq!(escaneada.sin_leer, 1);
    assert!(escaneada
        .proyecto
        .nodes
        .values()
        .any(|nodo| nodo.title.contains("principal.rs")));
}
