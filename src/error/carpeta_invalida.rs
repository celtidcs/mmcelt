//! Construcción y consulta con nombre del error de una carpeta que no puede usarse como proyecto.
//!
//! Es el único sitio donde se compone [`AppError::CarpetaProyectoInvalida`] a mano: quien
//! necesita el error lo pide con [`AppError::carpeta_proyecto_invalida`], y quien necesita
//! mirar dentro lo lee con [`AppError::carpeta_invalida`].

use super::{AppError, MotivoCarpetaInvalida};
use std::path::{Path, PathBuf};

impl AppError {
    /// Crea el error de una carpeta que no puede usarse como proyecto.
    ///
    /// # Parámetros
    /// - `ruta`: la carpeta concreta que se intentó usar.
    /// - `motivo`: por qué no vale.
    pub(crate) fn carpeta_proyecto_invalida(
        ruta: impl Into<PathBuf>,
        motivo: MotivoCarpetaInvalida,
    ) -> Self {
        Self::CarpetaProyectoInvalida {
            ruta: ruta.into(),
            motivo,
        }
    }

    /// Devuelve la carpeta y el motivo si el error es el de una carpeta que no puede usarse como
    /// proyecto, o `None` si es otro error.
    pub(crate) fn carpeta_invalida(&self) -> Option<(&Path, &MotivoCarpetaInvalida)> {
        match self {
            Self::CarpetaProyectoInvalida { ruta, motivo } => Some((ruta.as_path(), motivo)),
            _ => None,
        }
    }
}
