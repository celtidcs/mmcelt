//! # Aperturas del mapa (`ui/apertura_del_mapa.rs`)
//!
//! Abrir, escanear e importar se preparan en otro hilo ([`crate::apertura_en_segundo_plano`]).
//! Aquí la aplicación pide la apertura, dice en la barra de estado que se está abriendo y, en
//! un fotograma posterior, coloca el mapa preparado o informa del error.

use crate::apertura_en_segundo_plano::{ClaseDeApertura, MapaAbierto, PeticionDeApertura};
use crate::aplicacion::AplicacionMapaMental;
use crate::textos::Texto;
use std::path::PathBuf;

/// Una apertura pedida y aún sin colocar, con lo que hace falta para leerla otra vez.
pub(crate) struct AperturaPedida {
    /// Qué se pidió abrir.
    clase: ClaseDeApertura,
    /// El archivo o la carpeta elegidos.
    ruta: PathBuf,
    /// Los guardados del mapa pedidos cuando empezó a leerse, o `None` mientras espera a que
    /// terminen los que estaban en curso. Si al recogerla se han pedido más, se guardó algo
    /// mientras se leía, quizá en el mismo archivo, y se vuelve a leer.
    guardados_al_leer: Option<u64>,
}

/// Pide abrir `ruta` como dice `clase`, sin esperar, y lo dice en la barra de estado.
///
/// Si ya hay otra apertura pedida, no pide nada. Si hay guardados del mapa en curso, la lectura
/// empieza cuando terminen.
pub(crate) fn pedir_apertura(
    app: &mut AplicacionMapaMental,
    clase: ClaseDeApertura,
    ruta: PathBuf,
) {
    if !se_puede_abrir(app) {
        return;
    }
    app.persistencia_mut().apertura_pedida = Some(AperturaPedida {
        clase,
        ruta,
        guardados_al_leer: None,
    });
    let idioma = app.idioma();
    app.establecer_estado(Texto::EstadoAbriendoElMapa.en(idioma));
    empezar_a_leer(app);
}

/// Entrega al trabajador la apertura pedida que aún no ha empezado a leerse, si no queda ningún
/// guardado del mapa en curso: hasta entonces, el archivo que se abre puede ser el que se está
/// escribiendo, sea el del mapa o el de una copia.
fn empezar_a_leer(app: &mut AplicacionMapaMental) {
    let idioma = app.idioma();
    let persistencia = app.persistencia_mut();
    let guardando = persistencia.guardado.hay_guardados_en_curso();
    let guardados = persistencia.guardado.guardados_pedidos();
    let Some(pedida) = persistencia.apertura_pedida.as_mut() else {
        return;
    };
    if guardando || pedida.guardados_al_leer.is_some() {
        return;
    }
    let peticion = PeticionDeApertura {
        clase: pedida.clase,
        ruta: pedida.ruta.clone(),
        idioma,
    };
    if persistencia.apertura.solicitar(peticion) {
        pedida.guardados_al_leer = Some(guardados);
    }
}

/// Dice si se puede pedir una apertura: no hay otra pedida ni en curso.
pub(crate) fn se_puede_abrir(app: &AplicacionMapaMental) -> bool {
    let persistencia = app.persistencia();
    persistencia.apertura_pedida.is_none() && !persistencia.apertura.hay_uno_en_curso()
}

/// Empieza la apertura pedida si ya puede leerse y recoge, sin esperar, la que el trabajador ya
/// terminó para colocarla.
///
/// Si se pidió algún guardado del mapa mientras se leía un archivo, lo leído puede ser de antes
/// de ese guardado y se vuelve a leer cuando terminen los guardados.
pub(crate) fn procesar_aperturas(app: &mut AplicacionMapaMental) {
    crate::ui::guardado_del_mapa::procesar_guardados(app);
    empezar_a_leer(app);
    let Some(abierto) = app.persistencia_mut().apertura.intentar_recibir() else {
        return;
    };
    let guardados = app.persistencia().guardado.guardados_pedidos();
    let persistencia = app.persistencia_mut();
    if let (
        Some(pedida),
        MapaAbierto::Listo {
            archivo: Some(_), ..
        },
    ) = (persistencia.apertura_pedida.as_mut(), &abierto)
    {
        if pedida.guardados_al_leer != Some(guardados) {
            pedida.guardados_al_leer = None;
            empezar_a_leer(app);
            return;
        }
    }
    app.persistencia_mut().apertura_pedida = None;
    colocar_mapa_abierto(app, abierto);
}

/// Coloca el mapa preparado en lugar del abierto, o informa de por qué no se pudo preparar.
///
/// Se coloca por la puerta común, que deja antes una copia de recuperación del mapa que había
/// y no sustituye un mapa bloqueado por un agente.
pub(crate) fn colocar_mapa_abierto(app: &mut AplicacionMapaMental, abierto: MapaAbierto) {
    let idioma = app.idioma();
    match abierto {
        MapaAbierto::Listo {
            proyecto,
            archivo,
            aviso,
        } => {
            app.sustituir_el_mapa_abierto(*proyecto, archivo, &aviso);
        }
        MapaAbierto::Fallo { error, contexto } => {
            // Por el punto central: así el error queda registrado y la persona recibe la
            // sugerencia que lleva asociada su tipo.
            app.reportar_error(&error, contexto);
        }
        MapaAbierto::SinInterpretar(aviso) => {
            app.establecer_estado(aviso.en(idioma));
        }
    }
}
