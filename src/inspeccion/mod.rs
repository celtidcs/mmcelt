//! # Modo de inspección
//!
//! `mmcelt --inspeccion --carpeta <ruta>` ejecuta la aplicación entera sin ventana ni GPU y la
//! deja gobernar por JSON, una petición por línea en la entrada estándar y una respuesta por línea
//! en la salida. Sirve para que un agente pruebe la aplicación como lo haría una persona: mira lo
//! que hay en pantalla, pulsa, arrastra, teclea, espera y captura la imagen.
//!
//! Lo genérico, que sirve para cualquier aplicación de `egui`, es la biblioteca
//! `inspeccion_egui`, y este es el único módulo que la conecta: crea la sesión y atiende el
//! bucle. Lo propio de MMCelt está en el adaptador, [`mmcelt`].
//!
//! El protocolo está en el `README.md` de `bibliotecas/inspeccion-egui`, y lo propio de MMCelt
//! en `documentacion/inspeccion.md`.

pub(crate) mod mmcelt;

use inspeccion_egui::{bucle, Sesion};

/// Código de salida cuando los argumentos o la carpeta no valen.
const SALIDA_ARGUMENTOS_NO_VALIDOS: i32 = 2;

/// Código de salida cuando falla la lectura de la entrada o la escritura de la salida.
const SALIDA_FALLO_DE_ENTRADA_O_SALIDA: i32 = 1;

/// Código de salida de una sesión terminada con normalidad.
const SALIDA_CORRECTA: i32 = 0;

/// Ejecuta el modo de inspección hasta que se cierre la entrada o se pida salir.
///
/// Desactiva antes los diálogos nativos del sistema: sin ventana no habría quién los cerrara y
/// el proceso se quedaría bloqueado. Con ellos desactivados, todo diálogo responde como si la
/// persona hubiera cancelado.
///
/// # Parámetros
/// - `argumentos`: los del proceso.
///
/// # Devuelve
/// El código de salida del proceso. Un fallo de arranque se describe en JSON por la salida de
/// errores.
pub(crate) fn ejecutar(argumentos: &[String]) -> i32 {
    let opciones = match mmcelt::argumentos::leer(argumentos) {
        Ok(opciones) => opciones,
        Err(fallo) => {
            eprintln!("{}", fallo.a_json());
            return SALIDA_ARGUMENTOS_NO_VALIDOS;
        }
    };
    crate::ui::dialogos::desactivar_los_dialogos_nativos();

    let ctx = egui::Context::default();
    let adaptador = match mmcelt::AdaptadorMmcelt::nuevo(&ctx, &opciones) {
        Ok(adaptador) => adaptador,
        Err(fallo) => {
            eprintln!("{}", fallo.a_json());
            return SALIDA_ARGUMENTOS_NO_VALIDOS;
        }
    };
    let tamano = egui::Vec2::from(crate::TAMANO_INICIAL_DE_LA_VENTANA);
    let mut sesion = Sesion::nueva(ctx, adaptador, tamano, Some(opciones.carpeta));

    let entrada = std::io::stdin().lock();
    let salida = std::io::stdout().lock();
    match bucle::atender(entrada, salida, &mut sesion) {
        Ok(()) => SALIDA_CORRECTA,
        Err(error) => {
            eprintln!("fallo de entrada o salida en la inspección: {error}");
            SALIDA_FALLO_DE_ENTRADA_O_SALIDA
        }
    }
}

#[cfg(test)]
mod pruebas;
