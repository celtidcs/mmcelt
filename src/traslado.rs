//! # Traslado y Reubicación de Mapas Mentales
//!
//! Este módulo centraliza las operaciones del sistema de archivos y flujos de usuario
//! necesarios para reubicar mapas mentales fuera de la raíz de unidades o volúmenes hacia
//! carpetas de proyecto dedicadas.
//!
//! Cumple con los principios de diseño (separando las operaciones de disco
//! y flujos de traslado de la lógica de aplicación principal).

use std::path::{Path, PathBuf};

use crate::aplicacion::AplicacionMapaMental;
use crate::error::{AppError, MotivoCarpetaInvalida};
use crate::textos::Texto;

/// Mueve el archivo de un mapa mental desde su ubicación actual a una carpeta de proyecto de destino.
///
/// # Reglas y Comprobaciones
/// - Comprueba que la carpeta de destino sea una ubicación válida para proyecto (no raíz de disco ni restringida).
/// - Extrae y valida el nombre del archivo de origen.
/// - Comprueba que en la carpeta de destino no exista un archivo con el mismo nombre para evitar sobreescrituras.
/// - Intenta un renombrado atómico. Solo si el sistema responde que origen y destino están en
///   volúmenes distintos copia y borra el original; si el original no se puede borrar, retira la
///   copia. Cualquier otro fallo del renombrado se rechaza sin copiar nada.
///
/// # Retorno
/// - `Ok(PathBuf)`: Ruta absoluta final del archivo trasladado en su nuevo destino.
/// - `Err(MotivoCarpetaInvalida)`: Causa estructurada y tipada del rechazo.
pub fn trasladar_archivo_mapa(
    ruta_origen: &Path,
    carpeta_destino: &Path,
) -> Result<PathBuf, MotivoCarpetaInvalida> {
    if !crate::conectores::es_carpeta_valida_para_espacio_trabajo(carpeta_destino) {
        return Err(MotivoCarpetaInvalida::RaizDeVolumenONoValida);
    }

    let nombre_archivo = ruta_origen
        .file_name()
        .ok_or(MotivoCarpetaInvalida::NoSePudoMoverMapa)?;

    let ruta_destino = carpeta_destino.join(nombre_archivo);
    if ruta_destino.exists() {
        return Err(MotivoCarpetaInvalida::DestinoYaExiste);
    }

    mover_archivo(ruta_origen, &ruta_destino)?;
    Ok(ruta_destino)
}

/// Mueve un archivo con un renombrado atómico y, solo si origen y destino están en volúmenes
/// distintos, con copia y borrado.
///
/// Antes cualquier fallo del renombrado (permisos, archivo en uso) pasaba a copiar, y si el
/// original no se podía borrar quedaba el mapa duplicado sin avisar. Ahora un fallo que no sea
/// de volumen se rechaza, y si el original no se puede borrar se retira la copia para no dejar
/// dos mapas.
fn mover_archivo(origen: &Path, destino: &Path) -> Result<(), MotivoCarpetaInvalida> {
    mover_archivo_con(origen, destino, |origen, destino| {
        std::fs::rename(origen, destino)
    })
}

/// [`mover_archivo`] con el renombrado que se le pase, para poder comprobar qué hace ante
/// cada fallo del sistema sin tener que provocarlo de verdad.
pub(crate) fn mover_archivo_con(
    origen: &Path,
    destino: &Path,
    renombrar: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
) -> Result<(), MotivoCarpetaInvalida> {
    match renombrar(origen, destino) {
        Ok(()) => return Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::CrossesDevices => {}
        Err(error) => {
            crate::error::registrar(&AppError::escritura(destino, error), "mover el mapa");
            return Err(MotivoCarpetaInvalida::NoSePudoMoverMapa);
        }
    }
    if let Err(error) = std::fs::copy(origen, destino) {
        crate::error::registrar(&AppError::escritura(destino, error), "copiar el mapa");
        return Err(MotivoCarpetaInvalida::NoSePudoMoverMapa);
    }
    if let Err(error) = std::fs::remove_file(origen) {
        crate::error::registrar(
            &AppError::escritura(origen, error),
            "borrar el mapa original",
        );
        if let Err(error) = std::fs::remove_file(destino) {
            crate::error::registrar(&AppError::escritura(destino, error), "retirar la copia");
        }
        return Err(MotivoCarpetaInvalida::NoSePudoMoverMapa);
    }
    Ok(())
}

