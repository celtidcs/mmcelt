//! Pruebas de los arreglos de la revisión de la versión 0.18.0.
//!
//! Cubren nueve contratos: que un descarte que la persona hace en el inspector o en el menú
//! contextual cuenta como suyo en el documento para la IA, en la consulta del agente y al
//! decidir si el agente puede borrar el nodo; que un agente no puede escribir en la carpeta
//! visible de la persona; que la poda nunca borra la copia que se acaba de hacer; que las
//! copias de `x` y de `x.bak` no se confunden; que la carpeta de Codex se compara con las
//! mayúsculas de cada sistema; que una confianza de Codex escrita a mano no se duplica; que dos
//! hilos que anotan a la vez en el historial no pierden ninguna entrada; que el envío busca otro
//! nombre si el suyo se ocupa justo antes de renombrar; y que la acción del fin del agente se
//! ejecuta una sola vez por bloqueo.
//!
//! Archivo de pruebas hijo de `audit_checks`. Se declara allí con
//! `#[path = "pruebas_auditoria_de_la_version.rs"] mod pruebas_auditoria_de_la_version;`.
//!
//! Ninguna abre una consola, usa la red ni un modelo. Las fechas que importan se inyectan.

use crate::ai_export::{exportar_markdown_para_ia, rellenar};
use crate::bloqueo_por_agente::accion_del_fin::AccionDelFin;
use crate::bloqueo_por_agente::{
    comprobar_el_fin, BloqueoPorAgente, INTERVALO_DE_LECTURA_DEL_RECIBO,
};
use crate::carpeta_de_trabajo::copias_de_los_mapas::{copiar_y_podar, MomentoDeLaCopia};
use crate::carpeta_de_trabajo::marcas_de_tiempo::INTENTOS_MAXIMOS;
use crate::conectores::permiso_de_las_herramientas::{
    clave_de_proyecto_para_codex, confiar_en_el_proyecto_toml, ruta_de_proyecto_comparable,
};
use crate::conectores::{
    conectar_con_permiso, FormatoConfiguracion, PermisoDeLasHerramientas, Sistema,
};
use crate::error::AppError;
use crate::model::{
    AtribucionDeLaRevision, EstadoNodo, EstadoRevision, MetadatosNodoExterno, Nodo, Proyecto,
};
use crate::respaldo::poda::podar_junto_al_original;
use crate::sesiones_agentes::carpeta_del_envio::{
    mover_a_la_primera_carpeta_libre_con, ruta_del_historial, EntornoDelEnvio,
};
use crate::sesiones_agentes::historial_de_encargos::{anotar_el_envio, entrada_del_historial};
use crate::sesiones_agentes::preparar_sesion_en;
use crate::storage::{cargar_proyecto_de_archivo, guardar_proyecto_en_archivo};
use crate::textos::{Idioma, Texto};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Mapa de las pruebas del servidor MCP, relativo al espacio de trabajo.
const MAPA: &str = "mapa.mmcelt";

/// Nodo de la IA que la persona descarta en el inspector.
const DESCARTADO_POR_LA_PERSONA: &str = "Camino que descarta la persona";

/// Nodo de la IA que descartó la propia IA y nadie ha tocado.
const DESCARTADO_POR_LA_IA: &str = "Camino que descartó la IA";

/// Anotaciones que hace cada hilo en la prueba del historial: bastantes para que, sin turno,
/// dos lecturas y escrituras se crucen y se pierda alguna entrada.
const ANOTACIONES_POR_HILO: usize = 20;

/// Hilos que anotan a la vez en el historial.
const HILOS_QUE_ANOTAN: usize = 2;

/// El nodo con ese título.
fn nodo_titulado<'a>(proyecto: &'a Proyecto, titulo: &str) -> &'a Nodo {
    proyecto
        .nodes
        .values()
        .find(|nodo| nodo.title == titulo)
        .unwrap_or_else(|| panic!("falta el nodo «{titulo}»"))
}

