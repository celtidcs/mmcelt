//! Cada regla que compartían varios caminos de los agentes vive ahora en un solo sitio.
//!
//! Comprueba que el documento para la IA se llama igual por cualquier camino, que la ruta que
//! aún no existe se resuelve desde su antepasado, que la sección de MMCelt en el TOML de Codex
//! se sustituye sin tocar el resto, que las rutas se enseñan sin el prefijo técnico de Windows,
//! que una referencia sin identidad se rechaza, que las rutas de la carpeta de control salen de
//! un único nombre y que los nombres de archivo propuestos nunca son reservados ni vacíos.
//!
//! Ninguna prueba usa red, GPU ni modelo.

use crate::envio_agente::PersistenciaEnvio;
use crate::mcp_server::{exigir_identidad, ReferenciaIncompleta, ReferenciaNodoPrestada};
use crate::model::{
    es_nombre_reservado_en_windows, limpiar_ruta_para_interfaz, nombre_de_archivo_propuesto,
    nombre_del_documento_para_ia, ruta_del_documento_para_ia, EXTENSION_DE_MAPA, NOMBRE_DE_RESERVA,
};
use crate::proyecto_trabajo::{canonizar_hasta_ancestro_existente, CARPETA_DE_CONTROL};
use std::path::{Path, PathBuf};

/// Nombres de mapa con la extensión en mayúsculas y con un punto de más en el nombre.
const MAPAS_DE_PRUEBA: [(&str, &str); 2] =
    [("Plan.MMCELT", "Plan_AI.md"), ("a.b.mmcelt", "a.b_AI.md")];

/// La ruta del documento que el envío con persistencia inyectada le pide escribir.
fn ruta_exportada_por_el_envio(ruta_del_mapa: &Path) -> PathBuf {
    let mut recibida = None;
    {
        let mut persistencia = crate::envio_agente_comando::PersistenciaEnvioAplicacion::nuevo(
            || None,
            |ruta: &Path| {
                recibida = Some(ruta.to_path_buf());
                Ok(())
            },
        );
        persistencia
            .exportar(ruta_del_mapa)
            .expect("la exportación inyectada no falla");
    }
    recibida.expect("el envío pidió exportar el documento")
}

/// El diálogo de exportar, la vista previa de la IA, el servidor MCP y el envío a un agente
/// dan el mismo nombre de documento para el mismo mapa.
#[test]
fn los_cuatro_caminos_del_documento_para_la_ia_dan_el_mismo_nombre() {
    let carpeta = Path::new("carpeta");
    for (mapa, esperado) in MAPAS_DE_PRUEBA {
        // Diálogo de exportar y vista previa: parten del título.
        assert_eq!(
            nombre_del_documento_para_ia(mapa),
            esperado,
            "título {mapa}"
        );
        // Servidor MCP y envío local: parten de la ruta del mapa.
        let ruta = carpeta.join(mapa);
        assert_eq!(
            ruta_del_documento_para_ia(&ruta),
            carpeta.join(esperado),
            "ruta {mapa}"
        );
        // Adaptador del envío.
        assert_eq!(
            ruta_exportada_por_el_envio(&ruta),
            carpeta.join(esperado),
            "envío {mapa}"
        );
    }
}

