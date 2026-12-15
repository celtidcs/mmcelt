//! Orquestación desacoplada del envío de contexto y encargos a agentes de IA.
//!
//! Este módulo aísla la preparación, confirmación y atención del ciclo de vida del envío
//! a agentes de IA, liberando a `AplicacionMapaMental` de la lógica de negocio y
//! manteniendo interfaces explícitas y comprobables sin dependencias monolíticas.

use std::path::{Path, PathBuf};

use crate::aplicacion::ServiciosAplicacion;
use crate::conectores::{estado_de_la_conexion, Agente, EstadoDeLaConexion};
use crate::envio_agente::{EstadoEnvio, SolicitudEnvio, TrabajoEnvio};
use crate::error::{AppError, AppResult, MotivoCarpetaInvalida};
use crate::model::Proyecto;
use crate::sesiones_agentes::{BorradorSesion, ConfirmacionSesion};
use crate::textos::Idioma;
use crate::ui::dialogos;
use crate::ui::estado_agentes::EstadoAgentes;
use crate::ui::proyecto_ia_modal::EstadoEditorProyectoIa;
use crate::ui::sesion_agente_modal::{self, EditorSesionAgente};

/// Prepara en memoria la vista previa de una sesión con un agente de IA sin abrir procesos externos,
/// leyendo del disco en el momento.
///
/// La aplicación lo reparte entre [`pedir_preparacion`], la lectura en otro hilo y
/// [`abrir_la_sesion`].
#[cfg(test)]
pub(crate) fn preparar_envio(
    agentes: &mut EstadoAgentes,
    agente: &Agente,
    proyecto: &Proyecto,
    idioma_defecto: Idioma,
    es_solo_lectura_por_raiz: bool,
    editor_ia: Option<&EstadoEditorProyectoIa>,
) -> AppResult<()> {
    comprobar_antes_de_preparar(agentes, agente, es_solo_lectura_por_raiz)?;
    let peticion = peticion_de_preparacion(agentes, agente, idioma_defecto, editor_ia);
    let lectura = crate::preparacion_del_envio::leer_para_el_envio(&peticion)?;
    let _ = abrir_la_sesion(agentes, lectura, proyecto, editor_ia);
    Ok(())
}

/// Pide preparar la sesión con un agente sin esperar: lo que hay que leer del disco lo lee otro
/// hilo, y la ventana de la sesión se abre al recogerlo ([`abrir_la_sesion`]).
///
/// # Devuelve
/// `false` si ya había otra preparación en curso.
///
/// # Errores
/// Si el mapa activo se encuentra en la raíz de un volumen, o si el agente está vinculado a otra
/// carpeta, o si no dispone de CLI ni conexión MCP, el error específico correspondiente.
pub(crate) fn pedir_preparacion(
    agentes: &mut EstadoAgentes,
    agente: &Agente,
    idioma_defecto: Idioma,
    es_solo_lectura_por_raiz: bool,
    editor_ia: Option<&EstadoEditorProyectoIa>,
) -> AppResult<bool> {
    comprobar_antes_de_preparar(agentes, agente, es_solo_lectura_por_raiz)?;
    let peticion = peticion_de_preparacion(agentes, agente, idioma_defecto, editor_ia);
    Ok(agentes.preparacion.solicitar(peticion))
}

/// Lo que se pide leer para preparar la sesión con `agente`.
fn peticion_de_preparacion(
    agentes: &EstadoAgentes,
    agente: &Agente,
    idioma_defecto: Idioma,
    editor_ia: Option<&EstadoEditorProyectoIa>,
) -> crate::preparacion_del_envio::PeticionDePreparacion {
    crate::preparacion_del_envio::PeticionDePreparacion {
        agente: agente.clone(),
        espacio: agentes.espacio_de_trabajo.clone(),
        carpeta_por_defecto: agentes.carpeta_por_defecto.clone(),
        raiz_del_editor: editor_ia.map(|editor| editor.raiz_proyecto.clone()),
        idioma_defecto,
    }
}