/// Lo que hace el inspector cuando la persona elige «Descartado» en el desplegable de estado.
fn descartar_en_el_inspector(nodo: &mut Nodo) {
    let antes = nodo.clone();
    nodo.status = EstadoNodo::Descartado;
    nodo.registrar_la_edicion_de_una_persona(&antes);
}

/// Los títulos de una lista de la respuesta de `mmcelt_get_human_feedback`, ordenados.
fn titulos_de(respuesta: &serde_json::Value, clave: &str) -> Vec<String> {
    let mut titulos: Vec<String> = respuesta[clave]
        .as_array()
        .unwrap_or_else(|| panic!("la respuesta no trae «{clave}»: {respuesta}"))
        .iter()
        .filter_map(|entrada| {
            entrada
                .as_str()
                .or_else(|| entrada["title"].as_str())
                .map(str::to_string)
        })
        .collect();
    titulos.sort();
    titulos
}

/// Crea con el servidor un mapa de la IA con dos hojas: la persona descarta una en el
/// inspector y la otra la deja descartada la propia IA. Devuelve la ruta del mapa.
fn mapa_con_un_descarte_de_cada_uno(carpeta: &Path) -> PathBuf {
    super::llamar_herramienta(
        "mmcelt_create_mindmap",
        serde_json::json!({
            "file_path": MAPA,
            "title": "Descartes",
            "mindmap_data": { "root_node": { "title": "Raíz", "children": [
                { "title": DESCARTADO_POR_LA_PERSONA },
                { "title": DESCARTADO_POR_LA_IA }
            ]}}
        }),
    );
    let ruta = carpeta.join(MAPA);
    let mut proyecto = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    for nodo in proyecto.nodes.values_mut() {
        if nodo.title == DESCARTADO_POR_LA_PERSONA {
            assert_eq!(nodo.review_status, EstadoRevision::GeneradoPorIA);
            descartar_en_el_inspector(nodo);
        } else if nodo.title == DESCARTADO_POR_LA_IA {
            nodo.status = EstadoNodo::Descartado;
        }
    }
    guardar_proyecto_en_archivo(&proyecto, &ruta).expect("el mapa debería guardarse");
    ruta
}

