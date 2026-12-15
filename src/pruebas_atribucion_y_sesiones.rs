//! Pruebas de quién pide cada cosa en el mapa y del registro de las sesiones de los agentes.
//!
//! Cubren cuatro contratos: que un descarte o una corrección se atribuyen igual en el documento
//! para la IA y en la consulta del agente por MCP; que el expediente de cada envío guarda su
//! encargo, se cierra cuando el agente termina y deja un historial legible para la persona; que
//! un encargo sin reglas del proyecto no lleva su cabecera; y que el mapa inicial no trae notas
//! de relleno en la idea central.
//!
//! Archivo de pruebas hijo de `audit_checks`. Se declara allí con
//! `#[path = "pruebas_atribucion_y_sesiones.rs"] mod pruebas_atribucion_y_sesiones;`.
//!
//! Ninguna abre una consola, usa la red, un modelo ni el reloj del sistema: las fechas que
//! importan se inyectan.

use crate::ai_export::{exportar_correcciones_del_usuario, exportar_markdown_para_ia, rellenar};
use crate::conectores::IdAgente;
use crate::envio_agente::{
    EnvioAAgente, LanzadorAgente, PersistenciaEnvio, RepositorioSesionesLocal,
    ResultadoLanzamiento, ResultadoPreparacion, SolicitudEnvio,
};
use crate::error::{AppError, AppResult};
use crate::lanzador_agentes::EjecutableConfirmado;
use crate::model::{AtribucionDeLaRevision, EstadoNodo, EstadoRevision, Proyecto};
use crate::proyecto_trabajo::ContextoProyecto;
use crate::sesiones_agentes::carpeta_del_envio::fecha_del_historial;
use crate::sesiones_agentes::historial_de_encargos::{
    entrada_del_historial, historial_con, linea_de_fin_del_historial, terminar_la_sesion,
};
use crate::sesiones_agentes::{
    actualizar_estado, componer_prompt_validado, preparar_sesion, sesion_que_termina,
    ConfirmacionSesion, EstadoLanzamiento, MetadatosSesion, SesionPreparada,
};
use crate::textos::{Idioma, Texto};
use std::path::{Path, PathBuf};

/// Zona horaria fija de una hora más que UTC, para que las fechas del historial no dependan del
/// huso del equipo que ejecuta las pruebas.
fn una_hora_mas_que_utc() -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::fixed(jiff::tz::offset(1))
}

/// Nodo con una corrección que la persona exige.
const EXIGIDA: &str = "Corrección exigida";
/// Corrección escrita por la persona en el nodo exigido.
const TEXTO_EXIGIDO: &str = "Cambia la base de datos";
/// Nodo que descartó la persona.
const DESCARTE_DE_LA_PERSONA: &str = "Descarte de la persona";
/// Nodo nuevo de la IA que la propia IA descartó.
const DESCARTE_DE_LA_IA: &str = "Descarte de la IA";
/// Nodo de la persona que la IA descartó después y espera revisión.
const DESCARTE_DE_LA_IA_PENDIENTE: &str = "Descarte de la IA sobre un nodo revisable";
/// Nodo cuya corrección ya atendió la IA.
const ATENDIDA: &str = "Corrección atendida";
/// Corrección escrita por la persona en el nodo atendido.
const TEXTO_ATENDIDO: &str = "Usa PostgreSQL";
/// Nodo aprobado sin reparos.
const APROBADO: &str = "Aprobado sin reparos";

/// Cuelga de la raíz un nodo con el estado, la revisión y la corrección indicados.
fn anadir(
    proyecto: &mut Proyecto,
    titulo: &str,
    estado: EstadoNodo,
    revision: EstadoRevision,
    correccion: &str,
) {
    let raiz = proyecto.root_id;
    let id = proyecto.anadir_hijo(raiz, titulo);
    let nodo = proyecto
        .nodes
        .get_mut(&id)
        .expect("el nodo recién creado existe");
    nodo.status = estado;
    nodo.review_status = revision;
    nodo.correction_feedback = correccion.to_string();
}

/// Un mapa con un nodo de cada clase de revisión, más uno aprobado.
fn mapa_con_todas_las_atribuciones() -> Proyecto {
    let mut proyecto = Proyecto::nuevo_vacio("Mapa con revisiones");
    anadir(
        &mut proyecto,
        EXIGIDA,
        EstadoNodo::Idea,
        EstadoRevision::RequiereCorreccion,
        TEXTO_EXIGIDO,
    );
    anadir(
        &mut proyecto,
        DESCARTE_DE_LA_PERSONA,
        EstadoNodo::Descartado,
        EstadoRevision::SinMarcar,
        "",
    );
    anadir(
        &mut proyecto,
        DESCARTE_DE_LA_IA,
        EstadoNodo::Descartado,
        EstadoRevision::GeneradoPorIA,
        "",
    );
    anadir(
        &mut proyecto,
        DESCARTE_DE_LA_IA_PENDIENTE,
        EstadoNodo::Descartado,
        EstadoRevision::PendienteRevision,
        "",
    );
    anadir(
        &mut proyecto,
        ATENDIDA,
        EstadoNodo::EnProgreso,
        EstadoRevision::PendienteRevision,
        TEXTO_ATENDIDO,
    );
    anadir(
        &mut proyecto,
        APROBADO,
        EstadoNodo::Completado,
        EstadoRevision::AprobadoPorHumano,
        "",
    );
    proyecto
}

