//! Lectura y escritura de la conversación, el latido y la bandeja de cada agente.
//!
//! Lo comparten MMCelt, que escribe la conversación de Claude Code y los encargos, y las órdenes
//! `--esperar-encargo` y `--anotar-hilo`, que escriben el latido y el hilo de Codex. Todo se
//! escribe de forma atómica: quien lee nunca encuentra un archivo a medias. Los encargos se
//! recogen y se retiran moviéndolos, también de forma atómica, a una subcarpeta de la bandeja.

use super::protocolo::{
    carpeta_relativa_del_agente, es_un_encargo, nombre_de_un_encargo_nuevo, Conversacion,
    IdentificadorDeConversacion, Presencia, CARPETA_DE_LOS_ENCARGOS, CARPETA_DE_LOS_RECOGIDOS,
    CARPETA_DE_LOS_RETIRADOS, NOMBRE_DE_LA_CONVERSACION, NOMBRE_DE_LA_PRESENCIA,
    VERSION_DEL_FORMATO,
};
use crate::conectores::IdAgente;
use crate::error::{AppError, AppResult, OperacionDeFormato};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// La carpeta de `agente` dentro del proyecto cuya raíz canónica es `raiz`.
///
/// Solo compone la ruta; no la crea ni la lee.
///
/// # Devuelve
/// `None` para los agentes sin consola.
pub(crate) fn carpeta_del_agente(raiz: &Path, agente: IdAgente) -> Option<PathBuf> {
    carpeta_relativa_del_agente(agente).map(|relativa| raiz.join(relativa))
}

/// Crea `carpeta` si falta y comprueba que, resuelta, sigue dentro de `raiz`.
///
/// Un enlace en la carpeta de control podría llevar las escrituras fuera del proyecto; aquí se
/// rechaza antes de escribir nada.
///
/// # Errores
/// El de crear la carpeta o resolverla, o [`AppError::RutaFueraDelProyecto`].
fn asegurar_la_carpeta(raiz: &Path, carpeta: &Path) -> AppResult<()> {
    std::fs::create_dir_all(carpeta).map_err(|error| AppError::escritura(carpeta, error))?;
    let resuelta = carpeta
        .canonicalize()
        .map_err(|error| AppError::lectura(carpeta, error))?;
    if resuelta.starts_with(raiz) {
        Ok(())
    } else {
        Err(AppError::RutaFueraDelProyecto)
    }
}

/// Lee la conversación anotada para el agente de `carpeta`.
///
/// # Devuelve
/// `None` si no hay ninguna, o si la anotada no se puede usar: un archivo dañado, de otra
/// versión o con un identificador que no vale no puede impedir el envío, que entonces empieza
/// una conversación nueva y la anota encima. El archivo que no se puede interpretar queda en el
/// registro de errores.
pub(crate) fn leer_la_conversacion(carpeta: &Path) -> Option<IdentificadorDeConversacion> {
    let ruta = carpeta.join(NOMBRE_DE_LA_CONVERSACION);
    let bytes = std::fs::read(&ruta).ok()?;
    let conversacion = match serde_json::from_slice::<Conversacion>(&bytes) {
        Ok(conversacion) => conversacion,
        Err(error) => {
            crate::error::registrar(
                &AppError::formato(OperacionDeFormato::ValidarExpedienteSesion, error),
                "conversación anotada del agente que no se puede leer",
            );
            return None;
        }
    };
    if conversacion.version_formato != VERSION_DEL_FORMATO {
        return None;
    }
    IdentificadorDeConversacion::nuevo(&conversacion.identificador)
}

/// Anota `identificador` como la conversación del agente de `carpeta`.
///
/// # Errores
/// Los de crear la carpeta y escribir el archivo, y [`AppError::RutaFueraDelProyecto`] si la
/// carpeta resuelta sale del proyecto.
pub(crate) fn guardar_la_conversacion(
    raiz: &Path,
    carpeta: &Path,
    identificador: &IdentificadorDeConversacion,
) -> AppResult<()> {
    asegurar_la_carpeta(raiz, carpeta)?;
    let conversacion = Conversacion {
        version_formato: VERSION_DEL_FORMATO,
        identificador: identificador.como_texto().to_owned(),
    };
    escribir_json(&carpeta.join(NOMBRE_DE_LA_CONVERSACION), &conversacion)
}