/// Un nodo de la IA que la persona descarta en el inspector, sin tocar su control humano, es
/// un descarte suyo en el documento para la IA, en la consulta del agente y al borrar.
#[test]
fn el_descarte_hecho_en_el_inspector_es_de_la_persona_en_todos_los_caminos() {
    let espacio = super::aislar_espacio_mcp("descarte_en_el_inspector");
    let ruta = mapa_con_un_descarte_de_cada_uno(&espacio.carpeta);
    let proyecto = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");

    assert_eq!(
        nodo_titulado(&proyecto, DESCARTADO_POR_LA_PERSONA).atribucion_de_la_revision(),
        Some(AtribucionDeLaRevision::DescartadoPorLaPersona),
        "la marca de la persona tiene que sobrevivir al guardado"
    );
    for idioma in Idioma::TODOS {
        let documento = exportar_markdown_para_ia(&proyecto, idioma);
        let directiva = |titulo: &str| rellenar(Texto::MdNodoAfectadoN.en(idioma), &[titulo]);
        let de_la_ia = |titulo: &str| rellenar(Texto::MdDescartadoPorLaIaN.en(idioma), &[titulo]);
        assert!(
            documento.contains(&directiva(DESCARTADO_POR_LA_PERSONA)),
            "en {idioma:?} el descarte de la persona falta entre sus directivas"
        );
        assert!(
            !documento.contains(&de_la_ia(DESCARTADO_POR_LA_PERSONA)),
            "en {idioma:?} el descarte de la persona sale como de la IA"
        );
        assert!(
            documento.contains(&de_la_ia(DESCARTADO_POR_LA_IA)),
            "en {idioma:?} el descarte de la IA tiene que seguir en su lista"
        );
    }

    let respuesta = super::llamar_herramienta(
        "mmcelt_get_human_feedback",
        serde_json::json!({ "file_path": MAPA }),
    );
    assert_eq!(
        titulos_de(&respuesta, "corrections_required"),
        [DESCARTADO_POR_LA_PERSONA],
        "{respuesta}"
    );
    assert_eq!(
        titulos_de(&respuesta, "discarded_by_ai_pending_review"),
        [DESCARTADO_POR_LA_IA],
        "{respuesta}"
    );

    let de_la_persona = nodo_titulado(&proyecto, DESCARTADO_POR_LA_PERSONA).id;
    let rechazo = super::llamar_herramienta(
        "mmcelt_sync_ai_progress",
        serde_json::json!({
            "file_path": MAPA,
            "node_updates": [ { "id": de_la_persona.to_string(), "delete": true } ]
        }),
    );
    assert_eq!(rechazo["status"], "error", "{rechazo}");
    let despues = cargar_proyecto_de_archivo(&ruta).expect("el mapa debería abrirse");
    assert!(
        despues.nodes.contains_key(&de_la_persona),
        "el agente borró un nodo que la persona había descartado"
    );

    let de_la_ia = nodo_titulado(&proyecto, DESCARTADO_POR_LA_IA).id;
    let borrado = super::llamar_herramienta(
        "mmcelt_sync_ai_progress",
        serde_json::json!({
            "file_path": MAPA,
            "node_updates": [ { "id": de_la_ia.to_string(), "delete": true } ]
        }),
    );
    assert_eq!(
        borrado["status"], "success",
        "la hoja que solo tocó la IA se sigue pudiendo borrar: {borrado}"
    );
}

/// Descartar desde el menú contextual, o elegir a mano la revisión de un descarte de la IA,
/// también es contacto humano; y un cambio posterior de la IA le devuelve la última mano.
#[test]
fn el_menu_contextual_cuenta_como_la_persona_y_la_ia_recupera_la_ultima_mano() {
    let mut proyecto = Proyecto::nuevo_vacio("Menú contextual");
    let raiz = proyecto.root_id;
    let id = proyecto.anadir_hijo(raiz, "Paso de la IA");
    let otro = proyecto.anadir_hijo(raiz, "Otro paso de la IA");
    for nodo in proyecto.nodes.values_mut() {
        nodo.review_status = EstadoRevision::GeneradoPorIA;
    }

    assert!(proyecto.fijar_estado(id, EstadoNodo::Descartado));
    let nodo = &proyecto.nodes[&id];
    assert_eq!(
        nodo.atribucion_de_la_revision(),
        Some(AtribucionDeLaRevision::DescartadoPorLaPersona)
    );
    assert!(!nodo.la_ultima_mano_es_de_la_ia());

    if let Some(nodo) = proyecto.nodes.get_mut(&otro) {
        nodo.status = EstadoNodo::Descartado;
    }
    assert!(proyecto.fijar_revision(otro, EstadoRevision::PendienteRevision));
    assert_eq!(
        proyecto.nodes[&otro].atribucion_de_la_revision(),
        Some(AtribucionDeLaRevision::DescartadoPorLaPersona),
        "elegir a mano «Pendiente de revisión» es una decisión de la persona"
    );

    let nodo = proyecto.nodes.get_mut(&id).expect("el nodo existe");
    nodo.registrar_un_cambio_de_la_ia();
    assert_eq!(
        nodo.atribucion_de_la_revision(),
        Some(AtribucionDeLaRevision::DescartadoPorLaIa),
        "tras un cambio de la IA, la última mano vuelve a ser suya"
    );
}