/// La atribución de un nodo con el estado, la revisión y la corrección indicados.
fn atribucion_de(
    estado: EstadoNodo,
    revision: EstadoRevision,
    correccion: &str,
) -> Option<AtribucionDeLaRevision> {
    let mut nodo = crate::model::Nodo::new("Nodo", None, [0.0, 0.0]);
    nodo.status = estado;
    nodo.review_status = revision;
    nodo.correction_feedback = correccion.to_string();
    nodo.atribucion_de_la_revision()
}

/// Cada combinación de estado, revisión y corrección cae en su clase, y solo las exigidas y los
/// descartes de la persona cuentan como órdenes de la persona.
#[test]
fn cada_nodo_recibe_la_atribucion_de_quien_pide_el_cambio() {
    use AtribucionDeLaRevision::{
        CorreccionAtendida, CorreccionExigida, DescartadoPorLaIa, DescartadoPorLaPersona,
    };
    let casos = [
        (
            EstadoNodo::Idea,
            EstadoRevision::RequiereCorreccion,
            "",
            Some(CorreccionExigida),
        ),
        (
            EstadoNodo::Idea,
            EstadoRevision::SinMarcar,
            "Cámbialo",
            Some(CorreccionExigida),
        ),
        (
            EstadoNodo::Idea,
            EstadoRevision::AprobadoPorHumano,
            "Cámbialo",
            Some(CorreccionExigida),
        ),
        (
            EstadoNodo::Idea,
            EstadoRevision::GeneradoPorIA,
            "Cámbialo",
            Some(CorreccionExigida),
        ),
        (
            EstadoNodo::Idea,
            EstadoRevision::PendienteRevision,
            "Cámbialo",
            Some(CorreccionAtendida),
        ),
        (
            EstadoNodo::Descartado,
            EstadoRevision::SinMarcar,
            "",
            Some(DescartadoPorLaPersona),
        ),
        (
            EstadoNodo::Descartado,
            EstadoRevision::AprobadoPorHumano,
            "",
            Some(DescartadoPorLaPersona),
        ),
        (
            EstadoNodo::Descartado,
            EstadoRevision::RequiereCorreccion,
            "",
            Some(CorreccionExigida),
        ),
        (
            EstadoNodo::Descartado,
            EstadoRevision::GeneradoPorIA,
            "",
            Some(DescartadoPorLaIa),
        ),
        (
            EstadoNodo::Descartado,
            EstadoRevision::PendienteRevision,
            "",
            Some(DescartadoPorLaIa),
        ),
        (
            EstadoNodo::Descartado,
            EstadoRevision::PendienteRevision,
            "Cámbialo",
            Some(DescartadoPorLaIa),
        ),
        (
            EstadoNodo::Idea,
            EstadoRevision::PendienteRevision,
            " ",
            None,
        ),
        (
            EstadoNodo::Completado,
            EstadoRevision::AprobadoPorHumano,
            "",
            None,
        ),
        (EstadoNodo::Idea, EstadoRevision::GeneradoPorIA, "", None),
    ];
    for (estado, revision, correccion, esperada) in casos {
        let obtenida = atribucion_de(estado, revision, correccion);
        assert_eq!(
            obtenida, esperada,
            "{estado:?} con {revision:?} y la corrección «{correccion}»"
        );

        let mut nodo = crate::model::Nodo::new("Nodo", None, [0.0, 0.0]);
        nodo.status = estado;
        nodo.review_status = revision;
        nodo.correction_feedback = correccion.to_string();
        assert_eq!(
            nodo.exige_correccion_del_usuario(),
            matches!(
                esperada,
                Some(CorreccionExigida) | Some(DescartadoPorLaPersona)
            ),
            "solo las correcciones exigidas y los descartes de la persona son órdenes suyas: \
             {estado:?} con {revision:?}"
        );
    }
}

