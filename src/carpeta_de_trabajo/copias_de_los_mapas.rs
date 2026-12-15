//! Copias de seguridad de los mapas y de sus documentos para la IA.
//!
//! Antes de que un agente sobrescriba un mapa o su documento para la IA, MMCelt guarda lo que
//! había en la carpeta de copias de la carpeta visible, en una subcarpeta por mapa, con un
//! nombre que la persona entiende y abre con MMCelt: `plan 2026-12-15 16.11.05.mmcelt` y
//! `plan_AI 2026-12-15 16.11.05.md`. Después borra las más antiguas de ese mismo archivo que
//! pasen de la cifra elegida.
//!
//! Dónde va cada copia y qué nombres son copias de un original son decisiones puras
//! (`destino_de_la_copia` y `orden_si_es_copia_de`); solo se borra lo que tiene el nombre
//! exacto de una copia de ese original.

use super::marcas_de_tiempo::{
    es_marca_de_copia, largo_de_la_marca_de_copia, marca_de_la_copia, primer_nombre_libre,
    repeticion_de,
};
use super::CarpetaParaPersonas;
use crate::respaldo::poda::{self, OrdenDeLaCopia};
use crate::textos::{Idioma, Texto};
use jiff::tz::TimeZone;
use jiff::Timestamp;
use std::path::{Path, PathBuf};

/// Dónde se guardan las copias de un archivo y cómo se llaman.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DestinoDeLaCopia {
    /// Subcarpeta dentro de la carpeta de copias: la carpeta del mapa, relativa a la carpeta
    /// de trabajo, más el nombre del mapa sin extensión.
    pub(crate) subcarpeta: PathBuf,
    /// Inicio del nombre de cada copia: el nombre del original sin extensión.
    pub(crate) prefijo: String,
    /// Extensión del original, sin el punto.
    pub(crate) extension: String,
}

/// Decide dónde van las copias de un archivo de la carpeta de trabajo.
///
/// Las del mapa `informes/plan.mmcelt` y las de su documento `informes/plan_AI.md` comparten la
/// subcarpeta `informes/plan`, para que la persona encuentre juntas las de un mismo mapa.
///
/// # Parámetros
/// - `relativa`: la ruta del original relativa a la carpeta de trabajo.
///
/// # Devuelve
/// El destino, o `None` si la ruta no tiene nombre de archivo.
pub(crate) fn destino_de_la_copia(relativa: &Path) -> Option<DestinoDeLaCopia> {
    let prefijo = relativa.file_stem()?.to_str()?.to_string();
    let extension = relativa
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_string();
    let sufijo_del_documento = format!("_{}", crate::model::SUFIJO_DEL_DOCUMENTO_PARA_IA);
    let mapa: &str = if extension.eq_ignore_ascii_case(crate::model::EXTENSION_MARKDOWN) {
        prefijo
            .strip_suffix(sufijo_del_documento.as_str())
            .filter(|mapa| !mapa.is_empty())
            .unwrap_or(prefijo.as_str())
    } else {
        prefijo.as_str()
    };
    let subcarpeta = relativa
        .parent()
        .map(|carpeta| carpeta.join(mapa))
        .unwrap_or_else(|| PathBuf::from(mapa));
    Some(DestinoDeLaCopia {
        subcarpeta,
        prefijo,
        extension,
    })
}

/// La terminación de los nombres de copia: la extensión con su punto, o nada.
fn terminacion(extension: &str) -> String {
    if extension.is_empty() {
        String::new()
    } else {
        format!(".{extension}")
    }
}

/// Dice si `nombre` es una copia del original con ese prefijo y esa extensión, y cuál es su
/// orden en el tiempo.
///
/// Una copia se llama `<prefijo> <marca>.<extensión>` o, si coincidió en el segundo con otra,
/// `<prefijo> <marca> (N).<extensión>`. Cualquier otro nombre no es una copia de ese original,
/// aunque se le parezca: `plan_AI 2026-12-15 16.11.05.md` no es una copia de `plan.mmcelt`.
///
/// # Devuelve
/// El orden de la copia, o `None` si no lo es.
pub(crate) fn orden_si_es_copia_de(
    nombre: &str,
    prefijo: &str,
    extension: &str,
) -> Option<OrdenDeLaCopia> {
    let resto = nombre
        .strip_prefix(prefijo)?
        .strip_prefix(' ')?
        .strip_suffix(terminacion(extension).as_str())?;
    let marca = resto.get(..largo_de_la_marca_de_copia())?;
    if !es_marca_de_copia(marca) {
        return None;
    }
    let repeticion = repeticion_de(resto.get(largo_de_la_marca_de_copia()..)?)?;
    Some((marca.to_string(), repeticion))
}

