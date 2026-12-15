//! Casos de uso de persistencia que separan la interfaz gráfica del disco.
//!
//! La interfaz elige rutas mediante los diálogos nativos y presenta el resultado. Este módulo
//! decide cómo se abre, guarda o exporta un mapa y cómo se preparan sus carpetas. Así, el mismo
//! recorrido puede probarse con un repositorio en memoria sin abrir ventanas ni crear archivos.

#[cfg(test)]
use crate::error::AppError;
use crate::error::AppResult;
use crate::model::Proyecto;
use crate::textos::Idioma;
use std::path::Path;
use std::sync::Arc;

/// Escribe un mapa en un archivo y se puede compartir con otro hilo.
///
/// Es lo que usa el trabajador de guardado: la interfaz le entrega la copia del mapa y el
/// destino, y el escritor hace la escritura en ese hilo.
pub(crate) type EscritorDeMapas = Arc<dyn Fn(&Proyecto, &Path) -> AppResult<()> + Send + Sync>;

/// Lee y valida un mapa de un archivo y se puede compartir con otro hilo.
///
/// Es lo que usa el trabajador de aperturas para abrir un mapa sin detener la interfaz.
pub(crate) type LectorDeMapas = Arc<dyn Fn(&Path) -> AppResult<Proyecto> + Send + Sync>;

/// Lectura y escritura del archivo principal de un mapa.
pub trait RepositorioMapas {
    /// Abre y valida un mapa almacenado.
    fn abrir(&self, ruta: &Path) -> AppResult<Proyecto>;

    /// Guarda un mapa de forma segura.
    fn guardar(&self, proyecto: &Proyecto, ruta: &Path) -> AppResult<()>;
}

/// Preparación de carpetas elegidas como espacio de trabajo.
pub trait PreparadorCarpetas {
    /// Crea una carpeta de trabajo, incluidas las carpetas intermedias necesarias.
    fn preparar_carpeta(&self, ruta: &Path) -> AppResult<()>;
}

/// Escritura de documentos derivados o auxiliares de un mapa.
pub trait RepositorioDocumentos {
    /// Exporta el mapa al formato de intercambio con agentes.
    fn exportar(&self, proyecto: &Proyecto, ruta: &Path, idioma: Idioma) -> AppResult<()>;

    /// Guarda un documento perteneciente al proyecto y prepara su carpeta.
    fn guardar_documento(&self, ruta: &Path, contenido: &[u8]) -> AppResult<()>;
}

/// Lee bytes para el vigilante sin devolver esa responsabilidad a la capa gráfica.
pub fn leer_bytes(ruta: &Path) -> AppResult<Vec<u8>> {
    crate::storage::leer_bytes(ruta)
}

/// Calcula la huella de un archivo mediante la capa de persistencia.
pub fn huella(ruta: &Path) -> Option<u64> {
    crate::storage::huella_del_archivo(ruta)
}

impl Proyecto {
    /// Deduce la carpeta del proyecto de código al que se refiere el mapa, mirando el disco.
    ///
    /// Es [`Proyecto::carpeta_comun_de_los_archivos`] con la respuesta real del sistema de
    /// archivos. Vive aquí, y no en el modelo, porque consulta el disco.
    ///
    /// # Para qué sirve
    ///
    /// Para **proponer** un destino al guardar, no para elegirlo. Un mapa de un proyecto
    /// suele querer vivir junto a ese proyecto, y sugerir esa carpeta ahorra al usuario
    /// navegar hasta ella.
    ///
    /// La sugerencia nunca se aplica sola. Escribir por iniciativa propia en una carpeta
    /// deducida podría colar archivos dentro de un repositorio ajeno sin que el usuario
    /// se diera cuenta, así que la decisión sigue siendo suya: la carpeta solo llega
    /// preseleccionada al diálogo de guardar.
    ///
    /// # Devuelve
    /// La carpeta común a todas las rutas del mapa, o `None` si el mapa no referencia
    /// ningún archivo, si las rutas no comparten raíz (por ejemplo, unidades distintas en
    /// Windows) o si la carpeta deducida ya no existe en el disco: la ruta pudo escribirla una
    /// IA que se la inventó, o proceder de otro equipo.
    pub fn carpeta_proyecto_sugerida(&self) -> Option<std::path::PathBuf> {
        self.carpeta_comun_de_los_archivos(Path::is_dir)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::path::PathBuf;

    #[derive(Default)]
    struct RepositorioEnMemoria {
        mapas: RefCell<HashMap<PathBuf, Proyecto>>,
        carpetas: RefCell<Vec<PathBuf>>,
    }

    impl RepositorioMapas for RepositorioEnMemoria {
        fn abrir(&self, ruta: &Path) -> AppResult<Proyecto> {
            self.mapas.borrow().get(ruta).cloned().ok_or_else(|| {
                AppError::lectura(
                    ruta,
                    std::io::Error::new(std::io::ErrorKind::NotFound, "mapa inexistente"),
                )
            })
        }

        fn guardar(&self, proyecto: &Proyecto, ruta: &Path) -> AppResult<()> {
            self.mapas
                .borrow_mut()
                .insert(ruta.to_path_buf(), proyecto.clone());
            Ok(())
        }
    }

    impl PreparadorCarpetas for RepositorioEnMemoria {
        fn preparar_carpeta(&self, ruta: &Path) -> AppResult<()> {
            self.carpetas.borrow_mut().push(ruta.to_path_buf());
            Ok(())
        }
    }

    #[test]
    fn proyectos_abre_guarda_y_propaga_errores_sin_tocar_el_disco() {
        let repositorio = RepositorioEnMemoria::default();
        let ruta = Path::new("memoria/proyecto.mmcelt");
        let proyecto = Proyecto::nuevo_vacio("Mapa en memoria");

        repositorio
            .guardar(&proyecto, ruta)
            .expect("guardar en memoria");
        let abierto = repositorio.abrir(ruta).expect("abrir desde memoria");
        assert_eq!(abierto.title, "Mapa en memoria");

        let carpeta = Path::new("memoria/proyecto");
        repositorio
            .preparar_carpeta(carpeta)
            .expect("preparar la carpeta lógica");
        assert_eq!(repositorio.carpetas.borrow().as_slice(), [carpeta]);

        let error = repositorio
            .abrir(Path::new("memoria/ausente.mmcelt"))
            .expect_err("el error del repositorio no debe ocultarse");
        assert!(matches!(error, AppError::Lectura { .. }));
    }
}
