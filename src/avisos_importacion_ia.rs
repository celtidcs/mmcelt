//! Lo que una importación de la IA no ha podido crear tal como venía.
//!
//! Antes la importación descartaba en silencio los nodos demasiado hondos, las conexiones que
//! nombraban un título inexistente o repetido y los tipos de relación desconocidos, y el agente
//! recibía «success». Ahora cada descarte deja su aviso, que la ventana de pegado muestra y el
//! servidor MCP devuelve al agente.

use crate::model::{Proyecto, TipoRelacion};
use crate::textos::{Idioma, Texto};

/// Un descarte o una sustitución hechos al importar lo que escribió una IA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AvisoImportacionIa {
    /// Nodos por debajo de la profundidad máxima, con su descendencia, que no se han creado.
    NodosDemasiadoHondos {
        /// Cuántos nodos se han quedado fuera.
        cuantos: usize,
    },
    /// Una conexión nombra un título que no tiene ningún nodo.
    ConexionSinExtremo {
        /// El título tal como lo escribió la IA.
        titulo: String,
    },
    /// Una conexión nombra un título que tienen varios nodos: no se sabe a cuál va.
    ConexionAmbigua {
        /// El título tal como lo escribió la IA.
        titulo: String,
    },
    /// Un tipo de relación que no se reconoce, sustituido por el de por defecto.
    RelacionDesconocida {
        /// El tipo tal como lo escribió la IA.
        valor: String,
    },
}

impl AvisoImportacionIa {
    /// El aviso explicado a la persona, en su idioma.
    pub(crate) fn en(&self, idioma: Idioma) -> String {
        match self {
            Self::NodosDemasiadoHondos { cuantos } => rellenar(
                Texto::AvisoIaNodosDemasiadoHondos.en(idioma),
                &[&cuantos.to_string()],
            ),
            Self::ConexionSinExtremo { titulo } => {
                rellenar(Texto::AvisoIaConexionSinExtremo.en(idioma), &[titulo])
            }
            Self::ConexionAmbigua { titulo } => {
                rellenar(Texto::AvisoIaConexionAmbigua.en(idioma), &[titulo])
            }
            Self::RelacionDesconocida { valor } => rellenar(
                Texto::AvisoIaRelacionDesconocida.en(idioma),
                // Un texto vacío da el tipo que se usa cuando no se reconoce el escrito.
                &[
                    valor,
                    TipoRelacion::desde_texto("").nombre_para_interfaz(idioma),
                ],
            ),
        }
    }
}

/// Un mapa importado de la IA con lo que no se ha podido crear tal como venía.
#[derive(Debug)]
pub(crate) struct ImportacionIa {
    /// El mapa ya construido y validado.
    pub(crate) proyecto: Proyecto,
    /// Los descartes y sustituciones, en el orden en que se hicieron.
    pub(crate) avisos: Vec<AvisoImportacionIa>,
}

/// Cuántos avisos de una importación caben en la barra de estado; los demás se cuentan.
///
/// Cinco se leen de un vistazo en una línea. El agente que importa por MCP los recibe todos.
pub(crate) const AVISOS_MAXIMOS_EN_LA_BARRA: usize = 5;

impl ImportacionIa {
    /// El aviso de la barra de estado tras importar, seguido de cada aviso de la importación.
    ///
    /// # Parámetros
    /// - `aviso`: lo que se diría si todo hubiera entrado tal cual.
    /// - `idioma`: la lengua de la interfaz.
    pub(crate) fn aviso_para_la_barra(&self, aviso: &str, idioma: Idioma) -> String {
        /// Separa el aviso general de cada aviso de la importación.
        const SEPARADOR: &str = " · ";
        let mut texto = aviso.to_string();
        for cada in self.avisos.iter().take(AVISOS_MAXIMOS_EN_LA_BARRA) {
            texto.push_str(SEPARADOR);
            texto.push_str(&cada.en(idioma));
        }
        // Mil conexiones rotas dejaban un aviso de ochenta mil caracteres: el resto se cuenta.
        let resto = self.avisos.len().saturating_sub(AVISOS_MAXIMOS_EN_LA_BARRA);
        if resto > 0 {
            texto.push_str(SEPARADOR);
            texto.push_str(&rellenar(
                Texto::AvisoIaYMas.en(idioma),
                &[&resto.to_string()],
            ));
        }
        texto
    }
}

/// Pone cada valor en un hueco `{}` de la plantilla, por orden.
///
/// Se hace parte a parte y no con `replacen`, para que un `{}` que traiga el propio título no
/// se tome por el hueco siguiente.
fn rellenar(plantilla: &str, valores: &[&str]) -> String {
    let mut texto = String::with_capacity(plantilla.len());
    let mut valores = valores.iter();
    let mut partes = plantilla.split("{}").peekable();
    while let Some(parte) = partes.next() {
        texto.push_str(parte);
        if partes.peek().is_some() {
            texto.push_str(valores.next().copied().unwrap_or_default());
        }
    }
    texto
}
