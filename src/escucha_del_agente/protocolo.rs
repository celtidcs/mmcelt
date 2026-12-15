//! Dónde y con qué forma se entienden MMCelt y la espera del agente.
//!
//! Todo vive en la carpeta de control del proyecto, en `.mmcelt/conversaciones/<agente>/`:
//!
//! - `conversacion.json`: la conversación que MMCelt puede reanudar. Para Claude Code es el UUID
//!   que MMCelt le dio con `--session-id`; para Codex, el hilo que anotó `--anotar-hilo`.
//! - `presencia.json`: el latido de la espera. Lo reescribe cada [`INTERVALO_DEL_LATIDO`]
//!   mientras espera y lo retira al terminar. Un latido más viejo que
//!   [`ANTIGUEDAD_MAXIMA_DEL_LATIDO_EN_SEGUNDOS`] es de una espera que ya no está.
//! - `encargos/encargo-<uuid>.md`: la bandeja. Cada encargo es un archivo nuevo con el mensaje
//!   que le pide al agente leer su expediente de inicio.
//! - `encargos/recogidos/`: la espera mueve aquí el encargo que recoge, y así MMCelt sabe que
//!   le llegó al agente.
//! - `encargos/retirados/`: MMCelt mueve aquí el encargo que nadie recogió a tiempo, para que
//!   ninguna espera posterior lo tome por nuevo.
//!
//! La espera no comprueba procesos: solo el latido. Así funciona igual en cualquier sistema y
//! no necesita código inseguro.

use crate::conectores::IdAgente;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Carpeta, dentro de la de control, con una subcarpeta por agente.
pub(crate) const RUTA_DE_LAS_CONVERSACIONES: &str =
    crate::proyecto_trabajo::carpeta_de_control!("conversaciones");

/// Archivo con la conversación que se puede reanudar.
pub(crate) const NOMBRE_DE_LA_CONVERSACION: &str = "conversacion.json";

/// Archivo con el latido de la espera.
pub(crate) const NOMBRE_DE_LA_PRESENCIA: &str = "presencia.json";

/// Carpeta de la bandeja de encargos.
pub(crate) const CARPETA_DE_LOS_ENCARGOS: &str = "encargos";

/// Subcarpeta de la bandeja con los encargos que la espera ya recogió.
pub(crate) const CARPETA_DE_LOS_RECOGIDOS: &str = "recogidos";

/// Subcarpeta de la bandeja con los encargos que MMCelt retiró porque nadie los recogió.
pub(crate) const CARPETA_DE_LOS_RETIRADOS: &str = "retirados";

/// Comienzo del nombre de cada encargo. El temporal de la escritura atómica empieza por un
/// punto, así que la espera nunca toma por encargo un archivo a medio escribir.
pub(crate) const PREFIJO_DEL_ENCARGO: &str = "encargo-";

/// Extensión de cada encargo: es texto para que el agente lo lea.
pub(crate) const EXTENSION_DEL_ENCARGO: &str = "md";

/// Versión del formato de `conversacion.json` y `presencia.json`.
pub(crate) const VERSION_DEL_FORMATO: u32 = 1;

/// Cada cuánto renueva la espera su latido.
///
/// Cinco segundos: el latido es una escritura en disco, y la carpeta del proyecto puede estar
/// en una unidad sincronizada con la nube; renovarlo cada segundo la tendría subiendo un archivo
/// sin parar.
pub(crate) const INTERVALO_DEL_LATIDO: Duration = Duration::from_secs(5);

/// Cada cuánto mira la espera si ha llegado un encargo.
///
/// Un segundo: leer una carpeta pequeña no cuesta nada, y es lo más que tarda el agente en
/// enterarse del encargo.
pub(crate) const INTERVALO_DE_LA_BANDEJA: Duration = Duration::from_secs(1);

/// Antigüedad a partir de la cual un latido es de una espera que ya no está, en segundos.
///
/// Cuatro latidos ([`INTERVALO_DEL_LATIDO`]): tolera que una escritura lenta se retrase uno o
/// dos sin dar por cerrada la consola, y a la vez una consola cerrada se reconoce en veinte
/// segundos.
pub(crate) const ANTIGUEDAD_MAXIMA_DEL_LATIDO_EN_SEGUNDOS: u64 = 20;

/// Lo más largo que puede ser el identificador de una conversación.
///
/// Un UUID ocupa 36 caracteres; el margen admite el nombre de una sesión de Codex sin aceptar
/// cualquier cosa.
const LONGITUD_MAXIMA_DEL_IDENTIFICADOR: usize = 128;

