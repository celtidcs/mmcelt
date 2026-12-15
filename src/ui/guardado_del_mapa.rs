//! # Resultados del guardado del mapa (`ui/guardado_del_mapa.rs`)
//!
//! El mapa se escribe en otro hilo ([`crate::guardado_en_segundo_plano`]). Aquí la aplicación
//! recoge lo que ese hilo terminó y lo convierte en cambios visibles: registra la ruta y la
//! huella del archivo, dice en la barra de estado dónde se guardó o informa del error.

use crate::aplicacion::AplicacionMapaMental;
use crate::guardado_en_segundo_plano::{
    ModoDelGuardado, ResultadoCopia, ResultadoGuardado, Terminado,
};
use crate::textos::Texto;
use std::path::PathBuf;

/// Pide al trabajador que guarde el mapa abierto en `destino`, tal como está ahora, y lo dice
/// en la barra de estado.
pub(crate) fn pedir_guardado(
    app: &mut AplicacionMapaMental,
    destino: PathBuf,
    modo: ModoDelGuardado,
) {
    let copia = app.mapa().proyecto().clone();
    app.persistencia_mut()
        .guardado
        .solicitar(copia, destino, modo);
    let idioma = app.idioma();
    app.establecer_estado(Texto::EstadoGuardandoElMapa.en(idioma));
}

/// Pide guardar el mapa abierto en `destino`, que pasa a ser su archivo.
pub(crate) fn pedir_guardado_en_su_archivo(app: &mut AplicacionMapaMental, destino: PathBuf) {
    pedir_guardado(app, destino, ModoDelGuardado::Archivo);
}

/// Recoge, sin esperar, los guardados que el trabajador ya terminó y los registra.
pub(crate) fn procesar_guardados(app: &mut AplicacionMapaMental) {
    while let Some(terminado) = app.persistencia_mut().guardado.intentar_recibir() {
        registrar_terminado(app, terminado);
    }
}

/// Espera a que terminen los guardados pedidos y los registra.
///
/// Bloquea la interfaz mientras tanto: es para cuando hay que saber cómo terminó antes de
/// seguir, como al cerrar o al cambiar de mapa.
///
/// # Devuelve
/// `true` si todos salieron bien (también si no había ninguno pendiente).
pub(crate) fn esperar_los_guardados(app: &mut AplicacionMapaMental) -> bool {
    let mut todos_bien = true;
    for terminado in app.persistencia_mut().guardado.esperar() {
        todos_bien &= registrar_terminado(app, terminado);
    }
    todos_bien
}

/// Registra un trabajo terminado del trabajador.
///
/// # Devuelve
/// `true` si salió bien. Una copia de recuperación que falla no cuenta como fallo: el mapa no
/// depende de ella, y al cerrar no debe impedir que se cierre.
fn registrar_terminado(app: &mut AplicacionMapaMental, terminado: Terminado) -> bool {
    match terminado {
        Terminado::Mapa(guardado) => registrar_resultado(app, guardado),
        Terminado::Copia(copia) => {
            registrar_copia(app, copia);
            true
        }
    }
}

/// Registra una copia de recuperación terminada.
///
/// Solo se da por copiada la revisión que se escribió: lo editado mientras se escribía se
/// copia en la siguiente vuelta. Un fallo no interrumpe con un error: se registra y se dice en
/// la barra de estado, porque la copia es una red de seguridad y el guardado sigue funcionando.
fn registrar_copia(app: &mut AplicacionMapaMental, copia: ResultadoCopia) {
    let idioma = app.idioma();
    match copia.resultado {
        Ok(()) => {
            app.persistencia_mut()
                .autoguardado
                .dar_por_copiado(copia.revision);
            app.establecer_estado(Texto::AvisoAutoguardadoOk.en(idioma));
        }
        Err(error) => {
            crate::error::registrar(&error, "autoguardado");
            app.establecer_estado(Texto::AvisoAutoguardadoError.en(idioma));
        }
    }
}

/// Registra un guardado terminado, o informa del error si falló.
///
/// Solo cuenta como guardado lo que recoge la copia que se escribió: lo editado mientras se
/// escribía sigue como cambio sin guardar. Una copia en otro sitio no cambia el archivo del
/// mapa abierto; un traslado lo cambia y lleva a los agentes a la carpeta nueva, y el primer
/// guardado de un mapa que aún no tenía archivo los lleva a la carpeta de ese archivo.
fn registrar_resultado(app: &mut AplicacionMapaMental, guardado: ResultadoGuardado) -> bool {
    let idioma = app.idioma();
    match guardado.resultado {
        Ok(()) => {
            let lleva_a_su_carpeta = crate::guardado_como::el_primer_guardado_lleva_a_su_carpeta(
                app.persistencia().ruta_actual.as_deref(),
                &guardado.modo,
            );
            if guardado.modo.cambia_el_archivo() {
                app.anotar_guardado_con_huella(
                    &guardado.destino,
                    guardado.huella,
                    guardado.instantanea.revision,
                    &guardado.instantanea.resaltados,
                );
            }
            // Trabajar en la carpeta nueva lleva allí también a los agentes.
            if matches!(guardado.modo, ModoDelGuardado::Traslado { .. }) {
                crate::guardado_como::trabajar_en_la_carpeta_de(app, &guardado.destino);
            }
            // El primer archivo de un mapa nuevo le da su carpeta, y los agentes pasan a ella
            // igual que al abrirlo: ya está registrado, así que se calcula desde ese archivo.
            if lleva_a_su_carpeta {
                app.sincronizar_espacio_de_trabajo_con_el_mapa();
            }
            let destino = super::limpiar_ruta_para_interfaz(&guardado.destino);
            app.establecer_estado(Texto::ModalGuardadoEn.en(idioma).replace("{}", &destino));
            true
        }
        Err(error) => {
            app.reportar_error(&error, Texto::ContextoGuardarMapaMental);
            false
        }
    }
}
