//! # El segundo envío llega a la conversación que el agente ya tiene abierta
//!
//! El primer envío abre una consola. Los siguientes, mientras la persona no cierre esa consola,
//! llegan a la misma conversación sin copiar ni pegar nada:
//!
//! - **Claude Code y agy** dejan en segundo plano `mmcelt --esperar-encargo` al terminar cada
//!   encargo (`espera`). Mientras espera, la orden renueva un latido en la carpeta de control
//!   del proyecto; MMCelt escribe el encargo siguiente en su bandeja y la orden termina
//!   imprimiendo su ruta, que es lo que despierta al agente.
//! - **Codex** anota su conversación con `mmcelt --anotar-hilo` (`hilo`) y MMCelt le encola
//!   el encargo con `codex queue` (`cola_de_codex`).
//! - **Sin nadie escuchando**, la conversación se reanuda en una consola nueva cuando la
//!   herramienta sabe hacerlo, y si no se abre una consola nueva como la primera vez.
//!
//! Antes de dejar un encargo en la bandeja, MMCelt mira si la consola que abrió sigue abierta
//! (`consolas`) y espera a que la espera esté viva; después, a que la espera lo recoja. Si nadie
//! lo recoge a tiempo, lo retira y sigue como si no hubiera espera, salvo que la consola siga
//! abierta: entonces no abre otra sobre la misma conversación y se lo dice a la persona.
//!
//! La decisión es una función pura (`decision`); el disco está en `disco`, el protocolo
//! compartido con la espera en `protocolo`, el registro de las consolas en `consolas` y el
//! recorrido que lo junta en `entrega`.

pub(crate) mod cola_de_codex;
pub(crate) mod consolas;
pub(crate) mod contrato;
pub(crate) mod decision;
pub(crate) mod disco;
pub(crate) mod entrega;
pub(crate) mod espera;
pub(crate) mod hilo;
pub(crate) mod opciones;
pub(crate) mod protocolo;

pub(crate) use cola_de_codex::{ColaDeCodex, ColaDelSistema};
pub(crate) use consolas::{ConsolasAbiertas, ConsolasDelSistema};
pub(crate) use contrato::contrato_para;
pub(crate) use entrega::{
    aviso_de_la_entrega, entregar, Entrega, MediosDeEntrega, PLAZOS_DE_LA_BANDEJA,
};
pub(crate) use espera::{ejecutar_la_espera, ARGUMENTO_ESPERAR_ENCARGO};
pub(crate) use hilo::{ejecutar_la_anotacion, ARGUMENTO_ANOTAR_HILO};
