//! Lo que la interfaz compone a partir de datos sale entero en el idioma de la persona.
//!
//! Comprueba los textos que se armaban fuera del catálogo: el nombre de archivo que se
//! propone al exportar, el contexto de los errores de formato y de estructura, la frase de la
//! copia de recuperación con su hora local, el resumen de la ayuda con el intervalo real de
//! autoguardado y los nombres de los temas y de las teclas.
//!
//! Archivo de pruebas hijo de `audit_checks`.

use crate::autoguardado::{Recuperacion, FORMATO_FECHA_DE_LA_COPIA, FORMATO_HORA_DE_LA_COPIA};
use crate::error::{AppError, AppResult, FalloEstructural, NodoSenalado, OperacionDeFormato};
use crate::model::nombre_de_archivo_propuesto;
use crate::model::Proyecto;
use crate::storage::SistemaDeArchivos;
use crate::textos::{Idioma, Texto, MARCADOR_DE_MINUTOS_DE_AUTOGUARDADO};
use crate::theme::AppThemeMode;
use crate::ui::help_system::{guia_con_intervalo, resumen_con_intervalo, TemaDeAyuda};
use std::path::{Path, PathBuf};

/// Un error de `serde_json` cualquiera, para construir errores de formato.
fn error_de_json() -> serde_json::Error {
    serde_json::from_str::<serde_json::Value>("{ no es json").expect_err("no es JSON")
}

/// Sistema de archivos con un único archivo en memoria, para cargar un mapa sin disco.
struct UnArchivoEnMemoria(Vec<u8>);

impl SistemaDeArchivos for UnArchivoEnMemoria {
    fn leer(&self, _ruta: &Path) -> AppResult<Vec<u8>> {
        Ok(self.0.clone())
    }

    fn escribir_de_forma_atomica(&self, _ruta: &Path, _contenido: &[u8]) -> AppResult<()> {
        Ok(())
    }

    fn crear_carpeta(&self, _ruta: &Path) -> AppResult<()> {
        Ok(())
    }
}

/// El nombre propuesto cambia por guiones lo que ningún sistema admite y no repite la
/// extensión que ya trae el título.
#[test]
fn el_nombre_de_archivo_propuesto_se_limpia_y_no_repite_la_extension() {
    assert_eq!(nombre_de_archivo_propuesto("a/b:c?", "", "md"), "a-b-c-.md");
    assert_eq!(
        nombre_de_archivo_propuesto("x\\y*z\"<>|", "AI", "md"),
        "x-y-z----_AI.md"
    );
    assert_eq!(
        nombre_de_archivo_propuesto("informe.md", "AI", "md"),
        "informe_AI.md"
    );
    assert_eq!(
        nombre_de_archivo_propuesto("Plan.MMCELT", "", "mmcelt"),
        "Plan.mmcelt"
    );
    assert_eq!(
        nombre_de_archivo_propuesto("  Mapa de ventas  ", "Correcciones_IA", "md"),
        "Mapa de ventas_Correcciones_IA.md"
    );
    assert_eq!(
        nombre_de_archivo_propuesto("línea\nnueva", "", "md"),
        "línea-nueva.md"
    );
}

/// Un mapa que no es JSON da en inglés un mensaje sin la frase castellana del contexto.
#[test]
fn el_error_de_formato_de_un_mapa_sale_entero_en_ingles() {
    let archivos = UnArchivoEnMemoria(b"{ no es json".to_vec());
    let error = crate::storage::cargar_proyecto_con(&archivos, Path::new("mapa.mmcelt"))
        .expect_err("un mapa que no es JSON no se carga");

    let ingles = error.mensaje_usuario().en(Idioma::Ingles);
    assert!(
        ingles.contains(Texto::FormatoAlInterpretarMapa.en(Idioma::Ingles)),
        "falta el contexto en inglés: {ingles}"
    );
    assert!(
        !ingles.contains(Texto::FormatoAlInterpretarMapa.en(Idioma::Espanol)),
        "el mensaje en inglés lleva el contexto en castellano: {ingles}"
    );
}

/// Los contextos de formato de la copia de recuperación y de la configuración de agentes
/// tampoco dejan castellano en el mensaje en inglés.
#[test]
fn los_contextos_de_formato_se_traducen() {
    for (operacion, castellano) in [
        (
            OperacionDeFormato::LeerRecuperacion,
            Texto::FormatoAlLeerRecuperacion,
        ),
        (
            OperacionDeFormato::LeerConfiguracionAgentes,
            Texto::FormatoAlLeerConfiguracionAgentes,
        ),
        (
            OperacionDeFormato::SerializarPreferencias,
            Texto::FormatoAlSerializarPreferencias,
        ),
        (
            OperacionDeFormato::InterpretarCambioExterno,
            Texto::FormatoAlInterpretarCambioExterno,
        ),
        (
            OperacionDeFormato::GenerarConfiguracionDelAgente,
            Texto::FormatoAlGenerarConfiguracionDelAgente,
        ),
        (
            OperacionDeFormato::ValidarExpedienteSesion,
            Texto::FormatoAlValidarExpedienteSesion,
        ),
        (
            OperacionDeFormato::PrepararDatosDeNodo,
            Texto::FormatoAlPrepararDatosDeNodo,
        ),
    ] {
        let ingles = AppError::formato(operacion.clone(), error_de_json())
            .mensaje_usuario()
            .en(Idioma::Ingles);
        assert!(
            !ingles.contains(castellano.en(Idioma::Espanol)),
            "{operacion:?} deja castellano en inglés: {ingles}"
        );
        assert!(
            ingles.contains(castellano.en(Idioma::Ingles)),
            "{operacion:?} no dice en inglés qué se hacía: {ingles}"
        );
    }
}

