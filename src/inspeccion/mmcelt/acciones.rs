//! # Acciones propias de MMCelt
//!
//! Abrir y guardar un mapa por su ruta relativa a la carpeta autorizada, sin diálogos nativos:
//! se llama directamente a lo que la aplicación hace después de que la persona elige el archivo.
//! Las dos trabajan en segundo plano, como en la aplicación de verdad; el núcleo avanza después
//! hasta que no quedan trabajos pendientes, y el estado devuelto ya muestra el resultado.

use crate::aplicacion::AplicacionMapaMental;
use inspeccion_egui::{CarpetaConfinada, CodigoDeFallo, Fallo};
use serde_json::{json, Value};

/// Nombre de la acción que abre un mapa.
const ACCION_ABRIR_MAPA: &str = "abrir_mapa";

/// Nombre de la acción que guarda el mapa.
const ACCION_GUARDAR_MAPA: &str = "guardar_mapa";

/// Atiende una acción propia de MMCelt, si lo es.
///
/// # Devuelve
/// `None` si el nombre no es de MMCelt.
pub(crate) fn atender(
    app: &mut AplicacionMapaMental,
    carpeta: &CarpetaConfinada,
    nombre: &str,
    datos: &Value,
) -> Option<Result<Value, Fallo>> {
    match nombre {
        ACCION_ABRIR_MAPA => Some(abrir(app, carpeta, datos)),
        ACCION_GUARDAR_MAPA => Some(guardar(app, carpeta, datos)),
        _ => None,
    }
}

/// Si queda alguna apertura o algún guardado cuyo resultado no se ha recogido.
pub(crate) fn trabajos_pendientes(app: &AplicacionMapaMental) -> bool {
    let persistencia = app.persistencia();
    persistencia.apertura_pedida.is_some()
        || persistencia.apertura.hay_uno_en_curso()
        || persistencia.guardado.hay_trabajo_en_curso()
}

/// La ruta relativa que trae la petición en `ruta`.
fn ruta_pedida(datos: &Value) -> Result<&str, Fallo> {
    datos.get("ruta").and_then(Value::as_str).ok_or_else(|| {
        Fallo::nuevo(
            CodigoDeFallo::PeticionMalFormada,
            "falta «ruta», relativa a la carpeta autorizada",
        )
    })
}

/// Pide abrir un mapa que existe dentro de la carpeta.
fn abrir(
    app: &mut AplicacionMapaMental,
    carpeta: &CarpetaConfinada,
    datos: &Value,
) -> Result<Value, Fallo> {
    let ruta = carpeta.archivo_existente(ruta_pedida(datos)?)?;
    if !crate::ui::apertura_del_mapa::se_puede_abrir(app) {
        return Err(Fallo::nuevo(
            CodigoDeFallo::AccionRechazada,
            "ya hay otra apertura en curso",
        ));
    }
    crate::ui::apertura_del_mapa::pedir_apertura(
        app,
        crate::apertura_en_segundo_plano::ClaseDeApertura::Abrir,
        ruta,
    );
    Ok(json!({ "pedida": true }))
}

/// Guarda el mapa en un archivo dentro de la carpeta, como «Guardar como» tras elegir destino.
///
/// Si el destino está en otra carpeta que la del archivo actual, la aplicación no guarda todavía:
/// abre su aviso para preguntar, y el resultado lo dice con `pedido` en falso.
fn guardar(
    app: &mut AplicacionMapaMental,
    carpeta: &CarpetaConfinada,
    datos: &Value,
) -> Result<Value, Fallo> {
    let destino = carpeta.archivo_para_escribir(ruta_pedida(datos)?)?;
    let pedido = app.solicitar_guardar_como_en(destino);
    let correcto = pedido && crate::ui::guardado_del_mapa::esperar_los_guardados(app);
    Ok(json!({ "pedido": pedido, "correcto": correcto }))
}