/// En el documento para la IA, un descarte de la IA nunca sale como descartado por el usuario:
/// va en su propia lista, la de lo que la persona todavía puede revisar.
#[test]
fn el_documento_no_atribuye_al_usuario_los_descartes_de_la_ia() {
    let proyecto = mapa_con_todas_las_atribuciones();
    for idioma in Idioma::TODOS {
        let documento = exportar_markdown_para_ia(&proyecto, idioma);
        let aviso_de_descarte = Texto::MdAtencionEsteEnfoqueHa.en(idioma);
        assert_eq!(
            documento.matches(aviso_de_descarte).count(),
            1,
            "en {idioma:?} solo el descarte de la persona lleva el aviso de descarte del usuario"
        );
        assert!(
            documento.contains(&rellenar(
                Texto::MdNodoAfectadoN.en(idioma),
                &[DESCARTE_DE_LA_PERSONA]
            )),
            "en {idioma:?} el descarte de la persona sigue entre las directivas"
        );

        let lista = Texto::MdDescartadosPorLaIaPendientes.en(idioma);
        let inicio = documento
            .find(lista)
            .unwrap_or_else(|| panic!("en {idioma:?} falta la lista de descartes de la IA"));
        for titulo in [DESCARTE_DE_LA_IA, DESCARTE_DE_LA_IA_PENDIENTE] {
            let linea = rellenar(Texto::MdDescartadoPorLaIaN.en(idioma), &[titulo]);
            let posicion = documento
                .find(&linea)
                .unwrap_or_else(|| panic!("en {idioma:?} falta «{titulo}» entre los de la IA"));
            assert!(
                posicion > inicio,
                "en {idioma:?} «{titulo}» tiene que ir bajo el encabezado de su lista"
            );
            assert!(
                !documento.contains(&rellenar(Texto::MdNodoAfectadoN.en(idioma), &[titulo])),
                "en {idioma:?} «{titulo}» sale como si lo hubiera descartado el usuario"
            );
        }
    }
}

/// Una corrección que la IA ya atendió sale aparte, como atendida, y no como una corrección
/// que la persona sigue exigiendo.
#[test]
fn el_documento_lista_aparte_las_correcciones_atendidas() {
    let proyecto = mapa_con_todas_las_atribuciones();
    for idioma in Idioma::TODOS {
        let documento = exportar_markdown_para_ia(&proyecto, idioma);
        let lista = documento
            .find(Texto::MdCorreccionesAtendidasPendientes.en(idioma))
            .unwrap_or_else(|| panic!("en {idioma:?} falta la lista de correcciones atendidas"));
        let linea = documento
            .find(&rellenar(
                Texto::MdCorreccionAtendidaN.en(idioma),
                &[ATENDIDA],
            ))
            .unwrap_or_else(|| panic!("en {idioma:?} falta la corrección atendida"));
        assert!(
            linea > lista,
            "en {idioma:?} la atendida va bajo su encabezado"
        );
        assert!(
            documento[linea..].contains(TEXTO_ATENDIDO),
            "en {idioma:?} la atendida conserva la corrección que pidió la persona"
        );
        assert!(
            !documento.contains(&rellenar(Texto::MdNodoAfectadoN.en(idioma), &[ATENDIDA])),
            "en {idioma:?} la atendida sale como si siguiera exigida"
        );
        assert!(
            documento.contains(&rellenar(Texto::MdNodoAfectadoN.en(idioma), &[EXIGIDA])),
            "en {idioma:?} la corrección exigida sigue entre las directivas"
        );
    }
}

/// Sin descartes de la IA ni correcciones atendidas, el documento no trae esas listas vacías.
#[test]
fn sin_nada_pendiente_de_revisar_no_salen_las_listas_nuevas() {
    let mut proyecto = Proyecto::nuevo_vacio("Mapa sin pendientes");
    anadir(
        &mut proyecto,
        DESCARTE_DE_LA_PERSONA,
        EstadoNodo::Descartado,
        EstadoRevision::SinMarcar,
        "",
    );
    for idioma in Idioma::TODOS {
        let documento = exportar_markdown_para_ia(&proyecto, idioma);
        for encabezado in [
            Texto::MdDescartadosPorLaIaPendientes,
            Texto::MdCorreccionesAtendidasPendientes,
        ] {
            assert!(
                !documento.contains(encabezado.en(idioma)),
                "en {idioma:?} sale {encabezado:?} sin nada que listar"
            );
        }
    }
}

/// El prompt de correcciones que copia la persona solo le pide a la IA lo que la persona pidió.
#[test]
fn el_prompt_de_correcciones_no_presenta_como_ordenes_lo_que_hizo_la_ia() {
    let proyecto = mapa_con_todas_las_atribuciones();
    for idioma in Idioma::TODOS {
        let prompt = exportar_correcciones_del_usuario(&proyecto, idioma);
        let sobre = |titulo: &str| rellenar(Texto::MdSobreN.en(idioma), &[titulo]);
        for titulo in [EXIGIDA, DESCARTE_DE_LA_PERSONA] {
            assert!(
                prompt.contains(&sobre(titulo)),
                "en {idioma:?} «{titulo}» es una orden de la persona y falta en el prompt"
            );
        }
        for titulo in [
            DESCARTE_DE_LA_IA,
            DESCARTE_DE_LA_IA_PENDIENTE,
            ATENDIDA,
            APROBADO,
        ] {
            assert!(
                !prompt.contains(&sobre(titulo)),
                "en {idioma:?} «{titulo}» sale como una orden de la persona"
            );
        }
    }
}

