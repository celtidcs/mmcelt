//! `mmcelt --esperar-encargo --carpeta <raíz> --agente <agente>`: la espera del agente.
//!
//! El agente la deja en segundo plano al terminar cada encargo. Mientras espera renueva su
//! latido; cuando llega a su bandeja un encargo que no estaba al empezar, lo recoge moviéndolo a
//! `encargos/recogidos/`, imprime su ruta nueva, retira el latido y termina. Terminar es lo que
//! despierta al agente: en Claude Code, una orden en segundo plano avisa al agente cuando acaba.
//! Recogerlo es lo que le dice a MMCelt que el encargo llegó.

use super::disco::{
    carpeta_del_agente, encargos_presentes, escribir_la_presencia, recoger_el_encargo,
    retirar_la_presencia_si_es_propia,
};
use super::opciones::{
    leer_las_opciones, raiz_del_proyecto, SALIDA_ARGUMENTOS_NO_VALIDOS, SALIDA_CORRECTA,
    SALIDA_FALLO_DE_DISCO,
};
use super::protocolo::{
    Presencia, ANTIGUEDAD_MAXIMA_DEL_LATIDO_EN_SEGUNDOS, INTERVALO_DEL_LATIDO,
    INTERVALO_DE_LA_BANDEJA, VERSION_DEL_FORMATO,
};
use crate::conectores::IdAgente;
use crate::error::AppResult;
use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Argumento que arranca la espera.
pub(crate) const ARGUMENTO_ESPERAR_ENCARGO: &str = "--esperar-encargo";

/// Lo que pide la orden, ya comprobado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PeticionDeEspera {
    /// La raíz canónica del proyecto.
    pub raiz: PathBuf,
    /// El agente que espera.
    pub agente: IdAgente,
}

/// Lee y comprueba los argumentos de la espera.
///
/// # Errores
/// La explicación, si falta la carpeta o el agente, o la carpeta no es de un proyecto de MMCelt.
pub(crate) fn interpretar_la_espera(argumentos: &[String]) -> Result<PeticionDeEspera, String> {
    let opciones = leer_las_opciones(argumentos, ARGUMENTO_ESPERAR_ENCARGO)?;
    let agente = opciones
        .agente
        .ok_or_else(|| "falta --agente <claude|codex|agy>".to_owned())?;
    Ok(PeticionDeEspera {
        raiz: raiz_del_proyecto(&opciones.carpeta)?,
        agente,
    })
}

/// Ejecuta la espera hasta que llega un encargo nuevo.
///
/// # Devuelve
/// El código de salida del proceso. Con un encargo, imprime en la salida estándar la ruta a la
/// que lo movió al recogerlo.
pub(crate) fn ejecutar_la_espera(argumentos: &[String]) -> i32 {
    let peticion = match interpretar_la_espera(argumentos) {
        Ok(peticion) => peticion,
        Err(motivo) => {
            eprintln!("{motivo}");
            return SALIDA_ARGUMENTOS_NO_VALIDOS;
        }
    };
    let Some(carpeta) = carpeta_del_agente(&peticion.raiz, peticion.agente) else {
        eprintln!("ese agente no tiene consola");
        return SALIDA_ARGUMENTOS_NO_VALIDOS;
    };
    match esperar(&peticion.raiz, &carpeta) {
        Ok(encargo) => {
            let ruta = super::super::ruta_portable(&encargo);
            if writeln!(std::io::stdout().lock(), "{ruta}").is_err() {
                return SALIDA_FALLO_DE_DISCO;
            }
            SALIDA_CORRECTA
        }
        Err(error) => {
            eprintln!("{error}");
            SALIDA_FALLO_DE_DISCO
        }
    }
}

/// El primer encargo de `presentes` que no estaba en `vistos`.
pub(crate) fn encargo_nuevo(
    vistos: &BTreeSet<PathBuf>,
    presentes: &BTreeSet<PathBuf>,
) -> Option<PathBuf> {
    presentes.difference(vistos).next().cloned()
}

/// Si, sin renovar el latido desde `ultimo_renovado`, ya habría envejecido.
///
/// Mientras no, un fallo al escribirlo se tolera: una unidad lenta o sincronizada puede rechazar
/// una escritura suelta. Después, la espera ya no se ve desde MMCelt y debe terminar.
fn latido_perdido(ultimo_renovado: Instant) -> bool {
    ultimo_renovado.elapsed() >= Duration::from_secs(ANTIGUEDAD_MAXIMA_DEL_LATIDO_EN_SEGUNDOS)
}

/// Espera, renovando el latido, a que llegue un encargo nuevo a la bandeja de `carpeta`, y lo
/// recoge.
///
/// Los encargos que ya estaban al empezar se dan por vistos: son los que el agente ya atendió.
/// Un encargo nuevo que MMCelt retira antes de que la espera lo recoja no cuenta: la espera
/// sigue. El latido se retira al terminar, con encargo o con error.
///
/// # Devuelve
/// La ruta del encargo recogido, en `encargos/recogidos/`.
///
/// # Errores
/// El de leer la bandeja o recoger el encargo, o el de escribir el latido cuando ya lleva
/// demasiado sin renovarse.
fn esperar(raiz: &Path, carpeta: &Path) -> AppResult<PathBuf> {
    let escucha = uuid::Uuid::new_v4();
    let resultado = esperar_con_latido(raiz, carpeta, escucha);
    retirar_la_presencia_si_es_propia(carpeta, escucha);
    resultado
}

/// El bucle de [`esperar`], sin la retirada final del latido.
fn esperar_con_latido(raiz: &Path, carpeta: &Path, escucha: uuid::Uuid) -> AppResult<PathBuf> {
    let vistos = encargos_presentes(carpeta)?;
    let mut ultimo_renovado = Instant::now();
    let mut proximo_latido = Instant::now();
    loop {
        if Instant::now() >= proximo_latido {
            let presencia = Presencia {
                version_formato: VERSION_DEL_FORMATO,
                escucha,
                latido_utc: jiff::Timestamp::now(),
            };
            match escribir_la_presencia(raiz, carpeta, &presencia) {
                Ok(()) => ultimo_renovado = Instant::now(),
                Err(error) if latido_perdido(ultimo_renovado) => return Err(error),
                Err(error) => crate::error::registrar(&error, "renovar el latido de la espera"),
            }
            proximo_latido = Instant::now() + INTERVALO_DEL_LATIDO;
        }
        if let Some(encargo) = encargo_nuevo(&vistos, &encargos_presentes(carpeta)?) {
            // Si ya no está, MMCelt lo retiró porque no se recogió a tiempo: se sigue esperando.
            if let Some(recogido) = recoger_el_encargo(raiz, carpeta, &encargo)? {
                return Ok(recogido);
            }
        }
        std::thread::sleep(INTERVALO_DE_LA_BANDEJA);
    }
}
