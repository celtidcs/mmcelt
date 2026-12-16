//! Canonización de rutas que tolera un archivo que otro proceso está reemplazando.
//!
//! Los agentes guardan el mapa con un reemplazo atómico: escriben un temporal y lo renombran
//! encima del mapa. En Windows, durante un instante, el archivo antiguo sigue abierto pero ya
//! está borrado, y `Path::canonicalize` sobre el nombre del mapa puede devolver la ruta interna
//! donde NTFS guarda esos archivos (`\\?\C:\$Extend\$Deleted\…`) o fallar con «acceso
//! denegado». Esa ruta queda fuera de cualquier proyecto, así que sin esta tolerancia MMCelt
//! rechazaba como «fuera de la carpeta del proyecto» un mapa que estaba dentro.
//!
//! La regla es esperar y repetir mientras el resultado sea de ese estado pasajero, y devolver el
//! primero que no lo sea. Agotados los intentos se devuelve el último resultado tal cual, de modo
//! que una ruta que sale de verdad del proyecto se sigue rechazando igual que antes: la
//! tolerancia solo da tiempo, nunca da por buena una ruta.
//!
//! La decisión es pura (`es_resultado_pasajero` y `canonizar_con`); la única función que toca
//! el disco y el reloj es `canonizar_tolerando_reemplazo`.

use std::io::{self, ErrorKind};
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

/// Número máximo de veces que se canoniza una ruta cuyo resultado es pasajero.
///
/// Con [`ESPERA_ENTRE_INTENTOS`] da una espera máxima de unos 200 ms, y solo en el caso raro de
/// un reemplazo en curso: una ruta normal se canoniza una vez y no espera nada. Origen: medido en
/// Windows 11 con un proceso que reemplaza el mapa sin parar, en reposo y con la máquina cargada,
/// el estado pasajero duró como mucho 13 ms en 162 casos; 200 ms dan unas quince veces ese margen.
pub(crate) const INTENTOS_ANTE_REEMPLAZO_EN_CURSO: u32 = 40;

/// Espera entre dos intentos de canonizar una ruta cuyo resultado fue pasajero.
///
/// Origen: en la misma medida que [`INTENTOS_ANTE_REEMPLAZO_EN_CURSO`], el estado pasajero
/// más largo duró 13 ms. Con esperas cortas, la comprobación termina poco después de que el
/// estado pasajero acabe.
pub(crate) const ESPERA_ENTRE_INTENTOS: Duration = Duration::from_millis(5);

/// Primer nombre de la ruta interna de NTFS donde quedan los archivos borrados aún abiertos.
const CARPETA_DE_SISTEMA_DE_NTFS: &str = "$extend";

/// Segundo nombre de esa ruta interna (`$Extend\$Deleted`).
const CARPETA_DE_BORRADOS_DE_NTFS: &str = "$deleted";

/// Indica si una ruta canónica es la de un archivo que NTFS ha borrado pero sigue abierto.
///
/// Solo reconoce `$Extend\$Deleted` justo debajo de la raíz de una unidad, sin distinguir
/// mayúsculas, que es donde lo pone el sistema. Una carpeta de usuario con ese nombre dentro de
/// otra ruta no cuenta.
pub(crate) fn esta_en_los_borrados_de_ntfs(ruta: &Path) -> bool {
    let mut componentes = ruta
        .components()
        .skip_while(|componente| matches!(componente, Component::Prefix(_)));
    matches!(componentes.next(), Some(Component::RootDir))
        && se_llama(componentes.next(), CARPETA_DE_SISTEMA_DE_NTFS)
        && se_llama(componentes.next(), CARPETA_DE_BORRADOS_DE_NTFS)
}

/// Indica si un componente de ruta es un nombre igual a `nombre`, sin distinguir mayúsculas.
fn se_llama(componente: Option<Component<'_>>, nombre: &str) -> bool {
    matches!(componente, Some(Component::Normal(valor)) if valor.to_string_lossy().to_lowercase() == nombre)
}

/// Indica si el resultado de canonizar puede deberse a un reemplazo en curso.
///
/// Lo es la ruta de un archivo borrado aún abierto, y los errores «no encontrado» y «acceso
/// denegado», que son los que da Windows al abrir un archivo en pleno reemplazo. Cualquier otro
/// resultado, también una ruta normal fuera del proyecto, es definitivo.
pub(crate) fn es_resultado_pasajero(resultado: &io::Result<PathBuf>) -> bool {
    match resultado {
        Ok(ruta) => esta_en_los_borrados_de_ntfs(ruta),
        Err(error) => matches!(
            error.kind(),
            ErrorKind::NotFound | ErrorKind::PermissionDenied
        ),
    }
}

/// Canoniza con el canonizador y la espera que se le inyectan, repitiendo ante un resultado
/// pasajero.
///
/// # Parámetros
/// - `ruta`: la ruta que se canoniza.
/// - `intentos`: el número máximo de llamadas a `canonizar`; con 0 o 1 se llama una sola vez.
/// - `canonizar`: la operación real o la simulada de las pruebas.
/// - `esperar`: se llama entre dos intentos, nunca antes del primero ni después del último.
///
/// # Devuelve
/// El primer resultado que no es pasajero o, agotados los intentos, el último.
pub(crate) fn canonizar_con(
    ruta: &Path,
    intentos: u32,
    mut canonizar: impl FnMut(&Path) -> io::Result<PathBuf>,
    mut esperar: impl FnMut(),
) -> io::Result<PathBuf> {
    let mut resultado = canonizar(ruta);
    for _ in 1..intentos {
        if !es_resultado_pasajero(&resultado) {
            break;
        }
        esperar();
        resultado = canonizar(ruta);
    }
    resultado
}

/// Canoniza una ruta del disco tolerando que otro proceso esté reemplazando el archivo.
///
/// Es `Path::canonicalize` con hasta [`INTENTOS_ANTE_REEMPLAZO_EN_CURSO`] intentos separados
/// por [`ESPERA_ENTRE_INTENTOS`] mientras el resultado sea pasajero.
///
/// # Errores
/// Los de `Path::canonicalize` en el último intento.
///
/// # Efectos
/// Lee el sistema de archivos y, solo ante un resultado pasajero, duerme el hilo que la llama.
pub(crate) fn canonizar_tolerando_reemplazo(ruta: &Path) -> io::Result<PathBuf> {
    canonizar_con(
        ruta,
        INTENTOS_ANTE_REEMPLAZO_EN_CURSO,
        |ruta| ruta.canonicalize(),
        || std::thread::sleep(ESPERA_ENTRE_INTENTOS),
    )
}
