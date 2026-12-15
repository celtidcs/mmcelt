//! Dónde y con qué nombres queda cada envío a un agente.
//!
//! Cada envío tiene su carpeta en la carpeta de envíos de la carpeta visible para la persona,
//! con un nombre que se entiende a simple vista: la fecha y la hora local, el agente y el mapa
//! (`2026-12-15 16.11 Codex CLI - plan`). Dentro, el encargo tal como lo escribió la persona,
//! las instrucciones completas que lee el agente y los datos técnicos del envío.
//!
//! Los envíos se reconocen por sus datos, no por el nombre de su carpeta: la persona puede
//! renombrarla, y los nombres dependen del idioma de la interfaz. Los expedientes de las
//! versiones anteriores, en `.mmcelt/sesiones`, se siguen leyendo para poder cerrarlos.

use super::{nombre_visible_del_agente, MetadatosSesion};
/// Fecha de una línea del historial de encargos, en la misma familia de formato que el nombre
/// de la carpeta de cada envío.
pub(crate) use crate::carpeta_de_trabajo::marcas_de_tiempo::fecha_del_historial;
use crate::carpeta_de_trabajo::marcas_de_tiempo::{
    marca_del_envio, primer_nombre_libre, INTENTOS_MAXIMOS,
};
use crate::carpeta_de_trabajo::{self, CarpetaParaPersonas};
use crate::error::{AppError, AppResult};
use crate::textos::{Idioma, Texto};
use jiff::tz::TimeZone;
use jiff::Timestamp;
use std::path::{Path, PathBuf};

/// Carpeta de los expedientes de las versiones anteriores, que se siguen leyendo.
const RUTA_DE_LOS_EXPEDIENTES_ANTIGUOS: &str =
    crate::proyecto_trabajo::carpeta_de_control!("sesiones");

/// Nombre de las instrucciones en los expedientes de las versiones anteriores.
const INSTRUCCIONES_ANTIGUAS: &str = "inicio.md";

/// Nombre de los datos en los expedientes de las versiones anteriores.
const DATOS_ANTIGUOS: &str = "sesion.json";

/// Caracteres del nombre del mapa que entran en el nombre de la carpeta de un envío.
///
/// Con la marca y el agente, el nombre queda por debajo de los cien caracteres: cabe en la
/// columna del explorador de archivos y deja margen al límite de 260 de las rutas de Windows.
const CARACTERES_MAXIMOS_DEL_MAPA: usize = 60;

/// Lo que depende del momento y del equipo al preparar un envío, recibido desde fuera para
/// poder probarlo sin reloj ni preferencias.
#[derive(Debug, Clone)]
pub(crate) struct EntornoDelEnvio {
    /// Idioma de la interfaz, con el que se nombran las carpetas y los archivos nuevos.
    pub(crate) idioma: Idioma,
    /// Zona horaria de la marca del nombre de la carpeta.
    pub(crate) zona: TimeZone,
    /// Momento del envío.
    pub(crate) ahora: Timestamp,
}

/// El entorno real: el idioma elegido por el usuario, la zona del equipo y la hora actual.
pub(crate) fn entorno_del_sistema() -> EntornoDelEnvio {
    EntornoDelEnvio {
        idioma: crate::preferencias::idioma_elegido(),
        zona: TimeZone::system(),
        ahora: Timestamp::now(),
    }
}

/// Los nombres de los tres archivos de un envío, en un idioma.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ArchivosDelEnvio {
    /// El encargo tal como lo escribió la persona.
    pub(crate) encargo: &'static str,
    /// Las instrucciones completas que lee el agente.
    pub(crate) instrucciones: &'static str,
    /// Los datos técnicos del envío.
    pub(crate) datos: &'static str,
}

/// Los nombres de los archivos de un envío nuevo en `idioma`.
pub(crate) fn archivos_del_envio(idioma: Idioma) -> ArchivosDelEnvio {
    ArchivosDelEnvio {
        encargo: Texto::NombreDelEncargoDelEnvio.en(idioma),
        instrucciones: Texto::NombreDeLasInstruccionesDelEnvio.en(idioma),
        datos: Texto::NombreDeLosDatosDelEnvio.en(idioma),
    }
}

