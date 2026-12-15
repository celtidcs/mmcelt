//! Adaptadores seguros para convertir una sesión confirmada en una orden de consola.
//!
//! Las órdenes se representan como programa, argumentos y directorio independientes. Este módulo
//! no construye cadenas de shell y nunca coloca el prompt completo en la línea de comandos.

use crate::conectores::{Agente, IdAgente};
use crate::error::MotivoAgenteNoDisponible;
use crate::error::{AppError, AppResult, MotivoCarpetaInvalida};
use crate::proyecto_trabajo::ContextoProyecto;
use crate::sesiones_agentes::SesionPreparada;
use crate::textos::{componer_para_el_agente, Idioma, TextoAgente};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Cómo llega el segundo encargo a la conversación que el agente ya tiene abierta.
#[path = "escucha_del_agente/mod.rs"]
pub(crate) mod escucha;

/// Rasgos portables con los que MMCelt reconoce el mismo archivo antes de abrirlo.
///
/// No es una firma criptográfica. Su finalidad es detectar que el ejecutable visible en la
/// confirmación ha desaparecido o ha sido sustituido durante el recorrido de «Enviar a...».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentidadArchivo {
    /// Tamaño del archivo medido en bytes.
    pub bytes: u64,
    /// Fecha de modificación proporcionada por el sistema de archivos.
    pub modificado: SystemTime,
}

/// Ejecutable concreto aceptado por el usuario para una sesión.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EjecutableConfirmado {
    /// Ruta absoluta y canónica que se muestra completa en la vista previa.
    pub ruta_canonica: PathBuf,
    /// Identidad que debe mantenerse hasta el instante del lanzamiento.
    pub identidad: IdentidadArchivo,
    /// Variable de entorno que elige la cuenta del agente al abrir su consola, si su
    /// herramienta tiene una (`CLAUDE_CONFIG_DIR`, `CODEX_HOME`).
    pub ajuste_de_cuenta: Option<deteccion_agentes::AjusteDeEntorno>,
}

/// Programa y argumentos ya separados para abrir una consola oficial.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrdenCli {
    /// Ejecutable localizado previamente por MMCelt.
    pub programa: PathBuf,
    /// Argumentos individuales que recibirá `Command`, sin intérprete de órdenes.
    pub argumentos: Vec<String>,
    /// Raíz canónica y autorizada que actuará como directorio de trabajo.
    pub directorio: PathBuf,
    /// Confirmación que el adaptador real vuelve a comprobar justo antes de crear el proceso.
    pub ejecutable_confirmado: EjecutableConfirmado,
}

/// Pone o quita en `comando` la variable que elige la cuenta del agente de `orden`.
pub(crate) fn ajustar_la_cuenta(orden: &OrdenCli, comando: &mut std::process::Command) {
    if let Some(ajuste) = &orden.ejecutable_confirmado.ajuste_de_cuenta {
        ajuste.aplicar_a(comando);
    }
}

/// Confirmación mínima devuelta por el sistema al crear el proceso de consola.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResultadoLanzamiento {
    /// Identificador del proceso recién creado.
    pub pid: u32,
}

/// Contrato inyectable que permite verificar el lanzamiento sin abrir ventanas en las pruebas.
pub trait EjecutorDeConsola {
    /// Abre la consola representada por una orden ya validada.
    fn abrir(&self, orden: &OrdenCli) -> AppResult<ResultadoLanzamiento>;
}

/// Ejecutor real que delega la creación de la ventana en el sistema operativo.
pub struct ConsolaDelSistema;

impl EjecutorDeConsola for ConsolaDelSistema {
    /// Abre la consola de verdad, delegando en el sistema operativo.
    ///
    /// Es la única implementación que llega a lanzar un proceso. Las pruebas usan otra que
    /// anota la orden sin ejecutarla, que es lo que permite comprobar **qué** se iba a
    /// lanzar sin abrir ventanas en el ordenador de quien ejecuta la batería.
    fn abrir(&self, orden: &OrdenCli) -> AppResult<ResultadoLanzamiento> {
        abrir_en_el_sistema(orden)
    }
}

