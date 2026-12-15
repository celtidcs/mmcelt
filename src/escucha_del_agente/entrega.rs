//! El recorrido que hace llegar el encargo al agente: mira el disco, decide y lo entrega.
//!
//! Lo ejecuta el hilo del envío, nunca la interfaz: lee la conversación y el latido, puede
//! lanzar `codex queue` y esperar su respuesta, y espera a que la espera del agente recoja el
//! encargo que deja en su bandeja.

use super::super::{
    mensaje_de_inicio, orden_con, orden_para, ruta_portable, verificar_ejecutable,
    EjecutableConfirmado, EjecutorDeConsola, OrdenCli,
};
use super::cola_de_codex::{argumentos_de_la_cola, ColaDeCodex, ResultadoDeLaCola};
use super::consolas::ConsolasAbiertas;
use super::decision::{
    argumentos_de_conversacion_nueva, argumentos_para_reanudar, decidir_el_camino,
    si_nadie_recoge_el_encargo, CaminoDelEnvio, EstadoDeLaConsola, EstadoDeLaEscucha,
    TrasNoRecogerlo,
};
use super::disco::{
    carpeta_del_agente, dejar_el_encargo, encargo_pendiente, guardar_la_conversacion,
    leer_la_conversacion, leer_la_presencia, retirar_el_encargo, Retirada,
};
use super::protocolo::{latido_reciente, IdentificadorDeConversacion, INTERVALO_DE_LA_BANDEJA};
use crate::conectores::IdAgente;
use crate::error::{AppError, AppResult, MotivoAgenteNoDisponible};
use crate::proyecto_trabajo::ContextoProyecto;
use crate::sesiones_agentes::SesionPreparada;
use crate::textos::{Idioma, Texto};
use std::path::Path;
use std::time::{Duration, Instant};

/// Cuánto se espera, con la consola abierta, a que el agente deje su espera.
///
/// Treinta segundos: en la prueba real con Claude Code, el agente dejó su espera dos segundos
/// después de sincronizar su trabajo, que es cuando se desbloquea el mapa; pero un modelo puede
/// tardar decenas de segundos en terminar su turno.
const PLAZO_PARA_QUE_EMPIECE_A_ESPERAR: Duration = Duration::from_secs(30);

/// Cuántas veces mira la espera su bandeja ([`INTERVALO_DE_LA_BANDEJA`]) antes de dar el
/// encargo por no recogido.
///
/// Diez: una espera viva lo recoge en la primera vuelta; las demás toleran una unidad lenta o
/// sincronizada con la nube.
const VUELTAS_DE_LA_BANDEJA_PARA_RECOGERLO: u64 = 10;

/// Cuánto se espera a que la espera recoja el encargo: diez vueltas de su bandeja.
const PLAZO_DE_RECOGIDA: Duration =
    Duration::from_secs(INTERVALO_DE_LA_BANDEJA.as_secs() * VUELTAS_DE_LA_BANDEJA_PARA_RECOGERLO);

/// Cada cuánto mira MMCelt el latido y la bandeja mientras espera.
///
/// Un cuarto de segundo: leer un archivo pequeño no cuesta nada, y así MMCelt ve que el encargo
/// se recogió, como mucho, un cuarto de segundo después de que ocurra.
const CADENCIA_DE_LA_COMPROBACION: Duration = Duration::from_millis(250);

/// Cuánto se espera en cada paso de la entrega por la bandeja, y cada cuánto se mira.
///
/// Se inyecta en [`MediosDeEntrega`] para que las pruebas esperen milisegundos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PlazosDeLaBandeja {
    /// Lo más que se espera, con la consola abierta, a que el agente deje su espera.
    pub para_que_empiece_a_esperar: Duration,
    /// Lo más que se espera a que la espera recoja el encargo.
    pub de_recogida: Duration,
    /// Cada cuánto se miran el latido y la bandeja.
    pub cadencia: Duration,
}

