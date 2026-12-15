//! `mmcelt --anotar-hilo --carpeta <raíz>`: Codex anota su conversación para MMCelt.
//!
//! Codex pone en las órdenes que ejecuta la variable `CODEX_THREAD_ID` con el hilo de la
//! conversación. Cuando el agente ejecuta esta orden desde su consola, MMCelt lee la variable y
//! la anota en el proyecto; los envíos siguientes se encolan en ese hilo con `codex queue`.

use super::disco::{carpeta_del_agente, guardar_la_conversacion};
use super::opciones::{
    leer_las_opciones, raiz_del_proyecto, SALIDA_ARGUMENTOS_NO_VALIDOS, SALIDA_CORRECTA,
    SALIDA_FALLO_DE_DISCO,
};
use super::protocolo::IdentificadorDeConversacion;
use crate::conectores::IdAgente;
use std::io::Write;

/// Argumento que arranca la anotación.
pub(crate) const ARGUMENTO_ANOTAR_HILO: &str = "--anotar-hilo";

/// Variable con el hilo de la conversación en las órdenes que ejecuta Codex.
///
/// No figura en la referencia oficial de Codex; es la que Codex pone en el entorno de las
/// órdenes que lanza. Si falta, la orden lo dice y el envío sigue reanudando la conversación en
/// una consola nueva.
const VARIABLE_DEL_HILO_DE_CODEX: &str = "CODEX_THREAD_ID";

/// Comprueba el valor de la variable del hilo.
///
/// # Errores
/// La explicación, si falta o no vale como identificador.
pub(crate) fn hilo_valido(valor: Option<String>) -> Result<IdentificadorDeConversacion, String> {
    let valor = valor.ok_or_else(|| {
        format!("falta la variable {VARIABLE_DEL_HILO_DE_CODEX}: esta orden se ejecuta desde Codex")
    })?;
    IdentificadorDeConversacion::nuevo(valor.trim())
        .ok_or_else(|| format!("la variable {VARIABLE_DEL_HILO_DE_CODEX} no trae un hilo válido"))
}

/// Anota el hilo de Codex del proceso en la carpeta del proyecto.
///
/// # Devuelve
/// El código de salida del proceso.
pub(crate) fn ejecutar_la_anotacion(argumentos: &[String]) -> i32 {
    let opciones = match leer_las_opciones(argumentos, ARGUMENTO_ANOTAR_HILO) {
        Ok(opciones) => opciones,
        Err(motivo) => {
            eprintln!("{motivo}");
            return SALIDA_ARGUMENTOS_NO_VALIDOS;
        }
    };
    if opciones
        .agente
        .is_some_and(|agente| agente != IdAgente::CodexCli)
    {
        eprintln!("solo Codex anota su hilo");
        return SALIDA_ARGUMENTOS_NO_VALIDOS;
    }
    let comprobado = raiz_del_proyecto(&opciones.carpeta).and_then(|raiz| {
        hilo_valido(std::env::var(VARIABLE_DEL_HILO_DE_CODEX).ok()).map(|hilo| (raiz, hilo))
    });
    let (raiz, hilo) = match comprobado {
        Ok(comprobado) => comprobado,
        Err(motivo) => {
            eprintln!("{motivo}");
            return SALIDA_ARGUMENTOS_NO_VALIDOS;
        }
    };
    let Some(carpeta) = carpeta_del_agente(&raiz, IdAgente::CodexCli) else {
        return SALIDA_ARGUMENTOS_NO_VALIDOS;
    };
    match guardar_la_conversacion(&raiz, &carpeta, &hilo) {
        Ok(()) => {
            let anotado = super::super::ruta_portable(&carpeta);
            if writeln!(std::io::stdout().lock(), "{anotado}").is_err() {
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
