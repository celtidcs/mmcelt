//! Abre, escanea e importa mapas sin detener la interfaz.
//!
//! Leer un mapa grande, recorrer una carpeta para escanearla o interpretar un documento OPML
//! o FreeMind puede tardar, sobre todo en una unidad de red o sincronizada, y mientras tanto la
//! ventana no respondía. Aquí un único trabajador estable recibe la petición, prepara el mapa y
//! devuelve el resultado ya listo para colocarlo ([`TrabajadorUnico`]); la interfaz lo recoge en
//! un fotograma posterior. Si no se puede crear el hilo, se prepara en el momento, como antes.

use crate::error::AppError;
use crate::model::Proyecto;
use crate::textos::{Idioma, Texto};
use crate::trabajador_unico::{Tarea, TrabajadorUnico};
use std::path::PathBuf;
use std::sync::Arc;

/// Lee un mapa de un archivo y se puede compartir con otro hilo.
pub(crate) use crate::proyectos::LectorDeMapas;

/// Qué se pide abrir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ClaseDeApertura {
    /// Un mapa de MMCelt, que pasa a tener ese archivo.
    Abrir,
    /// Una carpeta, de la que se hace un mapa.
    Escanear,
    /// Un documento OPML.
    ImportarOpml,
    /// Un documento FreeMind.
    ImportarFreemind,
}

/// Una apertura pedida.
pub(crate) struct PeticionDeApertura {
    /// Qué se abre.
    pub clase: ClaseDeApertura,
    /// El archivo o la carpeta elegidos.
    pub ruta: PathBuf,
    /// El idioma de la persona, para el aviso y para lo que el escaneo escribe en el mapa.
    pub idioma: Idioma,
}

/// Lo que queda tras preparar una apertura.
pub(crate) enum MapaAbierto {
    /// El mapa está listo para sustituir al abierto.
    Listo {
        /// El mapa preparado, en el montón: es mucho mayor que las otras variantes.
        proyecto: Box<Proyecto>,
        /// El archivo que pasa a tener, si lo tiene.
        archivo: Option<PathBuf>,
        /// Lo que se dice en la barra de estado al colocarlo.
        aviso: String,
    },
    /// No se pudo preparar: el error y el contexto con que se informa.
    Fallo {
        /// Lo que falló.
        error: AppError,
        /// Qué se estaba haciendo.
        contexto: Texto,
    },
    /// El documento no se pudo interpretar; se dice en la barra de estado.
    SinInterpretar(Texto),
}

/// Prepara una apertura. Es lo único que el trabajador sabe hacer.
pub(crate) type Abridor = Tarea<PeticionDeApertura, MapaAbierto>;

/// El abridor de verdad: lee los mapas con `lector` y escanea e importa en el disco.
pub(crate) fn abridor_con(lector: LectorDeMapas) -> Abridor {
    Arc::new(move |peticion| preparar(&lector, peticion))
}

/// El aviso de una carpeta escaneada: si algo no se pudo leer, cuánto.
pub(crate) fn aviso_del_escaneo(ruta: &str, sin_leer: usize, idioma: Idioma) -> String {
    if sin_leer == 0 {
        Texto::AvisoRepositorioMapeado
            .en(idioma)
            .replace("{}", ruta)
    } else {
        Texto::AvisoRepositorioMapeadoConOmisiones
            .en(idioma)
            .replace("{}", ruta)
            .replace("{n}", &sin_leer.to_string())
    }
}

/// Prepara una apertura según su clase.
fn preparar(lector: &LectorDeMapas, peticion: &PeticionDeApertura) -> MapaAbierto {
    let ruta = &peticion.ruta;
    let ruta_texto = ruta.display().to_string();
    match peticion.clase {
        ClaseDeApertura::Abrir => match lector(ruta.as_path()) {
            Ok(proyecto) => MapaAbierto::Listo {
                proyecto: Box::new(proyecto),
                archivo: Some(ruta.clone()),
                aviso: Texto::AvisoArchivoAbierto
                    .en(peticion.idioma)
                    .replace("{}", &ruta_texto),
            },
            Err(error) => MapaAbierto::Fallo {
                error,
                contexto: Texto::ContextoAbrirMapaMental,
            },
        },
        ClaseDeApertura::Escanear => {
            match crate::escaner_repositorio::escanear_carpeta(ruta, peticion.idioma) {
                Ok(escaneada) => MapaAbierto::Listo {
                    proyecto: Box::new(escaneada.proyecto),
                    archivo: None,
                    aviso: aviso_del_escaneo(&ruta_texto, escaneada.sin_leer, peticion.idioma),
                },
                Err(error) => MapaAbierto::Fallo {
                    error,
                    contexto: Texto::ContextoEscanearCarpeta,
                },
            }
        }
        ClaseDeApertura::ImportarOpml => {
            crate::exportacion_opml_comando::preparar_importacion(ruta, peticion.idioma)
        }
        ClaseDeApertura::ImportarFreemind => {
            crate::exportacion_freemind_comando::preparar_importacion(ruta, peticion.idioma)
        }
    }
}

/// El nombre del hilo que prepara las aperturas.
const NOMBRE_DEL_HILO: &str = "mmcelt-apertura";

/// El trabajador de aperturas y la apertura pedida que aún no se ha recogido.
pub(crate) type AperturaEnSegundoPlano = TrabajadorUnico<PeticionDeApertura, MapaAbierto>;

/// Arranca el trabajador de aperturas, que abre con `abridor` y despierta a `ctx` al terminar.
pub(crate) fn trabajador_de_aperturas(
    ctx: egui::Context,
    abridor: Abridor,
) -> AperturaEnSegundoPlano {
    TrabajadorUnico::nuevo(ctx, NOMBRE_DEL_HILO, abridor)
}