/// La marca de la persona viaja en los metadatos de OPML y FreeMind y se recupera al importar.
#[test]
fn la_marca_de_la_persona_sobrevive_a_la_exportacion_a_otro_formato() {
    let mut nodo = Nodo::new("Paso de la IA", None, [0.0, 0.0]);
    nodo.review_status = EstadoRevision::GeneradoPorIA;
    descartar_en_el_inspector(&mut nodo);

    let texto = serde_json::to_string(&MetadatosNodoExterno::desde_nodo(&nodo))
        .expect("los metadatos se serializan");
    let leidos: MetadatosNodoExterno = serde_json::from_str(&texto).expect("los metadatos se leen");
    let mut importado = Nodo::new("Paso de la IA", None, [0.0, 0.0]);
    leidos.aplicar_a(&mut importado);

    assert_eq!(
        importado.atribucion_de_la_revision(),
        Some(AtribucionDeLaRevision::DescartadoPorLaPersona)
    );

    let sin_tocar = Nodo::new("Nadie lo tocó", None, [0.0, 0.0]);
    let texto = serde_json::to_string(&MetadatosNodoExterno::desde_nodo(&sin_tocar))
        .expect("los metadatos se serializan");
    assert!(
        !texto.contains("tocado_por_una_persona"),
        "un nodo sin tocar no añade nada a lo exportado: {texto}"
    );
}

/// Ninguna de las tres herramientas que escriben puede hacerlo en la carpeta visible de la
/// persona, con su nombre en cualquier idioma y con cualquier caja; leer sí puede.
#[test]
fn ninguna_herramienta_escribe_en_la_carpeta_de_la_persona() {
    let espacio = super::aislar_espacio_mcp("carpeta_de_la_persona");
    super::llamar_herramienta(
        "mmcelt_create_mindmap",
        serde_json::json!({
            "file_path": MAPA,
            "title": "Mapa válido",
            "mindmap_data": { "root_node": { "title": "Raíz" } }
        }),
    );
    let carpetas = [
        "Trabajo con agentes",
        "TRABAJO CON AGENTES",
        "work with agents",
        "Работа с агентами",
        "РАБОТА С АГЕНТАМИ",
        "代理工作",
    ];

    for carpeta in carpetas {
        let mapa = format!("{carpeta}/Copias de seguridad/mapa.mmcelt");
        let llamadas = [
            (
                "mmcelt_create_mindmap",
                serde_json::json!({
                    "file_path": mapa,
                    "title": "No debe entrar",
                    "mindmap_data": { "root_node": { "title": "Raíz" } }
                }),
            ),
            (
                "mmcelt_sync_ai_progress",
                serde_json::json!({
                    "file_path": mapa,
                    "node_updates": [ { "title": "No debe entrar" } ]
                }),
            ),
            (
                "mmcelt_export_ai_markdown",
                serde_json::json!({
                    "mmcelt_file_path": MAPA,
                    "output_md_path": format!("{carpeta}/mapa_AI.md")
                }),
            ),
        ];
        for (herramienta, argumentos) in llamadas {
            let resultado = super::llamar_herramienta(herramienta, argumentos);
            assert_eq!(
                resultado["status"], "error",
                "{herramienta} en {carpeta}: {resultado}"
            );
            assert_eq!(
                resultado["error_type"], "security",
                "{herramienta} en {carpeta}: {resultado}"
            );
            assert!(
                resultado["error"]
                    .as_str()
                    .is_some_and(|texto| texto.contains(carpeta)),
                "el rechazo nombra la carpeta tal como la escribió el agente: {resultado}"
            );
        }
        assert!(
            !espacio.carpeta.join(carpeta).exists(),
            "un agente creó la carpeta «{carpeta}»"
        );
    }

    let copia = espacio.carpeta.join("Trabajo con agentes/copia.mmcelt");
    std::fs::create_dir_all(copia.parent().expect("la copia tiene carpeta")).expect("carpeta");
    guardar_proyecto_en_archivo(&Proyecto::nuevo_vacio("Copia"), &copia).expect("guardar");
    let lectura = super::llamar_herramienta(
        "mmcelt_read_mindmap",
        serde_json::json!({ "file_path": "Trabajo con agentes/copia.mmcelt" }),
    );
    assert_eq!(
        lectura["status"], "success",
        "leer la carpeta sigue permitido: {lectura}"
    );
}

