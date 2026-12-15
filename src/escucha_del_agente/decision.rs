//! Por qué camino llega un encargo al agente. Es una decisión pura: no lee el disco ni el reloj.

use super::protocolo::IdentificadorDeConversacion;
use crate::conectores::IdAgente;

/// Si el agente tiene una espera en marcha, con un latido reciente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EstadoDeLaEscucha {
    /// Hay una espera con un latido reciente: la consola sigue abierta y espera encargos.
    Viva,
    /// No hay espera, o su latido es viejo: la consola se cerró o el agente no la dejó.
    Ausente,
}

/// Lo que sabe este MMCelt de la consola que abrió para el agente en el proyecto.
///
/// Lo da el registro de las consolas abiertas, no el disco: un latido reciente puede ser de una
/// consola que se acaba de cerrar, y una consola recién abierta puede no haber dejado aún su
/// espera.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum EstadoDeLaConsola {
    /// La consola que abrió este MMCelt sigue abierta.
    Abierta,
    /// La consola que abrió este MMCelt ya se cerró.
    Cerrada,
    /// Este MMCelt no abrió ninguna consola para ese agente en ese proyecto (por ejemplo, se
    /// reinició), o el sistema no permite saberlo. Solo queda el latido.
    #[default]
    Desconocida,
}

/// El camino por el que llega el encargo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CaminoDelEnvio {
    /// Se abre una consola nueva, como la primera vez, sin conversación que continuar.
    ConsolaNueva,
    /// Se abre una consola nueva con una conversación cuyo identificador pone MMCelt, para
    /// poder reanudarla después.
    ConsolaNuevaConConversacion {
        /// El identificador de la conversación nueva.
        identificador: IdentificadorDeConversacion,
    },
    /// Se abre una consola nueva que reanuda la conversación anterior.
    ReanudarEnConsolaNueva {
        /// La conversación que se reanuda.
        identificador: IdentificadorDeConversacion,
    },
    /// El encargo se deja en la bandeja de la espera, que despierta al agente en su consola.
    DejarEnLaBandeja,
    /// El encargo se encola en la conversación abierta de Codex.
    EncolarEnElHilo {
        /// El hilo de Codex.
        hilo: IdentificadorDeConversacion,
    },
}

/// Qué hacer cuando el encargo dejado en la bandeja no lo recoge nadie a tiempo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TrasNoRecogerlo {
    /// La consola sigue abierta pero el agente no espera: no se abre otra consola sobre la
    /// misma conversación, y se le dice a la persona.
    NoAbrirOtraConsola,
    /// Se sigue por el camino de cuando no hay espera. Nunca es la bandeja.
    Seguir(CaminoDelEnvio),
}

/// Decide por dónde llega el encargo.
///
/// # Parámetros
/// - `agente`: a quién se envía.
/// - `consola`: lo que sabe este MMCelt de la consola que abrió para el agente.
/// - `escucha`: si tiene una espera viva.
/// - `conocida`: la conversación anotada para ese agente en este proyecto, si la hay.
/// - `nueva`: el identificador que tendría una conversación nueva de Claude Code. Lo da quien
///   llama para que esta función no dependa del azar.
///
/// # Devuelve
/// - Con la consola abierta, la bandeja, haya latido o no: el agente puede estar a punto de
///   dejar su espera, y abrir otra consola pondría dos sobre la misma conversación.
/// - Con la consola cerrada, el camino sin espera ([`camino_sin_espera`]), aunque el latido
///   parezca reciente: es de la consola que se cerró.
/// - Sin saber nada de la consola, la bandeja si hay una espera viva y, si no, el camino sin
///   espera.
pub(crate) fn decidir_el_camino(
    agente: IdAgente,
    consola: EstadoDeLaConsola,
    escucha: EstadoDeLaEscucha,
    conocida: Option<IdentificadorDeConversacion>,
    nueva: IdentificadorDeConversacion,
) -> CaminoDelEnvio {
    // Codex no deja espera: recibe los encargos por la cola de su conversación abierta
    // (`codex queue`), así que su consola abierta no lleva a la bandeja.
    let deja_espera = agente != IdAgente::CodexCli;
    match (consola, escucha) {
        (EstadoDeLaConsola::Abierta, _) if deja_espera => CaminoDelEnvio::DejarEnLaBandeja,
        (EstadoDeLaConsola::Desconocida, EstadoDeLaEscucha::Viva) => {
            CaminoDelEnvio::DejarEnLaBandeja
        }
        _ => camino_sin_espera(agente, consola, conocida, nueva),
    }
}

