//! Contrato neutral con el que cualquier agente devuelve un mapa a MMCelt.

use crate::error::{registrar, AppError, AppResult, MotivoCarpetaInvalida, OperacionDeFormato};
use crate::proyecto_trabajo::{ContextoProyecto, IdProyecto};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// Ruta del recibo de entrega dentro de la carpeta del proyecto.
///
/// Es parte del contrato: el servidor MCP lo escribe aquí y la aplicación lo lee aquí para saber
/// que el agente ha terminado. Las dos partes usan esta misma constante.
pub(crate) const RUTA_DEL_RECIBO: &str =
    crate::proyecto_trabajo::carpeta_de_control!("devolucion.json");

/// Clase de cambio que un agente declara haber realizado sobre el mapa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OperacionDevolucion {
    /// El agente creó un mapa nuevo.
    Generado,
    /// El agente actualizó un mapa existente.
    Modificado,
}

/// Recibo durable e independiente del proveedor que identifica una devolución.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReciboDevolucion {
    /// Identificador único de esta entrega concreta.
    pub id_entrega: Uuid,
    /// Proyecto al que afirma pertenecer el resultado.
    pub project_id: IdProyecto,
    /// Raíz canónica utilizada por el agente.
    pub base_path: PathBuf,
    /// Mapa devuelto, siempre relativo a `base_path`.
    pub map_path: PathBuf,
    /// Nombre legible del modelo o aplicación remitente.
    pub modelo: String,
    /// Si el mapa fue creado o modificado.
    pub operacion: OperacionDevolucion,
    /// El agente declara que con esta entrega termina su trabajo. Mientras no llega una entrega
    /// así, la aplicación mantiene el mapa bloqueado a la edición. Los recibos anteriores a este
    /// campo se leen como `false`.
    #[serde(default)]
    pub trabajo_terminado: bool,
}

impl ReciboDevolucion {
    /// Construye un recibo bien formado sin establecer diferencias entre proveedores.
    ///
    /// # Errores
    ///
    /// Devuelve un error si la ruta del mapa es absoluta, está vacía, no termina en
    /// `.mmcelt` o el nombre del modelo no contiene texto.
    pub fn nuevo(
        contexto: &ContextoProyecto,
        map_path: impl Into<PathBuf>,
        modelo: impl Into<String>,
        operacion: OperacionDevolucion,
    ) -> AppResult<Self> {
        let recibo = Self {
            id_entrega: Uuid::new_v4(),
            project_id: contexto.id(),
            base_path: contexto.raiz().to_path_buf(),
            map_path: map_path.into(),
            modelo: modelo.into(),
            operacion,
            trabajo_terminado: false,
        };
        recibo.validar_formato()?;
        Ok(recibo)
    }

    /// Comprueba la coherencia del recibo con el proyecto y resuelve el mapa al que se refiere.
    ///
    /// Es una defensa en profundidad antes de conservar la trazabilidad. Un resultado correcto
    /// no concede permiso para escribir, no confirma que el contenido del mapa sea válido y no
    /// provoca su recarga: esas decisiones pertenecen a las fronteras de escritura y vigilancia.
    ///
    /// # Errores
    ///
    /// Rechaza recibos incompletos, una identidad que no sea la del proyecto activo, una raíz
    /// distinta de la configurada y cualquier ruta que pueda salir de esa raíz.
    pub fn validar(&self, contexto: &ContextoProyecto) -> AppResult<PathBuf> {
        self.validar_formato()?;
        contexto.comprobar_id(self.project_id)?;
        let base =
            self.base_path
                .canonicalize()
                .map_err(|_| AppError::CarpetaProyectoInvalida {
                    ruta: self.base_path.clone(),
                    motivo: MotivoCarpetaInvalida::CarpetaAgenteNoExiste,
                })?;
        if base != contexto.raiz() {
            return Err(AppError::RutaFueraDelProyecto);
        }
        contexto.resolver_relativa(&self.map_path)
    }

    /// Comprueba los campos que no dependen del proyecto activo.
    fn validar_formato(&self) -> AppResult<()> {
        let extension_valida = self
            .map_path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("mmcelt"));
        if self.modelo.trim().is_empty()
            || self.map_path == Path::new("")
            || self.map_path.is_absolute()
            || !extension_valida
        {
            return Err(AppError::CarpetaProyectoInvalida {
                ruta: self.base_path.clone(),
                motivo: MotivoCarpetaInvalida::ReciboAgenteIncompleto,
            });
        }
        Ok(())
    }
}

/// Contexto con el que se registran los fallos al leer el recibo.
pub(crate) const CONTEXTO_DEL_RECIBO: &str = "Lectura del recibo de entrega del agente";