/// Lo que se comprueba en memoria antes de leer nada: el mapa no está en la raíz de un volumen,
/// el agente no está vinculado a otra carpeta y tiene consola o conexión MCP.
fn comprobar_antes_de_preparar(
    agentes: &EstadoAgentes,
    agente: &Agente,
    es_solo_lectura_por_raiz: bool,
) -> AppResult<()> {
    if es_solo_lectura_por_raiz {
        return Err(AppError::CarpetaProyectoInvalida {
            ruta: agentes.espacio_de_trabajo.clone(),
            motivo: MotivoCarpetaInvalida::MapaEnRaizDebeTrasladarse,
        });
    }
    let motivo = match estado_de_la_conexion(agente, &agentes.espacio_de_trabajo) {
        EstadoDeLaConexion::ConectadoAOtraCarpeta => {
            Some(MotivoCarpetaInvalida::AgenteRegistradoParaOtraCarpeta)
        }
        EstadoDeLaConexion::RegistradoPorOtraCopia => {
            Some(MotivoCarpetaInvalida::AgenteRegistradoPorOtraCopia)
        }
        EstadoDeLaConexion::Conectado | EstadoDeLaConexion::SinConectar => None,
    };
    if let Some(motivo) = motivo {
        return Err(AppError::CarpetaProyectoInvalida {
            ruta: agentes.espacio_de_trabajo.clone(),
            motivo,
        });
    }
    crate::envio_agente::exigir_consola_o_mcp(agente.cli.is_some(), agente.conectado)
}

/// Abre la ventana de la sesión con lo leído del disco y el mapa de ahora.
///
/// # Devuelve
/// `Err` con el agente si la lectura daba por buenas las reglas del editor de instrucciones y
/// ese editor ya no tiene abierto el proyecto: hay que volver a leer.
pub(crate) fn abrir_la_sesion(
    agentes: &mut EstadoAgentes,
    lectura: crate::preparacion_del_envio::LecturaDelEnvio,
    proyecto: &Proyecto,
    editor_ia: Option<&EstadoEditorProyectoIa>,
) -> Result<(), Box<Agente>> {
    let crate::preparacion_del_envio::LecturaDelEnvio {
        agente,
        contexto,
        ejecutable_confirmado,
        leido,
    } = lectura;
    let (reglas_originales, encargo_original, idioma_documento, fuentes_nativas) = match leido {
        Some(leido) => {
            let encargo_memoria = agentes.encargo_preparado_para(contexto.raiz());
            let encargo = if !encargo_memoria.is_empty() {
                encargo_memoria
            } else {
                leido.encargo
            };
            (leido.reglas, encargo, leido.idioma, leido.fuentes)
        }
        None => match editor_ia.filter(|ed| ed.raiz_proyecto == *contexto.raiz()) {
            Some(ed) => (
                ed.reglas.clone(),
                ed.encargo.clone(),
                ed.idioma_documento,
                ed.fuentes.clone(),
            ),
            None => return Err(Box::new(agente)),
        },
    };
    let borrador = BorradorSesion {
        agente: agente.id,
        contrato_mmcelt: crate::ai_export::contrato_mmcelt_para_agente(idioma_documento)
            + &crate::envio_agente::contrato_de_los_encargos_siguientes(
                agente.id,
                contexto.raiz(),
                idioma_documento,
            ),
        reglas_proyecto: reglas_originales.clone(),
        contexto_mapa: crate::ai_export::exportar_contexto_mapa_para_agente(
            proyecto,
            idioma_documento,
        ),
        encargo: encargo_original.clone(),
        fuentes_nativas,
        cabeceras: crate::textos::cabeceras_del_encargo(idioma_documento),
    };
    agentes.editor_sesion = Some(EditorSesionAgente {
        agente: agente.clone(),
        borrador,
        contexto,
        revision_mapa: proyecto.revision(),
        idioma_documento,
        ejecutable_confirmado,
        reglas_originales,
        vista_previa: None,
    });
    Ok(())
}

/// Descarta una vista previa no confirmada sin crear expediente ni alterar el mapa.
pub(crate) fn cancelar_envio(agentes: &mut EstadoAgentes) {
    if agentes.envio != EstadoEnvio::Preparando {
        agentes.editor_sesion = None;
        agentes.envio = EstadoEnvio::Inactivo;
    }
}

