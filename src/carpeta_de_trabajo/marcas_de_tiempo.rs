//! Marcas de fecha y hora en los nombres que ve la persona, y desempate de los repetidos.
//!
//! Las marcas van en hora local, la del reloj del equipo, porque las lee una persona que busca
//! «lo que mandé esta tarde». La zona horaria se recibe como parámetro para que las pruebas no
//! dependan del huso del equipo que las ejecuta.
//!
//! Las horas se separan con puntos y no con dos puntos, que Windows no admite en un nombre.

use jiff::tz::TimeZone;
use jiff::Timestamp;

/// Formato de la marca de un envío: hasta el minuto, que basta para reconocerlo a simple vista.
pub(crate) const FORMATO_DEL_ENVIO: &str = "%Y-%m-%d %H.%M";

/// Formato de la marca de una copia de seguridad: hasta el segundo, porque un agente puede
/// guardar varias veces en el mismo minuto.
pub(crate) const FORMATO_DE_LA_COPIA: &str = "%Y-%m-%d %H.%M.%S";

/// Formato de las fechas del historial de encargos: el de [`FORMATO_DEL_ENVIO`], para que la
/// persona reconozca en el historial la carpeta de cada envío, con la diferencia con UTC entre
/// paréntesis, porque el historial se lee aunque el equipo haya cambiado de huso o de horario.
/// `%:z` escribe esa diferencia como `+01:00`.
const FORMATO_DEL_HISTORIAL: &str = "%Y-%m-%d %H.%M (UTC%:z)";

/// Patrón de la marca de una copia: `d` es una cifra y cualquier otro carácter va tal cual.
/// Tiene el ancho fijo de [`FORMATO_DE_LA_COPIA`], así que ordenar las marcas como texto las
/// ordena en el tiempo.
const PATRON_DE_LA_MARCA_DE_COPIA: &str = "dddd-dd-dd dd.dd.dd";

/// Cuántos nombres se prueban antes de rendirse al desempatar.
///
/// El límite existe para no quedarse dando vueltas si algo impide crear archivos. Es el único
/// del programa: lo usan las copias de la carpeta visible, las de la configuración de los
/// agentes y la carpeta de cada envío.
pub(crate) const INTENTOS_MAXIMOS: u32 = 100;

/// Marca de un envío en la hora local de `zona`, por ejemplo `2026-12-15 16.11`.
pub(crate) fn marca_del_envio(momento: Timestamp, zona: &TimeZone) -> String {
    momento
        .to_zoned_datetime(zona.clone())
        .strftime(FORMATO_DEL_ENVIO)
        .to_string()
}

/// Marca de una copia de seguridad en la hora local de `zona`, por ejemplo
/// `2026-12-15 16.11.05`.
pub(crate) fn marca_de_la_copia(momento: Timestamp, zona: &TimeZone) -> String {
    momento
        .to_zoned_datetime(zona.clone())
        .strftime(FORMATO_DE_LA_COPIA)
        .to_string()
}

/// Fecha de una línea del historial de encargos en la hora local de `zona`, por ejemplo
/// `2026-12-15 16.19 (UTC+01:00)`.
pub(crate) fn fecha_del_historial(momento: Timestamp, zona: &TimeZone) -> String {
    momento
        .to_zoned_datetime(zona.clone())
        .strftime(FORMATO_DEL_HISTORIAL)
        .to_string()
}

/// Largo en bytes de la marca de una copia.
pub(crate) fn largo_de_la_marca_de_copia() -> usize {
    PATRON_DE_LA_MARCA_DE_COPIA.len()
}

/// Dice si un texto tiene exactamente la forma de la marca de una copia.
pub(crate) fn es_marca_de_copia(texto: &str) -> bool {
    texto.len() == PATRON_DE_LA_MARCA_DE_COPIA.len()
        && texto
            .bytes()
            .zip(PATRON_DE_LA_MARCA_DE_COPIA.bytes())
            .all(|(byte, patron)| match patron {
                b'd' => byte.is_ascii_digit(),
                _ => byte == patron,
            })
}

/// El nombre `base` con su número de repetición: `base (2)`. La primera no lleva número.
pub(crate) fn con_repeticion(base: &str, repeticion: u32) -> String {
    if repeticion <= 1 {
        base.to_string()
    } else {
        format!("{base} ({repeticion})")
    }
}

/// Lee el número de repetición del final de un nombre: `""` es la primera y ` (N)` la N-ésima.
///
/// # Devuelve
/// El número, o `None` si el resto no tiene esa forma exacta.
pub(crate) fn repeticion_de(resto: &str) -> Option<u32> {
    if resto.is_empty() {
        return Some(1);
    }
    let numero = resto.strip_prefix(" (")?.strip_suffix(')')?;
    if numero.is_empty() || !numero.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    numero.parse().ok().filter(|numero| *numero > 1)
}

/// El primer nombre libre para `base` con la terminación `extension` (vacía para una carpeta,
/// o `.mmcelt` con su punto): `base.mmcelt`, `base (2).mmcelt`, `base (3).mmcelt`...
///
/// # Parámetros
/// - `ocupado`: dice si un nombre completo ya existe.
///
/// # Devuelve
/// El primer nombre que no está ocupado. Si todos los intentos lo están, el último, y el error
/// lo dará quien intente crearlo.
pub(crate) fn primer_nombre_libre(
    base: &str,
    extension: &str,
    ocupado: impl Fn(&str) -> bool,
) -> String {
    primer_nombre_libre_con(
        |repeticion| format!("{}{extension}", con_repeticion(base, repeticion)),
        ocupado,
    )
}

/// El primer nombre libre de una serie numerada, con cualquier forma de numerar.
///
/// Es la única vuelta de desempate del programa: prueba las repeticiones 1, 2, 3... hasta
/// [`INTENTOS_MAXIMOS`] y se queda con la primera cuyo nombre no esté ocupado.
///
/// # Parámetros
/// - `nombre`: compone el nombre de una repetición; la 1 es la del nombre sin número.
/// - `ocupado`: dice si un nombre completo ya existe.
///
/// # Devuelve
/// El primer nombre que no está ocupado. Si todos los intentos lo están, el último, y el error
/// lo dará quien intente crearlo.
pub(crate) fn primer_nombre_libre_con(
    nombre: impl Fn(u32) -> String,
    ocupado: impl Fn(&str) -> bool,
) -> String {
    (1..=INTENTOS_MAXIMOS)
        .map(&nombre)
        .find(|candidato| !ocupado(candidato.as_str()))
        .unwrap_or_else(|| nombre(INTENTOS_MAXIMOS))
}
