//! # Adaptador de MMCelt para el núcleo de inspección
//!
//! Lo propio de MMCelt: cómo se construye la aplicación en limpio, qué fotograma dibuja, qué
//! añade al estado (tarjetas, foco, mapa, idioma) y qué acciones propias atiende (abrir y
//! guardar mapas). Todo lo demás lo pone la biblioteca de inspección.

pub(crate) mod acciones;
pub(crate) mod argumentos;
pub(crate) mod estado;

use crate::aplicacion::AplicacionMapaMental;
use inspeccion_egui::{
    AplicacionInspeccionable, CarpetaConfinada, CodigoDeFallo, Fallo, UltimoFotograma,
};

/// Carpeta, dentro de la autorizada, donde la aplicación inspeccionada guarda sus preferencias
/// y sus copias de recuperación en lugar del perfil de la persona.
pub(crate) const CARPETA_DE_DATOS: &str = ".mmcelt-inspeccion";

/// MMCelt preparada para que la inspeccionen.
pub(crate) struct AdaptadorMmcelt {
    /// La aplicación entera.
    app: AplicacionMapaMental,
    /// La única carpeta en la que se lee y se escribe.
    carpeta: CarpetaConfinada,
}

impl AdaptadorMmcelt {
    /// Construye la aplicación en limpio dentro de la carpeta autorizada.
    ///
    /// # Parámetros
    /// - `ctx`: el contexto de `egui` de la sesión.
    /// - `opciones`: la carpeta y el idioma pedidos.
    ///
    /// # Errores
    /// [`CodigoDeFallo::EscrituraFallida`] si no se puede crear la carpeta de datos.
    pub(crate) fn nuevo(
        ctx: &egui::Context,
        opciones: &argumentos::OpcionesDeInspeccion,
    ) -> Result<Self, Fallo> {
        let datos = opciones.carpeta.raiz().join(CARPETA_DE_DATOS);
        std::fs::create_dir_all(&datos).map_err(|error| {
            Fallo::nuevo(
                CodigoDeFallo::EscrituraFallida,
                format!("no se pudo crear {}: {error}", datos.display()),
            )
        })?;
        let app = crate::aplicacion::aplicacion_para_inspeccion(ctx, opciones.idioma, datos);
        Ok(Self {
            app,
            carpeta: opciones.carpeta.clone(),
        })
    }

    /// La aplicación, para las pruebas.
    #[cfg(test)]
    pub(crate) fn app(&self) -> &AplicacionMapaMental {
        &self.app
    }
}

impl AplicacionInspeccionable for AdaptadorMmcelt {
    fn fotograma(&mut self, ui: &mut egui::Ui) {
        crate::aplicacion::fotograma(&mut self.app, ui);
    }

    fn estado_propio(&self, ultimo: &UltimoFotograma) -> serde_json::Value {
        estado::componer(&self.app, &self.carpeta, ultimo)
    }

    fn accion_propia(
        &mut self,
        nombre: &str,
        datos: &serde_json::Value,
    ) -> Option<Result<serde_json::Value, Fallo>> {
        acciones::atender(&mut self.app, &self.carpeta, nombre, datos)
    }

    fn trabajos_pendientes(&self) -> bool {
        acciones::trabajos_pendientes(&self.app)
    }

    fn titulo_de_la_ventana(&self) -> Option<String> {
        Some(crate::titulo_de_la_ventana(self.app.idioma()))
    }
}