/// Las operaciones sobre un archivo concreto lo nombran, y la frase que lo rodea se traduce.
#[test]
fn los_contextos_de_formato_con_archivo_lo_nombran_en_cada_idioma() {
    let ruta = PathBuf::from("config-del-agente.json");
    for (operacion, plantilla) in [
        (
            OperacionDeFormato::LeerConfiguracionDelAgente(ruta.clone()),
            Texto::FormatoAlLeerConfiguracionDelAgente,
        ),
        (
            OperacionDeFormato::LeerReciboDevolucion(ruta.clone()),
            Texto::FormatoAlLeerReciboDevolucion,
        ),
    ] {
        let error = AppError::formato(operacion.clone(), error_de_json());
        for idioma in Idioma::TODOS {
            let mensaje = error.mensaje_usuario().en(idioma);
            assert!(
                mensaje.contains("config-del-agente.json"),
                "{operacion:?} no nombra el archivo en {idioma:?}: {mensaje}"
            );
            let fija = plantilla.en(idioma).split("{}").next().unwrap_or_default();
            assert!(
                mensaje.contains(fija),
                "{operacion:?} no dice en {idioma:?} qué se hacía: {mensaje}"
            );
        }
        let ingles = error.mensaje_usuario().en(Idioma::Ingles);
        let castellano = plantilla
            .en(Idioma::Espanol)
            .split("{}")
            .next()
            .unwrap_or_default();
        assert!(!ingles.contains(castellano), "{operacion:?}: {ingles}");
    }
}

/// Un nodo que no se puede nombrar se dice en el idioma del mensaje, no con una palabra fija.
#[test]
fn el_nodo_sin_nombre_de_un_fallo_estructural_se_traduce() {
    let sin_padre = AppError::estructura(FalloEstructural::PadreNoReciproco {
        nodo: "n1".to_string(),
        padre: NodoSenalado::Ninguno,
    });
    let ingles = sin_padre.mensaje_usuario().en(Idioma::Ingles);
    assert!(
        !ingles.contains(Texto::NodoNinguno.en(Idioma::Espanol)),
        "{ingles}"
    );
    assert!(
        ingles.contains(Texto::NodoNinguno.en(Idioma::Ingles)),
        "{ingles}"
    );

    let desconocido = AppError::estructura(FalloEstructural::HijoInexistente {
        padre: NodoSenalado::Desconocido,
        hijo: "n2".to_string(),
    });
    let ingles = desconocido.mensaje_usuario().en(Idioma::Ingles);
    assert!(
        !ingles.contains(Texto::NodoDesconocido.en(Idioma::Espanol)),
        "{ingles}"
    );
    assert!(
        ingles.contains(Texto::NodoDesconocido.en(Idioma::Ingles)),
        "{ingles}"
    );
}

/// La frase de la copia de recuperación sale en inglés y con la hora del reloj del equipo.
#[test]
fn la_descripcion_de_la_recuperacion_sale_en_ingles_y_en_hora_local() {
    let momento = jiff::Timestamp::from_second(1_790_000_000).expect("instante válido");
    let local = momento.to_zoned_datetime(jiff::tz::TimeZone::system());
    let fecha = local.strftime(FORMATO_FECHA_DE_LA_COPIA).to_string();
    let hora = local.strftime(FORMATO_HORA_DE_LA_COPIA).to_string();

    let con_archivo = Recuperacion {
        proyecto: Proyecto::nuevo_vacio("Plan"),
        ruta_original: Some(PathBuf::from("mapa.mmcelt")),
        momento,
    };
    let ingles = con_archivo.descripcion(Idioma::Ingles);
    assert!(ingles.contains(&fecha), "falta la fecha local: {ingles}");
    assert!(ingles.contains(&hora), "falta la hora local: {ingles}");
    assert!(ingles.contains("mapa.mmcelt"), "{ingles}");
    assert!(
        !ingles.contains("a las") && !ingles.contains('{'),
        "queda castellano o un hueco sin rellenar: {ingles}"
    );

    let sin_archivo = Recuperacion {
        ruta_original: None,
        ..con_archivo
    };
    let ingles = sin_archivo.descripcion(Idioma::Ingles);
    assert!(ingles.contains(&hora), "falta la hora local: {ingles}");
    assert!(
        !ingles.contains("nunca") && !ingles.contains('{'),
        "queda castellano o un hueco sin rellenar: {ingles}"
    );
}