/// Construye la orden neutral de un agente a partir del expediente ya persistido.
///
/// Solo se transmite una referencia relativa a `inicio.md`. El prompt permanece en el expediente,
/// fuera de la lista de procesos del sistema y de las reglas de escape de cada terminal.
///
/// `idioma` es el de la persona: el mensaje con el que se abre la consola sale en ese idioma,
/// igual que el expediente que le pide leer.
pub fn orden_para(
    agente: IdAgente,
    ejecutable: EjecutableConfirmado,
    contexto: &ContextoProyecto,
    sesion: &SesionPreparada,
    idioma: Idioma,
) -> AppResult<OrdenCli> {
    verificar_ejecutable(&ejecutable)?;
    let mensaje = mensaje_de_inicio(contexto, sesion, idioma)?;
    let argumentos = match agente {
        IdAgente::ClaudeCode | IdAgente::CodexCli => vec![mensaje],
        IdAgente::Agy => vec![
            "--new-project".to_string(),
            "--add-dir".to_string(),
            ruta_portable(contexto.raiz()),
            "-i".to_string(),
            mensaje,
        ],
        IdAgente::ClaudeDesktop | IdAgente::Antigravity | IdAgente::Cursor | IdAgente::Windsurf => {
            return Err(AppError::AgenteNoDisponible {
                motivo: MotivoAgenteNoDisponible::ConsolaNoCompatible,
            })
        }
    };
    Ok(orden_con(ejecutable, contexto, argumentos))
}

/// El mensaje que le pide al agente leer el expediente de inicio de `sesion`.
///
/// Es el mismo para abrir una consola, reanudar una conversación o dejar el encargo en la
/// espera del agente: solo cambia por dónde le llega.
///
/// # Errores
/// [`AppError::RutaFueraDelProyecto`] si el expediente no está dentro del proyecto, o el error
/// de resolver su ruta.
fn mensaje_de_inicio(
    contexto: &ContextoProyecto,
    sesion: &SesionPreparada,
    idioma: Idioma,
) -> AppResult<String> {
    let inicio = sesion
        .ruta_inicio
        .canonicalize()
        .map_err(|error| AppError::lectura(&sesion.ruta_inicio, error))?;
    if !contexto.contiene(&inicio)? || !inicio.is_file() {
        return Err(AppError::RutaFueraDelProyecto);
    }
    let relativa = inicio
        .strip_prefix(contexto.raiz())
        .map_err(|_| AppError::RutaFueraDelProyecto)?;
    let referencia = ruta_portable(relativa);
    Ok(componer_para_el_agente(
        TextoAgente::OrdenDeInicioPorConsola,
        idioma,
        &[("referencia", referencia.as_str())],
    ))
}

/// Junta el ejecutable confirmado, la raíz del proyecto y unos argumentos ya separados.
///
/// No vuelve a medir el ejecutable: quien abre el proceso lo comprueba justo antes de crearlo.
fn orden_con(
    ejecutable: EjecutableConfirmado,
    contexto: &ContextoProyecto,
    argumentos: Vec<String>,
) -> OrdenCli {
    OrdenCli {
        programa: ejecutable.ruta_canonica.clone(),
        argumentos,
        directorio: contexto.raiz().to_path_buf(),
        ejecutable_confirmado: ejecutable,
    }
}

/// Resuelve y mide la consola del agente antes de presentar la confirmación al usuario.
///
/// La carpeta dirigida no puede contener el ejecutable: los agentes trabajan dentro de esa
/// carpeta y, por tanto, podrían sustituir un programa almacenado en ella.
pub fn confirmar_ejecutable(
    agente: &Agente,
    carpeta_dirigida: &Path,
) -> AppResult<EjecutableConfirmado> {
    let capacidad = agente.cli.as_ref().ok_or(AppError::AgenteNoDisponible {
        motivo: MotivoAgenteNoDisponible::SinConsola,
    })?;
    let ruta_canonica = capacidad
        .ejecutable
        .canonicalize()
        .map_err(|error| AppError::lectura(&capacidad.ejecutable, error))?;
    let proyecto_canonico = carpeta_dirigida
        .canonicalize()
        .map_err(|error| AppError::lectura(carpeta_dirigida, error))?;
    if ruta_canonica.starts_with(&proyecto_canonico) {
        return Err(AppError::CarpetaProyectoInvalida {
            ruta: proyecto_canonico,
            motivo: MotivoCarpetaInvalida::EjecutableDentroDeCarpetaDirigida {
                ruta_ejecutable: ruta_canonica,
            },
        });
    }
    let identidad = medir_ejecutable(&ruta_canonica)?;
    Ok(EjecutableConfirmado {
        ruta_canonica,
        identidad,
        ajuste_de_cuenta: agente.cuenta.ajuste_de_entorno(),
    })
}

/// Comprueba que el archivo sigue siendo el que se mostró al usuario.
fn verificar_ejecutable(ejecutable: &EjecutableConfirmado) -> AppResult<()> {
    let identidad_actual = medir_ejecutable(&ejecutable.ruta_canonica)?;
    if identidad_actual != ejecutable.identidad {
        return Err(AppError::AgenteNoDisponible {
            motivo: MotivoAgenteNoDisponible::ConsolaCambiada {
                ruta: ejecutable.ruta_canonica.clone(),
            },
        });
    }
    Ok(())
}