/// Guarda una copia de un mapa o de su documento para la IA antes de sobrescribirlo y poda las
/// antiguas.
///
/// La cifra de copias que se conservan es la de las preferencias del usuario; la hora, la del
/// reloj y la zona del equipo.
///
/// # Parámetros
/// - `raiz`: la carpeta de trabajo, ya resuelta.
/// - `original`: el archivo que se va a sobrescribir, dentro de `raiz`.
/// - `idioma`: el de la interfaz, con el que se nombran las carpetas que aún no existen.
///
/// # Devuelve
/// La ruta de la copia, o `None` si el original no existía y no había nada que copiar.
///
/// # Errores
/// Devuelve el error del sistema si la carpeta o la copia no se pueden crear.
pub(crate) fn copiar_antes_de_sobrescribir(
    raiz: &Path,
    original: &Path,
    idioma: Idioma,
) -> std::io::Result<Option<PathBuf>> {
    let momento = MomentoDeLaCopia {
        ahora: Timestamp::now(),
        zona: TimeZone::system(),
        conservar: crate::preferencias::copias_de_seguridad_elegidas(),
    };
    copiar_y_podar(raiz, original, idioma, &momento)
}

/// Cuándo se hace una copia y cuántas se conservan, recibido desde fuera para poder probarlo
/// sin reloj ni preferencias.
#[derive(Debug, Clone)]
pub(crate) struct MomentoDeLaCopia {
    /// El instante de la copia.
    pub(crate) ahora: Timestamp,
    /// La zona horaria de la marca.
    pub(crate) zona: TimeZone,
    /// Cuántas copias de cada archivo se conservan.
    pub(crate) conservar: usize,
}

/// Guarda la copia, borra las que sobren de ese mismo original y pone al día el léame.
///
/// La copia que se acaba de hacer no se poda nunca, aunque el reloj haya retrocedido y su marca
/// sea anterior a las de las copias que ya había.
///
/// Un fallo al podar o al escribir el léame se registra y no impide la escritura que viene
/// después: la copia, que es lo que protege el trabajo, ya está hecha.
///
/// # Errores
/// Los de [`copiar_antes_de_sobrescribir`].
pub(crate) fn copiar_y_podar(
    raiz: &Path,
    original: &Path,
    idioma: Idioma,
    momento: &MomentoDeLaCopia,
) -> std::io::Result<Option<PathBuf>> {
    if !original.is_file() {
        return Ok(None);
    }
    // Un original fuera de la carpeta de trabajo no debería llegar aquí; si llega, su copia va
    // a una subcarpeta con su nombre en lugar de colgar de una ruta que sale de la carpeta.
    let relativa = match original.strip_prefix(raiz) {
        Ok(relativa) => relativa.to_path_buf(),
        Err(_) => original.file_name().map(PathBuf::from).unwrap_or_default(),
    };
    let Some(destino) = destino_de_la_copia(&relativa) else {
        return Ok(None);
    };
    let carpeta = CarpetaParaPersonas::en(raiz, idioma);
    let carpeta_de_copias = carpeta
        .ruta_de(Texto::CarpetaDeLasCopiasDeSeguridad)
        .join(&destino.subcarpeta);
    std::fs::create_dir_all(&carpeta_de_copias)?;

    let base = format!(
        "{} {}",
        destino.prefijo,
        marca_de_la_copia(momento.ahora, &momento.zona)
    );
    let nombre = primer_nombre_libre(&base, &terminacion(&destino.extension), |candidato| {
        carpeta_de_copias.join(candidato).exists()
    });
    let copia = carpeta_de_copias.join(nombre);
    std::fs::copy(original, &copia)?;

    let copias = poda::copias_en(&carpeta_de_copias, |nombre| {
        orden_si_es_copia_de(nombre, &destino.prefijo, &destino.extension)
    });
    poda::borrar_registrando(poda::sobrantes(copias, momento.conservar, &copia));

    if let Err(error) = super::leeme::escribir(&carpeta, momento.conservar) {
        crate::error::registrar(&error, "escribir el léame de la carpeta de trabajo");
    }
    Ok(Some(copia))
}