/// Los plazos de verdad.
pub(crate) const PLAZOS_DE_LA_BANDEJA: PlazosDeLaBandeja = PlazosDeLaBandeja {
    para_que_empiece_a_esperar: PLAZO_PARA_QUE_EMPIECE_A_ESPERAR,
    de_recogida: PLAZO_DE_RECOGIDA,
    cadencia: CADENCIA_DE_LA_COMPROBACION,
};

/// Cómo llegó el encargo al agente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Entrega {
    /// En una consola nueva, como la primera vez.
    ConsolaNueva {
        /// Identificador del proceso de la consola.
        pid: u32,
    },
    /// En una consola nueva que reanuda la conversación anterior: la otra se había cerrado.
    ConversacionReanudada {
        /// Identificador del proceso de la consola.
        pid: u32,
    },
    /// En la bandeja de la espera, que lo recogió: le llegó a la consola que sigue abierta.
    EnLaBandeja,
    /// En la cola de la conversación abierta de Codex.
    EnLaColaDeCodex,
}

/// Con qué se entrega: quien abre consolas, quien sabe si siguen abiertas, quien encola en
/// Codex, cuánto se espera a la bandeja y el idioma del mensaje.
pub(crate) struct MediosDeEntrega<'a, E> {
    /// Quien abre las consolas.
    pub ejecutor: &'a E,
    /// Quien anota las consolas abiertas y sabe si siguen abiertas.
    pub consolas: &'a dyn ConsolasAbiertas,
    /// Quien encola en Codex. Sin ella, a Codex se le reanuda la conversación en una consola.
    pub cola: Option<&'a dyn ColaDeCodex>,
    /// Cuánto se espera a que el agente deje su espera y recoja el encargo.
    pub plazos: PlazosDeLaBandeja,
    /// El idioma del documento para la IA, en el que sale el mensaje.
    pub idioma: Idioma,
}

/// Lo que hay que decir en la barra de estado sobre una entrega, si hay algo que decir.
///
/// La consola nueva no lleva aviso propio: es lo de siempre.
pub(crate) fn aviso_de_la_entrega(entrega: &Entrega) -> Option<Texto> {
    match entrega {
        Entrega::ConsolaNueva { .. } => None,
        Entrega::ConversacionReanudada { .. } => Some(Texto::AvisoConversacionReanudada),
        Entrega::EnLaBandeja => Some(Texto::AvisoEncargoEnLaConsolaAbierta),
        Entrega::EnLaColaDeCodex => Some(Texto::AvisoEncargoEnLaColaDeCodex),
    }
}

/// Hace llegar el encargo de `sesion` a `agente` por el camino que corresponda.
///
/// Por la bandeja, solo cuenta como entregado si la espera del agente lo recoge; si no, se
/// retira y se sigue como si no hubiera espera, salvo con la consola abierta.
///
/// # Errores
/// [`MotivoAgenteNoDisponible::ConsolaCambiada`] si el ejecutable ya no es el que vio la
/// persona, sea cual sea el camino; [`MotivoAgenteNoDisponible::ConsolaAbiertaSinEspera`] si la
/// consola sigue abierta y el agente no recoge el encargo; además, los de componer el mensaje,
/// abrir la consola o escribir, recoger y retirar en la bandeja. Que no se pueda anotar la
/// conversación nueva no es un error del envío: la consola ya está abierta, y la próxima vez se
/// empezará otra.
///
/// # Efectos secundarios
/// Puede abrir una consola y anotarla, lanzar `codex queue`, escribir un encargo en la bandeja
/// o retirarlo, anotar la conversación de Claude Code y bloquear el hilo que llama mientras
/// espera a la bandeja, como mucho la suma de los dos plazos de [`MediosDeEntrega::plazos`].
pub(crate) fn entregar<E: EjecutorDeConsola>(
    medios: &MediosDeEntrega<'_, E>,
    agente: IdAgente,
    ejecutable: EjecutableConfirmado,
    contexto: &ContextoProyecto,
    sesion: &SesionPreparada,
) -> AppResult<Entrega> {
    verificar_ejecutable(&ejecutable)?;
    let Some(carpeta) = carpeta_del_agente(contexto.raiz(), agente) else {
        return abrir_como_la_primera_vez(medios, agente, ejecutable, contexto, sesion);
    };
    let situacion = Situacion {
        consola: medios.consolas.estado(contexto.raiz(), agente),
        conocida: leer_la_conversacion(&carpeta),
        nueva: IdentificadorDeConversacion::desde_uuid(uuid::Uuid::new_v4()),
    };
    let camino = decidir_el_camino(
        agente,
        situacion.consola,
        estado_de_la_escucha(&carpeta, jiff::Timestamp::now()),
        situacion.conocida.clone(),
        situacion.nueva.clone(),
    );
    let mensaje = mensaje_de_inicio(contexto, sesion, medios.idioma)?;
    let destino = Destino {
        agente,
        ejecutable,
        contexto,
        carpeta: &carpeta,
        mensaje,
    };
    match camino {
        CaminoDelEnvio::DejarEnLaBandeja => por_la_bandeja(medios, destino, situacion, sesion),
        otro => por_un_camino_sin_espera(medios, destino, otro, sesion),
    }
}