/// Copia la intención ya revisada en el modal sin exponer el estado gráfico al caso de uso.
pub(crate) fn solicitud_de_envio(
    agentes: &EstadoAgentes,
    revision_actual_mapa: crate::model::RevisionProyecto,
) -> AppResult<Option<SolicitudEnvio>> {
    let Some(editor) = agentes.editor_sesion.as_ref() else {
        return Ok(None);
    };
    let prompt = sesion_agente_modal::componer_vista_previa(&editor.borrador)?;
    let confirmacion = ConfirmacionSesion::nueva(
        prompt,
        editor.revision_mapa,
        &editor.reglas_originales,
        &editor.borrador.encargo,
        &editor.borrador.fuentes_nativas,
    );
    // Las reglas y las fuentes del disco las vuelve a comprobar el hilo del envío.
    confirmacion.validar_el_mapa_y_el_encargo(revision_actual_mapa, &editor.borrador.encargo)?;
    Ok(Some(SolicitudEnvio {
        contexto: editor.contexto.clone(),
        confirmacion,
        ejecutable: editor.ejecutable_confirmado.clone(),
        conectado_por_mcp: editor.agente.conectado,
    }))
}

/// Conserva la ruta actual del mapa o solicita mediante diálogo dónde guardar un mapa nuevo.
pub(crate) fn elegir_ruta_para_envio(
    ruta_actual: Option<&Path>,
    carpeta_sugerida: Option<&Path>,
    titulo_proyecto: &str,
    idioma: Idioma,
) -> Option<PathBuf> {
    if let Some(ruta) = ruta_actual {
        return Some(ruta.to_path_buf());
    }
    let nombre = format!("{titulo_proyecto}.mmcelt");
    dialogos::pedir_archivo_para_guardar(&nombre, carpeta_sugerida, idioma)
}

/// Empaqueta el mapa y la solicitud confirmada en una estructura para el hilo de trabajo.
pub(crate) fn construir_trabajo_de_envio(
    proyecto: &Proyecto,
    idioma: Idioma,
    solicitud: SolicitudEnvio,
    ruta_mapa: PathBuf,
) -> TrabajoEnvio {
    TrabajoEnvio {
        solicitud,
        proyecto: proyecto.clone(),
        ruta_mapa,
        idioma,
    }
}

/// Idioma en que el agente recibe el envío: el `_AI.md`, el expediente y la orden de la consola.
///
/// Es el idioma del documento de la sesión que la persona revisó, el mismo del contrato y de
/// las cabeceras de su vista previa. Sin sesión preparada, el de la interfaz.
pub(crate) fn idioma_del_envio(agentes: &EstadoAgentes, idioma_de_la_interfaz: Idioma) -> Idioma {
    agentes
        .editor_sesion
        .as_ref()
        .map_or(idioma_de_la_interfaz, |editor| editor.idioma_documento)
}

/// Confirma el borrador, solicita la tarea al trabajador en segundo plano y pasa a fase `Preparando`.
///
/// `idioma` es el de la interfaz: en él sale el diálogo de guardar. Lo que recibe el agente va
/// en el idioma del documento ([`idioma_del_envio`]).
///
/// Devuelve `false` si el envío ya está en curso, si no hay borrador o si el usuario canceló el diálogo de guardado.
pub(crate) fn iniciar_envio_confirmado(
    agentes: &mut EstadoAgentes,
    proyecto: &Proyecto,
    ruta_actual: Option<&Path>,
    carpeta_sugerida: Option<&Path>,
    idioma: Idioma,
    ctx: &egui::Context,
) -> AppResult<bool> {
    if agentes.envio == EstadoEnvio::Preparando {
        return Ok(false);
    }
    let Some(solicitud) = solicitud_de_envio(agentes, proyecto.revision())? else {
        return Ok(false);
    };
    let Some(ruta_mapa) =
        elegir_ruta_para_envio(ruta_actual, carpeta_sugerida, &proyecto.title, idioma)
    else {
        return Ok(false);
    };
    let idioma_para_el_agente = idioma_del_envio(agentes, idioma);
    let al_terminar = crate::sesiones_agentes::historial_de_encargos::cerrar_la_sesion_al_terminar(
        solicitud.contexto.clone(),
        solicitud.confirmacion.prompt.agente(),
        idioma_para_el_agente,
    );
    let trabajo = construir_trabajo_de_envio(proyecto, idioma_para_el_agente, solicitud, ruta_mapa);
    if !agentes.trabajador.solicitar(trabajo) {
        return Ok(false);
    }
    agentes.envio = EstadoEnvio::Preparando;
    // Desde aquí el mapa es del agente hasta que diga que ha terminado. Cuando lo diga, su
    // expediente se da por terminado.
    agentes
        .bloqueo
        .bloquear(proyecto, &agentes.espacio_de_trabajo, Some(al_terminar));
    ctx.request_repaint();
    Ok(true)
}