/// El nombre de la carpeta de un envío, sin desempatar: `2026-12-15 16.11 Codex CLI - plan`.
///
/// # Parámetros
/// - `metadatos`: los datos del envío, de los que salen la fecha, el agente y el mapa.
/// - `zona`: la zona horaria en que se escribe la hora.
pub(crate) fn nombre_de_la_carpeta(metadatos: &MetadatosSesion, zona: &TimeZone) -> String {
    let mapa: String = metadatos
        .mapa_relativo
        .file_stem()
        .map(|nombre| nombre.to_string_lossy().into_owned())
        .unwrap_or_default()
        .chars()
        .take(CARACTERES_MAXIMOS_DEL_MAPA)
        .collect();
    let nombre = format!(
        "{} {} - {mapa}",
        marca_del_envio(metadatos.fecha_utc, zona),
        nombre_visible_del_agente(metadatos.agente)
    );
    // Windows no admite un nombre que acabe en punto o en espacio, y recortar el mapa puede
    // dejar uno al final.
    nombre.trim_end_matches(['.', ' ']).to_string()
}

/// La carpeta de los envíos del proyecto, reutilizando la que ya exista en otro idioma.
///
/// # Parámetros
/// - `raiz`: la carpeta de trabajo.
/// - `idioma`: el de la interfaz.
pub(crate) fn carpeta_de_los_envios(raiz: &Path, idioma: Idioma) -> PathBuf {
    CarpetaParaPersonas::en(raiz, idioma).ruta_de(Texto::CarpetaDeLosEnvios)
}

/// La primera carpeta libre para un envío: `base`, `base (2)`, `base (3)`...
pub(crate) fn primera_carpeta_libre(carpeta_de_los_envios: &Path, base: &str) -> PathBuf {
    carpeta_de_los_envios.join(primer_nombre_libre(base, "", |candidato| {
        carpeta_de_los_envios.join(candidato).exists()
    }))
}

/// Mueve la carpeta temporal de un envío a la primera carpeta libre de la carpeta de envíos.
///
/// Entre elegir el nombre libre y renombrar, otro envío del mismo minuto puede haber ocupado
/// ese nombre. Si el renombrado falla porque el destino ya existe, se elige el siguiente
/// nombre libre y se vuelve a intentar, hasta [`INTENTOS_MAXIMOS`] veces.
///
/// # Parámetros
/// - `temporal`: la carpeta del envío ya escrita, con nombre provisional.
/// - `carpeta_de_los_envios`: donde se deja.
/// - `base`: el nombre sin desempatar, de [`nombre_de_la_carpeta`].
///
/// # Devuelve
/// La carpeta definitiva del envío.
///
/// # Errores
/// [`AppError::Escritura`] si el renombrado falla por otro motivo, o si todos los intentos
/// encuentran el destino ocupado.
pub(crate) fn mover_a_la_primera_carpeta_libre(
    temporal: &Path,
    carpeta_de_los_envios: &Path,
    base: &str,
) -> AppResult<PathBuf> {
    mover_a_la_primera_carpeta_libre_con(
        temporal,
        carpeta_de_los_envios,
        base,
        |origen, destino| std::fs::rename(origen, destino),
    )
}

/// Lo mismo que [`mover_a_la_primera_carpeta_libre`], con el renombrado recibido desde fuera
/// para poder probar el choque con otro envío sin depender de la suerte.
///
/// # Parámetros
/// - `mover`: renombra una carpeta; en producción, `std::fs::rename`.
///
/// # Errores
/// Los de [`mover_a_la_primera_carpeta_libre`].
pub(crate) fn mover_a_la_primera_carpeta_libre_con(
    temporal: &Path,
    carpeta_de_los_envios: &Path,
    base: &str,
    mover: impl Fn(&Path, &Path) -> std::io::Result<()>,
) -> AppResult<PathBuf> {
    for _ in 1..INTENTOS_MAXIMOS {
        let destino = primera_carpeta_libre(carpeta_de_los_envios, base);
        match mover(temporal, &destino) {
            Ok(()) => return Ok(destino),
            Err(error) if el_destino_ya_existe(&error) => continue,
            Err(error) => return Err(AppError::escritura(&destino, error)),
        }
    }
    let destino = primera_carpeta_libre(carpeta_de_los_envios, base);
    mover(temporal, &destino).map_err(|error| AppError::escritura(&destino, error))?;
    Ok(destino)
}

/// Dice si un renombrado falló porque el destino ya existe. Windows lo dice con «ya existe», y
/// Linux, con «la carpeta no está vacía» cuando el destino es una carpeta con contenido.
fn el_destino_ya_existe(error: &std::io::Error) -> bool {
    matches!(
        error.kind(),
        std::io::ErrorKind::AlreadyExists | std::io::ErrorKind::DirectoryNotEmpty
    )
}

/// El historial de encargos del proyecto, reutilizando el que ya exista en otro idioma.
///
/// # Parámetros
/// - `raiz`: la carpeta de trabajo.
/// - `idioma`: el de la interfaz.
pub(crate) fn ruta_del_historial(raiz: &Path, idioma: Idioma) -> PathBuf {
    CarpetaParaPersonas::en(raiz, idioma).ruta_de(Texto::NombreDelHistorialDeEncargos)
}

