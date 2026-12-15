//! Orquestación explícita de la vigilancia del mapa abierto.
//!
//! Este módulo separa la reacción a cambios del archivo de la aplicación gráfica. La interfaz
//! seguirá decidiendo cómo presentar cada resultado, mientras este límite conserva la identidad
//! del archivo vigilado, descarta auto-disparos y clasifica las cargas externas.

use crate::carga_en_segundo_plano::ResultadoCargaExterna;
use crate::error::{AppError, AppResult};
use crate::model::Proyecto;
use crate::ui::estado_persistencia::EstadoPersistencia;

/// Decisión ya clasificada que la interfaz debe presentar tras una carga externa.
pub(crate) enum AccionCargaExterna {
    /// El resultado era atrasado, propio o inválido y no requiere ninguna reacción visual.
    Ignorar,
    /// Hay trabajo local sin guardar; se conserva y se avisa del cambio externo pendiente.
    RetenerPorCambiosLocales,
    /// El mapa externo es válido y puede sustituir al actual después de guardar su recuperación.
    Sustituir(Box<Proyecto>),
    /// El archivo cambió y lo que hay no se puede abrir: se registra, se avisa y el mapa abierto
    /// se queda como está. Antes se descartaba sin decir nada.
    Rechazar(AppError),
}

/// Inicia la vigilancia del archivo activo sin conocer la aplicación gráfica completa.
///
/// Devuelve `true` cuando existe un archivo que vigilar y el observador quedó instalado. Si el
/// mapa aún no tiene ruta, no hace nada y devuelve `false`.
///
/// # Parámetros
/// - `huella_de_lo_guardado`: huella de lo que escribió MMCelt, si se conoce. Se toma como
///   propia en lugar de leer el disco, porque el agente pudo escribir ya entre el guardado y
///   este momento, y su escritura no dio ningún aviso: nadie vigilaba aún.
pub(crate) fn iniciar_vigilancia(
    estado: &mut EstadoPersistencia,
    ctx: &egui::Context,
    huella_de_lo_guardado: Option<u64>,
) -> AppResult<bool> {
    let Some(ruta) = estado.ruta_actual.clone() else {
        return Ok(false);
    };
    let vigilante = crate::vigilante::VigilanteArchivo::iniciar(&ruta, ctx.clone())?;
    if let Some(huella) = huella_de_lo_guardado.or_else(|| crate::proyectos::huella(&ruta)) {
        estado.ultima_huella_guardada = Some(huella);
    }
    // Se lee ya una vez: si el archivo no es lo que escribió MMCelt, se recarga sin esperar a
    // un aviso que no llegará.
    estado.cargador_externo.solicitar(ruta);
    estado.vigilante = Some(vigilante);
    Ok(true)
}

/// Detiene el observador y descarta cualquier aviso externo ya retenido.
pub(crate) fn detener_vigilancia(estado: &mut EstadoPersistencia) {
    estado.vigilante = None;
    estado.cambio_externo_pendiente = false;
}

/// Solicita las lecturas notificadas y clasifica todos los resultados ya disponibles.
pub(crate) fn atender_vigilancia(
    estado: &mut EstadoPersistencia,
    hay_cambios_locales: bool,
) -> Vec<AccionCargaExterna> {
    if let Some(vigilante) = &estado.vigilante {
        if vigilante.hay_cambios() {
            estado
                .cargador_externo
                .solicitar(vigilante.ruta().to_path_buf());
        }
    }

    let mut acciones = Vec::new();
    while let Some(resultado) = estado.cargador_externo.intentar_recibir() {
        acciones.push(aplicar_carga_externa(
            estado,
            resultado,
            hay_cambios_locales,
        ));
    }
    acciones
}

/// Descarta resultados obsoletos o propios y convierte una carga válida en una acción cerrada.
pub(crate) fn aplicar_carga_externa(
    estado: &mut EstadoPersistencia,
    resultado: ResultadoCargaExterna,
    hay_cambios_locales: bool,
) -> AccionCargaExterna {
    let sigue_siendo_el_archivo_vigilado = estado
        .vigilante
        .as_ref()
        .is_some_and(|vigilante| vigilante.ruta() == resultado.ruta);
    if !sigue_siendo_el_archivo_vigilado || Some(resultado.huella) == estado.ultima_huella_guardada
    {
        return AccionCargaExterna::Ignorar;
    }
    let nuevo_proyecto = match resultado.proyecto {
        Ok(proyecto) => proyecto,
        Err(error) => {
            if estado.ultima_huella_rechazada == Some(resultado.huella) {
                return AccionCargaExterna::Ignorar;
            }
            estado.ultima_huella_rechazada = Some(resultado.huella);
            return AccionCargaExterna::Rechazar(error);
        }
    };
    estado.ultima_huella_rechazada = None;

    if hay_cambios_locales {
        estado.cambio_externo_pendiente = true;
        return AccionCargaExterna::RetenerPorCambiosLocales;
    }

    estado
        .autoguardado
        .dar_por_copiado(nuevo_proyecto.revision());
    estado.ultima_huella_guardada = Some(resultado.huella);
    estado.cambio_externo_pendiente = false;
    AccionCargaExterna::Sustituir(Box::new(nuevo_proyecto))
}