/// Todo lo que hace falta para mandar el mensaje por un camino concreto.
struct Destino<'a> {
    agente: IdAgente,
    ejecutable: EjecutableConfirmado,
    contexto: &'a ContextoProyecto,
    carpeta: &'a Path,
    mensaje: String,
}

/// Lo que se sabía al decidir el camino, para decidir de nuevo si nadie recoge el encargo.
struct Situacion {
    /// Lo que se sabía de la consola que abrió este MMCelt.
    consola: EstadoDeLaConsola,
    /// La conversación anotada para el agente, si la hay.
    conocida: Option<IdentificadorDeConversacion>,
    /// El identificador que tendría una conversación nueva de Claude Code.
    nueva: IdentificadorDeConversacion,
}

/// Si el encargo dejado en la bandeja le llegó al agente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResultadoDeLaBandeja {
    /// La espera lo recogió.
    Recogido,
    /// Nadie lo recogió, o ni siquiera se dejó porque el agente no llegó a esperar.
    SinRecoger,
}

/// Si el agente de `carpeta` tiene una espera viva en el instante `ahora`.
fn estado_de_la_escucha(carpeta: &Path, ahora: jiff::Timestamp) -> EstadoDeLaEscucha {
    match leer_la_presencia(carpeta) {
        Some(presencia) if latido_reciente(presencia.latido_utc, ahora) => EstadoDeLaEscucha::Viva,
        _ => EstadoDeLaEscucha::Ausente,
    }
}

/// Deja el encargo en la bandeja y, si nadie lo recoge, sigue la regla de lo no recogido.
fn por_la_bandeja<E: EjecutorDeConsola>(
    medios: &MediosDeEntrega<'_, E>,
    destino: Destino<'_>,
    situacion: Situacion,
    sesion: &SesionPreparada,
) -> AppResult<Entrega> {
    if dejar_y_confirmar(medios.plazos, &destino)? == ResultadoDeLaBandeja::Recogido {
        return Ok(Entrega::EnLaBandeja);
    }
    match si_nadie_recoge_el_encargo(
        destino.agente,
        situacion.consola,
        situacion.conocida,
        situacion.nueva,
    ) {
        TrasNoRecogerlo::NoAbrirOtraConsola => Err(consola_abierta_sin_espera()),
        TrasNoRecogerlo::Seguir(camino) => {
            por_un_camino_sin_espera(medios, destino, camino, sesion)
        }
    }
}

/// El error de una consola que sigue abierta con el agente sin esperar encargos.
fn consola_abierta_sin_espera() -> AppError {
    AppError::AgenteNoDisponible {
        motivo: MotivoAgenteNoDisponible::ConsolaAbiertaSinEspera,
    }
}

