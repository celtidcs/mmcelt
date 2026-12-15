//! Poda de las copias de seguridad: de cada archivo se conservan solo las más recientes.
//!
//! Hasta ahora las copias se acumulaban sin límite: en una prueba real quedaron 48 junto a un
//! solo mapa. La decisión de qué se borra es pura y no mira el disco: `sobrantes` recibe las
//! copias con su orden, sacado del nombre, y la que se acaba de hacer, y devuelve las que pasan
//! de la cifra elegida. La que se acaba de hacer no se borra nunca.
//!
//! El orden sale del nombre y no de la fecha de modificación: copiar un archivo puede conservar
//! la fecha del original, y una copia que la persona abre y vuelve a guardar cambiaría de
//! puesto. Y solo se borra lo que tiene el nombre exacto de una copia de ese mismo original:
//! cualquier otro archivo de la carpeta queda fuera de la poda.

use super::nombre_de_la_copia::{prefijo_de_las_copias, TERMINACION_DE_LAS_COPIAS};
use std::path::{Path, PathBuf};

/// Lugar de una copia en el tiempo: su marca, de ancho fijo para que el orden del texto sea el
/// cronológico, y el número de repetición que distingue a las que comparten marca (1 para la
/// que no lleva ninguno).
pub(crate) type OrdenDeLaCopia = (String, u32);

/// Cifras de la fecha en la marca de una copia de configuración: `AAAAMMDD`, el `%Y%m%d` del
/// formato de [`super`].
const CIFRAS_DE_LA_FECHA: usize = 8;

/// Cifras de la hora en la marca de una copia de configuración: `HHMMSS`, el `%H%M%S` del
/// formato de [`super`].
const CIFRAS_DE_LA_HORA: usize = 6;

/// Las copias que sobran: la que se acaba de hacer se queda siempre, y de las demás, las más
/// recientes hasta completar `conservar`.
///
/// La copia recién hecha se aparta antes de ordenar, porque el orden sale de una marca en hora
/// local: si el reloj retrocede (cambio de horario, de zona o ajuste manual), la copia nueva
/// lleva una marca anterior a las que ya había y, ordenada con ellas, sería la primera en
/// borrarse. Entre las demás, el orden del nombre sigue siendo el criterio.
///
/// # Parámetros
/// - `copias`: cada copia con su orden, en cualquier orden. Puede incluir la recién hecha.
/// - `conservar`: cuántas copias se quedan, contando la recién hecha. Nunca menos de
///   [`crate::preferencias::COPIAS_DE_SEGURIDAD_MINIMAS`].
/// - `recien_hecha`: la copia que se acaba de hacer, que no se borra nunca.
///
/// # Devuelve
/// Las rutas que hay que borrar, de la más reciente a la más antigua.
pub(crate) fn sobrantes(
    mut copias: Vec<(OrdenDeLaCopia, PathBuf)>,
    conservar: usize,
    recien_hecha: &Path,
) -> Vec<PathBuf> {
    copias.retain(|(_, ruta)| ruta != recien_hecha);
    copias.sort_by(|una, otra| otra.0.cmp(&una.0));
    let otras_que_se_quedan = conservar
        .max(crate::preferencias::COPIAS_DE_SEGURIDAD_MINIMAS)
        .saturating_sub(1);
    copias
        .into_iter()
        .skip(otras_que_se_quedan)
        .map(|(_, ruta)| ruta)
        .collect()
}