/// Lo que el envío dejó guardado en disco antes de lanzar al agente.
pub(crate) struct GuardadoDelEnvio {
    /// Archivo en el que se guardó el mapa.
    pub ruta: PathBuf,
    /// Huella del archivo escrito, si se pudo calcular.
    pub huella: Option<u64>,
    /// Qué contenía el mapa cuando se escribió: lo editado después sigue pendiente.
    pub instantanea: crate::envio_agente::InstantaneaGuardada,
}

/// Resultado clasificado de la atención a eventos del trabajador de envío.
pub(crate) enum ReaccionEnvioSegundoPlano {
    /// No había trabajos terminados pendientes en la cola del trabajador.
    Ninguna,
    /// El proceso concluyó con éxito y la vigilancia del mapa quedó iniciada.
    Exito {
        /// Ruta y huella si el mapa tuvo que ser guardado durante la preparación.
        mapa_guardado: Option<GuardadoDelEnvio>,
        /// Indica si la vigilancia se activó por primera vez para este mapa.
        iniciada: bool,
        /// Lo que hay que decir sobre cómo llegó el encargo, si no fue en una consola nueva.
        aviso: Option<crate::textos::Texto>,
    },
    /// Ocurrió un fallo al ejecutar o al iniciar la vigilancia posterior.
    Fallo {
        /// Ruta y huella si el mapa se llegó a guardar antes de fallar.
        mapa_guardado: Option<GuardadoDelEnvio>,
        error: AppError,
    },
}

/// Aplica en la capa de agentes el resultado que dejó listo el hilo auxiliar de envío.
pub(crate) fn atender_envio_en_segundo_plano(
    agentes: &mut EstadoAgentes,
    persistencia: &mut crate::ui::estado_persistencia::EstadoPersistencia,
    ctx: &egui::Context,
) -> ReaccionEnvioSegundoPlano {
    let Some(trabajo) = agentes.trabajador.intentar_recibir() else {
        return ReaccionEnvioSegundoPlano::Ninguna;
    };
    let mapa_guardado = if trabajo.mapa_guardado {
        Some(GuardadoDelEnvio {
            ruta: trabajo.ruta_mapa,
            huella: trabajo.huella_guardada,
            instantanea: trabajo.instantanea,
        })
    } else {
        None
    };
    match trabajo.resultado {
        Ok(lanzamiento) => {
            let aviso = crate::envio_agente::aviso_del_lanzamiento(&lanzamiento);
            // El envío pudo guardar el mapa en una ruta nueva (un mapa sin archivo pide nombre).
            // La vigilancia mira `ruta_actual`: tiene que apuntar ya a esa ruta, o vigilaría la
            // anterior, o nada, y los cambios del agente no llegarían a la pantalla.
            if let Some(guardado) = &mapa_guardado {
                persistencia.ruta_actual = Some(guardado.ruta.clone());
            }
            let huella_propia = mapa_guardado.as_ref().and_then(|guardado| guardado.huella);
            match crate::vigilancia_mapa::iniciar_vigilancia(persistencia, ctx, huella_propia) {
                Ok(iniciada) => {
                    agentes.envio = EstadoEnvio::Preparado;
                    agentes.editor_sesion = None;
                    ReaccionEnvioSegundoPlano::Exito {
                        mapa_guardado,
                        iniciada,
                        aviso,
                    }
                }
                Err(error) => {
                    agentes.envio = EstadoEnvio::Fallido;
                    agentes.bloqueo.desbloquear();
                    ReaccionEnvioSegundoPlano::Fallo {
                        mapa_guardado,
                        error,
                    }
                }
            }
        }
        Err(error) => {
            agentes.envio = EstadoEnvio::Fallido;
            agentes.bloqueo.desbloquear();
            ReaccionEnvioSegundoPlano::Fallo {
                mapa_guardado,
                error,
            }
        }
    }
}

/// Resultado clasificado de la exportación de Markdown para IA solicitada por la persona.
pub(crate) enum ResultadoExportacionMarkdown {
    /// El mapa activo está en la raíz de un volumen (modo solo lectura por seguridad).
    SoloLecturaPorRaiz,
    /// El diálogo de selección de archivo fue cancelado por el usuario.
    Cancelado,
    /// El archivo Markdown se exportó satisfactoriamente a la ruta indicada.
    Exito(PathBuf),
    /// Ocurrió un error de entrada/salida o serialización durante la exportación.
    Fallo(AppError),
}