/// El inventario de mapas no ofrece lo que hay en la carpeta de la persona aunque su nombre
/// esté escrito con otra caja.
#[test]
fn el_inventario_oculta_la_carpeta_de_la_persona_con_cualquier_caja() {
    let espacio = super::aislar_espacio_mcp("inventario_con_otra_caja");
    guardar_proyecto_en_archivo(&Proyecto::nuevo_vacio("Mapa"), &espacio.carpeta.join(MAPA))
        .expect("guardar el mapa");
    let oculta = espacio.carpeta.join("trabajo con agentes/copia.mmcelt");
    std::fs::create_dir_all(oculta.parent().expect("la copia tiene carpeta")).expect("carpeta");
    guardar_proyecto_en_archivo(&Proyecto::nuevo_vacio("Copia"), &oculta).expect("guardar");

    let informe = super::llamar_herramienta("mmcelt_workspace_info", serde_json::json!({}));
    let rutas: Vec<&str> = informe["mindmaps"]
        .as_array()
        .expect("lista de mapas")
        .iter()
        .filter_map(|mapa| mapa["path"].as_str())
        .collect();
    assert_eq!(rutas, [MAPA], "{informe}");
    assert!(crate::carpeta_de_trabajo::es_la_carpeta_para_personas(
        "РАБОТА С АГЕНТАМИ"
    ));
    assert!(!crate::carpeta_de_trabajo::es_la_carpeta_para_personas(
        "Trabajo"
    ));
}