/// La ayuda de «Guardado y recuperación» cita el intervalo elegido, no el de fábrica.
#[test]
fn la_ayuda_del_autoguardado_cita_el_intervalo_elegido() {
    let elegido = 7;
    assert_ne!(
        elegido,
        crate::autoguardado::MINUTOS_DE_AUTOGUARDADO_POR_DEFECTO
    );
    for idioma in Idioma::TODOS {
        let resumen = resumen_con_intervalo(TemaDeAyuda::GuardadoYRecuperacion, idioma, elegido);
        assert!(
            resumen.contains(&elegido.to_string()),
            "en {idioma:?} no cita los {elegido} minutos: {resumen}"
        );
        assert!(
            !resumen.contains(MARCADOR_DE_MINUTOS_DE_AUTOGUARDADO),
            "{resumen}"
        );

        let apagado = resumen_con_intervalo(TemaDeAyuda::GuardadoYRecuperacion, idioma, 0);
        assert_ne!(
            apagado, resumen,
            "en {idioma:?} no dice que está desactivado"
        );
        assert!(
            !apagado.contains(MARCADOR_DE_MINUTOS_DE_AUTOGUARDADO),
            "{apagado}"
        );
    }
    let castellano =
        resumen_con_intervalo(TemaDeAyuda::GuardadoYRecuperacion, Idioma::Espanol, elegido);
    assert!(!castellano.contains("dos minutos"), "{castellano}");
}

/// La guía de «Guardado y recuperación» también cita el intervalo elegido y, si el autoguardado
/// está desactivado, lo dice en lugar de citar un intervalo que no existe.
#[test]
fn la_guia_del_autoguardado_cita_el_intervalo_elegido() {
    let desactivado_en = |idioma| Texto::AyudaAutoguardadoDesactivado.en(idioma);
    for idioma in Idioma::TODOS {
        let original = TemaDeAyuda::GuardadoYRecuperacion.guia_completa(idioma);
        assert!(
            original.contains(MARCADOR_DE_MINUTOS_DE_AUTOGUARDADO),
            "la guía en {idioma:?} no lleva el marcador del intervalo"
        );

        let con_siete = guia_con_intervalo(TemaDeAyuda::GuardadoYRecuperacion, idioma, 7);
        assert!(
            !con_siete.contains(MARCADOR_DE_MINUTOS_DE_AUTOGUARDADO),
            "{idioma:?}"
        );
        let linea_del_intervalo = original
            .lines()
            .find(|linea| linea.contains(MARCADOR_DE_MINUTOS_DE_AUTOGUARDADO))
            .unwrap_or_default()
            .replace(MARCADOR_DE_MINUTOS_DE_AUTOGUARDADO, "7");
        assert!(
            con_siete.lines().any(|linea| linea == linea_del_intervalo),
            "la guía en {idioma:?} no cita los 7 minutos"
        );
        assert!(!con_siete.contains(desactivado_en(idioma)), "{idioma:?}");

        // Un minuto es el intervalo más corto, no un autoguardado desactivado.
        let con_uno = guia_con_intervalo(TemaDeAyuda::GuardadoYRecuperacion, idioma, 1);
        assert!(
            !con_uno.contains(desactivado_en(idioma)),
            "la guía en {idioma:?} da por desactivado un autoguardado de un minuto"
        );

        let apagado = guia_con_intervalo(TemaDeAyuda::GuardadoYRecuperacion, idioma, 0);
        assert!(
            !apagado.contains(MARCADOR_DE_MINUTOS_DE_AUTOGUARDADO),
            "{idioma:?}"
        );
        assert!(
            apagado.contains(desactivado_en(idioma)),
            "la guía en {idioma:?} no dice que el autoguardado está desactivado"
        );
        assert_eq!(
            apagado.lines().count(),
            original.lines().count(),
            "la guía en {idioma:?} perdió o ganó líneas al quitar el intervalo"
        );
    }
}

/// El resumen de los atajos nombra las teclas como la interfaz, en cada idioma.
#[test]
fn el_resumen_de_los_atajos_nombra_las_teclas_como_la_interfaz() {
    for idioma in Idioma::TODOS {
        let resumen = TemaDeAyuda::AtajosYCreacionNodos.resumen_de_galleta(idioma);
        for tecla in [Texto::TeclaTabulador, Texto::TeclaIntro] {
            let entre_corchetes = format!("[{}]", tecla.en(idioma));
            assert!(
                resumen.contains(&entre_corchetes),
                "el resumen de los atajos en {idioma:?} no dice {entre_corchetes}: {resumen}"
            );
        }
    }
}

/// Los nombres de los temas y de las teclas cambian con el idioma.
#[test]
fn los_nombres_de_tema_y_de_tecla_se_traducen() {
    for tema in AppThemeMode::TODOS {
        assert_ne!(
            tema.nombre_para_interfaz(Idioma::Ingles),
            tema.nombre_para_interfaz(Idioma::Espanol),
            "{tema:?}"
        );
    }
    for tecla in [Texto::TeclaTabulador, Texto::TeclaIntro] {
        assert_ne!(
            tecla.en(Idioma::Ingles),
            tecla.en(Idioma::Espanol),
            "{tecla:?}"
        );
    }
}