/// Espera a que el agente esté esperando, le deja el encargo y espera a que lo recoja.
///
/// Si el agente no llega a esperar en [`PlazosDeLaBandeja::para_que_empiece_a_esperar`], no se
/// deja nada: una espera que empezara después daría el encargo por visto y nunca lo recogería.
/// Si no lo recoge en [`PlazosDeLaBandeja::de_recogida`], se retira de la bandeja.
///
/// # Errores
/// Los de escribir el encargo o retirarlo.
fn dejar_y_confirmar(
    plazos: PlazosDeLaBandeja,
    destino: &Destino<'_>,
) -> AppResult<ResultadoDeLaBandeja> {
    let escucha_viva =
        || estado_de_la_escucha(destino.carpeta, jiff::Timestamp::now()) == EstadoDeLaEscucha::Viva;
    if !se_cumple_antes_de(
        plazos.para_que_empiece_a_esperar,
        plazos.cadencia,
        escucha_viva,
    ) {
        return Ok(ResultadoDeLaBandeja::SinRecoger);
    }
    let raiz = destino.contexto.raiz();
    let encargo = dejar_el_encargo(raiz, destino.carpeta, &destino.mensaje)?;
    if se_cumple_antes_de(plazos.de_recogida, plazos.cadencia, || {
        !encargo_pendiente(&encargo)
    }) {
        return Ok(ResultadoDeLaBandeja::Recogido);
    }
    Ok(match retirar_el_encargo(raiz, destino.carpeta, &encargo)? {
        Retirada::YaRecogido => ResultadoDeLaBandeja::Recogido,
        Retirada::Retirado => ResultadoDeLaBandeja::SinRecoger,
    })
}

/// Mira `condicion` cada `cadencia` hasta que se cumpla o pase `plazo`.
///
/// # Devuelve
/// Si se cumplió. Se mira siempre al menos una vez, también con un plazo nulo.
fn se_cumple_antes_de(
    plazo: Duration,
    cadencia: Duration,
    mut condicion: impl FnMut() -> bool,
) -> bool {
    let limite = Instant::now() + plazo;
    loop {
        if condicion() {
            return true;
        }
        if Instant::now() >= limite {
            return false;
        }
        std::thread::sleep(cadencia);
    }
}

/// Manda el mensaje por un camino que no pasa por la bandeja.
fn por_un_camino_sin_espera<E: EjecutorDeConsola>(
    medios: &MediosDeEntrega<'_, E>,
    destino: Destino<'_>,
    camino: CaminoDelEnvio,
    sesion: &SesionPreparada,
) -> AppResult<Entrega> {
    match camino {
        CaminoDelEnvio::ConsolaNueva => abrir_como_la_primera_vez(
            medios,
            destino.agente,
            destino.ejecutable,
            destino.contexto,
            sesion,
        ),
        CaminoDelEnvio::ConsolaNuevaConConversacion { identificador } => {
            abrir_con_conversacion_nueva(medios, destino, &identificador)
        }
        CaminoDelEnvio::ReanudarEnConsolaNueva { identificador } => {
            reanudar(medios, destino, &identificador)
        }
        CaminoDelEnvio::EncolarEnElHilo { hilo } => encolar(medios, destino, &hilo),
        // Solo la decisión inicial lleva a la bandeja, y ya se atendió: si una regla volviera a
        // pedirla después de que nadie recogiera el encargo, no hay a quién dárselo, y abrir otra
        // consola podría duplicar la conversación.
        CaminoDelEnvio::DejarEnLaBandeja => Err(consola_abierta_sin_espera()),
    }
}

/// Abre la consola de `orden` y la anota como la de `agente` en el proyecto de `contexto`.
///
/// # Devuelve
/// El identificador del proceso de la consola.
fn abrir_y_anotar<E: EjecutorDeConsola>(
    medios: &MediosDeEntrega<'_, E>,
    agente: IdAgente,
    contexto: &ContextoProyecto,
    orden: &OrdenCli,
) -> AppResult<u32> {
    let proceso = medios.ejecutor.abrir(orden)?;
    medios.consolas.anotar(contexto.raiz(), agente, proceso.pid);
    Ok(proceso.pid)
}

