//! # Presentación gráfica de MMCelt
//!
//! Los módulos de esta carpeta dibujan el lienzo, los paneles y las ventanas de `egui`. El estado
//! raíz pertenece a [`crate::aplicacion`], que es un módulo hermano: la presentación no obtiene
//! acceso privilegiado a sus invariantes por la jerarquía de módulos.

pub mod ai_modal;
pub(crate) mod apertura_del_mapa;
pub mod ayuda_textos;
pub mod canvas;
pub mod conexiones_modal;
pub(crate) mod dialogo_de_cierre;
pub mod dialogos;
pub(crate) mod estado_agentes;
pub(crate) mod estado_persistencia;
pub(crate) mod estado_version_nueva;
pub(crate) mod guardado_del_mapa;
pub mod help_system;
pub(crate) mod menu_contextual_nodo;
pub(crate) mod paso_a_paso;
pub mod proyecto_ia_modal;
pub mod sesion_agente_modal;
pub mod sidebar;
pub(crate) mod suelta_de_nodo;
pub mod toolbar;
/// Vuelta a la ventana de envío después de configurar el encargo desde ella.
pub(crate) mod vuelta_al_envio;

/// Representación legible de una ruta, sin los prefijos técnicos del sistema operativo.
///
/// Vive en el modelo, porque también la usan la conexión con los agentes y su lanzador, que no
/// deben depender de la interfaz; aquí se reexporta para las ventanas que ya la llaman por este
/// nombre.
pub(crate) use crate::model::limpiar_ruta_para_interfaz;

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn limpiar_ruta_retira_prefijo_verbatim_de_windows() {
        assert_eq!(
            limpiar_ruta_para_interfaz(Path::new(r"\\?\O:\pruebas_mmcelt\AGENTS.md")),
            r"O:\pruebas_mmcelt\AGENTS.md"
        );
    }

    #[test]
    fn limpiar_ruta_retira_prefijo_unc_de_windows() {
        assert_eq!(
            limpiar_ruta_para_interfaz(Path::new(r"\\?\UNC\servidor\recurso\AGENTS.md")),
            r"\\servidor\recurso\AGENTS.md"
        );
    }

    #[test]
    fn limpiar_ruta_conserva_rutas_estandar() {
        assert_eq!(
            limpiar_ruta_para_interfaz(Path::new(r"O:\pruebas_mmcelt\AGENTS.md")),
            r"O:\pruebas_mmcelt\AGENTS.md"
        );
    }
}