/// Ejecuta el traslado completo de un mapa mental a una carpeta de proyecto, actualizando
/// de forma coherente el estado de persistencia, sincronización y presentación de la aplicación.
pub fn ejecutar_traslado_de_mapa(
    app: &mut AplicacionMapaMental,
    ruta_origen: &Path,
    carpeta_destino: &Path,
) -> Result<PathBuf, MotivoCarpetaInvalida> {
    // El archivo es del agente mientras trabaja: moverlo le dejaría escribiendo en otro sitio.
    if !crate::aplicacion::AccionSobreElMapa::TrasladarElMapa.se_permite_en(app) {
        app.establecer_estado(Texto::AvisoBloqueoEdicionRechazada.en(app.idioma()));
        return Err(MotivoCarpetaInvalida::NoSePudoMoverMapa);
    }
    let ruta_destino = trasladar_archivo_mapa(ruta_origen, carpeta_destino)?;

    // Se movió el archivo tal como estaba en disco: lo que la persona editó después de
    // guardarlo sigue pendiente. Antes se anotaba como guardado y se perdía al cerrar.
    crate::aplicacion::registrar_traslado(app.persistencia_mut(), &ruta_destino);
    app.sincronizar_espacio_de_trabajo_con_el_mapa();
    app.presentacion_mut().aviso_mapa_en_raiz = None;
    let idioma = app.idioma();
    app.establecer_estado(Texto::AvisoMapaMovidoConExito.en(idioma));

    Ok(ruta_destino)
}

/// Solicita al usuario elegir una carpeta mediante diálogo nativo y traslada el mapa actual a ella.
///
/// Si el traslado falla (ej. colisión de nombres o carpeta inválida), se notifica adecuadamente
/// mediante el sistema centralizado de errores de la aplicación.
pub fn pedir_y_trasladar_mapa_en_raiz(app: &mut AplicacionMapaMental, ruta_origen: &Path) {
    let idioma = app.idioma();
    // Ni siquiera se pide la carpeta: el traslado se rechazaría igual.
    if !crate::aplicacion::AccionSobreElMapa::TrasladarElMapa.se_permite_en(app) {
        app.establecer_estado(Texto::AvisoBloqueoEdicionRechazada.en(idioma));
        return;
    }
    if let Some(carpeta) =
        crate::ui::dialogos::pedir_carpeta(Texto::BotonMoverMapaACarpeta.en(idioma))
    {
        if let Err(motivo) = ejecutar_traslado_de_mapa(app, ruta_origen, &carpeta) {
            app.reportar_error(
                &AppError::CarpetaProyectoInvalida {
                    ruta: carpeta,
                    motivo,
                },
                Texto::ModalMapaEnRaizTitulo,
            );
        }
    }
}

/// Solicita al usuario elegir una carpeta y crea un mapa nuevo dentro de ella con proyecto configurado.
pub fn pedir_y_crear_nuevo_en_carpeta(app: &mut AplicacionMapaMental) {
    let idioma = app.idioma();
    if let Some(carpeta) =
        crate::ui::dialogos::pedir_carpeta(Texto::BotonCrearNuevoEnCarpeta.en(idioma))
    {
        if crate::conectores::es_carpeta_valida_para_espacio_trabajo(&carpeta) {
            crate::aplicacion::abrir_un_mapa_nuevo(app);
            // Misma canonicalización que `sincronizar_espacio_de_trabajo_con_el_mapa`: sin
            // esto, la carpeta recién elegida podía mostrarse distinta a como la pintan las
            // pantallas que sí pasan por el punto de cálculo compartido.
            let carpeta_canonica = crate::conectores::canonizar_o_conservar(carpeta);
            app.agentes_mut().espacio_de_trabajo = carpeta_canonica.clone();
            app.presentacion_mut().preferencias().espacio_trabajo_ia =
                carpeta_canonica.display().to_string();
            if let Err(error) = app.guardar_preferencias() {
                crate::error::registrar(&error, "guardar preferencia tras crear en carpeta");
            }
            app.presentacion_mut().aviso_mapa_en_raiz = None;
        } else {
            app.reportar_error(
                &AppError::CarpetaProyectoInvalida {
                    ruta: carpeta,
                    motivo: MotivoCarpetaInvalida::UbicacionDemasiadoAmplia,
                },
                Texto::ModalMapaEnRaizTitulo,
            );
        }
    }
}
