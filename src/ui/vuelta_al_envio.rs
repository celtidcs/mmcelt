//! Vuelta a la ventana de envío después de configurar el encargo.
//!
//! Con el encargo vacío, la ventana de envío ofrece «Configurar encargo...»: cierra el envío y
//! abre «Proyecto e instrucciones» en la pestaña de plantillas. Al cerrar esa ventana, guardando
//! o cancelando, la persona vuelve al envío con el mismo agente y el encargo que acaba de
//! escribir. Si abrió «Proyecto e instrucciones» por otro camino, al cerrarla no se abre nada.

use super::proyecto_ia_modal::PestanaProyectoIa;
use crate::aplicacion::AplicacionMapaMental;
use crate::conectores::Agente;

/// El agente a cuyo envío se vuelve al cerrar «Proyecto e instrucciones».
///
/// Invariante: solo guarda un agente entre el clic en «Configurar encargo...» y el cierre de
/// la ventana de proyecto e instrucciones que ese clic abrió. Cualquier otra apertura de esa
/// ventana lo encuentra vacío, y al cerrarse no abre ningún envío.
#[derive(Default)]
pub(crate) struct VueltaAlEnvio {
    /// Agente elegido en la ventana de envío que se cerró para configurar el encargo.
    agente: Option<Agente>,
}

impl VueltaAlEnvio {
    /// Anota que, al cerrar «Proyecto e instrucciones», se vuelve al envío con `agente`.
    pub(crate) fn recordar(&mut self, agente: Agente) {
        self.agente = Some(agente);
    }

    /// Olvida la vuelta pendiente, si la hay.
    pub(crate) fn olvidar(&mut self) {
        self.agente = None;
    }

    /// Devuelve el agente con el que hay que volver al envío, si lo hay, y da la vuelta por
    /// atendida: una segunda llamada devuelve `None`.
    pub(crate) fn tomar(&mut self) -> Option<Agente> {
        self.agente.take()
    }
}

/// Deja el envío con `agente` para configurar el encargo, y recuerda volver a él.
///
/// Cierra la ventana de envío, abre «Proyecto e instrucciones» en la pestaña de plantillas y
/// anota la vuelta. Si esa ventana no llega a abrirse, por ejemplo porque la carpeta de trabajo
/// no vale, no se anota nada: no habría ningún cierre después del cual volver.
///
/// # Parámetros
/// - `app`: la aplicación.
/// - `agente`: el agente de la ventana de envío que se deja.
pub(crate) fn configurar_el_encargo(app: &mut AplicacionMapaMental, agente: Agente) {
    app.cancelar_sesion_agente();
    app.agentes_mut().vuelta_al_envio.recordar(agente);
    app.abrir_proyecto_ia_en_pestana(PestanaProyectoIa::Plantillas);
    if !app.presentacion_mut().ventanas().modal_datos_del_proyecto {
        app.agentes_mut().vuelta_al_envio.olvidar();
    }
}

/// Vuelve al envío que se dejó para configurar el encargo, si se dejó alguno.
///
/// Se llama al cerrarse «Proyecto e instrucciones». Prepara de nuevo la sesión con el mismo
/// agente: la preparación lee el encargo recién guardado, así que la ventana de envío se abre
/// con él. Si mientras tanto la persona ya abrió otro envío, ese manda y no se prepara otro.
///
/// # Efectos secundarios
/// Da la vuelta por atendida aunque no se prepare nada.
pub(crate) fn volver_al_envio_si_se_dejo(app: &mut AplicacionMapaMental) {
    let Some(agente) = app.agentes_mut().vuelta_al_envio.tomar() else {
        return;
    };
    let hay_otro_envio =
        app.agentes().editor_sesion.is_some() || app.agentes().preparacion.hay_uno_en_curso();
    if hay_otro_envio {
        return;
    }
    app.preparar_sesion_agente(&agente);
}
