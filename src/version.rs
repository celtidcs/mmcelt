//! # Módulo de Identificación de la Compilación (`version.rs`)
//!
//! Expone qué versión, de qué fecha y de qué commit es el ejecutable que se está
//! ejecutando.
//!
//! ## Por qué no basta el número de versión
//!
//! El número de versión no cambia entre compilaciones. Dice qué
//! versión *pretende* ser el programa, no **qué binario concreto** se ha abierto.
//!
//! Y esa es justo la pregunta que surge cuando hay varios ejecutables por el disco: el de
//! `target/release`, el de una copia portable en una memoria USB, el de una carpeta de
//! trabajo aparte. Todos se llaman igual y todos declaran la misma versión.
//!
//! La fecha de compilación y el identificador del commit sí lo distinguen. Se capturan al
//! compilar en `build.rs` y se incrustan en el binario.
//!
//! ## Dónde se muestra
//!
//! | Sitio | Qué se ve |
//! |---|---|
//! | Barra de estado | Versión y fecha, discreto, siempre visible |
//! | Ventana «Acerca de» | Todo el detalle, con un botón para copiarlo |
//! | `mmcelt --version` | Todo el detalle, en texto |
//!
//! El último es útil para comprobar un ejecutable **sin abrirlo**, que es lo que hace
//! falta cuando uno duda de cuál de las copias que tiene es la buena.

/// Versión declarada en `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Nombre del programa.
pub const NOMBRE: &str = "MMCelt";

/// Fecha y hora UTC en que se compiló este ejecutable.
pub const FECHA_COMPILACION: &str = env!("MMCELT_FECHA_COMPILACION");

/// Identificador corto del commit desde el que se compiló.
///
/// Vale `desconocido` si se compiló sin git disponible o fuera de un repositorio.
pub const COMMIT: &str = env!("MMCELT_COMMIT");

/// Rama de git desde la que se compiló.
pub const RAMA: &str = env!("MMCELT_RAMA");

/// Si había cambios sin commitear en el momento de compilar.
///
/// Cuando vale `sí`, el binario **no corresponde exactamente a ningún commit**: contiene
/// además modificaciones que en ese momento solo estaban en el disco.
pub const ARBOL_SUCIO: &str = env!("MMCELT_ARBOL_SUCIO");

/// Valor de [`ARBOL_SUCIO`] cuando había cambios sin confirmar; lo escribe `build.rs`.
const VALOR_DE_ARBOL_SUCIO: &str = "sí";

/// Comprueba si el binario fue compilado con cambios locales sin confirmar en git.
///
/// Es el único sitio que interpreta [`ARBOL_SUCIO`].
pub fn es_arbol_sucio() -> bool {
    ARBOL_SUCIO == VALOR_DE_ARBOL_SUCIO
}

/// Devuelve una línea corta para la barra de estado.
///
/// # Devuelve
/// Un texto del estilo `v0.3.0 · 2026-08-23 09:48 UTC`.
pub fn resumen_corto() -> String {
    format!("v{VERSION} · {FECHA_COMPILACION}")
}

/// Devuelve la identificación completa de la compilación, en el idioma que tiene elegido el
/// usuario.
///
/// Es lo que imprime `--version`, que se responde sin abrir la ventana y por eso lee el idioma
/// de las preferencias guardadas. Dentro de la aplicación se usa [`detalle_completo_en`] con el
/// idioma que ya se conoce.
pub fn detalle_completo() -> String {
    detalle_completo_en(crate::preferencias::idioma_elegido())
}

/// Devuelve la identificación completa de la compilación, en varias líneas.
///
/// Es lo que se muestra en la ventana «Acerca de» y lo que imprime `--version`. Incluye
/// todo lo necesario para saber si un ejecutable es el que uno cree.
///
/// # Parámetros
/// - `idioma`: el de los rótulos. Los datos (versión, commit, rama y ruta) no se traducen.
pub fn detalle_completo_en(idioma: crate::textos::Idioma) -> String {
    use crate::textos::Texto;

    let mut texto = format!(
        "{NOMBRE} v{VERSION}\n{}: {FECHA_COMPILACION}\nCommit: {COMMIT}\n{}: {RAMA}",
        Texto::VersionCompilado.en(idioma),
        Texto::VersionRama.en(idioma),
    );

    if es_arbol_sucio() {
        texto.push_str("\n\n");
        texto.push_str(Texto::VersionArbolSucio.en(idioma));
    }

    if let Ok(ruta) = std::env::current_exe() {
        texto.push_str(&format!(
            "\n\n{}: {}",
            Texto::VersionEjecutable.en(idioma),
            ruta.display()
        ));
    }

    texto
}

/// Imprime la identificación de la compilación por la salida estándar.
///
/// Responde a `mmcelt --version`. Permite comprobar qué es un ejecutable **sin abrirlo**,
/// que es lo práctico cuando hay varias copias y se duda de cuál es la actual.
pub fn imprimir_version() {
    // Con la salida estándar cerrada no hay a quién decírselo: no se trata como un fallo.
    let _ = escribir_version(&mut std::io::stdout());
}

/// Escribe la identificación de la compilación, con su salto de línea, en `destino`.
///
/// # Errores
/// El error de E/S de `destino`.
pub(crate) fn escribir_version(destino: &mut impl std::io::Write) -> std::io::Result<()> {
    writeln!(destino, "{}", detalle_completo())
}