/// Lee el latido de la espera del agente de `carpeta`.
///
/// # Devuelve
/// `None` si no hay espera o su archivo no se puede leer: en los dos casos nadie escucha.
pub(crate) fn leer_la_presencia(carpeta: &Path) -> Option<Presencia> {
    let bytes = std::fs::read(carpeta.join(NOMBRE_DE_LA_PRESENCIA)).ok()?;
    serde_json::from_slice::<Presencia>(&bytes)
        .ok()
        .filter(|presencia| presencia.version_formato == VERSION_DEL_FORMATO)
}

/// Renueva el latido de la espera del agente de `carpeta`.
///
/// # Errores
/// Los de crear la carpeta y escribir el archivo.
pub(crate) fn escribir_la_presencia(
    raiz: &Path,
    carpeta: &Path,
    presencia: &Presencia,
) -> AppResult<()> {
    asegurar_la_carpeta(raiz, carpeta)?;
    escribir_json(&carpeta.join(NOMBRE_DE_LA_PRESENCIA), presencia)
}

/// Retira el latido de la espera `escucha`, si sigue siendo el suyo.
///
/// Si otra espera del mismo agente lo ha reescrito, se deja: retirarlo la daría por cerrada.
/// Un fallo al retirarlo no importa: el latido envejece solo.
pub(crate) fn retirar_la_presencia_si_es_propia(carpeta: &Path, escucha: uuid::Uuid) {
    let es_propia =
        leer_la_presencia(carpeta).is_some_and(|presencia| presencia.escucha == escucha);
    if es_propia {
        let _ = std::fs::remove_file(carpeta.join(NOMBRE_DE_LA_PRESENCIA));
    }
}

/// Deja `mensaje` como encargo nuevo en la bandeja del agente de `carpeta`.
///
/// # Devuelve
/// La ruta del encargo escrito.
///
/// # Errores
/// Los de crear la bandeja y escribir el archivo.
pub(crate) fn dejar_el_encargo(raiz: &Path, carpeta: &Path, mensaje: &str) -> AppResult<PathBuf> {
    let bandeja = carpeta.join(CARPETA_DE_LOS_ENCARGOS);
    asegurar_la_carpeta(raiz, &bandeja)?;
    let ruta = bandeja.join(nombre_de_un_encargo_nuevo(uuid::Uuid::new_v4()));
    crate::storage::escribir_de_forma_atomica(&ruta, mensaje.as_bytes())?;
    Ok(ruta)
}

/// Cómo terminó el intento de retirar un encargo de la bandeja.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Retirada {
    /// El encargo estaba aún en la bandeja y ya está en `encargos/retirados/`.
    Retirado,
    /// El encargo ya no estaba: la espera lo recogió antes.
    YaRecogido,
}

/// Si `encargo` sigue en la bandeja, sin que nadie lo haya recogido ni retirado.
pub(crate) fn encargo_pendiente(encargo: &Path) -> bool {
    encargo.is_file()
}

/// La espera recoge `encargo`: lo mueve de la bandeja de `carpeta` a `encargos/recogidos/`.
///
/// Mover es atómico dentro del mismo volumen, así que la espera y MMCelt nunca se quedan los
/// dos con el mismo encargo: el primero que lo mueve se lo lleva.
///
/// # Devuelve
/// La ruta nueva del encargo, que conserva su nombre, o `None` si ya no estaba: MMCelt lo
/// retiró porque nadie lo recogía.
///
/// # Errores
/// Los de crear la carpeta de los recogidos o mover el archivo, y
/// [`AppError::RutaFueraDelProyecto`] si esa carpeta sale del proyecto.
pub(crate) fn recoger_el_encargo(
    raiz: &Path,
    carpeta: &Path,
    encargo: &Path,
) -> AppResult<Option<PathBuf>> {
    mover_el_encargo(raiz, carpeta, encargo, CARPETA_DE_LOS_RECOGIDOS)
}