/// Obtiene la identidad portable de un archivo regular.
fn medir_ejecutable(ruta: &Path) -> AppResult<IdentidadArchivo> {
    let metadatos = std::fs::metadata(ruta).map_err(|error| AppError::lectura(ruta, error))?;
    if !metadatos.is_file() {
        return Err(AppError::AgenteNoDisponible {
            motivo: MotivoAgenteNoDisponible::ConsolaNoEsUnArchivo {
                ruta: ruta.to_path_buf(),
            },
        });
    }
    let modificado = metadatos
        .modified()
        .map_err(|error| AppError::lectura(ruta, error))?;
    Ok(IdentidadArchivo {
        bytes: metadatos.len(),
        modificado,
    })
}

/// Normaliza una ruta a formato portable con barras inclinadas `/`, retirando
/// prefijos técnicos de Windows (`\\?\` o `\\?\UNC\`) para no contaminar argumentos de consola.
///
/// El prefijo lo retira [`crate::model::limpiar_ruta_para_interfaz`], el mismo que usa la
/// interfaz: antes había aquí una copia de esa función.
pub(crate) fn ruta_portable(ruta: &Path) -> String {
    crate::model::limpiar_ruta_para_interfaz(ruta).replace('\\', "/")
}

/// Abre una consola nueva en Windows, sin construir una cadena para `cmd.exe`.
///
/// La abre el paso intermedio de [`crate::consola_del_agente`], lanzado sin consola y sin la
/// entrada ni la salida de MMCelt: así el agente escribe en su ventana y lee del teclado aunque
/// MMCelt tenga las suyas redirigidas. El identificador devuelto es el del paso intermedio, que
/// vive lo mismo que el agente; su proceso queda en el registro de las consolas abiertas, que
/// así sabe si la consola sigue abierta.
#[cfg(windows)]
fn abrir_en_el_sistema(orden: &OrdenCli) -> AppResult<ResultadoLanzamiento> {
    use std::os::windows::process::CommandExt;
    use std::process::Stdio;

    /// Crea el proceso sin consola: el paso intermedio se crea la suya.
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    verificar_ejecutable(&orden.ejecutable_confirmado)?;
    let propio = crate::conectores::ruta_ejecutable()?;
    let (programa, argumentos) = crate::consola_del_agente::orden_del_paso_intermedio(
        &propio,
        &orden.programa,
        &orden.argumentos,
    );
    let mut comando = std::process::Command::new(&programa);
    ajustar_la_cuenta(orden, &mut comando);
    let proceso = comando
        .args(&argumentos)
        .current_dir(&orden.directorio)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(DETACHED_PROCESS)
        .spawn()
        .map_err(|error| AppError::escritura(&programa, error))?;
    Ok(ResultadoLanzamiento {
        pid: escucha::consolas::guardar_el_proceso(proceso),
    })
}

/// Abre una terminal conocida en Unix y le pasa programa y argumentos como elementos separados.
#[cfg(unix)]
fn abrir_en_el_sistema(orden: &OrdenCli) -> AppResult<ResultadoLanzamiento> {
    use std::ffi::OsStr;

    verificar_ejecutable(&orden.ejecutable_confirmado)?;
    let path = std::env::var_os("PATH").unwrap_or_default();
    let candidatos = [
        "x-terminal-emulator",
        "gnome-terminal",
        "konsole",
        "xfce4-terminal",
    ];
    let terminal = candidatos
        .iter()
        .find_map(|nombre| crate::conectores::buscar_ejecutable(nombre, &path, OsStr::new("")))
        .ok_or(AppError::AgenteNoDisponible {
            motivo: MotivoAgenteNoDisponible::SinTerminal,
        })?;
    let nombre = terminal.file_name().and_then(OsStr::to_str).unwrap_or("");
    let separador = match nombre {
        "gnome-terminal" => "--",
        "x-terminal-emulator" | "konsole" => "-e",
        "xfce4-terminal" => "--execute",
        _ => {
            return Err(AppError::AgenteNoDisponible {
                motivo: MotivoAgenteNoDisponible::TerminalNoAdmitida {
                    terminal: terminal.clone(),
                },
            })
        }
    };
    let mut comando = std::process::Command::new(&terminal);
    ajustar_la_cuenta(orden, &mut comando);
    let proceso = comando
        .arg(separador)
        .arg(&orden.programa)
        .args(&orden.argumentos)
        .current_dir(&orden.directorio)
        .spawn()
        .map_err(|error| AppError::escritura(&terminal, error))?;
    Ok(ResultadoLanzamiento { pid: proceso.id() })
}
