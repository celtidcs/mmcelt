//! Pruebas de la carpeta visible que MMCelt deja en la carpeta de trabajo para la persona: sus
//! nombres en cada idioma, el léame, el historial, la carpeta de cada envío y las copias de
//! seguridad de los mapas y de la configuración de los agentes.

use crate::carpeta_de_trabajo::copias_de_los_mapas::{
    copiar_y_podar, destino_de_la_copia, orden_si_es_copia_de, MomentoDeLaCopia,
};
use crate::carpeta_de_trabajo::{leeme, nombre_elegido, CarpetaParaPersonas};
use crate::respaldo::poda::{orden_de_una_copia_de_configuracion, podar_junto_al_original};
use crate::sesiones_agentes::carpeta_del_envio::{
    archivos_del_envio, nombre_de_la_carpeta, ruta_del_historial, EntornoDelEnvio,
};
use crate::sesiones_agentes::historial_de_encargos::{
    entrada_del_historial, historial_con, terminar_la_sesion,
};
use crate::sesiones_agentes::{
    actualizar_estado, preparar_sesion_en, EstadoLanzamiento, MetadatosSesion,
};
use crate::textos::{Idioma, Texto};
use jiff::tz::TimeZone;
use jiff::Timestamp;
use std::path::{Path, PathBuf};

/// Zona de las pruebas: una hora por delante de UTC, para que se note si la marca sale en UTC.
fn zona_de_prueba() -> TimeZone {
    TimeZone::fixed(jiff::tz::offset(1))
}

/// Un instante fijo, dado en UTC.
fn instante(texto: &str) -> Timestamp {
    texto.parse().expect("instante válido")
}

