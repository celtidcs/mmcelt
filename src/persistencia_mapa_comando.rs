//! Ciclo de persistencia del mapa activo.
//!
//! Este módulo concentra las decisiones de autoguardado, recuperación y registro de guardados
//! sobre estado e inputs explícitos. No conoce `AplicacionMapaMental` ni dibuja diálogos: la capa
//! de presentación traduce sus resultados a avisos, modales y cambios visibles.

use crate::autoguardado::Recuperacion;
use crate::error::{AppError, AppResult};
use crate::model::Proyecto;
use crate::ui::estado_persistencia::EstadoPersistencia;
use std::path::{Path, PathBuf};

/// Resultado semántico de una comprobación periódica de autoguardado.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ResultadoAutoguardado {
    /// No tocaba comprobar, el contenido no había cambiado o el trabajador estaba ocupado.
    SinCambios,
    /// Se pidió al trabajador una copia nueva; su resultado llega con los guardados.
    Pedida,
}

/// Pide la copia de recuperación cuando vence el intervalo, hay cambios y existe una carpeta
/// de recuperación.
///
/// No la pide mientras haya un guardado o una copia sin recoger: el guardado, al registrarse,
/// descarta la copia, y una copia pedida detrás de él la volvería a dejar con lo mismo que ya
/// está en el archivo. Se pide en la siguiente comprobación, cuando ya se sepa cómo terminó.
pub(crate) fn autoguardar_si_toca(
    estado: &mut EstadoPersistencia,
    proyecto: &Proyecto,
    es_solo_lectura_por_raiz: bool,
) -> ResultadoAutoguardado {
    if es_solo_lectura_por_raiz
        || !estado.autoguardado.toca_comprobar()
        || estado.guardado.hay_trabajo_en_curso()
    {
        return ResultadoAutoguardado::SinCambios;
    }
    let Some(carpeta) = estado.carpeta_datos.clone() else {
        return ResultadoAutoguardado::SinCambios;
    };
    estado.autoguardado.anotar_la_comprobacion();
    if !estado.autoguardado.ha_cambiado_desde_la_copia(proyecto) {
        return ResultadoAutoguardado::SinCambios;
    }
    estado
        .guardado
        .solicitar_copia(proyecto.clone(), carpeta, estado.ruta_actual.clone());
    ResultadoAutoguardado::Pedida
}

/// Extrae la recuperación pendiente para que la presentación decida cómo aplicarla.
pub(crate) fn restaurar_recuperacion(estado: &mut EstadoPersistencia) -> Option<Recuperacion> {
    estado.recuperacion.take()
}

/// Escribe una copia de recuperación del proyecto actual.
pub(crate) fn escribir_copia_de_recuperacion(
    estado: &EstadoPersistencia,
    proyecto: &Proyecto,
) -> AppResult<()> {
    let Some(carpeta) = estado.carpeta_datos.as_deref() else {
        return Err(AppError::escritura(
            "la carpeta de datos del usuario",
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "no se pudo determinar dónde guarda sus datos este usuario",
            ),
        ));
    };

    crate::autoguardado::escribir_recuperacion_en(carpeta, proyecto, estado.ruta_actual.as_deref())
}

/// Borra la copia de recuperación de esta ejecución, si existe.
fn borrar_copia_de_recuperacion(estado: &EstadoPersistencia) {
    if let Some(carpeta) = estado.carpeta_datos.as_deref() {
        if let Err(error) = crate::autoguardado::descartar_recuperacion_en(carpeta) {
            crate::error::registrar(&error, "descartar copia de recuperación obsoleta");
        }
    }
}

/// Descarta la recuperación pendiente tanto en memoria como en disco.
pub(crate) fn descartar_recuperacion(estado: &mut EstadoPersistencia) {
    estado.recuperacion = None;
    borrar_copia_de_recuperacion(estado);
}

/// Registra un guardado y calcula la huella del archivo resultante.
#[cfg(test)]
pub(crate) fn registrar_guardado(
    estado: &mut EstadoPersistencia,
    proyecto: &Proyecto,
    ruta: &Path,
) {
    registrar_guardado_con_huella(
        estado,
        proyecto.revision(),
        ruta,
        crate::proyectos::huella(ruta),
    );
}

/// Registra un guardado cuya huella ya se calculó fuera del hilo gráfico.
///
/// `revision` es la del mapa que se escribió, no necesariamente la que hay en pantalla: lo que
/// se editó después sigue contando como cambio sin guardar.
pub(crate) fn registrar_guardado_con_huella(
    estado: &mut EstadoPersistencia,
    revision: crate::model::RevisionProyecto,
    ruta: &Path,
    huella: Option<u64>,
) {
    estado.ruta_actual = Some(ruta.to_path_buf());
    estado.autoguardado.dar_por_copiado(revision);
    borrar_copia_de_recuperacion(estado);
    estado.recuperacion = None;
    estado.ultima_huella_guardada = huella;
    estado.cambio_externo_pendiente = false;
}

/// Registra que el archivo del mapa se ha movido a `ruta` sin escribirlo.
///
/// No toca la revisión guardada ni la copia de recuperación: el archivo movido es el último
/// guardado, y lo editado después sigue pendiente.
pub(crate) fn registrar_traslado(estado: &mut EstadoPersistencia, ruta: &Path) {
    estado.ruta_actual = Some(ruta.to_path_buf());
    estado.ultima_huella_guardada = crate::proyectos::huella(ruta);
}

/// Indica si el mapa o una edición transitoria difieren del último guardado.
pub(crate) fn tiene_cambios_locales_sin_guardar(
    estado: &EstadoPersistencia,
    proyecto: &Proyecto,
    hay_edicion_activa: bool,
) -> bool {
    estado.ruta_actual.is_none()
        || hay_edicion_activa
        || estado.autoguardado.ha_cambiado_desde_la_copia(proyecto)
}

/// Sugiere la carpeta del archivo actual o, en su defecto, la inferida del mapa.
pub(crate) fn carpeta_sugerida_para_guardar(
    estado: &EstadoPersistencia,
    proyecto: &Proyecto,
) -> Option<PathBuf> {
    estado
        .ruta_actual
        .as_deref()
        .and_then(|ruta| ruta.parent().map(Path::to_path_buf))
        .or_else(|| proyecto.carpeta_proyecto_sugerida())
}
