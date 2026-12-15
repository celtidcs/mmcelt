//! Paso intermedio con que se abre la consola de un agente.
//!
//! En Windows, un proceso hijo recibe la entrada y la salida estándar de quien lo crea aunque se
//! le abra una consola nueva. Si MMCelt las tiene redirigidas (el modo de inspección, o una
//! terminal con la salida a un archivo), el agente escribiría en esa tubería y no recibiría el
//! teclado: su ventana se quedaría en negro.
//!
//! Por eso la consola no se abre directamente con el agente, sino con el propio ejecutable de
//! MMCelt en un modo intermedio, lanzado sin entrada ni salida. Ese paso crea su consola, abre
//! sus dispositivos (`CONIN$` y `CONOUT$`), se los da al agente, espera a que termine y sale con
//! su código. El agente lo lanza la biblioteca estándar, con sus reglas de comillas de siempre.

use std::ffi::{OsStr, OsString};
#[cfg(any(windows, test))]
use std::path::{Path, PathBuf};

/// Primer argumento que arranca el ejecutable como paso intermedio de la consola de un agente.
pub(crate) const ARGUMENTO_ABRIR_EN_CONSOLA: &str = "--abrir-en-consola";

/// Código de salida cuando el paso intermedio no recibe el programa del agente.
const CODIGO_ORDEN_INCOMPLETA: i32 = 2;

/// Código de salida cuando el agente no se pudo abrir, o terminó sin código (cerrado a la fuerza).
const CODIGO_AGENTE_FALLIDO: i32 = 1;

/// Programa y argumentos con que se lanza el paso intermedio para abrir `programa`.
///
/// # Parámetros
/// - `propio`: el ejecutable de MMCelt.
/// - `programa`: el del agente.
/// - `argumentos`: los del agente, que pasan tal cual y en su orden.
///
/// # Devuelve
/// El ejecutable de MMCelt y sus argumentos: el del modo intermedio, el programa del agente y
/// los argumentos de este.
// Fuera de Windows la consola la abre una terminal, que no hereda la salida de MMCelt: allí
// solo la usan las pruebas. Se compila solo donde se usa porque el programa prohíbe con
// `forbid(dead_code)` cualquier `allow(dead_code)` local.
#[cfg(any(windows, test))]
pub(crate) fn orden_del_paso_intermedio(
    propio: &Path,
    programa: &Path,
    argumentos: &[String],
) -> (PathBuf, Vec<OsString>) {
    let mut todos = Vec::with_capacity(argumentos.len() + 2);
    todos.push(OsString::from(ARGUMENTO_ABRIR_EN_CONSOLA));
    todos.push(programa.as_os_str().to_os_string());
    todos.extend(argumentos.iter().map(OsString::from));
    (propio.to_path_buf(), todos)
}

/// Dice si los argumentos del proceso piden el paso intermedio.
///
/// Solo cuenta la primera posición: los argumentos del agente que vienen detrás pueden contener
/// cualquier cosa, también los de otros modos de MMCelt.
pub(crate) fn es_el_paso_intermedio(argumentos: &[OsString]) -> bool {
    argumentos.get(1).map(OsString::as_os_str) == Some(OsStr::new(ARGUMENTO_ABRIR_EN_CONSOLA))
}

/// El programa del agente y sus argumentos, sacados de los del paso intermedio.
///
/// # Devuelve
/// `None` si no es el paso intermedio o si falta el programa.
pub(crate) fn agente_del_paso_intermedio(argumentos: &[OsString]) -> Option<(&OsStr, &[OsString])> {
    if !es_el_paso_intermedio(argumentos) {
        return None;
    }
    let (programa, resto) = argumentos.get(2..)?.split_first()?;
    Some((programa.as_os_str(), resto))
}

/// Ejecuta el paso intermedio y devuelve el código con que debe salir el proceso.
///
/// # Parámetros
/// - `argumentos`: los del proceso, con el del modo intermedio en la primera posición.
pub(crate) fn ejecutar(argumentos: &[OsString]) -> i32 {
    let Some((programa, resto)) = agente_del_paso_intermedio(argumentos) else {
        return CODIGO_ORDEN_INCOMPLETA;
    };
    crate::consola_windows::crear_consola_propia();
    match lanzar_y_esperar(programa, resto) {
        Ok(codigo) => codigo,
        Err(error) => {
            avisar_y_esperar(programa, &error);
            CODIGO_AGENTE_FALLIDO
        }
    }
}

/// Lanza el agente con los dispositivos de la consola y espera a que termine.
fn lanzar_y_esperar(programa: &OsStr, argumentos: &[OsString]) -> std::io::Result<i32> {
    let (entrada, salida, error) = dispositivos::de_la_consola()?;
    let estado = std::process::Command::new(programa)
        .args(argumentos)
        .stdin(entrada)
        .stdout(salida)
        .stderr(error)
        .status()?;
    Ok(estado.code().unwrap_or(CODIGO_AGENTE_FALLIDO))
}

/// Explica en la consola por qué no se abrió el agente y espera a que la persona pulse Intro,
/// para que la ventana no se cierre antes de que lo lea.
fn avisar_y_esperar(programa: &OsStr, error: &std::io::Error) {
    use std::io::{BufRead, Write};

    let aviso = crate::textos::Texto::ConsolaNoSeAbrioElAgente
        .en(crate::textos::Idioma::del_sistema())
        .replacen("{}", &programa.to_string_lossy(), 1)
        .replacen("{}", &error.to_string(), 1);
    let Ok((entrada, mut salida)) = dispositivos::para_avisar() else {
        return;
    };
    let _ = writeln!(salida, "{aviso}");
    let _ = salida.flush();
    let mut linea = String::new();
    let _ = std::io::BufReader::new(entrada).read_line(&mut linea);
}

/// Los dispositivos de la consola del paso intermedio, en Windows.
#[cfg(windows)]
mod dispositivos {
    use std::fs::{File, OpenOptions};
    use std::process::Stdio;

    /// Teclado de la consola del proceso.
    const ENTRADA: &str = "CONIN$";
    /// Pantalla de la consola del proceso.
    const SALIDA: &str = "CONOUT$";

    /// Abre un dispositivo de la consola para leer y escribir, como pide Windows.
    fn abrir(nombre: &str) -> std::io::Result<File> {
        OpenOptions::new().read(true).write(true).open(nombre)
    }

    /// Entrada, salida y error estándar para el agente: los de la consola, nunca los heredados.
    pub(super) fn de_la_consola() -> std::io::Result<(Stdio, Stdio, Stdio)> {
        let salida = abrir(SALIDA)?;
        let error = salida.try_clone()?;
        Ok((abrir(ENTRADA)?.into(), salida.into(), error.into()))
    }

    /// Teclado y pantalla de la consola para avisar a la persona.
    pub(super) fn para_avisar() -> std::io::Result<(File, File)> {
        Ok((abrir(ENTRADA)?, abrir(SALIDA)?))
    }
}

/// Fuera de Windows la terminal ya da al agente su propia entrada y salida: se heredan.
#[cfg(not(windows))]
mod dispositivos {
    use std::process::Stdio;

    /// Entrada, salida y error estándar para el agente: los de la terminal.
    pub(super) fn de_la_consola() -> std::io::Result<(Stdio, Stdio, Stdio)> {
        Ok((Stdio::inherit(), Stdio::inherit(), Stdio::inherit()))
    }

    /// Teclado y pantalla de la terminal para avisar a la persona.
    pub(super) fn para_avisar() -> std::io::Result<(std::io::Stdin, std::io::Stderr)> {
        Ok((std::io::stdin(), std::io::stderr()))
    }
}