/// Pone al día el léame de la carpeta visible. Un fallo se registra y no impide el envío: el
/// léame solo explica la carpeta.
pub(crate) fn actualizar_el_leeme(raiz: &Path, idioma: Idioma) {
    let carpeta = CarpetaParaPersonas::en(raiz, idioma);
    if let Err(error) = carpeta_de_trabajo::leeme::actualizar(&carpeta) {
        crate::error::registrar(&error, "escribir el léame de la carpeta de trabajo");
    }
}

/// Dice si un nombre es el de las instrucciones de un envío, en cualquier idioma o con el
/// nombre de las versiones anteriores.
pub(crate) fn es_archivo_de_instrucciones(nombre: &str) -> bool {
    nombre == INSTRUCCIONES_ANTIGUAS
        || carpeta_de_trabajo::nombres_en_todos_los_idiomas(Texto::NombreDeLasInstruccionesDelEnvio)
            .any(|propio| propio == nombre)
}

/// Dice si un nombre es el de los datos de un envío, en cualquier idioma o con el nombre de
/// las versiones anteriores.
pub(crate) fn es_archivo_de_datos(nombre: &str) -> bool {
    nombre == DATOS_ANTIGUOS
        || carpeta_de_trabajo::nombres_en_todos_los_idiomas(Texto::NombreDeLosDatosDelEnvio)
            .any(|propio| propio == nombre)
}

/// Las carpetas donde puede haber envíos: las de envíos de la carpeta visible, con su nombre en
/// cualquier idioma, y la de los expedientes de las versiones anteriores.
fn carpetas_con_envios(raiz: &Path) -> Vec<PathBuf> {
    let mut carpetas: Vec<PathBuf> =
        carpeta_de_trabajo::rutas_existentes(raiz, Texto::CarpetaTrabajoConAgentes)
            .iter()
            .flat_map(|visible| {
                carpeta_de_trabajo::rutas_existentes(visible, Texto::CarpetaDeLosEnvios)
            })
            .collect();
    carpetas.push(raiz.join(RUTA_DE_LOS_EXPEDIENTES_ANTIGUOS));
    carpetas
}

/// Dice si `carpeta` es la de un envío del proyecto: cuelga directamente de una de las
/// carpetas de [`carpetas_con_envios`].
///
/// # Parámetros
/// - `raiz`: la carpeta de trabajo.
/// - `carpeta`: la carpeta que se comprueba, ya resuelta.
///
/// # Errores
/// Devuelve un error si la carpeta del envío no se puede resolver.
pub(crate) fn es_carpeta_de_un_envio(raiz: &Path, carpeta: &Path) -> AppResult<bool> {
    let carpeta = carpeta
        .canonicalize()
        .map_err(|error| AppError::lectura(carpeta, error))?;
    let Some(padre) = carpeta.parent() else {
        return Ok(false);
    };
    Ok(carpetas_con_envios(raiz)
        .iter()
        .filter_map(|posible| posible.canonicalize().ok())
        .any(|posible| posible == padre))
}

/// Los archivos de datos de todos los envíos del proyecto, nuevos y antiguos.
///
/// Las carpetas cuyo nombre empieza por punto se saltan: son las temporales de un envío que se
/// está preparando.
///
/// # Errores
/// Devuelve un error si una carpeta de envíos existe y no se puede listar.
pub(crate) fn archivos_de_datos_existentes(raiz: &Path) -> AppResult<Vec<PathBuf>> {
    let mut archivos = Vec::new();
    for carpeta_de_envios in carpetas_con_envios(raiz) {
        if !carpeta_de_envios.is_dir() {
            continue;
        }
        let entradas = std::fs::read_dir(&carpeta_de_envios)
            .map_err(|error| AppError::lectura(&carpeta_de_envios, error))?;
        for entrada in entradas.flatten() {
            let oculta = entrada.file_name().to_string_lossy().starts_with('.');
            if oculta || !entrada.file_type().is_ok_and(|tipo| tipo.is_dir()) {
                continue;
            }
            let Ok(contenido) = std::fs::read_dir(entrada.path()) else {
                continue;
            };
            archivos.extend(
                contenido
                    .flatten()
                    .filter(|archivo| {
                        archivo
                            .file_name()
                            .to_str()
                            .is_some_and(es_archivo_de_datos)
                    })
                    .map(|archivo| archivo.path()),
            );
        }
    }
    Ok(archivos)
}
