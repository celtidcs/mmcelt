//! Estado operativo de la comunicación con agentes de inteligencia artificial.
//!
//! Agrupa la sesión que la persona está preparando, el trabajador que realiza el envío y el
//! inventario de clientes disponibles. La estructura raíz de `eframe` ya no necesita conocer
//! cómo se inicializa ni qué campos forman conjuntamente este recorrido.

use crate::conectores::Agente;
use crate::envio_agente::{EnvioEnSegundoPlano, EstadoEnvio};
use crate::ui::sesion_agente_modal::EditorSesionAgente;
use std::path::PathBuf;

/// Encargo transitorio asociado exclusivamente al proyecto donde se redactó.
struct EncargoPreparado {
    /// Raíz canónica que identifica el ámbito del borrador mientras la aplicación está abierta.
    raiz_proyecto: PathBuf,
    /// Texto que se recuperará al reabrir la preparación o al elegir un agente.
    texto: String,
}

/// Estado completo del recorrido «Enviar a…» mientras la aplicación está abierta.
pub(crate) struct EstadoAgentes {
    /// Encargo preparado antes de elegir agente, aislado por la raíz donde se redactó.
    encargo_preparado: Option<EncargoPreparado>,
    /// Vista previa de un envío aún no confirmado; su presencia mantiene abierto el modal.
    pub(crate) editor_sesion: Option<EditorSesionAgente>,
    /// Fase de la confirmación, visible para impedir dobles clics y explicar la espera.
    pub(crate) envio: EstadoEnvio,
    /// Trabajador estable que prepara los archivos y abre la consola fuera del fotograma.
    pub(crate) trabajador: EnvioEnSegundoPlano,
    /// Agentes detectados en el equipo, o `None` mientras no se haya buscado.
    pub(crate) detectados: Option<Vec<Agente>>,
    /// Carpeta dentro de la cual podrán operar los agentes.
    pub(crate) espacio_de_trabajo: PathBuf,
    /// La carpeta de mapas que MMCelt propone por omisión, la única que el programa crea por su
    /// cuenta si falta al usarla. Las aplicaciones de prueba la dejan en `None` o la apuntan a
    /// una carpeta temporal, para no tocar nunca la carpeta de documentos real.
    pub(crate) carpeta_por_defecto: Option<PathBuf>,
    /// La preferencia y el archivo del mapa con que se calculó el espacio de trabajo mientras
    /// la ventana de conexiones sigue abierta: si no cambian, no se vuelve a calcular.
    pub(crate) espacio_calculado_para: Option<(String, Option<PathBuf>)>,
    /// Bloqueo del mapa mientras un agente trabaja en él.
    pub(crate) bloqueo: crate::bloqueo_por_agente::BloqueoPorAgente,
    /// Mira en otro hilo si el agente que tiene bloqueado el mapa ha terminado.
    pub(crate) fin_del_agente: crate::bloqueo_por_agente::TrabajadorDelFin,
    /// Lee en otro hilo lo que necesita la sesión con un agente.
    pub(crate) preparacion: crate::preparacion_del_envio::TrabajadorDePreparacion,
    /// Busca en otro hilo los agentes instalados.
    pub(crate) busqueda: crate::busqueda_de_agentes::BusquedaDeAgentes,
    /// El envío al que se vuelve al cerrar «Proyecto e instrucciones», si se dejó para
    /// configurar su encargo. Se cambia solo con sus operaciones.
    pub(crate) vuelta_al_envio: crate::ui::vuelta_al_envio::VueltaAlEnvio,
}

impl EstadoAgentes {
    /// Construye el recorrido inactivo y arranca su único trabajador estable.
    pub(crate) fn nuevo(ctx: egui::Context, espacio_de_trabajo: PathBuf) -> Self {
        Self {
            encargo_preparado: None,
            editor_sesion: None,
            envio: EstadoEnvio::Inactivo,
            trabajador: EnvioEnSegundoPlano::nuevo(ctx.clone()),
            busqueda: crate::busqueda_de_agentes::BusquedaDeAgentes::nueva(ctx.clone()),
            preparacion: crate::preparacion_del_envio::trabajador_de_preparacion(ctx.clone()),
            detectados: None,
            espacio_de_trabajo,
            carpeta_por_defecto: Some(crate::conectores::espacio_trabajo_sugerido()),
            espacio_calculado_para: None,
            bloqueo: Default::default(),
            fin_del_agente: crate::bloqueo_por_agente::trabajador_del_fin(ctx),
            vuelta_al_envio: Default::default(),
        }
    }

    /// Conserva un borrador para un proyecto concreto sin trasladarlo a otras carpetas.
    pub(crate) fn conservar_encargo_preparado(&mut self, raiz_proyecto: PathBuf, texto: String) {
        self.encargo_preparado = Some(EncargoPreparado {
            raiz_proyecto,
            texto,
        });
    }

    /// Devuelve el encargo de la raíz indicada o un borrador vacío si pertenece a otro proyecto.
    pub(crate) fn encargo_preparado_para(&self, raiz_proyecto: &std::path::Path) -> String {
        self.encargo_preparado
            .as_ref()
            .filter(|encargo| encargo.raiz_proyecto == raiz_proyecto)
            .map(|encargo| encargo.texto.clone())
            .unwrap_or_default()
    }
}