/// MMCelt retira `encargo`, que nadie recogió: lo mueve de la bandeja de `carpeta` a
/// `encargos/retirados/`, para que ninguna espera posterior lo tome por nuevo.
///
/// # Devuelve
/// [`Retirada::YaRecogido`] si ya no estaba porque la espera lo recogió entretanto.
///
/// # Errores
/// Los de crear la carpeta de los retirados o mover el archivo, y
/// [`AppError::RutaFueraDelProyecto`] si esa carpeta sale del proyecto.
pub(crate) fn retirar_el_encargo(
    raiz: &Path,
    carpeta: &Path,
    encargo: &Path,
) -> AppResult<Retirada> {
    Ok(
        match mover_el_encargo(raiz, carpeta, encargo, CARPETA_DE_LOS_RETIRADOS)? {
            Some(_) => Retirada::Retirado,
            None => Retirada::YaRecogido,
        },
    )
}

/// Mueve `encargo` a la subcarpeta `destino` de la bandeja de `carpeta`, con el mismo nombre.
///
/// # Devuelve
/// La ruta nueva, o `None` si el encargo ya no estaba en la bandeja.
///
/// # Errores
/// Los de crear la subcarpeta o mover el archivo; [`AppError::RutaFueraDelProyecto`] si la
/// subcarpeta sale del proyecto o `encargo` no tiene nombre de archivo.
fn mover_el_encargo(
    raiz: &Path,
    carpeta: &Path,
    encargo: &Path,
    destino: &str,
) -> AppResult<Option<PathBuf>> {
    let nombre = encargo.file_name().ok_or(AppError::RutaFueraDelProyecto)?;
    let subcarpeta = carpeta.join(CARPETA_DE_LOS_ENCARGOS).join(destino);
    asegurar_la_carpeta(raiz, &subcarpeta)?;
    let movido = subcarpeta.join(nombre);
    match std::fs::rename(encargo, &movido) {
        Ok(()) => Ok(Some(movido)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(AppError::escritura(movido, error)),
    }
}

/// Los encargos que hay ahora en la bandeja del agente de `carpeta`.
///
/// Solo cuentan los archivos que están directamente en la bandeja: los recogidos y los
/// retirados, en sus subcarpetas, no.
///
/// # Devuelve
/// Un conjunto vacío si aún no hay bandeja.
///
/// # Errores
/// El de leer una bandeja que existe.
pub(crate) fn encargos_presentes(carpeta: &Path) -> AppResult<BTreeSet<PathBuf>> {
    let bandeja = carpeta.join(CARPETA_DE_LOS_ENCARGOS);
    let entradas = match std::fs::read_dir(&bandeja) {
        Ok(entradas) => entradas,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        Err(error) => return Err(AppError::lectura(&bandeja, error)),
    };
    let mut encargos = BTreeSet::new();
    for entrada in entradas {
        let ruta = entrada
            .map_err(|error| AppError::lectura(&bandeja, error))?
            .path();
        let es_encargo = ruta
            .file_name()
            .and_then(|nombre| nombre.to_str())
            .is_some_and(es_un_encargo);
        if es_encargo && ruta.is_file() {
            encargos.insert(ruta);
        }
    }
    Ok(encargos)
}

/// Escribe `valor` como JSON en `ruta`, de forma atómica.
fn escribir_json<T: serde::Serialize>(ruta: &Path, valor: &T) -> AppResult<()> {
    let bytes = serde_json::to_vec_pretty(valor)
        .map_err(|error| AppError::formato(OperacionDeFormato::SerializarEstadoSesion, error))?;
    crate::storage::escribir_de_forma_atomica(ruta, &bytes)
}