/// Dice si `nombre` es una copia de configuración del original cuyo prefijo es `prefijo`, y
/// cuál es su orden.
///
/// Una copia se llama `<prefijo>AAAAMMDD-HHMMSS.bak` o, si coincidió en el segundo con otra,
/// `<prefijo>AAAAMMDD-HHMMSS-N.bak`.
///
/// # Parámetros
/// - `prefijo`: el del original, por ejemplo `config.toml.`.
/// - `nombre`: el nombre de un archivo de la misma carpeta.
///
/// # Devuelve
/// El orden de la copia, o `None` si el nombre no es exactamente el de una copia de ese
/// original.
pub(crate) fn orden_de_una_copia_de_configuracion(
    prefijo: &str,
    nombre: &str,
) -> Option<OrdenDeLaCopia> {
    let resto = nombre
        .strip_prefix(prefijo)?
        .strip_suffix(TERMINACION_DE_LAS_COPIAS)?;
    let fecha = resto.get(..CIFRAS_DE_LA_FECHA)?;
    let resto = resto.get(CIFRAS_DE_LA_FECHA..)?.strip_prefix('-')?;
    let hora = resto.get(..CIFRAS_DE_LA_HORA)?;
    let resto = resto.get(CIFRAS_DE_LA_HORA..)?;
    if !solo_cifras(fecha) || !solo_cifras(hora) {
        return None;
    }
    let repeticion = if resto.is_empty() {
        1
    } else {
        let numero = resto
            .strip_prefix('-')
            .filter(|numero| solo_cifras(numero))?;
        numero.parse().ok()?
    };
    Some((format!("{fecha}-{hora}"), repeticion))
}

/// Dice si un texto no vacío está hecho solo de cifras ASCII.
pub(crate) fn solo_cifras(texto: &str) -> bool {
    !texto.is_empty() && texto.bytes().all(|byte| byte.is_ascii_digit())
}

/// Borra las copias de configuración de `ruta` que pasan de las que eligió el usuario.
///
/// # Parámetros
/// - `ruta`: el original.
/// - `recien_hecha`: la copia que se acaba de hacer, que no se borra nunca.
///
/// # Efectos secundarios
/// Borra archivos de la carpeta de `ruta`; un fallo se registra y no detiene nada.
pub(crate) fn podar_las_copias_junto_al_original(ruta: &Path, recien_hecha: &Path) {
    podar_junto_al_original(
        ruta,
        crate::preferencias::copias_de_seguridad_elegidas(),
        recien_hecha,
    );
}

/// Borra las copias de configuración de `ruta` que pasan de `conservar`.
///
/// Solo mira la carpeta del original y solo toca los archivos que
/// [`orden_de_una_copia_de_configuracion`] reconoce como copias suyas. La copia
/// `recien_hecha` no se borra nunca, aunque su marca sea la más antigua.
///
/// # Efectos secundarios
/// Borra archivos; un fallo se registra y no detiene los demás borrados.
pub(crate) fn podar_junto_al_original(ruta: &Path, conservar: usize, recien_hecha: &Path) {
    let (Some(carpeta), Some(prefijo)) = (ruta.parent(), prefijo_de_las_copias(ruta)) else {
        return;
    };
    let copias = copias_en(carpeta, |nombre| {
        orden_de_una_copia_de_configuracion(&prefijo, nombre)
    });
    borrar_registrando(sobrantes(copias, conservar, recien_hecha));
}

/// Los archivos de una carpeta que `orden` reconoce como copias, con su orden.
///
/// Una carpeta que no existe o no se puede leer no tiene copias: no hay nada que podar.
pub(crate) fn copias_en(
    carpeta: &Path,
    orden: impl Fn(&str) -> Option<OrdenDeLaCopia>,
) -> Vec<(OrdenDeLaCopia, PathBuf)> {
    let Ok(entradas) = std::fs::read_dir(carpeta) else {
        return Vec::new();
    };
    entradas
        .flatten()
        .filter(|entrada| entrada.file_type().is_ok_and(|tipo| tipo.is_file()))
        .filter_map(|entrada| {
            let nombre = entrada.file_name();
            let lugar = orden(nombre.to_str()?)?;
            Some((lugar, entrada.path()))
        })
        .collect()
}

/// Borra las copias que sobran. Un fallo se registra y no detiene las demás: la copia nueva ya
/// está hecha, y una antigua que no se pudo borrar solo ocupa sitio.
pub(crate) fn borrar_registrando(sobrantes: Vec<PathBuf>) {
    for ruta in sobrantes {
        if let Err(error) = std::fs::remove_file(&ruta) {
            crate::error::registrar(
                &crate::error::AppError::escritura(ruta, error),
                "borrar una copia de seguridad antigua",
            );
        }
    }
}