/// Decide qué hacer cuando el encargo dejado en la bandeja no lo ha recogido nadie a tiempo.
///
/// # Parámetros
/// Los mismos que [`decidir_el_camino`], sin la escucha: ya se sabe que nadie recogió el
/// encargo.
///
/// # Devuelve
/// - Con la consola abierta, [`TrasNoRecogerlo::NoAbrirOtraConsola`]: hay una consola sobre esa
///   conversación y otra la duplicaría.
/// - Si no, el camino sin espera ([`camino_sin_espera`]).
pub(crate) fn si_nadie_recoge_el_encargo(
    agente: IdAgente,
    consola: EstadoDeLaConsola,
    conocida: Option<IdentificadorDeConversacion>,
    nueva: IdentificadorDeConversacion,
) -> TrasNoRecogerlo {
    if consola == EstadoDeLaConsola::Abierta {
        return TrasNoRecogerlo::NoAbrirOtraConsola;
    }
    TrasNoRecogerlo::Seguir(camino_sin_espera(agente, consola, conocida, nueva))
}

/// El camino cuando nadie espera el encargo.
///
/// # Parámetros
/// - `consola`: lo que sabe este MMCelt de la consola que abrió para el agente. Solo cuenta para
///   Codex.
///
/// # Devuelve
/// - Claude Code: reanuda la conversación conocida o abre una con identificador.
/// - Codex: con un hilo conocido, lo encola en ese hilo solo si la consola que abrió este MMCelt
///   sigue abierta, que es quien recoge la cola al terminar su turno. Si se cerró, o si este
///   MMCelt no sabe nada de ella (por ejemplo, porque se reinició), reanuda el hilo en una consola
///   nueva: `codex queue --resume` solo reanuda el hilo si el demonio local de Codex está en
///   marcha, y si no, el encargo se queda en la cola sin que nadie lo recoja. Sin hilo conocido,
///   abre una consola nueva.
/// - agy: consola nueva; su documentación no da cómo reanudar una conversación concreta sin
///   conocer su identificador, y MMCelt no tiene forma de saberlo.
pub(crate) fn camino_sin_espera(
    agente: IdAgente,
    consola: EstadoDeLaConsola,
    conocida: Option<IdentificadorDeConversacion>,
    nueva: IdentificadorDeConversacion,
) -> CaminoDelEnvio {
    match (agente, conocida) {
        (IdAgente::ClaudeCode, Some(identificador)) => {
            CaminoDelEnvio::ReanudarEnConsolaNueva { identificador }
        }
        (IdAgente::ClaudeCode, None) => CaminoDelEnvio::ConsolaNuevaConConversacion {
            identificador: nueva,
        },
        (IdAgente::CodexCli, Some(hilo)) if consola != EstadoDeLaConsola::Abierta => {
            CaminoDelEnvio::ReanudarEnConsolaNueva {
                identificador: hilo,
            }
        }
        (IdAgente::CodexCli, Some(hilo)) => CaminoDelEnvio::EncolarEnElHilo { hilo },
        _ => CaminoDelEnvio::ConsolaNueva,
    }
}

/// Los argumentos que abren una conversación nueva de Claude Code con `identificador`.
///
/// `claude --session-id <uuid> "<mensaje>"`, según
/// <https://code.claude.com/docs/en/cli-reference>.
pub(crate) fn argumentos_de_conversacion_nueva(
    identificador: &IdentificadorDeConversacion,
    mensaje: String,
) -> Vec<String> {
    vec![
        "--session-id".to_owned(),
        identificador.como_texto().to_owned(),
        mensaje,
    ]
}

/// Los argumentos que reanudan la conversación `identificador` de `agente` con `mensaje`.
///
/// - Claude Code: `claude --resume <uuid> "<mensaje>"`
///   (<https://code.claude.com/docs/en/cli-reference>).
/// - Codex: `codex resume <id> "<mensaje>"`. La referencia oficial documenta `codex resume` con
///   `SESSION_ID`; el mensaje detrás no aparece en ella.
///
/// # Devuelve
/// `None` para los agentes que MMCelt no sabe reanudar.
pub(crate) fn argumentos_para_reanudar(
    agente: IdAgente,
    identificador: &IdentificadorDeConversacion,
    mensaje: String,
) -> Option<Vec<String>> {
    let opcion = match agente {
        IdAgente::ClaudeCode => "--resume",
        IdAgente::CodexCli => "resume",
        _ => return None,
    };
    Some(vec![
        opcion.to_owned(),
        identificador.como_texto().to_owned(),
        mensaje,
    ])
}