/// Una ruta cuyo final no existe se resuelve desde la carpeta que sí existe.
#[test]
fn la_canonizacion_compartida_resuelve_una_ruta_cuyo_final_no_existe() {
    let carpeta = std::env::temp_dir().join(format!(
        "mmcelt_canonizacion_compartida_{}",
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&carpeta).expect("crear carpeta de prueba");
    let canonica = carpeta.canonicalize().expect("canonizar carpeta de prueba");

    let resuelta = canonizar_hasta_ancestro_existente(&carpeta.join("nueva").join("mapa.mmcelt"));

    std::fs::remove_dir_all(&carpeta).expect("limpiar carpeta de prueba");
    assert_eq!(
        resuelta,
        Some(canonica.join("nueva").join("mapa.mmcelt")),
        "los tramos que faltan se cuelgan del antepasado resuelto"
    );
}

/// Sustituir la sección de MMCelt cambia sus valores, retira su subsección y conserva lo
/// demás, incluido el comentario que la anuncia.
#[test]
fn reemplazar_la_seccion_toml_sustituye_la_marcada_y_conserva_el_resto() {
    let contenido = "[otra]\n\
                     clave = 1\n\
                     # --- MMCelt: mapas mentales para dirigir modelos de IA ---\n\
                     [mcp_servers.mmcelt]\n\
                     command = \"viejo\"\n\
                     [mcp_servers.mmcelt.env]\n\
                     MMCELT_WORKSPACE = \"carpeta vieja\"\n\
                     [final]\n\
                     dato = 2\n";

    let nuevo = crate::conectores::reemplazar_seccion_toml(
        contenido,
        "[mcp_servers.mmcelt]",
        "nuevo",
        "carpeta nueva",
    );

    assert!(nuevo.contains("command = \"nuevo\""), "{nuevo}");
    assert!(nuevo.contains("carpeta nueva"), "{nuevo}");
    assert!(
        !nuevo.contains("viejo"),
        "queda la sección anterior: {nuevo}"
    );
    assert!(
        !nuevo.contains("[mcp_servers.mmcelt.env]"),
        "queda la subsección anterior: {nuevo}"
    );
    assert!(nuevo.starts_with("[otra]\nclave = 1\n"), "{nuevo}");
    assert!(
        nuevo.contains("# --- MMCelt:"),
        "se perdió el anuncio: {nuevo}"
    );
    assert!(nuevo.ends_with("[final]\ndato = 2\n"), "{nuevo}");
}

/// La ruta que se enseña no lleva el prefijo de ruta extendida de Windows.
#[test]
fn limpiar_la_ruta_para_la_interfaz_quita_el_prefijo_extendido() {
    assert_eq!(
        limpiar_ruta_para_interfaz(Path::new(r"\\?\C:\proyecto\mapa.mmcelt")),
        r"C:\proyecto\mapa.mmcelt"
    );
    assert_eq!(
        limpiar_ruta_para_interfaz(Path::new(r"\\?\UNC\servidor\recurso\mapa.mmcelt")),
        r"\\servidor\recurso\mapa.mmcelt"
    );
}

/// Una referencia sin identificador ni título, o con los dos en blanco, se rechaza con el
/// fallo que se le indica; con cualquiera de los dos se acepta.
#[test]
fn la_validacion_unica_rechaza_una_referencia_sin_id_ni_titulo() {
    let fallo = ReferenciaIncompleta::OrigenDeConexion(3);
    let vacia = ReferenciaNodoPrestada {
        id: None,
        titulo: None,
    };
    let en_blanco = ReferenciaNodoPrestada {
        id: Some("  "),
        titulo: Some(""),
    };
    assert_eq!(exigir_identidad(vacia, fallo), Err(fallo));
    assert_eq!(exigir_identidad(en_blanco, fallo), Err(fallo));

    let con_titulo = ReferenciaNodoPrestada {
        id: None,
        titulo: Some("Raíz"),
    };
    assert_eq!(exigir_identidad(con_titulo, fallo), Ok(()));
}

/// Las rutas de la carpeta de control salen del mismo nombre que la carpeta.
#[test]
fn las_rutas_de_la_carpeta_de_control_salen_de_un_unico_nombre() {
    let prefijo = format!("{CARPETA_DE_CONTROL}/");
    for ruta in [
        crate::proyecto_trabajo::carpeta_de_control!("prueba"),
        crate::sesiones_agentes::RUTA_REGLAS_COMUNES,
        crate::configuracion_agente_proyecto::RUTA_CONFIGURACION_AGENTE,
        crate::devolucion_agentes::RUTA_DEL_RECIBO,
    ] {
        assert!(ruta.starts_with(&prefijo), "{ruta} no cuelga de {prefijo}");
    }
}

/// Un título que es un nombre reservado de Windows, o que no tiene nada, no se propone tal
/// cual: se propone el nombre de reserva.
#[test]
fn el_nombre_propuesto_nunca_es_reservado_ni_vacio() {
    let de_reserva = format!("{NOMBRE_DE_RESERVA}.{EXTENSION_DE_MAPA}");
    for titulo in ["CON", "nul", "COM1", "   "] {
        let propuesto = nombre_de_archivo_propuesto(titulo, "", EXTENSION_DE_MAPA);
        assert_ne!(
            propuesto,
            format!("{}.{EXTENSION_DE_MAPA}", titulo.trim()),
            "título {titulo:?}"
        );
        assert!(
            !es_nombre_reservado_en_windows(&propuesto),
            "{propuesto} es reservado"
        );
        assert_eq!(propuesto, de_reserva, "título {titulo:?}");
    }

    // Windows reserva el nombre antes del primer punto, no del último.
    for nombre in ["nul.tar.gz", "COM1.a.b", "con .txt"] {
        assert!(es_nombre_reservado_en_windows(nombre), "{nombre}");
    }
    assert!(!es_nombre_reservado_en_windows("notas.nul.txt"));
}

/// Un mapa se reconoce por su extensión sin distinguir mayúsculas, también al decidir si una
/// carpeta alberga otros proyectos.
#[test]
fn un_mapa_en_mayusculas_cuenta_como_mapa() {
    assert!(crate::model::es_ruta_de_mapa(Path::new("Plan.MMCELT")));
    assert!(crate::model::es_ruta_de_mapa(Path::new("plan.mmcelt")));
    assert!(!crate::model::es_ruta_de_mapa(Path::new("plan.mmcelt.md")));

    let carpeta = super::aislar_datos("mapa_en_mayusculas");
    for proyecto in ["uno", "dos"] {
        let sub = carpeta.carpeta().join(proyecto);
        std::fs::create_dir_all(&sub).expect("crear la subcarpeta");
        std::fs::write(sub.join("Plan.MMCELT"), "{}").expect("escribir el mapa");
    }
    assert!(
        crate::conectores::carpeta_contiene_otros_proyectos(carpeta.carpeta()),
        "dos subcarpetas con mapas en mayúsculas son otros proyectos"
    );
}