/// Exporta el mapa mental activo a formato Markdown estructurado para IA.
pub(crate) fn exportar_markdown_para_ia(
    proyecto: &Proyecto,
    es_solo_lectura_por_raiz: bool,
    idioma: Idioma,
    servicios: &ServiciosAplicacion,
) -> ResultadoExportacionMarkdown {
    if es_solo_lectura_por_raiz {
        return ResultadoExportacionMarkdown::SoloLecturaPorRaiz;
    }
    let nombre_propuesto = crate::model::nombre_del_documento_para_ia(&proyecto.title);
    let Some(ruta) = dialogos::pedir_archivo_para_exportar(&nombre_propuesto, idioma) else {
        return ResultadoExportacionMarkdown::Cancelado;
    };
    match servicios.exportar(proyecto, &ruta, idioma) {
        Ok(()) => ResultadoExportacionMarkdown::Exito(ruta),
        Err(e) => ResultadoExportacionMarkdown::Fallo(e),
    }
}

/// Adaptador de persistencia para flujos de envío con ejecutor inyectado en pruebas.
#[cfg(test)]
#[allow(clippy::type_complexity)]
pub(crate) struct PersistenciaEnvioAplicacion<'a> {
    guardar_fn: Box<dyn FnMut() -> Option<PathBuf> + 'a>,
    exportar_fn: Box<dyn FnMut(&Path) -> AppResult<()> + 'a>,
}

#[cfg(test)]
impl<'a> PersistenciaEnvioAplicacion<'a> {
    /// Construye un nuevo adaptador vinculando las operaciones de guardado y exportación.
    pub(crate) fn nuevo<G, E>(guardar: G, exportar: E) -> Self
    where
        G: FnMut() -> Option<PathBuf> + 'a,
        E: FnMut(&Path) -> AppResult<()> + 'a,
    {
        Self {
            guardar_fn: Box::new(guardar),
            exportar_fn: Box::new(exportar),
        }
    }
}

#[cfg(test)]
impl crate::envio_agente::PersistenciaEnvio for PersistenciaEnvioAplicacion<'_> {
    fn guardar(&mut self) -> AppResult<crate::envio_agente::ResultadoPreparacion> {
        let Some(ruta_mapa) = (self.guardar_fn)() else {
            return Err(AppError::lectura(
                "mapa de la sesión",
                std::io::Error::new(std::io::ErrorKind::Interrupted, "guardado cancelado"),
            ));
        };
        Ok(crate::envio_agente::ResultadoPreparacion::Preparado { ruta_mapa })
    }

    fn exportar(&mut self, ruta_mapa: &Path) -> AppResult<()> {
        let ruta_markdown = crate::model::ruta_del_documento_para_ia(ruta_mapa);
        (self.exportar_fn)(&ruta_markdown)
    }
}

/// Ejecuta la confirmación del envío con un ejecutor inyectado y activa la vigilancia.
#[cfg(test)]
pub(crate) fn iniciar_envio_confirmado_con<E, P>(
    agentes: &mut EstadoAgentes,
    persistencia: &mut crate::ui::estado_persistencia::EstadoPersistencia,
    revision_mapa: crate::model::RevisionProyecto,
    ctx: &egui::Context,
    ejecutor: &E,
    persistencia_envio: &mut P,
) -> AppResult<bool>
where
    E: crate::lanzador_agentes::EjecutorDeConsola,
    P: crate::envio_agente::PersistenciaEnvio,
{
    let Some(solicitud) = solicitud_de_envio(agentes, revision_mapa)? else {
        return Ok(false);
    };
    crate::envio_agente::comprobar_las_instrucciones(&solicitud)?;
    {
        let lanzador = crate::envio_agente::LanzadorConEjecutor::nuevo(
            ejecutor,
            crate::textos::Idioma::Espanol,
        );
        let sesiones = crate::envio_agente::RepositorioSesionesLocal;
        crate::envio_agente::EnvioAAgente::nuevo(&lanzador, persistencia_envio, &sesiones)
            .ejecutar(solicitud)?;
    }
    crate::vigilancia_mapa::iniciar_vigilancia(persistencia, ctx, None)?;
    agentes.editor_sesion = None;
    Ok(true)
}