/// Una copia hecha con el reloj atrasado no se borra al podar, aunque su marca sea la más
/// antigua de todas.
#[test]
fn la_poda_no_borra_la_copia_recien_hecha_con_el_reloj_atrasado() {
    let raiz = super::carpeta_temporal_contexto("poda-con-el-reloj-atrasado");
    let mapa = raiz.join(MAPA);
    std::fs::write(&mapa, "MAPA").expect("escribir el mapa");
    let copiar = |momento: &str, conservar: usize| {
        copiar_y_podar(
            &raiz,
            &mapa,
            Idioma::Espanol,
            &MomentoDeLaCopia {
                ahora: momento.parse().expect("instante válido"),
                zona: jiff::tz::TimeZone::UTC,
                conservar,
            },
        )
        .expect("copiar")
        .expect("el original existe")
    };
    copiar("2026-12-15T12:00:00Z", 2);
    copiar("2026-12-15T13:00:00Z", 2);

    let atrasada = copiar("2026-12-15T11:00:00Z", 2);

    assert!(
        atrasada.is_file(),
        "la poda borró la copia que acababa de hacer: {}",
        atrasada.display()
    );
    let hermanas = std::fs::read_dir(atrasada.parent().expect("carpeta de la copia"))
        .expect("listar")
        .count();
    assert_eq!(
        hermanas, 2,
        "se conservan dos copias, contando la recién hecha"
    );
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Podar las copias de un archivo sin extensión no borra las de otro que se llama igual con
/// `.bak`.
#[test]
fn las_copias_de_x_y_de_x_bak_no_se_confunden() {
    let raiz = super::carpeta_temporal_contexto("copias-de-x-y-x-bak");
    std::fs::write(raiz.join("x"), "X").expect("escribir x");
    std::fs::write(raiz.join("x.bak"), "X.BAK").expect("escribir x.bak");
    let copias_de_x = ["x.20260101-000000.bak", "x.20260102-000000.bak"];
    let copias_de_x_bak = ["x.bak.20260101-000000.bak", "x.bak.20260103-000000.bak"];
    for nombre in copias_de_x.iter().chain(copias_de_x_bak.iter()) {
        std::fs::write(raiz.join(nombre), "COPIA").expect("escribir la copia");
    }

    podar_junto_al_original(&raiz.join("x"), 1, &raiz.join(copias_de_x[1]));

    assert!(
        !raiz.join(copias_de_x[0]).exists(),
        "sobraba la copia antigua de x"
    );
    assert!(
        raiz.join(copias_de_x[1]).exists(),
        "la recién hecha se queda"
    );
    for nombre in copias_de_x_bak {
        assert!(
            raiz.join(nombre).exists(),
            "se borró {nombre}, que es de x.bak"
        );
    }
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// En Windows la carpeta de Codex se compara sin mayúsculas ni sentido de las barras; en Linux
/// las mayúsculas distinguen carpetas y no se confía en otra por parecerse.
#[test]
fn la_carpeta_de_codex_se_compara_con_las_mayusculas_de_cada_sistema() {
    assert_eq!(
        ruta_de_proyecto_comparable(r"\\?\D:\Proyectos\Mis Mapas\", Sistema::Windows),
        ruta_de_proyecto_comparable("d:/proyectos/mis mapas", Sistema::Windows)
    );
    assert_ne!(
        ruta_de_proyecto_comparable("/home/ana/Mapas", Sistema::Unix),
        ruta_de_proyecto_comparable("/home/ana/mapas", Sistema::Unix)
    );
    assert_eq!(
        ruta_de_proyecto_comparable("/home/ana/mapas/", Sistema::Unix),
        "/home/ana/mapas"
    );
    assert_eq!(ruta_de_proyecto_comparable("/", Sistema::Unix), "/");

    let ajena = "[projects.'/home/ana/Mapas']\ntrust_level = \"untrusted\"\n";
    let confiado = confiar_en_el_proyecto_toml(ajena, "/home/ana/mapas", Sistema::Unix)
        .expect("confiar en la carpeta");
    assert!(confiado.starts_with(ajena), "{confiado}");
    let documento: toml::Value = toml::from_str(&confiado).expect("TOML válido");
    assert_eq!(
        documento["projects"]["/home/ana/Mapas"]["trust_level"].as_str(),
        Some("untrusted"),
        "en Linux otra caja es otra carpeta y no se toca"
    );
    assert_eq!(
        documento["projects"]["/home/ana/mapas"]["trust_level"].as_str(),
        Some("trusted")
    );
}

/// Una confianza escrita a mano como clave con puntos o tabla en línea no se duplica: se
/// devuelve un error que pide cambiarla a mano.
#[test]
fn una_confianza_escrita_en_linea_o_con_puntos_no_se_duplica() {
    let carpeta = r"d:\proyectos\mis mapas";
    let escritas = [
        "[projects]\n'd:\\proyectos\\mis mapas' = { trust_level = \"untrusted\" }\n",
        "[projects]\n\"D:\\\\Proyectos\\\\Mis Mapas\".trust_level = \"untrusted\"\n",
        "projects.'d:/proyectos/mis mapas'.trust_level = \"untrusted\"\n",
        "projects = { 'm:\\otra' = { trust_level = \"trusted\" } }\n",
    ];
    for contenido in escritas {
        toml::from_str::<toml::Value>(contenido).expect("el caso de prueba es TOML válido");
        let resultado = confiar_en_el_proyecto_toml(contenido, carpeta, Sistema::Windows);
        assert!(
            matches!(
                resultado,
                Err(AppError::ConfianzaDeCodexEscritaAMano { .. })
            ),
            "{contenido}: {resultado:?}"
        );
    }

    let otra_carpeta = "[projects]\n'm:\\otra' = { trust_level = \"untrusted\" }\n";
    let confiado = confiar_en_el_proyecto_toml(otra_carpeta, carpeta, Sistema::Windows)
        .expect("otra carpeta en línea no impide añadir la de trabajo");
    let documento: toml::Value = toml::from_str(&confiado).expect("TOML válido");
    assert_eq!(
        documento["projects"][carpeta]["trust_level"].as_str(),
        Some("trusted")
    );
    assert_eq!(
        documento["projects"][r"m:\otra"]["trust_level"].as_str(),
        Some("untrusted")
    );
}

/// Con esa confianza escrita a mano, conectar Codex con la casilla no cambia el archivo ni deja
/// una copia de seguridad.
#[test]
fn conectar_codex_con_una_confianza_escrita_a_mano_no_toca_el_archivo() {
    let agente = super::agente_de_prueba("config.toml", FormatoConfiguracion::Toml);
    let espacio = super::espacio_de_trabajo_de_prueba();
    let proyecto = clave_de_proyecto_para_codex(
        &crate::model::limpiar_ruta_para_interfaz(&espacio),
        crate::conectores::sistema_actual(),
    );
    let original = format!("projects.'{proyecto}'.trust_level = \"untrusted\"\n");
    std::fs::write(&agente.ruta_configuracion, &original).expect("escribir la configuración");

    let resultado = conectar_con_permiso(&agente, &espacio, PermisoDeLasHerramientas::SinPreguntar);

    assert!(
        matches!(
            resultado,
            Err(AppError::ConfianzaDeCodexEscritaAMano { .. })
        ),
        "{resultado:?}"
    );
    assert_eq!(
        std::fs::read_to_string(&agente.ruta_configuracion).expect("leer la configuración"),
        original
    );
    let carpeta = agente
        .ruta_configuracion
        .parent()
        .expect("la configuración tiene carpeta");
    let copias = std::fs::read_dir(carpeta)
        .expect("listar")
        .filter_map(Result::ok)
        .filter(|entrada| entrada.file_name().to_string_lossy().ends_with(".bak"))
        .count();
    assert_eq!(copias, 0, "no se deja copia de un archivo que no cambia");
}

/// Dos hilos que anotan a la vez en el historial de encargos no pierden ninguna entrada.
#[test]
fn dos_hilos_que_anotan_a_la_vez_no_pierden_entradas() {
    let (raiz, contexto, borrador) = super::datos_de_expediente("historial-a-la-vez");
    let prompt = super::prompt_de_sesion(&borrador);
    let entorno = EntornoDelEnvio {
        idioma: Idioma::Espanol,
        zona: jiff::tz::TimeZone::UTC,
        ahora: "2026-12-15T15:11:05Z".parse().expect("instante válido"),
    };
    let sesion =
        preparar_sesion_en(&contexto, Path::new(MAPA), &prompt, &entorno).expect("preparar");

    std::thread::scope(|ambito| {
        for _ in 0..HILOS_QUE_ANOTAN {
            ambito.spawn(|| {
                for _ in 0..ANOTACIONES_POR_HILO {
                    anotar_el_envio(&contexto, &sesion, Idioma::Espanol).expect("anotar");
                }
            });
        }
    });

    let historial = std::fs::read_to_string(ruta_del_historial(contexto.raiz(), Idioma::Espanol))
        .expect("leer el historial");
    let entrada = entrada_del_historial(
        &sesion.metadatos,
        Idioma::Espanol,
        &jiff::tz::TimeZone::system(),
    );
    assert_eq!(
        historial.matches(entrada.as_str()).count(),
        HILOS_QUE_ANOTAN * ANOTACIONES_POR_HILO,
        "se perdieron anotaciones:\n{historial}"
    );
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Si otro envío ocupa el nombre justo antes de renombrar, el envío se queda con el siguiente
/// libre; y si todos los intentos chocan, se rinde con un error tras el límite común.
#[test]
fn el_envio_busca_otro_nombre_si_el_suyo_se_ocupa_al_renombrar() {
    let raiz = super::carpeta_temporal_contexto("envio-con-choque");
    let envios = raiz.join("Envíos");
    let temporal = raiz.join("temporal");
    std::fs::create_dir_all(&envios).expect("carpeta de envíos");
    std::fs::create_dir_all(&temporal).expect("carpeta temporal");
    std::fs::write(temporal.join("encargo.txt"), "ENCARGO").expect("escribir el encargo");
    let base = "2026-12-15 15.11 Claude Code";
    let llamadas = AtomicUsize::new(0);

    let carpeta =
        mover_a_la_primera_carpeta_libre_con(&temporal, &envios, base, |origen, destino| {
            if llamadas.fetch_add(1, Ordering::SeqCst) == 0 {
                std::fs::create_dir_all(destino)?;
                std::fs::write(destino.join("de otro envío.txt"), "OTRO")?;
                return Err(std::io::ErrorKind::AlreadyExists.into());
            }
            std::fs::rename(origen, destino)
        })
        .expect("el envío encuentra otro nombre");

    assert_eq!(carpeta, envios.join(format!("{base} (2)")));
    assert!(carpeta.join("encargo.txt").is_file());
    assert!(envios.join(base).join("de otro envío.txt").is_file());
    assert_eq!(llamadas.load(Ordering::SeqCst), 2);

    let intentos = AtomicUsize::new(0);
    let rendido =
        mover_a_la_primera_carpeta_libre_con(&raiz, &envios, "siempre ocupado", |_, _| {
            intentos.fetch_add(1, Ordering::SeqCst);
            Err(std::io::ErrorKind::AlreadyExists.into())
        });
    assert!(
        matches!(rendido, Err(AppError::Escritura { .. })),
        "{rendido:?}"
    );
    assert_eq!(
        intentos.load(Ordering::SeqCst),
        usize::try_from(INTENTOS_MAXIMOS).expect("cabe en usize")
    );
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Dos miradas en vuelo del mismo bloqueo que ven terminado al agente ejecutan la acción del fin
/// una sola vez; un bloqueo nuevo tiene la suya.
#[test]
fn la_accion_del_fin_se_ejecuta_una_vez_por_bloqueo() {
    let raiz = super::carpeta_temporal_contexto("fin-una-sola-vez");
    let ruta = raiz.join(MAPA);
    std::fs::write(&ruta, "mapa").expect("mapa");
    let ejecuciones = Arc::new(AtomicUsize::new(0));
    let contador = Arc::clone(&ejecuciones);
    let accion: crate::bloqueo_por_agente::AlTerminar = Arc::new(move |_: &Path| {
        contador.fetch_add(1, Ordering::SeqCst);
    });

    let mut bloqueo = BloqueoPorAgente::default();
    bloqueo.bloquear(
        &Proyecto::nuevo_vacio("Bloqueado"),
        &raiz,
        Some(Arc::clone(&accion)),
    );
    let ahora = Instant::now();
    let primera = bloqueo
        .pedir_comprobacion(&raiz, &ruta, ahora)
        .expect("toca mirar");
    let segunda = bloqueo
        .pedir_comprobacion(
            &raiz,
            &ruta,
            ahora + INTERVALO_DE_LECTURA_DEL_RECIBO + Duration::from_millis(1),
        )
        .expect("la primera mirada aún no ha vuelto, así que toca otra");
    super::pruebas_bloqueo::escribir_recibo(&raiz, MAPA, true);

    comprobar_el_fin(&primera);
    comprobar_el_fin(&segunda);

    assert_eq!(ejecuciones.load(Ordering::SeqCst), 1);

    let nueva = AccionDelFin::nueva(accion);
    let copia = nueva.clone();
    assert!(nueva.ejecutar_una_sola_vez(&ruta));
    assert!(!copia.ejecutar_una_sola_vez(&ruta));
    assert_eq!(ejecuciones.load(Ordering::SeqCst), 2);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}