/// Los títulos de una lista de la respuesta de `mmcelt_get_human_feedback`, ordenados.
fn titulos_de(respuesta: &serde_json::Value, clave: &str) -> Vec<String> {
    let mut titulos: Vec<String> = respuesta[clave]
        .as_array()
        .unwrap_or_else(|| panic!("la respuesta no trae «{clave}»: {respuesta}"))
        .iter()
        .map(|entrada| {
            entrada
                .as_str()
                .or_else(|| entrada["title"].as_str())
                .unwrap_or_else(|| panic!("entrada sin título en «{clave}»: {entrada}"))
                .to_string()
        })
        .collect();
    titulos.sort();
    titulos
}

/// El agente recibe por MCP la misma clasificación que el documento, cada clase en su lista y
/// sin perder los campos que ya existían.
#[test]
fn la_consulta_del_agente_clasifica_igual_que_el_documento() {
    let espacio = super::aislar_espacio_mcp("atribuciones");
    let proyecto = mapa_con_todas_las_atribuciones();
    let ruta = espacio.carpeta.join("revision.mmcelt");
    crate::storage::guardar_proyecto_en_archivo(&proyecto, &ruta)
        .expect("el mapa debería guardarse");

    let respuesta = super::llamar_herramienta(
        "mmcelt_get_human_feedback",
        serde_json::json!({ "file_path": "revision.mmcelt" }),
    );

    let ordenados = |titulos: &[&str]| {
        let mut lista: Vec<String> = titulos.iter().map(|titulo| titulo.to_string()).collect();
        lista.sort();
        lista
    };
    assert_eq!(respuesta["status"].as_str(), Some("success"), "{respuesta}");
    assert_eq!(
        respuesta["total_corrections"].as_u64(),
        Some(2),
        "{respuesta}"
    );
    assert_eq!(
        titulos_de(&respuesta, "corrections_required"),
        ordenados(&[EXIGIDA, DESCARTE_DE_LA_PERSONA])
    );
    assert_eq!(
        titulos_de(&respuesta, "discarded_by_ai_pending_review"),
        ordenados(&[DESCARTE_DE_LA_IA, DESCARTE_DE_LA_IA_PENDIENTE])
    );
    assert_eq!(
        titulos_de(&respuesta, "corrections_attended_pending_review"),
        ordenados(&[ATENDIDA])
    );
    assert_eq!(
        titulos_de(&respuesta, "approved_nodes"),
        ordenados(&[APROBADO])
    );

    // Cada entrada dice su clase con el mismo nombre que usa el dominio, y conserva los campos
    // de siempre.
    for clave in [
        "corrections_required",
        "discarded_by_ai_pending_review",
        "corrections_attended_pending_review",
    ] {
        let entradas = respuesta[clave]
            .as_array()
            .expect("cada clase es una lista");
        for entrada in entradas {
            comprobar_la_entrada(&proyecto, clave, entrada);
        }
    }
}

/// Comprueba que una entrada de `mmcelt_get_human_feedback` dice la clase del nodo con el nombre
/// del dominio y conserva los campos de siempre.
fn comprobar_la_entrada(proyecto: &Proyecto, clave: &str, entrada: &serde_json::Value) {
    let titulo = entrada["title"].as_str().expect("título");
    let nodo = proyecto
        .nodes
        .values()
        .find(|nodo| nodo.title == titulo)
        .expect("el nodo de la respuesta existe en el mapa");
    let atribucion = nodo
        .atribucion_de_la_revision()
        .expect("solo salen nodos que piden algo");
    assert_eq!(
        entrada["attribution"].as_str(),
        Some(atribucion.nombre_canonico()),
        "«{titulo}» en «{clave}»"
    );
    assert_eq!(
        entrada["discarded"].as_bool(),
        Some(nodo.status == EstadoNodo::Descartado),
        "«{titulo}» en «{clave}»"
    );
    assert_eq!(
        entrada["feedback"].as_str(),
        Some(nodo.correction_feedback.as_str()),
        "«{titulo}» en «{clave}»"
    );
    assert_eq!(
        entrada["review_status"].as_str(),
        Some(nodo.review_status.nombre_canonico()),
        "«{titulo}» en «{clave}»"
    );
}