/// Dónde se registra que el recibo no se pudo leer. `'a` es lo que vive quien registra.
pub(crate) type RegistroDelRecibo<'a> = dyn Fn(&AppError) + 'a;

/// Registra en `mmcelt-errores.log` que el recibo no se pudo leer.
pub(crate) fn registrar_fallo_del_recibo(error: &AppError) {
    registrar(error, CONTEXTO_DEL_RECIBO);
}

/// Lee el recibo de entrega del proyecto, si hay uno legible.
///
/// Un recibo que no se puede leer o que no es un JSON válido se registra en
/// `mmcelt-errores.log`, porque deja el mapa bloqueado hasta que el agente lo reescriba o la
/// persona recupere el control. Que todavía no exista es lo normal y no se registra.
pub(crate) fn leer_recibo(raiz: &Path) -> Option<ReciboDevolucion> {
    leer_recibo_sin_repetir(raiz, &mut None, &registrar_fallo_del_recibo)
}

/// Lee el recibo como [`leer_recibo`], pero registra cada recibo dañado una sola vez.
///
/// Mientras el mapa está bloqueado, el recibo se lee cada pocos segundos: un recibo dañado
/// que siguiera igual llenaría el registro con la misma línea. Solo se registra cuando el
/// contenido dañado es distinto del último que se registró. Un recibo bueno, o que ya no
/// esté, olvida esa huella: si después vuelve a dañarse, aunque sea igual, se registra otra vez.
///
/// # Parámetros
/// - `raiz`: carpeta del proyecto, donde el agente deja su recibo.
/// - `ya_registrado`: huella del último recibo dañado que se registró; se pone al día.
/// - `registrar_fallo`: dónde se registra el fallo.
pub(crate) fn leer_recibo_sin_repetir(
    raiz: &Path,
    ya_registrado: &mut Option<u64>,
    registrar_fallo: &RegistroDelRecibo<'_>,
) -> Option<ReciboDevolucion> {
    let ruta = raiz.join(RUTA_DEL_RECIBO);
    let (resultado, huella) = match leer_datos_del_recibo(&ruta) {
        Ok(None) => {
            *ya_registrado = None;
            return None;
        }
        Ok(Some(datos)) => {
            let huella = crate::vigilante::calcular_huella_bytes(&datos);
            (interpretar_recibo(ruta, &datos), huella)
        }
        // Un archivo que no se puede leer no tiene contenido: lo que se repite es el fallo.
        Err(error) => {
            let huella = crate::vigilante::calcular_huella_bytes(error.to_string().as_bytes());
            (Err(error), huella)
        }
    };
    match resultado {
        Ok(recibo) => {
            *ya_registrado = None;
            Some(recibo)
        }
        Err(error) => {
            if *ya_registrado != Some(huella) {
                *ya_registrado = Some(huella);
                registrar_fallo(&error);
            }
            None
        }
    }
}

/// Lee el recibo de entrega del proyecto sin registrar nada.
///
/// # Devuelve
/// `Ok(None)` si todavía no hay recibo, y `Ok(Some(recibo))` si hay uno válido.
///
/// # Errores
/// [`AppError::Lectura`] si el archivo existe pero no se puede leer, y [`AppError::Formato`] si
/// no es un recibo en JSON válido.
#[cfg(test)]
pub(crate) fn consultar_recibo(raiz: &Path) -> Result<Option<ReciboDevolucion>, AppError> {
    let ruta = raiz.join(RUTA_DEL_RECIBO);
    match leer_datos_del_recibo(&ruta)? {
        Some(datos) => interpretar_recibo(ruta, &datos).map(Some),
        None => Ok(None),
    }
}

/// Lee los bytes del recibo en `ruta`; `Ok(None)` si todavía no existe.
///
/// # Errores
/// [`AppError::Lectura`] si el archivo existe pero no se puede leer.
fn leer_datos_del_recibo(ruta: &Path) -> Result<Option<Vec<u8>>, AppError> {
    match std::fs::read(ruta) {
        Ok(datos) => Ok(Some(datos)),
        Err(origen) if origen.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(origen) => Err(AppError::Lectura {
            ruta: ruta.to_path_buf(),
            origen,
        }),
    }
}

/// Interpreta los bytes `datos` del recibo leído en `ruta`.
///
/// # Errores
/// [`AppError::Formato`] si no es un recibo en JSON válido.
fn interpretar_recibo(ruta: PathBuf, datos: &[u8]) -> Result<ReciboDevolucion, AppError> {
    serde_json::from_slice(datos)
        .map_err(|origen| AppError::formato(OperacionDeFormato::LeerReciboDevolucion(ruta), origen))
}
