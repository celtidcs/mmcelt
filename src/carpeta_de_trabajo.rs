//! La carpeta visible que MMCelt deja en la carpeta de trabajo para la persona.
//!
//! Lo que la persona puede querer mirar, guardar o borrar (el historial de encargos, lo enviado
//! a cada agente y las copias de seguridad de los mapas) vive en una sola carpeta con un nombre
//! en su idioma, con un léame que explica cada cosa. Lo que solo usa MMCelt sigue en la carpeta
//! oculta `.mmcelt`.
//!
//! Los nombres se traducen, así que una carpeta creada en un idioma tiene que seguir sirviendo
//! cuando la persona cambia a otro: `nombre_elegido` reutiliza la que ya exista con cualquiera
//! de sus nombres antes de crear otra. Esa decisión es pura y no mira el disco.

use crate::textos::{Idioma, Texto};
use std::path::{Path, PathBuf};

/// Copias de los mapas y de sus documentos para la IA antes de que un agente los sobrescriba.
pub(crate) mod copias_de_los_mapas;
/// El léame que explica a la persona cada elemento de la carpeta de trabajo.
pub(crate) mod leeme;
/// Marcas de fecha y hora local en los nombres, y desempate de los nombres repetidos.
pub(crate) mod marcas_de_tiempo;

/// Los nombres de un elemento visible en todos los idiomas de la interfaz.
///
/// # Parámetros
/// - `texto`: el nombre traducible del elemento, por ejemplo [`Texto::CarpetaDeLosEnvios`].
pub(crate) fn nombres_en_todos_los_idiomas(texto: Texto) -> impl Iterator<Item = &'static str> {
    Idioma::TODOS
        .into_iter()
        .map(move |idioma| texto.en(idioma))
}

/// El nombre que debe llevar un elemento visible, sabiendo qué hay ya en su carpeta.
///
/// Si ya existe con el nombre del idioma actual, ese. Si no, el primero que exista con el
/// nombre de otro idioma, para no partir el trabajo en dos carpetas al cambiar de idioma. Si no
/// existe con ninguno, el del idioma actual, que es con el que se creará.
///
/// # Parámetros
/// - `texto`: el nombre traducible del elemento.
/// - `idioma`: el de la interfaz.
/// - `existentes`: los nombres de lo que hay en la carpeta donde vive el elemento.
pub(crate) fn nombre_elegido(texto: Texto, idioma: Idioma, existentes: &[String]) -> &'static str {
    let existe = |nombre: &str| existentes.iter().any(|existente| existente == nombre);
    let actual = texto.en(idioma);
    if existe(actual) {
        return actual;
    }
    nombres_en_todos_los_idiomas(texto)
        .find(|nombre| existe(nombre))
        .unwrap_or(actual)
}

/// Dice si un nombre es el de la carpeta visible de la persona, en cualquier idioma y sin
/// distinguir mayúsculas.
///
/// Lo usa el servidor MCP para no ofrecer como mapas de trabajo las copias de seguridad y para
/// no dejar que un agente escriba en ella. No distingue mayúsculas porque en Windows otra caja
/// nombra la misma carpeta: «trabajo con agentes» es «Trabajo con agentes». Se compara en
/// minúsculas de Unicode, porque los nombres en ruso no son ASCII.
pub(crate) fn es_la_carpeta_para_personas(nombre: &str) -> bool {
    let buscado = nombre.to_lowercase();
    nombres_en_todos_los_idiomas(Texto::CarpetaTrabajoConAgentes)
        .any(|propio| propio.to_lowercase() == buscado)
}

/// Los nombres de lo que hay en una carpeta; ninguno si no existe o no se puede leer.
fn nombres_en(carpeta: &Path) -> Vec<String> {
    let Ok(entradas) = std::fs::read_dir(carpeta) else {
        return Vec::new();
    };
    entradas
        .flatten()
        .filter_map(|entrada| entrada.file_name().to_str().map(str::to_string))
        .collect()
}

/// Las rutas de un elemento visible que existen en una carpeta, con el nombre de cualquier
/// idioma. Sirve para leer lo que se escribió con otro idioma de la interfaz.
///
/// # Parámetros
/// - `carpeta`: donde se busca.
/// - `texto`: el nombre traducible del elemento.
pub(crate) fn rutas_existentes(carpeta: &Path, texto: Texto) -> Vec<PathBuf> {
    let existentes = nombres_en(carpeta);
    let mut rutas: Vec<PathBuf> = nombres_en_todos_los_idiomas(texto)
        .filter(|nombre| existentes.iter().any(|existente| existente == nombre))
        .map(|nombre| carpeta.join(nombre))
        .collect();
    rutas.dedup();
    rutas
}

/// La carpeta visible de un proyecto, con el idioma en que se nombra lo que contiene.
///
/// Construirla no crea nada en el disco: solo decide los nombres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CarpetaParaPersonas {
    /// Ruta de la carpeta, exista ya o no.
    ruta: PathBuf,
    /// Idioma de la interfaz, con el que se nombra lo que aún no existe.
    idioma: Idioma,
}

impl CarpetaParaPersonas {
    /// La carpeta visible de la carpeta de trabajo `raiz`, reutilizando la que ya exista.
    ///
    /// # Parámetros
    /// - `raiz`: la carpeta de trabajo del proyecto.
    /// - `idioma`: el de la interfaz.
    pub(crate) fn en(raiz: &Path, idioma: Idioma) -> Self {
        let nombre = nombre_elegido(Texto::CarpetaTrabajoConAgentes, idioma, &nombres_en(raiz));
        Self {
            ruta: raiz.join(nombre),
            idioma,
        }
    }

    /// La ruta de la carpeta.
    pub(crate) fn ruta(&self) -> &Path {
        &self.ruta
    }

    /// El idioma con que se nombra lo que aún no existe.
    pub(crate) fn idioma(&self) -> Idioma {
        self.idioma
    }

    /// La ruta de un elemento de la carpeta, reutilizando el que ya exista en otro idioma.
    ///
    /// # Parámetros
    /// - `texto`: el nombre traducible del elemento, por ejemplo
    ///   [`Texto::NombreDelHistorialDeEncargos`].
    pub(crate) fn ruta_de(&self, texto: Texto) -> PathBuf {
        self.ruta
            .join(nombre_elegido(texto, self.idioma, &nombres_en(&self.ruta)))
    }
}
