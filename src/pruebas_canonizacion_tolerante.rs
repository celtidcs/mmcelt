//! La canonización de rutas tolera un mapa que otro proceso está reemplazando.
//!
//! Mientras un agente reemplaza el mapa, Windows puede dar por un instante la ruta interna de
//! los archivos borrados aún abiertos, o un error de acceso. Estas pruebas fijan que ese
//! resultado pasajero se repite hasta que deja de serlo, que una ruta normal no espera nada y
//! que una ruta que sale de verdad del proyecto se sigue devolviendo tal cual, sin reintentos.
//!
//! Usan un canonizador y una espera simulados: ninguna toca el disco ni el reloj, y ninguna usa
//! red, GPU ni modelo.

use crate::proyecto_trabajo::canonizacion::{
    canonizar_con, es_resultado_pasajero, esta_en_los_borrados_de_ntfs,
    INTENTOS_ANTE_REEMPLAZO_EN_CURSO,
};
use std::cell::Cell;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// Ruta absoluta de la plataforma formada por estos nombres, colgados de la raíz.
fn absoluta(nombres: &[&str]) -> PathBuf {
    let mut ruta = PathBuf::from(std::path::MAIN_SEPARATOR_STR);
    for nombre in nombres {
        ruta.push(nombre);
    }
    ruta
}

/// Ruta de un archivo borrado aún abierto, como la da NTFS.
fn ruta_de_borrado() -> PathBuf {
    absoluta(&["$Extend", "$Deleted", "0013000000019ACF536E4159"])
}

/// El mapa dentro del proyecto, como debe quedar al canonizarlo.
fn ruta_del_mapa() -> PathBuf {
    absoluta(&["proyecto", "Juego del ahorcado.mmcelt"])
}

/// Canoniza con una lista de respuestas simuladas y devuelve el resultado, las llamadas al
/// canonizador y las esperas.
fn canonizar_simulando(
    intentos: u32,
    respuestas: Vec<io::Result<PathBuf>>,
) -> (io::Result<PathBuf>, usize, usize) {
    let llamadas = Cell::new(0usize);
    let esperas = Cell::new(0usize);
    let mut pendientes = respuestas.into_iter();
    let resultado = canonizar_con(
        Path::new("Juego del ahorcado.mmcelt"),
        intentos,
        |_| {
            llamadas.set(llamadas.get() + 1);
            pendientes
                .next()
                .unwrap_or_else(|| Err(io::Error::other("sin más respuestas simuladas")))
        },
        || esperas.set(esperas.get() + 1),
    );
    (resultado, llamadas.get(), esperas.get())
}

#[test]
fn la_ruta_de_los_archivos_borrados_de_ntfs_se_reconoce_solo_junto_a_la_raiz() {
    assert!(esta_en_los_borrados_de_ntfs(&ruta_de_borrado()));
    assert!(esta_en_los_borrados_de_ntfs(&absoluta(&[
        "$EXTEND", "$deleted", "x"
    ])));
    assert!(!esta_en_los_borrados_de_ntfs(&ruta_del_mapa()));
    assert!(!esta_en_los_borrados_de_ntfs(&absoluta(&[
        "proyecto", "$Extend", "$Deleted", "x"
    ])));
    assert!(!esta_en_los_borrados_de_ntfs(&absoluta(&[
        "$Extend", "otra", "x"
    ])));
    assert!(!esta_en_los_borrados_de_ntfs(Path::new(
        "$Extend/$Deleted/x"
    )));
}

#[cfg(windows)]
#[test]
fn la_ruta_de_borrado_con_prefijo_de_windows_se_reconoce() {
    assert!(esta_en_los_borrados_de_ntfs(Path::new(
        r"\\?\C:\$Extend\$Deleted\019D00000000033C66F5B882"
    )));
    assert!(!esta_en_los_borrados_de_ntfs(Path::new(
        r"\\?\C:\Users\testrunner\$Extend\$Deleted\x"
    )));
}

#[test]
fn solo_son_pasajeros_el_borrado_en_curso_el_no_encontrado_y_el_acceso_denegado() {
    assert!(es_resultado_pasajero(&Ok(ruta_de_borrado())));
    assert!(es_resultado_pasajero(&Err(
        ErrorKind::PermissionDenied.into()
    )));
    assert!(es_resultado_pasajero(&Err(ErrorKind::NotFound.into())));
    assert!(!es_resultado_pasajero(&Ok(ruta_del_mapa())));
    assert!(!es_resultado_pasajero(&Ok(absoluta(&[
        "fuera",
        "mapa.mmcelt"
    ]))));
    assert!(!es_resultado_pasajero(&Err(ErrorKind::InvalidInput.into())));
}

#[test]
fn un_reemplazo_en_curso_se_espera_hasta_ver_el_mapa_dentro_del_proyecto() {
    let respuestas = vec![
        Ok(ruta_de_borrado()),
        Err(ErrorKind::PermissionDenied.into()),
        Ok(ruta_de_borrado()),
        Ok(ruta_del_mapa()),
    ];
    let (resultado, llamadas, esperas) =
        canonizar_simulando(INTENTOS_ANTE_REEMPLAZO_EN_CURSO, respuestas);
    assert_eq!(resultado.ok(), Some(ruta_del_mapa()));
    assert_eq!((llamadas, esperas), (4, 3));
}

#[test]
fn una_ruta_normal_se_canoniza_una_vez_y_sin_esperar() {
    let (resultado, llamadas, esperas) =
        canonizar_simulando(INTENTOS_ANTE_REEMPLAZO_EN_CURSO, vec![Ok(ruta_del_mapa())]);
    assert_eq!(resultado.ok(), Some(ruta_del_mapa()));
    assert_eq!((llamadas, esperas), (1, 0));
}

#[test]
fn una_ruta_que_sale_del_proyecto_no_se_reintenta_y_se_devuelve_tal_cual() {
    let fuera = absoluta(&["fuera", "mapa.mmcelt"]);
    let (resultado, llamadas, esperas) =
        canonizar_simulando(INTENTOS_ANTE_REEMPLAZO_EN_CURSO, vec![Ok(fuera.clone())]);
    assert_eq!(resultado.ok(), Some(fuera));
    assert_eq!((llamadas, esperas), (1, 0));
}

#[test]
fn un_resultado_pasajero_que_no_cesa_se_devuelve_al_agotar_los_intentos() {
    let intentos = INTENTOS_ANTE_REEMPLAZO_EN_CURSO as usize;
    let respuestas = (0..intentos).map(|_| Ok(ruta_de_borrado())).collect();
    let (resultado, llamadas, esperas) =
        canonizar_simulando(INTENTOS_ANTE_REEMPLAZO_EN_CURSO, respuestas);
    assert_eq!(resultado.ok(), Some(ruta_de_borrado()));
    assert_eq!((llamadas, esperas), (intentos, intentos - 1));
}