/// Abre una consola nueva con la orden de siempre.
fn abrir_como_la_primera_vez<E: EjecutorDeConsola>(
    medios: &MediosDeEntrega<'_, E>,
    agente: IdAgente,
    ejecutable: EjecutableConfirmado,
    contexto: &ContextoProyecto,
    sesion: &SesionPreparada,
) -> AppResult<Entrega> {
    let orden = orden_para(agente, ejecutable, contexto, sesion, medios.idioma)?;
    let pid = abrir_y_anotar(medios, agente, contexto, &orden)?;
    Ok(Entrega::ConsolaNueva { pid })
}

/// Abre una consola de Claude Code con una conversación nueva y la anota para reanudarla.
fn abrir_con_conversacion_nueva<E: EjecutorDeConsola>(
    medios: &MediosDeEntrega<'_, E>,
    destino: Destino<'_>,
    identificador: &IdentificadorDeConversacion,
) -> AppResult<Entrega> {
    let argumentos = argumentos_de_conversacion_nueva(identificador, destino.mensaje);
    let orden = orden_con(destino.ejecutable, destino.contexto, argumentos);
    let pid = abrir_y_anotar(medios, destino.agente, destino.contexto, &orden)?;
    // Se anota después de abrir: anotada antes, una consola que no llegó a abrirse dejaría una
    // conversación inexistente que el siguiente envío intentaría reanudar.
    if let Err(error) =
        guardar_la_conversacion(destino.contexto.raiz(), destino.carpeta, identificador)
    {
        crate::error::registrar(&error, "anotar la conversación nueva del agente");
    }
    Ok(Entrega::ConsolaNueva { pid })
}

/// Abre una consola nueva que reanuda la conversación `identificador`.
fn reanudar<E: EjecutorDeConsola>(
    medios: &MediosDeEntrega<'_, E>,
    destino: Destino<'_>,
    identificador: &IdentificadorDeConversacion,
) -> AppResult<Entrega> {
    // La decisión solo pide reanudar a quien sabe hacerlo; otro agente aquí es un error.
    let Some(argumentos) = argumentos_para_reanudar(destino.agente, identificador, destino.mensaje)
    else {
        return Err(AppError::AgenteNoDisponible {
            motivo: MotivoAgenteNoDisponible::ConsolaNoCompatible,
        });
    };
    let orden = orden_con(destino.ejecutable, destino.contexto, argumentos);
    let pid = abrir_y_anotar(medios, destino.agente, destino.contexto, &orden)?;
    Ok(Entrega::ConversacionReanudada { pid })
}

/// Encola el mensaje en el hilo de Codex; si no consta que llegara, reanuda la conversación en
/// una consola nueva.
fn encolar<E: EjecutorDeConsola>(
    medios: &MediosDeEntrega<'_, E>,
    destino: Destino<'_>,
    hilo: &IdentificadorDeConversacion,
) -> AppResult<Entrega> {
    let Some(cola) = medios.cola else {
        return reanudar(medios, destino, hilo);
    };
    let argumentos = argumentos_de_la_cola(
        hilo.como_texto(),
        destino.mensaje.clone(),
        ruta_portable(destino.contexto.raiz()),
    );
    let orden = orden_con(destino.ejecutable.clone(), destino.contexto, argumentos);
    match cola.encolar(&orden) {
        ResultadoDeLaCola::Aceptada | ResultadoDeLaCola::EnLaColaSinReanudar => {
            Ok(Entrega::EnLaColaDeCodex)
        }
        ResultadoDeLaCola::NoAcreditada(motivo) => {
            crate::error::registrar(
                &AppError::lectura("codex queue", std::io::Error::other(motivo)),
                "encolar el encargo en la conversación abierta de Codex",
            );
            reanudar(medios, destino, hilo)
        }
    }
}