/// Unos metadatos de expediente con lo que importa para elegir cuál se cierra.
fn metadatos(
    agente: IdAgente,
    mapa: &str,
    estado: EstadoLanzamiento,
    segundo: i64,
) -> MetadatosSesion {
    MetadatosSesion {
        version_formato: 1,
        id_sesion: uuid::Uuid::new_v4(),
        fecha_utc: jiff::Timestamp::from_second(segundo).expect("instante válido"),
        agente,
        mapa_relativo: PathBuf::from(mapa),
        fuentes_incorporadas: Vec::new(),
        fuentes_nativas_detectadas: Vec::new(),
        prompt_bytes: 0,
        estado,
        encargo: String::new(),
        terminado_utc: None,
    }
}

/// Se cierra el expediente abierto más reciente del mismo agente y del mismo mapa, iniciado con
/// consola o preparado solo para MCP; ningún otro, y ninguno si no lo hay.
#[test]
fn solo_se_cierra_la_sesion_abierta_mas_reciente_del_agente_y_del_mapa() {
    let sesiones = [
        metadatos(
            IdAgente::ClaudeCode,
            "plan.mmcelt",
            EstadoLanzamiento::Iniciado,
            1_000,
        ),
        metadatos(
            IdAgente::ClaudeCode,
            "plan.mmcelt",
            EstadoLanzamiento::Iniciado,
            3_000,
        ),
        metadatos(
            IdAgente::ClaudeCode,
            "plan.mmcelt",
            EstadoLanzamiento::Fallido,
            5_000,
        ),
        metadatos(
            IdAgente::ClaudeCode,
            "plan.mmcelt",
            EstadoLanzamiento::Preparado,
            6_000,
        ),
        metadatos(
            IdAgente::ClaudeCode,
            "plan.mmcelt",
            EstadoLanzamiento::Terminado,
            7_000,
        ),
        metadatos(
            IdAgente::ClaudeCode,
            "otro.mmcelt",
            EstadoLanzamiento::Iniciado,
            8_000,
        ),
        metadatos(
            IdAgente::CodexCli,
            "plan.mmcelt",
            EstadoLanzamiento::Iniciado,
            9_000,
        ),
    ];
    assert_eq!(
        sesion_que_termina(&sesiones, IdAgente::ClaudeCode, Path::new("plan.mmcelt")),
        Some(3),
        "debe elegirse la abierta más reciente de ese agente y ese mapa: la preparada solo \
         para MCP también se cierra"
    );
    assert_eq!(
        sesion_que_termina(
            &sesiones[..3],
            IdAgente::ClaudeCode,
            Path::new("plan.mmcelt")
        ),
        Some(1),
        "sin preparadas más recientes, la iniciada más reciente"
    );
    assert_eq!(
        sesion_que_termina(&sesiones, IdAgente::CodexCli, Path::new("plan.mmcelt")),
        Some(6)
    );
    assert_eq!(
        sesion_que_termina(&sesiones, IdAgente::Agy, Path::new("plan.mmcelt")),
        None,
        "un agente sin sesión iniciada no cierra nada"
    );
    assert_eq!(
        sesion_que_termina(
            &sesiones[2..5],
            IdAgente::ClaudeCode,
            Path::new("plan.mmcelt")
        ),
        Some(1),
        "de una fallida, una preparada y una terminada, solo se cierra la preparada"
    );
    assert_eq!(
        sesion_que_termina(
            &[sesiones[2].clone(), sesiones[4].clone()],
            IdAgente::ClaudeCode,
            Path::new("plan.mmcelt")
        ),
        None,
        "las sesiones fallidas o ya terminadas no se cierran"
    );
    assert_eq!(
        sesion_que_termina(&[], IdAgente::ClaudeCode, Path::new("plan.mmcelt")),
        None
    );
}

/// El expediente guarda el encargo de su envío, y uno escrito antes de que existieran el
/// encargo y la fecha de fin se sigue leyendo.
#[test]
fn el_expediente_guarda_el_encargo_y_lee_los_anteriores() {
    let (raiz, contexto, borrador) = super::datos_de_expediente("encargo-en-el-expediente");
    let prompt = super::prompt_de_sesion(&borrador);
    let sesion = preparar_sesion(&contexto, &raiz.join("mapa.mmcelt"), &prompt)
        .expect("el expediente debería prepararse");

    assert_eq!(sesion.metadatos.encargo, "ENCARGO");
    assert_eq!(sesion.metadatos.terminado_utc, None);
    let en_disco: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&sesion.ruta_metadatos).expect("leer el expediente"))
            .expect("el expediente es JSON");
    assert_eq!(en_disco["encargo"].as_str(), Some("ENCARGO"), "{en_disco}");

    let mut anterior = serde_json::to_value(&sesion.metadatos).expect("serializar");
    let campos = anterior
        .as_object_mut()
        .expect("el expediente es un objeto");
    campos.remove("encargo");
    campos.remove("terminado_utc");
    let leido: MetadatosSesion =
        serde_json::from_value(anterior).expect("un expediente anterior se sigue leyendo");
    assert_eq!(leido.encargo, "");
    assert_eq!(leido.terminado_utc, None);

    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Cuando el agente termina, su expediente iniciado pasa a terminado con la fecha del cierre, y
