//! La parte del contrato que le dice al agente cómo recibir los encargos siguientes.
//!
//! El texto vive en el catálogo de textos, en los seis idiomas; aquí solo se compone la orden
//! exacta, con el ejecutable de MMCelt en marcha, la raíz del proyecto y el agente.

use super::espera::ARGUMENTO_ESPERAR_ENCARGO;
use super::hilo::ARGUMENTO_ANOTAR_HILO;
use super::protocolo::nombre_del_agente;
use crate::conectores::IdAgente;
use crate::textos::Idioma;
use std::path::Path;

/// El párrafo del contrato para `agente` en el proyecto de raíz `raiz`.
///
/// # Devuelve
/// - Codex: la orden con la que anota su hilo, para que MMCelt le encole los encargos.
/// - Claude Code y agy: la espera que dejan en segundo plano al terminar cada encargo.
/// - Un agente sin consola, o si no se sabe dónde está el ejecutable de MMCelt: nada, y el envío
///   sigue como siempre, abriendo una consola cada vez.
pub(crate) fn contrato_para(agente: IdAgente, raiz: &Path, idioma: Idioma) -> String {
    let Some(nombre) = nombre_del_agente(agente) else {
        return String::new();
    };
    let ejecutable = match crate::conectores::ruta_ejecutable() {
        Ok(ejecutable) => ejecutable,
        Err(error) => {
            crate::error::registrar(&error, "componer la orden de espera del contrato");
            return String::new();
        }
    };
    let programa = citar(&super::super::ruta_portable(&ejecutable));
    let carpeta = citar(&super::super::ruta_portable(raiz));
    if agente == IdAgente::CodexCli {
        let orden = format!("{programa} {ARGUMENTO_ANOTAR_HILO} --carpeta {carpeta}");
        return crate::ai_export::instruccion_de_anotar_el_hilo(idioma, &orden);
    }
    let orden =
        format!("{programa} {ARGUMENTO_ESPERAR_ENCARGO} --carpeta {carpeta} --agente {nombre}");
    crate::ai_export::instruccion_de_esperar_el_encargo(idioma, &orden)
}

/// Pone `ruta` entre comillas para copiarla en una orden de consola.
///
/// Comillas simples, que ni Bash ni PowerShell interpretan por dentro; si la ruta lleva una
/// comilla simple, dobles.
fn citar(ruta: &str) -> String {
    if ruta.contains('\'') {
        format!("\"{ruta}\"")
    } else {
        format!("'{ruta}'")
    }
}