/// El latido de una espera en marcha.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Presencia {
    /// Versión del formato ([`VERSION_DEL_FORMATO`]).
    pub version_formato: u32,
    /// Identidad de esta espera: al terminar, solo retira la presencia si sigue siendo la suya.
    pub escucha: uuid::Uuid,
    /// Cuándo se renovó por última vez, en UTC.
    pub latido_utc: Timestamp,
}

/// La conversación de un agente que MMCelt puede reanudar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Conversacion {
    /// Versión del formato ([`VERSION_DEL_FORMATO`]).
    pub version_formato: u32,
    /// El identificador que entiende la herramienta del agente.
    pub identificador: String,
}

/// El nombre corto con el que se nombra al agente en `--agente` y en su carpeta.
///
/// # Devuelve
/// `None` para los agentes sin consola, que no tienen conversación que reanudar.
pub(crate) fn nombre_del_agente(agente: IdAgente) -> Option<&'static str> {
    match agente {
        IdAgente::ClaudeCode => Some("claude"),
        IdAgente::CodexCli => Some("codex"),
        IdAgente::Agy => Some("agy"),
        IdAgente::ClaudeDesktop | IdAgente::Antigravity | IdAgente::Cursor | IdAgente::Windsurf => {
            None
        }
    }
}

/// El agente que corresponde a un nombre corto de [`nombre_del_agente`].
pub(crate) fn agente_por_nombre(nombre: &str) -> Option<IdAgente> {
    [IdAgente::ClaudeCode, IdAgente::CodexCli, IdAgente::Agy]
        .into_iter()
        .find(|agente| nombre_del_agente(*agente) == Some(nombre))
}

/// La carpeta de un agente, relativa a la raíz del proyecto.
pub(crate) fn carpeta_relativa_del_agente(agente: IdAgente) -> Option<PathBuf> {
    nombre_del_agente(agente).map(|nombre| Path::new(RUTA_DE_LAS_CONVERSACIONES).join(nombre))
}

/// Si un latido es de una espera que sigue en marcha.
///
/// Se mira la distancia en los dos sentidos: un latido del futuro, de un reloj adelantado, no
/// vale para siempre.
pub(crate) fn latido_reciente(latido: Timestamp, ahora: Timestamp) -> bool {
    ahora.as_second().abs_diff(latido.as_second()) <= ANTIGUEDAD_MAXIMA_DEL_LATIDO_EN_SEGUNDOS
}

/// El identificador de una conversación, ya comprobado.
///
/// Va como argumento suelto de la orden del agente, sin intérprete de órdenes, pero aun así no
/// puede empezar por un guion, que la herramienta leería como una opción, ni llevar nada que no
/// sean letras y cifras ASCII, guiones y guiones bajos. Solo se construye con [`Self::nuevo`] o
/// [`Self::desde_uuid`], así que no hay otro identificador que llegue a una orden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct IdentificadorDeConversacion(String);

impl IdentificadorDeConversacion {
    /// Comprueba `texto` y lo acepta como identificador.
    ///
    /// # Devuelve
    /// `None` si está vacío, es demasiado largo, empieza por algo que no sea letra o cifra, o
    /// lleva otros caracteres.
    pub(crate) fn nuevo(texto: &str) -> Option<Self> {
        let mut caracteres = texto.chars();
        let primero = caracteres.next()?;
        let vale = texto.len() <= LONGITUD_MAXIMA_DEL_IDENTIFICADOR
            && primero.is_ascii_alphanumeric()
            && caracteres.all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        vale.then(|| Self(texto.to_owned()))
    }

    /// El identificador de una conversación que MMCelt crea: un UUID siempre vale.
    pub(crate) fn desde_uuid(id: uuid::Uuid) -> Self {
        Self(id.to_string())
    }

    /// El identificador tal como se escribe en la orden y en el disco.
    pub(crate) fn como_texto(&self) -> &str {
        &self.0
    }
}

/// Si un nombre de archivo de la bandeja es un encargo.
pub(crate) fn es_un_encargo(nombre: &str) -> bool {
    Path::new(nombre)
        .extension()
        .is_some_and(|extension| extension == EXTENSION_DEL_ENCARGO)
        && nombre.starts_with(PREFIJO_DEL_ENCARGO)
}

/// El nombre de un encargo nuevo.
pub(crate) fn nombre_de_un_encargo_nuevo(id: uuid::Uuid) -> String {
    format!("{PREFIJO_DEL_ENCARGO}{id}.{EXTENSION_DEL_ENCARGO}")
}
