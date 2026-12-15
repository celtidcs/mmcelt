//! Lee del disco lo que necesita la sesión de un agente sin detener la interfaz.
//!
//! Preparar la sesión lee la configuración del proyecto, sus reglas comunes, las fuentes de
//! instrucciones nativas y confirma el ejecutable del agente. En una unidad lenta la ventana
//! dejaba de responder mientras tanto. Aquí lo lee un trabajador ([`TrabajadorUnico`]); la
//! interfaz abre la ventana de la sesión cuando llega la lectura, con el mapa de ese momento.

use crate::conectores::Agente;
use crate::error::AppResult;
use crate::lanzador_agentes::EjecutableConfirmado;
use crate::proyecto_trabajo::carpeta_por_defecto::crear_la_carpeta_por_defecto_si_falta;
use crate::proyecto_trabajo::{ContextoProyecto, RepositorioProyecto};
use crate::sesiones_agentes::{
    cargar_reglas_comunes, detectar_fuentes_nativas, FuenteInstrucciones,
};
use crate::textos::Idioma;
use crate::trabajador_unico::{Tarea, TrabajadorUnico};
use std::path::PathBuf;
use std::sync::Arc;

/// El nombre del hilo que prepara las sesiones.
const NOMBRE_DEL_HILO: &str = "mmcelt-preparacion-del-envio";

/// Qué leer para preparar la sesión de un agente.
pub(crate) struct PeticionDePreparacion {
    /// El agente al que se envía.
    pub agente: Agente,
    /// La carpeta de trabajo del proyecto.
    pub espacio: PathBuf,
    /// La carpeta de mapas que MMCelt propone por omisión, que se crea si es la de trabajo y
    /// falta; `None` si no se conoce.
    pub carpeta_por_defecto: Option<PathBuf>,
    /// La carpeta del proyecto abierto en el editor de instrucciones, si lo está: de ese
    /// proyecto valen las reglas y el encargo del editor, sin leerlos del disco.
    pub raiz_del_editor: Option<PathBuf>,
    /// El idioma de la interfaz, que es el del documento mientras la persona no elija otro para
    /// el proyecto.
    pub idioma_defecto: Idioma,
}

/// Lo leído del disco de un proyecto que no está abierto en el editor.
pub(crate) struct LeidoDelProyecto {
    /// Las reglas comunes del proyecto.
    pub reglas: String,
    /// Las fuentes de instrucciones nativas.
    pub fuentes: Vec<FuenteInstrucciones>,
    /// El idioma del documento.
    pub idioma: Idioma,
    /// El encargo guardado en la configuración.
    pub encargo: String,
}

/// Lo que se leyó para preparar la sesión.
pub(crate) struct LecturaDelEnvio {
    /// El agente al que se envía.
    pub agente: Agente,
    /// El proyecto en el que trabajará.
    pub contexto: ContextoProyecto,
    /// El ejecutable de su consola, si la tiene.
    pub ejecutable_confirmado: Option<EjecutableConfirmado>,
    /// Lo leído del proyecto, o `None` si es el del editor de instrucciones.
    pub leido: Option<LeidoDelProyecto>,
}

/// Lee lo que necesita la sesión. Es lo que hace el trabajador de preparación.
///
/// # Errores
/// Los de leer la configuración del proyecto, sus reglas o sus fuentes, los de confirmar el
/// ejecutable del agente y el de crear la carpeta de mapas por omisión cuando es la de trabajo
/// y falta.
pub(crate) fn leer_para_el_envio(peticion: &PeticionDePreparacion) -> AppResult<LecturaDelEnvio> {
    crear_la_carpeta_por_defecto_si_falta(
        &peticion.espacio,
        peticion.carpeta_por_defecto.as_deref(),
    )?;
    let contexto = RepositorioProyecto::contexto_para_vista_previa(&peticion.espacio)?;
    let ejecutable_confirmado = peticion
        .agente
        .cli
        .as_ref()
        .map(|_| crate::lanzador_agentes::confirmar_ejecutable(&peticion.agente, contexto.raiz()))
        .transpose()?;
    let es_el_del_editor = peticion.raiz_del_editor.as_deref() == Some(contexto.raiz());
    let leido = if es_el_del_editor {
        None
    } else {
        let reglas = cargar_reglas_comunes(&contexto)?;
        let fuentes = detectar_fuentes_nativas(&contexto)?;
        let configuracion = crate::configuracion_agente_proyecto::cargar_configuracion(&contexto)?;
        Some(LeidoDelProyecto {
            reglas,
            fuentes,
            idioma: crate::configuracion_agente_proyecto::idioma_del_documento(
                &configuracion,
                peticion.idioma_defecto,
            ),
            encargo: configuracion.encargo,
        })
    };
    Ok(LecturaDelEnvio {
        agente: peticion.agente.clone(),
        contexto,
        ejecutable_confirmado,
        leido,
    })
}

/// El trabajador que prepara las sesiones.
pub(crate) type TrabajadorDePreparacion =
    TrabajadorUnico<PeticionDePreparacion, AppResult<LecturaDelEnvio>>;

/// Arranca el trabajador de preparación, que despierta a `ctx` al terminar cada lectura.
pub(crate) fn trabajador_de_preparacion(ctx: egui::Context) -> TrabajadorDePreparacion {
    trabajador_de_preparacion_con(ctx, Arc::new(leer_para_el_envio))
}

/// Arranca el trabajador de preparación con la forma de leer `tarea`.
pub(crate) fn trabajador_de_preparacion_con(
    ctx: egui::Context,
    tarea: Tarea<PeticionDePreparacion, AppResult<LecturaDelEnvio>>,
) -> TrabajadorDePreparacion {
    TrabajadorUnico::nuevo(ctx, NOMBRE_DEL_HILO, tarea)
}