/// Los nombres de lo que hay en una carpeta, ordenados.
fn nombres_en(carpeta: &Path) -> Vec<String> {
    let mut nombres: Vec<String> = std::fs::read_dir(carpeta)
        .expect("listar la carpeta")
        .map(|entrada| {
            entrada
                .expect("entrada")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    nombres.sort();
    nombres
}

/// Un nombre que ya existe en cualquier idioma se reutiliza, y el del idioma actual manda sobre
/// los demás; sin ninguno, se usa el del idioma actual.
#[test]
fn el_nombre_de_la_carpeta_se_reutiliza_en_cualquier_idioma() {
    let texto = Texto::CarpetaTrabajoConAgentes;
    let ingles = texto.en(Idioma::Ingles).to_string();
    let espanol = texto.en(Idioma::Espanol).to_string();
    let otro = "Otra carpeta".to_string();

    assert_eq!(nombre_elegido(texto, Idioma::Espanol, &[]), espanol);
    assert_eq!(
        nombre_elegido(texto, Idioma::Espanol, std::slice::from_ref(&otro)),
        espanol
    );
    assert_eq!(
        nombre_elegido(texto, Idioma::Espanol, &[otro.clone(), ingles.clone()]),
        ingles,
        "la carpeta creada en inglés se sigue usando al cambiar a castellano"
    );
    assert_eq!(
        nombre_elegido(texto, Idioma::Espanol, &[ingles.clone(), espanol.clone()]),
        espanol,
        "si existe con el nombre del idioma actual, se usa esa"
    );
    for idioma in Idioma::TODOS {
        for creada_en in Idioma::TODOS {
            assert_eq!(
                nombre_elegido(texto, idioma, &[texto.en(creada_en).to_string()]),
                texto.en(creada_en),
                "en {idioma:?}, la carpeta creada en {creada_en:?} debe reutilizarse"
            );
        }
    }
}

/// Lo que ya existe en el disco con otro idioma se reutiliza al nombrar la carpeta y lo que
/// contiene.
#[test]
fn la_carpeta_visible_reutiliza_lo_que_ya_hay_en_el_disco() {
    let raiz = super::carpeta_temporal_contexto("reutiliza-idioma");
    let visible_rusa = raiz.join(Texto::CarpetaTrabajoConAgentes.en(Idioma::Ruso));
    let envios_rusos = visible_rusa.join(Texto::CarpetaDeLosEnvios.en(Idioma::Ruso));
    std::fs::create_dir_all(&envios_rusos).expect("crear carpetas en ruso");

    let carpeta = CarpetaParaPersonas::en(&raiz, Idioma::Aleman);
    assert_eq!(carpeta.ruta(), visible_rusa.as_path());
    assert_eq!(carpeta.ruta_de(Texto::CarpetaDeLosEnvios), envios_rusos);
    assert_eq!(
        carpeta.ruta_de(Texto::CarpetaDeLasCopiasDeSeguridad),
        visible_rusa.join(Texto::CarpetaDeLasCopiasDeSeguridad.en(Idioma::Aleman)),
        "lo que aún no existe se nombra en el idioma actual"
    );
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Los metadatos de un envío de prueba.
fn metadatos(mapa: &str, fecha: Timestamp) -> MetadatosSesion {
    MetadatosSesion {
        version_formato: 1,
        id_sesion: uuid::Uuid::nil(),
        fecha_utc: fecha,
        agente: crate::conectores::IdAgente::CodexCli,
        mapa_relativo: PathBuf::from(mapa),
        fuentes_incorporadas: Vec::new(),
        fuentes_nativas_detectadas: Vec::new(),
        prompt_bytes: 0,
        estado: EstadoLanzamiento::Preparado,
        encargo: "ENCARGO".to_string(),
        terminado_utc: None,
    }
}

/// La carpeta de un envío lleva la fecha y la hora local, el agente y el mapa sin extensión.
#[test]
fn la_carpeta_de_un_envio_dice_fecha_local_agente_y_mapa() {
    let datos = metadatos("informes/plan.mmcelt", instante("2026-12-15T15:11:59Z"));
    assert_eq!(
        nombre_de_la_carpeta(&datos, &zona_de_prueba()),
        "2026-12-15 16.11 Codex CLI - plan"
    );
    assert_eq!(
        nombre_de_la_carpeta(&datos, &TimeZone::UTC),
        "2026-12-15 15.11 Codex CLI - plan"
    );

    let largo = format!("{}.mmcelt", "x".repeat(200));
    let recortado = nombre_de_la_carpeta(
        &metadatos(&largo, instante("2026-12-15T15:11:59Z")),
        &zona_de_prueba(),
    );
    assert!(recortado.chars().count() < 100, "{recortado}");
    let con_punto = format!("{}. resto.mmcelt", "y".repeat(59));
    let sin_punto_final = nombre_de_la_carpeta(
        &metadatos(&con_punto, instante("2026-12-15T15:11:59Z")),
        &zona_de_prueba(),
    );
    assert!(
        !sin_punto_final.ends_with('.') && !sin_punto_final.ends_with(' '),
        "Windows no admite un nombre acabado en punto o espacio: «{sin_punto_final}»"
    );
}

/// Entorno fijo de un envío de prueba.
fn entorno(idioma: Idioma) -> EntornoDelEnvio {
    EntornoDelEnvio {
        idioma,
        zona: zona_de_prueba(),
        ahora: instante("2026-12-15T15:11:05Z"),
    }
}

/// Dos envíos en el mismo minuto no se pisan: el segundo lleva « (2)». Cada carpeta tiene el
/// encargo, las instrucciones completas y los datos, con sus nombres en el idioma del envío, y
/// las instrucciones que se dan al agente son las de esa carpeta.
#[test]
fn cada_envio_tiene_su_carpeta_con_sus_tres_archivos() {
    let (raiz, contexto, borrador) = super::datos_de_expediente("carpeta-del-envio");
    let prompt = super::prompt_de_sesion(&borrador);
    let mapa = Path::new("mapa.mmcelt");

    let primera =
        preparar_sesion_en(&contexto, mapa, &prompt, &entorno(Idioma::Espanol)).expect("primera");
    let segunda =
        preparar_sesion_en(&contexto, mapa, &prompt, &entorno(Idioma::Espanol)).expect("segunda");

    let envios = contexto.raiz().join("Trabajo con agentes").join("Envíos");
    assert_eq!(
        primera.carpeta,
        envios.join("2026-12-15 16.11 Claude Code - mapa")
    );
    assert_eq!(
        segunda.carpeta,
        envios.join("2026-12-15 16.11 Claude Code - mapa (2)")
    );
    assert_eq!(
        nombres_en(&primera.carpeta),
        [
            "Datos del envío.json",
            "Encargo.txt",
            "Instrucciones completas para el agente.md"
        ]
    );
    assert_eq!(
        primera.ruta_inicio,
        primera
            .carpeta
            .join("Instrucciones completas para el agente.md"),
        "el agente lee las instrucciones de la carpeta del envío"
    );
    assert_eq!(
        std::fs::read_to_string(primera.carpeta.join("Encargo.txt")).expect("leer el encargo"),
        borrador.encargo,
        "el encargo se guarda tal cual, sin el resto de las instrucciones"
    );
    assert_eq!(
        std::fs::read_to_string(&primera.ruta_inicio).expect("leer las instrucciones"),
        prompt.texto()
    );
    let guardados: MetadatosSesion =
        serde_json::from_slice(&std::fs::read(&primera.ruta_metadatos).expect("leer los datos"))
            .expect("los datos son JSON");
    assert_eq!(guardados, primera.metadatos);
    assert!(
        !contexto.raiz().join(".mmcelt/sesiones").exists(),
        "los envíos nuevos ya no van a la carpeta oculta"
    );
    assert!(
        contexto
            .raiz()
            .join("Trabajo con agentes")
            .join("LÉEME.txt")
            .is_file(),
        "preparar un envío deja el léame de la carpeta"
    );
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Los archivos de un envío se nombran en el idioma de la interfaz, y la carpeta de envíos ya
/// creada en otro idioma se reutiliza.
#[test]
fn los_archivos_del_envio_siguen_el_idioma_y_reutilizan_la_carpeta() {
    let (raiz, contexto, borrador) = super::datos_de_expediente("envio-en-ingles");
    let prompt = super::prompt_de_sesion(&borrador);
    let mapa = Path::new("mapa.mmcelt");
    let en_castellano =
        preparar_sesion_en(&contexto, mapa, &prompt, &entorno(Idioma::Espanol)).expect("es");
    let en_ingles =
        preparar_sesion_en(&contexto, mapa, &prompt, &entorno(Idioma::Ingles)).expect("en");

    assert_eq!(
        en_ingles.carpeta.parent(),
        en_castellano.carpeta.parent(),
        "la carpeta de envíos no se duplica al cambiar de idioma"
    );
    let archivos = archivos_del_envio(Idioma::Ingles);
    assert_eq!(
        en_ingles.ruta_inicio,
        en_ingles.carpeta.join(archivos.instrucciones)
    );
    assert_eq!(
        en_ingles.ruta_metadatos,
        en_ingles.carpeta.join(archivos.datos)
    );
    assert!(en_ingles.carpeta.join(archivos.encargo).is_file());
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Un envío en la carpeta nueva se puede iniciar y después cerrar cuando el agente termina, y
/// el cierre se anota en el historial de texto plano de la carpeta visible.
#[test]
fn el_envio_de_la_carpeta_nueva_se_cierra_al_terminar() {
    let (raiz, contexto, borrador) = super::datos_de_expediente("cierre-en-la-carpeta-nueva");
    let prompt = super::prompt_de_sesion(&borrador);
    let mapa = contexto.raiz().join("mapa.mmcelt");
    let mut sesion =
        preparar_sesion_en(&contexto, &mapa, &prompt, &entorno(Idioma::Espanol)).expect("preparar");
    actualizar_estado(&contexto, &mut sesion, EstadoLanzamiento::Iniciado).expect("iniciar");
    let ahora = instante("2026-12-15T17:00:00Z");

    assert!(
        terminar_la_sesion(&contexto, borrador.agente, &mapa, Idioma::Espanol, ahora)
            .expect("cerrar"),
        "el envío iniciado debe encontrarse en la carpeta nueva"
    );
    let cerrada: MetadatosSesion =
        serde_json::from_slice(&std::fs::read(&sesion.ruta_metadatos).expect("leer los datos"))
            .expect("los datos siguen siendo válidos");
    assert_eq!(cerrada.estado, EstadoLanzamiento::Terminado);
    assert_eq!(cerrada.terminado_utc, Some(ahora));

    let historial = ruta_del_historial(contexto.raiz(), Idioma::Espanol);
    assert_eq!(
        historial,
        contexto
            .raiz()
            .join("Trabajo con agentes")
            .join("Historial de encargos.txt")
    );
    assert!(historial.is_file(), "el cierre se anota en el historial");
    assert!(
        !contexto
            .raiz()
            .join(".mmcelt/historial-de-encargos.md")
            .exists(),
        "el historial ya no va a la carpeta oculta"
    );
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Un expediente de una versión anterior, en `.mmcelt/sesiones`, se sigue cerrando.
#[test]
fn un_expediente_de_la_version_anterior_se_sigue_cerrando() {
    let (raiz, contexto, borrador) = super::datos_de_expediente("cierre-de-un-expediente-antiguo");
    let carpeta = contexto
        .raiz()
        .join(".mmcelt/sesiones/20260101T000000.000Z-claude-code-antiguo");
    std::fs::create_dir_all(&carpeta).expect("crear el expediente antiguo");
    let mut antiguo = metadatos("mapa.mmcelt", instante("2026-01-01T00:00:00Z"));
    antiguo.agente = borrador.agente;
    antiguo.estado = EstadoLanzamiento::Iniciado;
    std::fs::write(
        carpeta.join("sesion.json"),
        serde_json::to_vec_pretty(&antiguo).expect("serializar"),
    )
    .expect("escribir el expediente antiguo");

    assert!(terminar_la_sesion(
        &contexto,
        borrador.agente,
        &contexto.raiz().join("mapa.mmcelt"),
        Idioma::Espanol,
        instante("2026-12-15T17:00:00Z"),
    )
    .expect("cerrar"));
    let cerrado: MetadatosSesion = serde_json::from_slice(
        &std::fs::read(carpeta.join("sesion.json")).expect("leer el expediente antiguo"),
    )
    .expect("sigue siendo válido");
    assert_eq!(cerrado.estado, EstadoLanzamiento::Terminado);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// El historial es texto plano: ningún símbolo de Markdown al principio de una línea, y el
/// encargo va sangrado tal cual.
#[test]
fn el_historial_es_texto_plano() {
    let mut datos = metadatos("plan.mmcelt", instante("2026-12-15T15:11:05Z"));
    datos.encargo = "# No es un título\n> ni una cita".to_string();
    for idioma in Idioma::TODOS {
        let historial = historial_con(
            "",
            &entrada_del_historial(&datos, idioma, &jiff::tz::TimeZone::system()),
            idioma,
        );
        assert!(
            historial.contains("    # No es un título\n    > ni una cita"),
            "en {idioma:?} el encargo no va sangrado tal cual: {historial}"
        );
        let propias: Vec<&str> = historial
            .lines()
            .filter(|linea| !linea.starts_with("    "))
            .collect();
        for linea in propias {
            assert!(
                !linea.starts_with('#') && !linea.starts_with('>') && !linea.starts_with("- "),
                "en {idioma:?} el historial lleva Markdown: «{linea}»"
            );
        }
    }
}

/// El léame no lleva símbolos de Markdown y explica cada cosa de la carpeta de trabajo con su
/// nombre real, incluida la cifra de copias y dónde se cambia.
#[test]
fn el_leeme_explica_cada_cosa_sin_markdown() {
    let raiz = super::carpeta_temporal_contexto("leeme");
    for idioma in Idioma::TODOS {
        let carpeta = CarpetaParaPersonas::en(&raiz, idioma);
        let texto = leeme::componer(&carpeta, 7, &leeme::preferencias_para_el_leeme());
        for simbolo in ['#', '*', '`', '{', '}'] {
            assert!(
                !texto.contains(simbolo),
                "en {idioma:?} el léame lleva «{simbolo}»: {texto}"
            );
        }
        for linea in texto.lines() {
            assert!(
                !linea.starts_with("- ") && !linea.starts_with("> "),
                "en {idioma:?} el léame lleva una lista o una cita de Markdown: «{linea}»"
            );
        }
        for mencion in [
            Texto::NombreDelHistorialDeEncargos.en(idioma),
            Texto::CarpetaDeLosEnvios.en(idioma),
            Texto::CarpetaDeLasCopiasDeSeguridad.en(idioma),
            Texto::NombreDelEncargoDelEnvio.en(idioma),
            Texto::NombreDeLasInstruccionesDelEnvio.en(idioma),
            Texto::NombreDeLosDatosDelEnvio.en(idioma),
            ".mmcelt",
            "_AI.md",
            "7",
            "preferencias.json",
            "copias_de_seguridad_por_archivo",
        ] {
            assert!(
                texto.contains(mencion),
                "en {idioma:?} el léame no menciona «{mencion}»"
            );
        }
    }
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// El léame se escribe en la carpeta visible y se pone al día cuando cambia lo que explica.
#[test]
fn el_leeme_se_reescribe_solo_si_cambia() {
    let raiz = super::carpeta_temporal_contexto("leeme-al-dia");
    let carpeta = CarpetaParaPersonas::en(&raiz, Idioma::Espanol);
    leeme::escribir(&carpeta, 10).expect("escribir el léame");
    let ruta = carpeta.ruta().join("LÉEME.txt");
    assert_eq!(
        std::fs::read_to_string(&ruta).expect("leer"),
        leeme::componer(&carpeta, 10, &leeme::preferencias_para_el_leeme())
    );
    leeme::escribir(&carpeta, 4).expect("reescribir el léame");
    assert_eq!(
        std::fs::read_to_string(&ruta).expect("leer"),
        leeme::componer(&carpeta, 4, &leeme::preferencias_para_el_leeme())
    );
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Copia de prueba de `original` hecha en `momento`, conservando `conservar`.
fn copiar(raiz: &Path, original: &Path, momento: &str, conservar: usize) -> PathBuf {
    copiar_y_podar(
        raiz,
        original,
        Idioma::Espanol,
        &MomentoDeLaCopia {
            ahora: instante(momento),
            zona: zona_de_prueba(),
            conservar,
        },
    )
    .expect("copiar")
    .expect("el original existe")
}

/// La copia de un mapa y la de su documento para la IA van juntas a la carpeta del mapa, con la
/// fecha y la hora local en el nombre, y la del mapa se abre como un mapa más.
#[test]
fn las_copias_van_a_la_carpeta_de_copias_con_fecha_local() {
    let raiz = super::carpeta_temporal_contexto("copias-con-fecha");
    std::fs::create_dir_all(raiz.join("informes")).expect("crear subcarpeta");
    let mapa = raiz.join("informes/plan.mmcelt");
    crate::storage::guardar_proyecto_en_archivo(
        &crate::model::Proyecto::nuevo_vacio("Plan"),
        &mapa,
    )
    .expect("escribir el mapa");
    let documento = raiz.join("informes/plan_AI.md");
    std::fs::write(&documento, "# Plan").expect("escribir el documento");

    let copia = copiar(&raiz, &mapa, "2026-12-15T15:11:05Z", 10);
    let copia_del_documento = copiar(&raiz, &documento, "2026-12-15T15:11:05Z", 10);
    let segunda = copiar(&raiz, &mapa, "2026-12-15T15:11:05Z", 10);

    let carpeta = raiz.join("Trabajo con agentes/Copias de seguridad/informes/plan");
    assert_eq!(copia, carpeta.join("plan 2026-12-15 16.11.05.mmcelt"));
    assert_eq!(
        copia_del_documento,
        carpeta.join("plan_AI 2026-12-15 16.11.05.md")
    );
    assert_eq!(
        segunda,
        carpeta.join("plan 2026-12-15 16.11.05 (2).mmcelt"),
        "dos copias en el mismo segundo no se pisan"
    );
    let abierta =
        crate::storage::cargar_proyecto_de_archivo(&copia).expect("la copia se abre como un mapa");
    assert_eq!(abierta.title, "Plan");
    assert!(
        raiz.join("Trabajo con agentes/LÉEME.txt").is_file(),
        "hacer una copia deja el léame de la carpeta"
    );
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Al podar quedan exactamente las N copias más recientes de ese original, y ningún otro
/// archivo de la carpeta se toca, aunque se le parezca.
#[test]
fn la_poda_conserva_las_mas_recientes_y_no_toca_lo_ajeno() {
    let raiz = super::carpeta_temporal_contexto("poda-de-copias");
    let mapa = raiz.join("plan.mmcelt");
    std::fs::write(&mapa, "MAPA").expect("escribir el mapa");
    let carpeta = raiz.join("Trabajo con agentes/Copias de seguridad/plan");
    std::fs::create_dir_all(&carpeta).expect("crear la carpeta de copias");
    let ajenos = [
        "notas.txt",
        "plan copia.mmcelt",
        "plan 2026-01-01 00.00.00.txt",
        "plan_AI 2020-01-01 00.00.00.md",
        "plan 2020-01-01 00.00.00 (x).mmcelt",
        "plan 2020-13-01 00.00.0.mmcelt",
        "otro 2020-01-01 00.00.00.mmcelt",
        "plan 2020-01-01 00.00.00.mmcelt.bak",
    ];
    for ajeno in ajenos {
        std::fs::write(carpeta.join(ajeno), "AJENO").expect("escribir un ajeno");
    }

    for minuto in 0..5 {
        copiar(&raiz, &mapa, &format!("2026-12-15T15:0{minuto}:00Z"), 3);
    }

    let mut esperados: Vec<String> = ajenos.iter().map(|ajeno| ajeno.to_string()).collect();
    esperados.extend([
        "plan 2026-12-15 16.02.00.mmcelt".to_string(),
        "plan 2026-12-15 16.03.00.mmcelt".to_string(),
        "plan 2026-12-15 16.04.00.mmcelt".to_string(),
    ]);
    esperados.sort();
    assert_eq!(nombres_en(&carpeta), esperados);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Reconocer una copia es exacto: prefijo, marca completa, repetición opcional y extensión.
#[test]
fn solo_es_copia_lo_que_tiene_su_nombre_exacto() {
    let destino = destino_de_la_copia(Path::new("a/b/plan_AI.md")).expect("destino");
    assert_eq!(destino.subcarpeta, Path::new("a/b/plan"));
    assert_eq!(destino.prefijo, "plan_AI");
    let es = |nombre: &str| orden_si_es_copia_de(nombre, &destino.prefijo, &destino.extension);
    assert_eq!(
        es("plan_AI 2026-12-15 16.11.05.md"),
        Some(("2026-12-15 16.11.05".to_string(), 1))
    );
    assert_eq!(
        es("plan_AI 2026-12-15 16.11.05 (3).md"),
        Some(("2026-12-15 16.11.05".to_string(), 3))
    );
    for ajeno in [
        "plan_AI 2026-12-15 16.11.05 (1).md",
        "plan_AI 2026-12-15 16.11.05 (a).md",
        "plan_AI 2026-12-15 16.11.md",
        "plan_AI2026-12-15 16.11.05.md",
        "plan 2026-12-15 16.11.05.md",
        "plan_AI 2026-12-15 16.11.05.mmcelt",
    ] {
        assert_eq!(es(ajeno), None, "«{ajeno}» no es una copia");
    }
}

/// Las copias de la configuración de los agentes siguen junto al original y con su nombre, y
/// al podar quedan las N más recientes, sin tocar ningún otro archivo.
#[test]
fn las_copias_de_la_configuracion_se_podan_sin_tocar_lo_ajeno() {
    let raiz = super::carpeta_temporal_contexto("poda-de-configuracion");
    let config = raiz.join("config.toml");
    std::fs::write(&config, "ACTUAL").expect("escribir la configuración");
    let copias = [
        "config.toml.20260101-000000.bak",
        "config.toml.20260102-000000.bak",
        "config.toml.20260102-000000-2.bak",
        "config.toml.20260103-000000.bak",
    ];
    let ajenos = [
        "config.toml.bak",
        "config.toml.20260101-000000.bak.txt",
        "config.toml.2026-01-01.bak",
        "otro.toml.20260101-000000.bak",
        "config.json.20260101-000000.bak",
        "notas.txt",
    ];
    for nombre in copias.iter().chain(ajenos.iter()) {
        std::fs::write(raiz.join(nombre), "COPIA").expect("escribir");
    }

    podar_junto_al_original(&config, 2, &raiz.join("config.toml.20260103-000000.bak"));

    let mut esperados: Vec<String> = ajenos.iter().map(|ajeno| ajeno.to_string()).collect();
    esperados.extend([
        "config.toml".to_string(),
        "config.toml.20260102-000000-2.bak".to_string(),
        "config.toml.20260103-000000.bak".to_string(),
    ]);
    esperados.sort();
    assert_eq!(nombres_en(&raiz), esperados);

    let nueva = crate::respaldo::copiar_y_conservar_las_ultimas(&config)
        .expect("copiar")
        .expect("el original existe");
    assert_eq!(nueva.parent(), Some(raiz.as_path()));
    assert!(
        orden_de_una_copia_de_configuracion(
            "config.toml.",
            &nueva.file_name().expect("nombre").to_string_lossy()
        )
        .is_some(),
        "la copia nueva conserva el nombre de siempre: {}",
        nueva.display()
    );
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Las copias de seguridad del servidor MCP van a la carpeta de copias, y el inventario de
/// mapas que recibe el agente no las ofrece como mapas de trabajo.
#[test]
fn el_servidor_mcp_copia_en_la_carpeta_nueva_y_no_ofrece_las_copias() {
    let espacio = super::aislar_espacio_mcp("copias_en_la_carpeta_nueva");
    let argumentos = serde_json::json!({
        "file_path": "mapa.mmcelt",
        "title": "Primera versión",
        "mindmap_data": { "root_node": { "title": "raíz" } }
    });
    super::llamar_herramienta("mmcelt_create_mindmap", argumentos.clone());
    super::llamar_herramienta("mmcelt_create_mindmap", argumentos);

    assert!(
        !super::copias_de_seguridad_de(&espacio.carpeta, "mapa.mmcelt").is_empty(),
        "sobrescribir el mapa deja su copia en la carpeta de copias"
    );
    let junto_al_mapa = nombres_en(&espacio.carpeta)
        .into_iter()
        .filter(|nombre| nombre.ends_with(".bak"))
        .count();
    assert_eq!(junto_al_mapa, 0, "ya no quedan copias junto al mapa");

    let informe = super::llamar_herramienta("mmcelt_workspace_info", serde_json::json!({}));
    let rutas: Vec<&str> = informe["mindmaps"]
        .as_array()
        .expect("lista de mapas")
        .iter()
        .filter_map(|mapa| mapa["path"].as_str())
        .collect();
    assert_eq!(rutas, ["mapa.mmcelt"], "{informe}");
}