/// el historial lo cuenta en una línea. Otro agente no lo cierra, y cerrar dos veces no hace
/// nada la segunda.
#[test]
fn terminar_la_sesion_cierra_el_expediente_y_lo_anota_en_el_historial() {
    let (raiz, contexto, borrador) = super::datos_de_expediente("cierre-de-la-sesion");
    let prompt = super::prompt_de_sesion(&borrador);
    let mapa = raiz.join("mapa.mmcelt");
    let mut sesion = preparar_sesion(&contexto, &mapa, &prompt).expect("preparar");
    actualizar_estado(&contexto, &mut sesion, EstadoLanzamiento::Iniciado).expect("iniciar");
    let ahora: jiff::Timestamp = "2026-03-04T05:06:07Z".parse().expect("instante válido");

    let otro_agente = if borrador.agente == IdAgente::CodexCli {
        IdAgente::Agy
    } else {
        IdAgente::CodexCli
    };
    assert!(
        !terminar_la_sesion(&contexto, otro_agente, &mapa, Idioma::Espanol, ahora)
            .expect("otro agente no es un error"),
        "otro agente no cierra la sesión"
    );
    assert!(
        !ruta_del_historial(&raiz).exists(),
        "sin cierre no se escribe nada en el historial"
    );

    assert!(
        terminar_la_sesion(&contexto, borrador.agente, &mapa, Idioma::Espanol, ahora)
            .expect("cerrar la sesión"),
        "la sesión iniciada del agente debería cerrarse"
    );
    let cerrada: MetadatosSesion =
        serde_json::from_slice(&std::fs::read(&sesion.ruta_metadatos).expect("leer el expediente"))
            .expect("el expediente sigue siendo válido");
    assert_eq!(cerrada.estado, EstadoLanzamiento::Terminado);
    assert_eq!(cerrada.terminado_utc, Some(ahora));
    assert_eq!(cerrada.encargo, "ENCARGO");

    let historial =
        std::fs::read_to_string(ruta_del_historial(&raiz)).expect("el historial debería existir");
    assert_eq!(
        historial,
        historial_con(
            "",
            &linea_de_fin_del_historial(
                &cerrada,
                ahora,
                Idioma::Espanol,
                &jiff::tz::TimeZone::system()
            ),
            Idioma::Espanol
        )
    );
    assert!(
        historial.contains(&fecha_del_historial(ahora, &jiff::tz::TimeZone::system())),
        "la fecha del cierre va en la hora local del equipo: {historial}"
    );
    assert!(historial.contains("mapa.mmcelt"), "{historial}");

    assert!(
        !terminar_la_sesion(&contexto, borrador.agente, &mapa, Idioma::Espanol, ahora)
            .expect("cerrar otra vez no es un error"),
        "una sesión ya terminada no se vuelve a cerrar"
    );
    assert_eq!(
        std::fs::read_to_string(ruta_del_historial(&raiz)).expect("leer"),
        historial,
        "un cierre que no cierra nada no escribe en el historial"
    );

    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// El historial de encargos de un proyecto de prueba, en la carpeta visible para la persona.
fn ruta_del_historial(raiz: &Path) -> PathBuf {
    crate::sesiones_agentes::carpeta_del_envio::ruta_del_historial(raiz, Idioma::Espanol)
}

/// Un proyecto sin expedientes no tiene nada que cerrar, y eso no es un error.
#[test]
fn sin_expedientes_no_hay_sesion_que_cerrar() {
    let (raiz, contexto, borrador) = super::datos_de_expediente("sin-expedientes");
    let ahora = jiff::Timestamp::from_second(1_800_000_000).expect("instante válido");
    assert!(!terminar_la_sesion(
        &contexto,
        borrador.agente,
        &raiz.join("mapa.mmcelt"),
        Idioma::Ingles,
        ahora
    )
    .expect("no tener expedientes no es un error"));
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// La entrada del historial cita el encargo línea a línea, dice el estado del envío y no
/// interpreta como hueco un `{}` que escribiera la persona.
#[test]
fn la_entrada_del_historial_cita_el_encargo_y_dice_el_estado() {
    let mut sesion = metadatos(
        IdAgente::CodexCli,
        "planes/plan.mmcelt",
        EstadoLanzamiento::Fallido,
        1_800_000_000,
    );
    sesion.encargo = "Primera línea con {} literal\nSegunda línea".to_string();
    for idioma in Idioma::TODOS {
        let entrada = entrada_del_historial(&sesion, idioma, &una_hora_mas_que_utc());
        assert!(
            entrada.contains("    Primera línea con {} literal\n    Segunda línea"),
            "en {idioma:?} el encargo no sale citado tal cual: {entrada}"
        );
        assert!(
            entrada.contains(Texto::HistorialEstadoFallido.en(idioma)),
            "en {idioma:?} falta el estado del envío: {entrada}"
        );
        assert!(
            entrada.contains("planes/plan.mmcelt") || entrada.contains("planes\\plan.mmcelt"),
            "en {idioma:?} falta el mapa: {entrada}"
        );
        assert!(
            entrada.contains("Codex CLI"),
            "en {idioma:?} falta el nombre del agente: {entrada}"
        );
        assert!(
            entrada.contains("2027-01-15 09.00 (UTC+01:00)"),
            "en {idioma:?} falta la fecha en hora local con su diferencia con UTC: {entrada}"
        );
    }

    let primera = entrada_del_historial(&sesion, Idioma::Espanol, &una_hora_mas_que_utc());
    let con_una = historial_con("", &primera, Idioma::Espanol);
    let con_dos = historial_con(&con_una, &primera, Idioma::Espanol);
    assert!(con_una.starts_with(Texto::HistorialEncargosTitulo.en(Idioma::Espanol)));
    assert_eq!(
        con_dos
            .matches(Texto::HistorialEncargosTitulo.en(Idioma::Espanol))
            .count(),
        1,
        "el encabezado del historial se escribe una sola vez"
    );
    assert!(con_dos.ends_with(&format!("{primera}{primera}")));
}

/// Mapa ya guardado en una ruta fija: el envío lo da por guardado y exportado.
struct MapaYaGuardado(PathBuf);

impl PersistenciaEnvio for MapaYaGuardado {
    fn guardar(&mut self) -> AppResult<ResultadoPreparacion> {
        Ok(ResultadoPreparacion::Preparado {
            ruta_mapa: self.0.clone(),
        })
    }

    fn exportar(&mut self, _ruta_mapa: &Path) -> AppResult<()> {
        Ok(())
    }
}

/// Consola simulada que se abre o falla sin lanzar ningún proceso.
struct ConsolaSimulada {
    /// Si la consola se abre.
    abre: bool,
}

impl LanzadorAgente for ConsolaSimulada {
    fn lanzar(
        &self,
        _agente: IdAgente,
        _ejecutable: EjecutableConfirmado,
        _contexto: &ContextoProyecto,
        _sesion: &SesionPreparada,
    ) -> AppResult<crate::lanzador_agentes::ResultadoLanzamiento> {
        if !self.abre {
            return Err(AppError::lectura(
                "consola simulada",
                std::io::Error::other("la consola simulada no se abre"),
            ));
        }
        Ok(crate::lanzador_agentes::ResultadoLanzamiento { pid: 7 })
    }
}

/// Envía el encargo de prueba con los expedientes reales y una consola simulada.
///
/// `consola` es `None` para un agente conectado solo por MCP, o `Some(abre)` para uno con
/// consola, que se abre o falla según `abre`. Con `con_historial`, el envío se anota en el
/// historial de encargos en castellano.
fn enviar(
    nombre: &str,
    consola: Option<bool>,
    con_historial: bool,
) -> (PathBuf, AppResult<ResultadoLanzamiento>) {
    let (raiz, contexto, borrador) = super::datos_de_expediente(nombre);
    let ejecutable = consola.map(|_| {
        let agente = super::agente_cli_para_vista_previa(
            std::env::current_exe().expect("localizar ejecutable de pruebas"),
        );
        crate::lanzador_agentes::confirmar_ejecutable(&agente, &raiz).expect("confirmar ejecutable")
    });
    let solicitud = SolicitudEnvio {
        contexto,
        confirmacion: ConfirmacionSesion::nueva(
            super::prompt_de_sesion(&borrador),
            crate::model::RevisionProyecto::INICIAL,
            &borrador.reglas_proyecto,
            &borrador.encargo,
            &borrador.fuentes_nativas,
        ),
        ejecutable,
        conectado_por_mcp: consola.is_none(),
    };
    let lanzador = ConsolaSimulada {
        abre: consola.unwrap_or(true),
    };
    let mut persistencia = MapaYaGuardado(raiz.join("mapa.mmcelt"));
    let sesiones = RepositorioSesionesLocal;
    let envio = EnvioAAgente::nuevo(&lanzador, &mut persistencia, &sesiones);
    let mut envio = if con_historial {
        envio.con_historial_en(Idioma::Espanol)
    } else {
        envio
    };
    let resultado = envio.ejecutar(solicitud);
    (raiz, resultado)
}

/// El historial que debería haber tras un único envío que dejó su expediente así.
fn historial_de_un_envio(sesion: &MetadatosSesion) -> String {
    historial_con(
        "",
        &entrada_del_historial(sesion, Idioma::Espanol, &jiff::tz::TimeZone::system()),
        Idioma::Espanol,
    )
}

/// Un envío con consola abierta se anota en el historial con su encargo y su estado.
#[test]
fn un_envio_con_consola_se_anota_en_el_historial() {
    let (raiz, resultado) = enviar("historial-con-consola", Some(true), true);
    let sesion = match resultado {
        Ok(ResultadoLanzamiento::Iniciado { sesion, .. }) => sesion,
        Ok(_) => panic!("con la consola abierta, el envío debería quedar iniciado"),
        Err(error) => panic!("el envío no debería fallar: {error}"),
    };
    assert_eq!(sesion.metadatos.estado, EstadoLanzamiento::Iniciado);
    let historial =
        std::fs::read_to_string(ruta_del_historial(&raiz)).expect("el historial debería existir");
    assert_eq!(historial, historial_de_un_envio(&sesion.metadatos));
    assert!(historial.contains("    ENCARGO"), "{historial}");
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Un envío que solo queda preparado para MCP también se anota, con su estado.
#[test]
fn un_envio_solo_por_mcp_se_anota_en_el_historial() {
    let (raiz, resultado) = enviar("historial-solo-mcp", None, true);
    let sesion = match resultado {
        Ok(ResultadoLanzamiento::PreparadoMcp { sesion }) => sesion,
        Ok(_) => panic!("sin consola, el envío debería quedar preparado para MCP"),
        Err(error) => panic!("el envío no debería fallar: {error}"),
    };
    let historial =
        std::fs::read_to_string(ruta_del_historial(&raiz)).expect("el historial debería existir");
    assert_eq!(historial, historial_de_un_envio(&sesion.metadatos));
    assert!(
        historial.contains(Texto::HistorialEstadoPreparado.en(Idioma::Espanol)),
        "{historial}"
    );
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Un envío cuya consola no se abre se anota como fallido, y el error del envío no cambia.
#[test]
fn un_envio_fallido_se_anota_en_el_historial() {
    let (raiz, resultado) = enviar("historial-fallido", Some(false), true);
    assert!(resultado.is_err(), "la consola simulada no se abre");
    let sesion = super::metadatos_del_unico_expediente(&raiz);
    assert_eq!(sesion.estado, EstadoLanzamiento::Fallido);
    let historial =
        std::fs::read_to_string(ruta_del_historial(&raiz)).expect("el historial debería existir");
    assert_eq!(historial, historial_de_un_envio(&sesion));
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Si no se pide el historial, el envío no lo escribe.
#[test]
fn sin_pedir_el_historial_el_envio_no_lo_escribe() {
    let (raiz, resultado) = enviar("sin-historial", Some(true), false);
    assert!(resultado.is_ok(), "el envío no debería fallar");
    assert!(!ruta_del_historial(&raiz).exists());
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Sin reglas del proyecto, el encargo no lleva su cabecera ni las líneas en blanco que la
/// acompañan: los demás bloques quedan seguidos, en su orden.
#[test]
fn sin_reglas_del_proyecto_el_encargo_no_lleva_su_cabecera() {
    for idioma in Idioma::TODOS {
        for reglas in ["", "  \n\t \n"] {
            let mut borrador = super::borrador_de_sesion(reglas, "MAPA", "ENCARGO");
            borrador.cabeceras = crate::textos::cabeceras_del_encargo(idioma);
            let compuesto = componer_prompt_validado(&borrador).expect("componer");
            let cabeceras = &borrador.cabeceras;
            let esperado = [
                cabeceras.contrato,
                cabeceras.precedencia,
                "CONTRATO REUTILIZADO",
                cabeceras.contexto,
                "MAPA",
                cabeceras.encargo,
                "ENCARGO",
            ]
            .concat();
            assert_eq!(
                compuesto.texto(),
                esperado,
                "en {idioma:?}, con las reglas {reglas:?}, sobra la cabecera de las reglas"
            );
            assert!(
                !compuesto
                    .texto()
                    .contains(Texto::PromptCabeceraReglas.en(idioma)),
                "en {idioma:?} sale la cabecera de unas reglas vacías"
            );
        }
    }
}

/// La idea central del mapa inicial no trae notas de relleno: la pista la pone el inspector
/// mientras no haya nada escrito. Los pilares conservan las suyas.
#[test]
fn el_mapa_inicial_deja_vacias_las_notas_de_la_idea_central() {
    for idioma in Idioma::TODOS {
        let inicial = Proyecto::nuevo_ejemplo_inicial(idioma);
        let raiz = inicial
            .nodes
            .get(&inicial.root_id)
            .expect("el mapa inicial tiene raíz");
        assert!(
            raiz.notes.is_empty(),
            "en {idioma:?} la idea central trae notas: {:?}",
            raiz.notes
        );
        assert!(
            inicial
                .nodes
                .values()
                .any(|nodo| nodo.notes == Texto::MapaInicialNotaArquitectura.en(idioma)),
            "en {idioma:?} el pilar de arquitectura perdió sus notas"
        );
    }
}
