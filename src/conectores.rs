//! # Módulo de Conexión con Agentes de IA (`conectores.rs`)
//!
//! Detecta qué agentes de IA hay instalados en el equipo y registra MMCelt en ellos como
//! servidor MCP, sin que el usuario tenga que editar ningún archivo a mano.
//!
//! Es lo que hay detrás de la opción de menú «Conectar con mis IAs».
//!
//! ## Por qué esto vive dentro de la aplicación
//!
//! Hubo dos scripts (`instalar_mcp.ps1` y `.sh`) que hacían lo mismo desde la terminal.
//! Se retiraron, y no solo por redundantes: mantenían una segunda copia de esta lógica que
//! acabó divergiendo de la de aquí, hasta el punto de no escapar las cadenas que escriben
//! en los archivos TOML y de conocer una lista de agentes distinta.
//!
//! Además nunca sirvieron para el caso que importa: **pasarle MMCelt a otra persona**.
//!
//! Esa persona no va a abrir PowerShell. Y si instala un agente nuevo la semana que
//! viene, tendría que acordarse de volver a ejecutar un script. Dentro de la aplicación,
//! la detección ocurre **cada vez que abre la ventana**, así que lo que se instaló
//! después aparece solo.
//!
//! ## Estos archivos se escriben de forma atómica
//!
//! Todo lo que este módulo escribe son archivos de configuración **que ya existen y que no
//! son suyos**: el `.mcp.json` de Claude o el `config.toml` de Codex, donde el usuario puede
//! tener declarados otros servidores MCP. Y no se escriben de cero: se leen, se les añade o
//! se les quita la sección de MMCelt, y se vuelven a escribir enteros.
//!
//! Por eso pasan todos por [`crate::storage::escribir_de_forma_atomica`] y no por
//! `fs::write`. Este último trunca el archivo a cero antes de empezar a escribir, así que un
//! corte de luz o un cierre forzado en esa ventana deja al usuario sin la configuración de
//! sus agentes —no solo sin la de MMCelt—. Escribir al lado y renombrar encima elimina esa
//! ventana: quien lea el archivo verá el contenido viejo entero o el nuevo entero.
//!
//! La copia previa de [`crate::respaldo`] sigue haciendo falta y no sobra: protege del error
//! humano y de una escritura correcta pero indeseada, que es otro problema distinto.
//!
//! ## Lo que se registra es el propio ejecutable
//!
//! El comando que se escribe en la configuración de cada agente es
//! `<ruta del ejecutable> --mcp-server` (ver [`crate::mcp_server`]).
//!
//! Esto es lo que hace la conexión realmente portable: no hace falta que el equipo de
//! destino tenga ninguna otra cosa instalada. Si el usuario puede ejecutar MMCelt,
//! puede conectarlo con su agente.
//!
//! ## Cada agente guarda su configuración en un sitio distinto
//!
//! Y no siempre donde uno esperaría:
//!
//! | Agente | Ubicación | Formato |
//! |---|---|---|
//! | Claude Code | `~/.claude.json` | JSON |
//! | Codex CLI | `~/.codex/config.toml` | **TOML** |
//! | Antigravity CLI (agy) | `~/.gemini/config/mcp_config.json` | JSON |
//!
//! ## Precauciones
//!
//! Estos archivos pertenecen a **otros programas** y suelen contener ajustes que costó
//! trabajo dejar bien. El de Claude Code, por ejemplo, guarda además el historial y las
//! preferencias del usuario. Por eso:
//!
//! - Siempre se hace **copia de seguridad** con marca de tiempo antes de modificar.
//! - Se **conserva todo lo demás**: los otros servidores MCP y el resto de claves.
//! - Un archivo con contenido ilegible **se deja intacto** y se informa del problema, en
//!   lugar de sobrescribirlo.

use crate::error::{AppError, AppResult, MotivoCarpetaInvalida, OperacionDeFormato};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// Permiso explícito para que el agente use las herramientas de MMCelt sin preguntar.
pub(crate) mod permiso_de_las_herramientas;
pub use permiso_de_las_herramientas::PermisoDeLasHerramientas;

/// Nombre con el que MMCelt se registra en los agentes.
const NOMBRE_SERVIDOR: &str = "mmcelt";

/// Argumento que arranca el ejecutable en modo servidor MCP.
const ARGUMENTO_SERVIDOR: &str = "--mcp-server";

/// Variable de entorno que delimita dónde puede operar el agente.
///
/// Se toma del servidor, que es quien la lee: son los dos extremos del mismo acuerdo y no
/// pueden desincronizarse.
use crate::mcp_server::VARIABLE_ESPACIO_TRABAJO;

/// Formato del archivo de configuración de un agente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatoConfiguracion {
    /// Estructura `{ "mcpServers": { … } }`. La usan casi todos.
    Json,
    /// Secciones `[mcp_servers.nombre]`. Solo la usa Codex.
    Toml,
}

/// Identidad estable de una aplicación o consola capaz de trabajar con MMCelt.
///
/// El nombre visible se traduce y puede cambiar; esta identidad es el contrato que permite
/// elegir un adaptador sin comparar textos ni confundir productos del mismo proveedor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum IdAgente {
    /// Consola oficial de Anthropic.
    ClaudeCode,
    /// Identidad histórica de Claude Desktop; ya no se ofrece ni se configura.
    ClaudeDesktop,
    /// Identidad histórica de Antigravity; ya no se ofrece ni se configura.
    Antigravity,
    /// Identidad histórica de Cursor; ya no se ofrece ni se configura.
    Cursor,
    /// Identidad histórica de Windsurf; ya no se ofrece ni se configura.
    Windsurf,
    /// Consola oficial de OpenAI.
    CodexCli,
    /// Consola oficial de Google Antigravity (agy).
    #[serde(alias = "GeminiCli")]
    Agy,
}

impl IdAgente {
    /// Nombre de la orden con que se abre la consola del agente, si tiene consola.
    fn orden_de_la_consola(self) -> Option<&'static str> {
        match self {
            Self::ClaudeCode => Some("claude"),
            Self::CodexCli => Some("codex"),
            Self::Agy => Some("agy"),
            Self::ClaudeDesktop | Self::Antigravity | Self::Cursor | Self::Windsurf => None,
        }
    }
}

/// Capacidad comprobada de abrir una consola oficial instalada.
///
/// Su presencia no implica que MCP esté registrado: ambas capacidades se detectan y se
/// presentan por separado para no prometer un recorrido que el equipo no puede ejecutar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapacidadCli {
    /// Ruta concreta localizada en `PATH`, pasada directamente a `Command`.
    pub ejecutable: PathBuf,
}

/// Capacidades efectivas que «Enviar a...» puede ofrecer para un agente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisponibilidadEnvio {
    /// No hay consola localizada ni servidor MCP utilizable.
    NoDisponible,
    /// Hay consola interactiva, pero falta registrar MCP para devolver el mapa.
    SoloConsola,
    /// MCP está registrado, pero MMCelt no puede abrir una consola de este agente.
    SoloMcp,
    /// Están disponibles la conversación por consola y el retorno estructurado por MCP.
    ConsolaYMcp,
}

/// Un agente de IA detectado en el equipo.
#[derive(Debug, Clone)]
pub struct Agente {
    /// Identidad estable usada por los adaptadores, independiente del rótulo visible.
    pub id: IdAgente,

    /// Nombre visible del agente.
    pub nombre: &'static str,

    /// Archivo de configuración donde se registra el servidor.
    pub ruta_configuracion: PathBuf,

    /// Formato de ese archivo.
    pub formato: FormatoConfiguracion,

    /// Si MMCelt ya figura registrado en él.
    pub conectado: bool,

    /// Consola oficial localizada, si este agente ofrece una y está instalada.
    pub cli: Option<CapacidadCli>,

    /// Carpeta de trabajo que quedó escrita en su configuración, si se puede leer.
    ///
    /// Es el dato que faltaba para saber si lo que anuncia la ventana coincide con lo que
    /// el agente va a obedecer: la carpeta viaja **dentro** del archivo del agente, así que
    /// cambiarla en MMCelt no la cambia allí. Ver [`estado_de_la_conexion`].
    ///
    /// `None` cuando no hay entrada, no se puede leer o la entrada no declara la variable
    /// —por ejemplo, si la escribió una versión anterior de MMCelt o se editó a mano—.
    pub espacio_registrado: Option<String>,

    /// Si su configuración tiene una entrada «mmcelt» que no es de este ejecutable: otra copia
    /// u otra versión de MMCelt, o una entrada que ya no arranca. El agente la carga igual y
    /// trabajaría con lo que ella diga, así que no basta con tratarlo como «sin conectar».
    pub registrado_por_otra_copia: bool,

    /// Si el archivo de configuración ya existe físicamente en el disco.
    pub existe_configuracion: bool,

    /// Cuenta de la herramienta: su carpeta de configuración y de dónde sale.
    pub cuenta: deteccion_agentes::Cuenta,
}

/// Cuenta de un agente dada de alta a mano, tal como se guarda en las preferencias.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CuentaManual {
    /// Herramienta a la que pertenece.
    pub agente: IdAgente,
    /// Carpeta de configuración de la cuenta.
    pub carpeta: PathBuf,
}

/// Añade una cuenta a mano a las guardadas, si no estaba ya, tras validarla con la biblioteca
/// de detección contra las cuentas ya detectadas.
///
/// # Errores
/// Devuelve el motivo del rechazo, sin guardar nada, si la herramienta no admite cuentas a mano
/// o si otra cuenta suya ya usa esa carpeta, aunque esté escrita de otra forma.
pub(crate) fn anadir_cuenta_manual(
    cuentas: &mut Vec<CuentaManual>,
    nueva: CuentaManual,
    detectadas: &[deteccion_agentes::Cuenta],
) -> Result<(), deteccion_agentes::RechazoDeAlta> {
    let herramienta = herramienta_de(nueva.agente)
        .ok_or(deteccion_agentes::RechazoDeAlta::SinVariableDeCuenta)?;
    deteccion_agentes::validar_alta_manual(herramienta, &nueva.carpeta, detectadas)?;
    if !cuentas.contains(&nueva) {
        cuentas.push(nueva);
    }
    Ok(())
}

/// Quita de las guardadas la cuenta a mano de `agente` con esa carpeta; las demás no cambian.
pub(crate) fn quitar_cuenta_manual(
    cuentas: &mut Vec<CuentaManual>,
    agente: IdAgente,
    carpeta: &Path,
) {
    cuentas.retain(|cuenta| !(cuenta.agente == agente && cuenta.carpeta == carpeta));
}

impl Agente {
    /// Indica si el archivo de configuración existe ya en el disco.
    ///
    /// Se consulta el valor determinado durante la detección para no realizar
    /// lecturas de disco por fotograma en el bucle de dibujado de la interfaz.
    pub fn tiene_configuracion(&self) -> bool {
        self.existe_configuracion
    }

    /// Resume por separado las dos vías necesarias para el recorrido bidireccional.
    ///
    /// # Devuelve
    /// La combinación real de consola y MCP detectada para este agente.
    pub fn disponibilidad_de_envio(&self) -> DisponibilidadEnvio {
        match (self.cli.is_some(), self.conectado) {
            (false, false) => DisponibilidadEnvio::NoDisponible,
            (true, false) => DisponibilidadEnvio::SoloConsola,
            (false, true) => DisponibilidadEnvio::SoloMcp,
            (true, true) => DisponibilidadEnvio::ConsolaYMcp,
        }
    }
}

/// Herramientas a las que se puede dar de alta una cuenta a mano, según la biblioteca de
/// detección ([`deteccion_agentes::Herramienta::admite_alta_manual`]).
pub fn herramientas_con_cuentas() -> Vec<(IdAgente, &'static str)> {
    HERRAMIENTAS_CON_CONSOLA
        .iter()
        .filter(|(id, ..)| {
            herramienta_de(*id).is_some_and(|herramienta| herramienta.admite_alta_manual())
        })
        .map(|(id, nombre, ..)| (*id, *nombre))
        .collect()
}

/// Herramienta de la biblioteca de detección que corresponde a un agente con consola.
fn herramienta_de(id: IdAgente) -> Option<deteccion_agentes::Herramienta> {
    match id {
        IdAgente::ClaudeCode => Some(deteccion_agentes::Herramienta::ClaudeCode),
        IdAgente::CodexCli => Some(deteccion_agentes::Herramienta::CodexCli),
        IdAgente::Agy => Some(deteccion_agentes::Herramienta::Agy),
        _ => None,
    }
}

/// Devuelve la carpeta personal del usuario.
///
/// # Devuelve
/// La ruta, o `None` si no se puede determinar, en cuyo caso no se detectará ningún
/// agente y la ventana lo indicará.
fn carpeta_personal() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

/// Busca los agentes de IA instalados, respetando el programa que el usuario eligió para cada uno.
///
/// # Parámetros
/// - `rutas_elegidas`: las rutas de las preferencias; una que no valga se ignora y se detecta.
/// - `manuales`: las cuentas dadas de alta a mano en las preferencias.
pub fn detectar_agentes_con_rutas(
    rutas_elegidas: &RutasDeAgentes,
    manuales: &[CuentaManual],
) -> Vec<Agente> {
    let Some(personal) = carpeta_personal() else {
        return Vec::new();
    };
    let path = std::env::var_os("PATH").unwrap_or_default();
    let pathext = std::env::var_os("PATHEXT").unwrap_or_default();
    let datos_locales = std::env::var_os(VARIABLE_DATOS_LOCALES_WINDOWS).map(PathBuf::from);
    let entorno = EntornoDeBusqueda {
        personal: &personal,
        datos_locales: datos_locales.as_deref(),
        path: &path,
        pathext: &pathext,
        sistema: sistema_actual(),
    };
    let busqueda =
        deteccion_agentes::buscar_cuentas_con_fallos(&personal, |nombre| std::env::var_os(nombre));
    let cuentas = deteccion_agentes::con_cuentas_manuales(
        cuentas_registrando_el_fallo(busqueda, &registrar_fallo_de_la_carpeta_personal),
        &cuentas_de_la_biblioteca(manuales),
    );
    agentes_de_las_cuentas(&entorno, rutas_elegidas, &cuentas)
}

/// Contexto con que se registra una carpeta personal que existe pero no se puede leer.
pub(crate) const CONTEXTO_DE_LA_CARPETA_PERSONAL: &str =
    "buscar los agentes en la carpeta personal";

/// Deja en `mmcelt-errores.log` que la carpeta personal no se pudo leer.
pub(crate) fn registrar_fallo_de_la_carpeta_personal(error: &AppError) {
    crate::error::registrar(error, CONTEXTO_DE_LA_CARPETA_PERSONAL);
}

/// Devuelve las cuentas de `busqueda` y, si la carpeta personal no se pudo leer, se lo pasa a
/// `registrar`: sin ella no se buscan cuentas por el nombre de su carpeta, y la lista que ve la
/// persona saldría corta sin ninguna explicación.
pub(crate) fn cuentas_registrando_el_fallo(
    busqueda: deteccion_agentes::BusquedaDeCuentas,
    registrar: &dyn Fn(&AppError),
) -> Vec<deteccion_agentes::Cuenta> {
    if let Some(fallo) = busqueda.carpeta_personal_ilegible {
        registrar(&AppError::Lectura {
            ruta: fallo.carpeta,
            origen: fallo.error,
        });
    }
    busqueda.cuentas
}

/// Pasa las cuentas manuales de las preferencias al tipo de la biblioteca.
pub(crate) fn cuentas_de_la_biblioteca(
    manuales: &[CuentaManual],
) -> Vec<(deteccion_agentes::Herramienta, PathBuf)> {
    manuales
        .iter()
        .filter_map(|manual| Some((herramienta_de(manual.agente)?, manual.carpeta.clone())))
        .collect()
}

/// Busca agentes bajo una carpeta personal ya determinada.
///
/// Separar la fuente de la ruta permite comprobar la detección completa con una carpeta aislada,
/// sin cambiar `USERPROFILE`/`HOME` del proceso ni consultar configuraciones reales del usuario.
///
/// # Parámetros
/// - `personal`: carpeta que desempeña el papel de directorio personal durante la búsqueda.
///
/// # Devuelve
/// Los agentes cuyas carpetas o configuraciones existen dentro de esa raíz.
/// Detecta configuraciones y consolas usando un entorno suministrado expresamente.
#[cfg(test)]
pub(crate) fn detectar_agentes_en_con_entorno(
    personal: &Path,
    path: &OsStr,
    pathext: &OsStr,
) -> Vec<Agente> {
    let entorno = EntornoDeBusqueda {
        personal,
        datos_locales: None,
        path,
        pathext,
        sistema: sistema_actual(),
    };
    detectar_agentes_en(&entorno, &RutasDeAgentes::new())
}

/// Detecta configuraciones y consolas en un entorno dado, con las rutas elegidas a mano.
///
/// # Parámetros
/// - `entorno`: carpetas y variables donde buscar, sin leer las del proceso.
/// - `rutas_elegidas`: el programa que el usuario fijó para cada agente, si fijó alguno.
///
/// # Devuelve
/// Los agentes cuyas carpetas, configuraciones o programas existen, en orden estable.
#[cfg(test)]
pub(crate) fn detectar_agentes_en(
    entorno: &EntornoDeBusqueda<'_>,
    rutas_elegidas: &RutasDeAgentes,
) -> Vec<Agente> {
    let cuentas = deteccion_agentes::buscar_cuentas(entorno.personal, |_| None);
    agentes_de_las_cuentas(entorno, rutas_elegidas, &cuentas)
}

/// Nombre visible y formato de configuración de cada herramienta con consola, en el orden en que
/// se presentan. Su descripción traducida está en el catálogo de textos.
const HERRAMIENTAS_CON_CONSOLA: [(IdAgente, &str, FormatoConfiguracion); 3] = [
    (
        IdAgente::ClaudeCode,
        "Claude Code",
        FormatoConfiguracion::Json,
    ),
    (IdAgente::CodexCli, "Codex CLI", FormatoConfiguracion::Toml),
    (
        IdAgente::Agy,
        "Antigravity CLI (agy)",
        FormatoConfiguracion::Json,
    ),
];

/// Nombre visible de una herramienta con consola, el mismo con que la presenta la interfaz.
///
/// # Devuelve
/// `None` para las identidades históricas, que ya no se ofrecen.
pub(crate) fn nombre_visible_de_la_herramienta(agente: IdAgente) -> Option<&'static str> {
    HERRAMIENTAS_CON_CONSOLA
        .iter()
        .find(|(id, _, _)| *id == agente)
        .map(|(_, nombre, _)| *nombre)
}

/// Un agente por cada cuenta de las herramientas con consola, en orden estable.
///
/// Una herramienta sin ninguna cuenta pero con su programa localizado aparece con su cuenta por
/// defecto, para que se pueda conectar aunque aún no haya creado su carpeta.
///
/// # Parámetros
/// - `entorno`: carpetas y variables donde buscar los programas, sin leer las del proceso.
/// - `rutas_elegidas`: el programa que el usuario fijó para cada herramienta, si fijó alguno.
/// - `cuentas`: las cuentas encontradas y las dadas de alta a mano.
pub(crate) fn agentes_de_las_cuentas(
    entorno: &EntornoDeBusqueda<'_>,
    rutas_elegidas: &RutasDeAgentes,
    cuentas: &[deteccion_agentes::Cuenta],
) -> Vec<Agente> {
    let mut agentes = Vec::new();
    for (id, nombre, formato) in HERRAMIENTAS_CON_CONSOLA {
        let Some(herramienta) = herramienta_de(id) else {
            continue;
        };
        let ejecutable =
            localizar_ejecutable(id, rutas_elegidas.get(&id).map(PathBuf::as_path), entorno);
        let mut propias: Vec<deteccion_agentes::Cuenta> = cuentas
            .iter()
            .filter(|cuenta| cuenta.herramienta == herramienta)
            .cloned()
            .collect();
        if propias.is_empty() && ejecutable.is_some() {
            propias.push(deteccion_agentes::Cuenta {
                herramienta,
                carpeta: herramienta.carpeta_por_defecto(entorno.personal),
                origen: deteccion_agentes::OrigenDeLaCuenta::PorDefecto,
            });
        }
        for cuenta in propias {
            let ruta_configuracion = cuenta.archivo_de_configuracion(entorno.personal);
            // Se lee una sola vez: de ella salen la conexión y la carpeta registrada.
            let contenido = std::fs::read_to_string(&ruta_configuracion).ok();
            let conectado = contenido
                .as_deref()
                .is_some_and(|contenido| esta_conectado_en(contenido, formato));
            agentes.push(Agente {
                id,
                nombre,
                conectado,
                registrado_por_otra_copia: !conectado
                    && contenido
                        .as_deref()
                        .is_some_and(|contenido| tiene_entrada_en(contenido, formato)),
                espacio_registrado: contenido
                    .as_deref()
                    .and_then(|contenido| espacio_registrado_en(contenido, formato)),
                existe_configuracion: ruta_configuracion.exists(),
                ruta_configuracion,
                formato,
                cli: ejecutable
                    .clone()
                    .map(|ejecutable| CapacidadCli { ejecutable }),
                cuenta,
            });
        }
    }
    agentes
}

/// Programa elegido a mano por el usuario para cada agente, guardado en sus preferencias.
pub type RutasDeAgentes = BTreeMap<IdAgente, PathBuf>;

/// Variable de entorno con la carpeta de datos locales del usuario en Windows.
///
/// Es la que usan los instaladores oficiales de Codex CLI y de Antigravity CLI para decidir
/// dónde dejar su programa (ver [`CARPETAS_INSTALADOR_CODEX_WINDOWS`]).
const VARIABLE_DATOS_LOCALES_WINDOWS: &str = "LOCALAPPDATA";

/// Carpeta de programas del usuario que usan los instaladores oficiales: `~/.local/bin`.
///
/// Claude Code la usa en Windows y en Linux («rm -f ~/.local/bin/claude» y
/// «$env:USERPROFILE\.local\bin\claude.exe» en <https://code.claude.com/docs/en/setup>),
/// Codex CLI en Linux («BIN_DIR="${CODEX_INSTALL_DIR:-$HOME/.local/bin}"» en
/// <https://releases.openai.com/codex/install.sh>) y Antigravity CLI en Linux
/// («Default binary location: ~/.local/bin/agy» en
/// <https://antigravity.google/docs/getting-started?tab=cli>).
const CARPETAS_BIN_DEL_USUARIO: [&str; 2] = [".local", "bin"];

/// Carpetas, bajo `%LOCALAPPDATA%`, donde el instalador oficial de Codex CLI deja `codex.exe`.
///
/// Fuente: «$defaultVisibleBinDir = Join-Path $env:LOCALAPPDATA "Programs\OpenAI\Codex\bin"»
/// en <https://releases.openai.com/codex/install.ps1>.
const CARPETAS_INSTALADOR_CODEX_WINDOWS: [&str; 4] = ["Programs", "OpenAI", "Codex", "bin"];

/// Carpetas, bajo `%LOCALAPPDATA%`, donde el instalador oficial de Antigravity CLI deja `agy`.
///
/// Fuente: «Default binary location: `C:\Users\<username>\AppData\Local\agy\bin`» en
/// <https://antigravity.google/docs/getting-started?tab=cli>.
const CARPETAS_INSTALADOR_AGY_WINDOWS: [&str; 2] = ["agy", "bin"];

/// Sistema para el que se calculan las carpetas de instalación.
///
/// Se pasa como dato, y no se lee con `cfg!`, para poder comprobar el orden de búsqueda de
/// cada sistema desde cualquiera de ellos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sistema {
    /// Windows: los programas llevan extensión y hay carpeta de datos locales.
    Windows,
    /// Linux: los programas no llevan extensión.
    Unix,
}

/// El sistema en que se está ejecutando MMCelt.
///
/// Es una función libre y no un método de [`Sistema`]: el enum es solo un dato que se pasa a la
/// búsqueda, y `conectores` ya tiene sus tipos con comportamiento.
pub(crate) fn sistema_actual() -> Sistema {
    if cfg!(windows) {
        Sistema::Windows
    } else {
        Sistema::Unix
    }
}

/// Dónde se buscan los programas de los agentes, sin leer nada del proceso.
pub(crate) struct EntornoDeBusqueda<'a> {
    /// Carpeta personal del usuario.
    pub(crate) personal: &'a Path,
    /// Carpeta de datos locales (`%LOCALAPPDATA%`), solo en Windows y si se conoce.
    pub(crate) datos_locales: Option<&'a Path>,
    /// Contenido de la variable `PATH`.
    pub(crate) path: &'a OsStr,
    /// Contenido de la variable `PATHEXT` (solo cuenta en Windows).
    pub(crate) pathext: &'a OsStr,
    /// Sistema para el que se calculan las carpetas.
    pub(crate) sistema: Sistema,
}

/// Texto con que se le enseña a la persona la ruta del programa de un agente.
///
/// Único punto que lo decide para la ventana de conexiones: quita el prefijo técnico de Windows
/// (`\\?\`) igual que el resto de rutas de la interfaz.
pub fn ruta_de_programa_para_interfaz(ruta: &Path) -> String {
    crate::model::limpiar_ruta_para_interfaz(ruta)
}

/// Carpetas, bajo la de datos locales, donde deja el programa el instalador oficial de Windows.
fn carpetas_del_instalador_windows(id: IdAgente) -> &'static [&'static str] {
    match id {
        IdAgente::CodexCli => &CARPETAS_INSTALADOR_CODEX_WINDOWS,
        IdAgente::Agy => &CARPETAS_INSTALADOR_AGY_WINDOWS,
        _ => &[],
    }
}

/// Rutas donde puede estar el programa de un agente, por orden, sin mirar el `PATH`.
///
/// Primero la carpeta del instalador oficial de Windows, si el agente tiene una; después
/// `~/.local/bin`. Cada carpeta se
/// combina con los nombres posibles del programa: en Windows, con las extensiones de `PATHEXT`.
///
/// # Devuelve
/// Las rutas candidatas; vacía si el agente no tiene consola.
pub(crate) fn rutas_candidatas(id: IdAgente, entorno: &EntornoDeBusqueda<'_>) -> Vec<PathBuf> {
    let Some(orden) = id.orden_de_la_consola() else {
        return Vec::new();
    };
    let nombres = nombres_segun_el_sistema(orden, entorno.pathext, entorno.sistema);
    let carpetas_del_instalador = carpetas_del_instalador_windows(id);
    let del_instalador = match (entorno.sistema, entorno.datos_locales) {
        (Sistema::Windows, Some(locales)) if !carpetas_del_instalador.is_empty() => {
            Some(unir(locales, carpetas_del_instalador))
        }
        _ => None,
    };
    let del_usuario = unir(entorno.personal, &CARPETAS_BIN_DEL_USUARIO);
    del_instalador
        .into_iter()
        .chain(std::iter::once(del_usuario))
        .flat_map(|carpeta| nombres.iter().map(move |nombre| carpeta.join(nombre)))
        .collect()
}

/// Une una carpeta base con una lista de subcarpetas.
fn unir(base: &Path, partes: &[&str]) -> PathBuf {
    partes
        .iter()
        .fold(base.to_path_buf(), |ruta, parte| ruta.join(parte))
}

/// El programa de un agente: el elegido a mano si vale, o el que se encuentre.
///
/// # Parámetros
/// - `id`: el agente.
/// - `ruta_elegida`: el programa que fijó el usuario, si fijó alguno.
/// - `entorno`: dónde buscar si no hay ruta elegida o no vale.
///
/// # Devuelve
/// La ruta elegida si es un archivo ejecutable; si no, la primera candidata de
/// [`rutas_candidatas`] que lo sea, y si tampoco, la primera del `PATH`. `None` si el agente
/// no tiene consola o no hay programa en ninguna parte.
pub(crate) fn localizar_ejecutable(
    id: IdAgente,
    ruta_elegida: Option<&Path>,
    entorno: &EntornoDeBusqueda<'_>,
) -> Option<PathBuf> {
    let orden = id.orden_de_la_consola()?;
    if let Some(ruta) = ruta_elegida.filter(|ruta| es_archivo_ejecutable(ruta)) {
        return Some(ruta.to_path_buf());
    }
    rutas_candidatas(id, entorno)
        .into_iter()
        .find(|candidata| es_archivo_ejecutable(candidata))
        .or_else(|| buscar_en_el_path(orden, entorno))
}

/// De dónde sale el programa que se usa para un agente, tal como se le explica al usuario.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstadoDeLaRuta {
    /// Se encontró solo, en una carpeta de instalación o en el `PATH`.
    Detectada,
    /// Es el que eligió el usuario.
    ElegidaAMano,
    /// El usuario eligió esta ruta, pero no existe o no es un programa; se usa la detección.
    ElegidaNoValida(PathBuf),
    /// No hay programa ni elegido ni detectado.
    NoEncontrada,
}

/// Explica de dónde sale el programa de un agente ya detectado.
///
/// # Parámetros
/// - `agente`: el agente, con el programa que se localizó.
/// - `ruta_elegida`: la que fijó el usuario, si fijó alguna.
pub fn estado_de_la_ruta(agente: &Agente, ruta_elegida: Option<&Path>) -> EstadoDeLaRuta {
    let localizada = agente.cli.as_ref().map(|cli| cli.ejecutable.as_path());
    match (ruta_elegida, localizada) {
        (Some(elegida), Some(usada)) if elegida == usada => EstadoDeLaRuta::ElegidaAMano,
        (Some(elegida), _) => EstadoDeLaRuta::ElegidaNoValida(elegida.to_path_buf()),
        (None, Some(_)) => EstadoDeLaRuta::Detectada,
        (None, None) => EstadoDeLaRuta::NoEncontrada,
    }
}

/// Busca la orden en las carpetas del `PATH` del entorno.
fn buscar_en_el_path(orden: &str, entorno: &EntornoDeBusqueda<'_>) -> Option<PathBuf> {
    buscar_en_las_carpetas_del_path(orden, entorno.path, entorno.pathext, entorno.sistema)
}

/// Busca un ejecutable por las entradas separadas de `PATH` y, en Windows, `PATHEXT`.
///
/// Solo existe fuera de las pruebas en Unix, donde el lanzador busca con ella una terminal; la
/// detección de agentes usa la misma búsqueda a través de [`localizar_ejecutable`].
#[cfg(any(unix, test))]
pub(crate) fn buscar_ejecutable(nombre: &str, path: &OsStr, pathext: &OsStr) -> Option<PathBuf> {
    buscar_en_las_carpetas_del_path(nombre, path, pathext, sistema_actual())
}

/// Único punto que recorre las carpetas de un `PATH` buscando un programa.
///
/// # Parámetros
/// - `nombre`: la orden, sin extensión.
/// - `path`: el contenido de la variable `PATH`.
/// - `pathext`: el de `PATHEXT`, que solo cuenta en Windows.
/// - `sistema`: el sistema para el que se generan los nombres de archivo.
fn buscar_en_las_carpetas_del_path(
    nombre: &str,
    path: &OsStr,
    pathext: &OsStr,
    sistema: Sistema,
) -> Option<PathBuf> {
    let nombres = nombres_segun_el_sistema(nombre, pathext, sistema);
    std::env::split_paths(path)
        .flat_map(|carpeta| nombres.iter().map(move |nombre| carpeta.join(nombre)))
        .find(|candidato| es_archivo_ejecutable(candidato))
}

/// Nombres de archivo posibles de una orden en un sistema dado.
///
/// En Windows se le añade cada extensión de `PATHEXT`, salvo que ya traiga una; en
/// Linux el programa no lleva extensión.
fn nombres_segun_el_sistema(nombre: &str, pathext: &OsStr, sistema: Sistema) -> Vec<String> {
    if sistema == Sistema::Unix || Path::new(nombre).extension().is_some() {
        return vec![nombre.to_string()];
    }
    pathext
        .to_string_lossy()
        .split(';')
        .map(str::trim)
        .filter(|extension| !extension.is_empty())
        .map(|extension| format!("{nombre}{extension}"))
        .collect()
}

/// Comprueba el tipo de archivo y el permiso ejecutable cuando el sistema lo representa.
fn es_archivo_ejecutable(ruta: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        ruta.is_file()
            && std::fs::metadata(ruta)
                .map(|metadatos| metadatos.permissions().mode() & 0o111 != 0)
                .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        ruta.is_file()
    }
}

/// En qué situación está un agente respecto a la carpeta de trabajo que se está mostrando.
///
/// Antes esto era un `bool`, y por eso el programa podía decir «Conectado» mientras la
/// configuración del agente autorizaba una carpeta distinta de la que la ventana acababa de
/// prometer. Son tres situaciones con tres acciones distintas, así que son tres valores.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoDeLaConexion {
    /// MMCelt no figura en su configuración, o la entrada no puede arrancar el servidor.
    SinConectar,

    /// Registrado, y con la misma carpeta de trabajo que se está mostrando.
    Conectado,

    /// Registrado, pero **no** con la carpeta que se está mostrando.
    ///
    /// Cubre también el caso de que la entrada no declare ninguna carpeta legible: en las
    /// dos situaciones lo que el agente obedecerá no es lo que la ventana promete, y la
    /// reparación es la misma —volver a registrarlo—.
    ConectadoAOtraCarpeta,

    /// Tiene una entrada «mmcelt», pero de otro ejecutable (otra copia o versión de MMCelt) o
    /// que ya no arranca. El agente la cargaría igual, así que hay que volver a registrarlo.
    RegistradoPorOtraCopia,
}

/// Los agentes que ya están conectados a la carpeta en uso, con esa misma carpeta.
///
/// Son los que reciben otra vez la conexión cuando la persona cambia la casilla de las
/// herramientas: los registrados con otra carpeta o por otra copia de MMCelt no se tocan, porque
/// reconectarlos cambiaría también su carpeta y eso lo pide la persona con su propio botón.
///
/// # Parámetros
/// - `agentes`: los agentes detectados.
/// - `espacio_en_uso`: la carpeta que la ventana está proponiendo ahora mismo.
pub fn agentes_conectados_a(agentes: &[Agente], espacio_en_uso: &Path) -> Vec<Agente> {
    agentes
        .iter()
        .filter(|agente| {
            estado_de_la_conexion(agente, espacio_en_uso) == EstadoDeLaConexion::Conectado
        })
        .cloned()
        .collect()
}

/// Compara lo que el agente tiene registrado con la carpeta que MMCelt está mostrando.
///
/// # Parámetros
/// - `agente`: el agente detectado, con su estado de conexión ya leído del disco.
/// - `espacio_en_uso`: la carpeta que la ventana está proponiendo ahora mismo.
///
/// # Devuelve
/// Cuál de las tres situaciones de [`EstadoDeLaConexion`] se da.
pub fn estado_de_la_conexion(agente: &Agente, espacio_en_uso: &Path) -> EstadoDeLaConexion {
    if !agente.conectado {
        return if agente.registrado_por_otra_copia {
            EstadoDeLaConexion::RegistradoPorOtraCopia
        } else {
            EstadoDeLaConexion::SinConectar
        };
    }

    let en_uso = ruta_para_configuracion(espacio_en_uso);

    match agente.espacio_registrado.as_deref() {
        Some(registrado) if registrado == en_uso => EstadoDeLaConexion::Conectado,
        _ => EstadoDeLaConexion::ConectadoAOtraCarpeta,
    }
}

/// Lee la carpeta de trabajo que quedó escrita en la configuración de un agente.
///
/// Se lee del disco, no de lo que MMCelt recuerde haber escrito: el archivo pertenece a
/// otro programa y pudo cambiarlo cualquiera, incluido el propio usuario a mano.
///
/// El texto se devuelve **tal cual está escrito**, sin deshacer los escapes del TOML. No
/// hace falta: [`conectar_con_permiso`] normaliza las rutas con barras normales antes de
/// escribirlas, así que en la práctica no queda ningún escape que deshacer. Una carpeta cuyo nombre
/// contuviera comillas o saltos de línea se leería distinta de la real y el agente
/// aparecería como pendiente de actualizar, que es el lado reparable del error.
///
/// # Parámetros
/// - `ruta`: archivo de configuración del agente.
/// - `formato`: cómo está escrito ese archivo.
///
/// # Devuelve
/// La carpeta registrada, o `None` si no hay entrada, no se puede leer o no declara la
/// variable [`VARIABLE_ESPACIO_TRABAJO`].
#[cfg(test)]
pub(crate) fn espacio_registrado(ruta: &Path, formato: FormatoConfiguracion) -> Option<String> {
    espacio_registrado_en(&std::fs::read_to_string(ruta).ok()?, formato)
}

/// La carpeta de trabajo escrita en `contenido`, una configuración de agente ya leída.
fn espacio_registrado_en(contenido: &str, formato: FormatoConfiguracion) -> Option<String> {
    match formato {
        FormatoConfiguracion::Json => {
            let raiz: Value = serde_json::from_str(contenido).ok()?;

            raiz.get("mcpServers")?
                .get(NOMBRE_SERVIDOR)?
                .get("env")?
                .get(VARIABLE_ESPACIO_TRABAJO)?
                .as_str()
                .map(str::to_string)
        }

        FormatoConfiguracion::Toml => {
            let cabecera = cabecera_toml();

            seccion_toml(contenido, &cabecera)?
                .iter()
                .copied()
                .find_map(|linea| {
                    valor_toml(linea, "env")
                        .and_then(|tabla| valor_de_tabla_toml(tabla, VARIABLE_ESPACIO_TRABAJO))
                })
                .map(str::to_string)
        }
    }
}

/// Comprueba si MMCelt está **realmente** conectado en un archivo de configuración.
///
/// No basta con que la entrada `mmcelt` figure en el archivo. Esa entrada sobrevive a que
/// el programa se mueva, se renombre o se borre, y también puede haberse escrito a mano
/// sin el argumento que arranca el servidor. En cualquiera de esos casos el agente no
/// puede levantar MMCelt, así que anunciar «Conectado» engaña a quien lo lee y, peor
/// todavía, esconde el botón «Conectar», que es justamente lo que lo arreglaría.
///
/// Por eso se exigen dos cosas: que el comando registrado sea el ejecutable de MMCelt
/// **que está haciendo la comprobación**, y que [`ARGUMENTO_SERVIDOR`] figure entre sus
/// argumentos. Que un candidato anterior siga existiendo en disco no lo convierte en la
/// conexión del candidato actual.
///
/// # Parámetros
/// - `ruta`: archivo de configuración del agente.
/// - `formato`: cómo está escrito ese archivo.
///
/// # Devuelve
/// `true` solo si la entrada existe y pertenece al ejecutable actual. Ante cualquier duda
/// devuelve `false`: la ventana ofrece entonces «Conectar» y [`conectar_con_permiso`]
/// reescribe la entrada con los valores correctos, de modo que equivocarse por este lado cuesta un
/// clic y equivocarse por el otro deja al usuario sin explicación.
#[cfg(test)]
pub(crate) fn esta_conectado(ruta: &Path, formato: FormatoConfiguracion) -> bool {
    std::fs::read_to_string(ruta).is_ok_and(|contenido| esta_conectado_en(&contenido, formato))
}

/// Dice si `contenido` tiene una entrada «mmcelt», sirva o no para este ejecutable.
fn tiene_entrada_en(contenido: &str, formato: FormatoConfiguracion) -> bool {
    match formato {
        FormatoConfiguracion::Json => {
            serde_json::from_str::<Value>(contenido)
                .ok()
                .is_some_and(|v| {
                    v.get("mcpServers")
                        .and_then(Value::as_object)
                        .is_some_and(|m| m.contains_key(NOMBRE_SERVIDOR))
                })
        }
        FormatoConfiguracion::Toml => seccion_toml(contenido, &cabecera_toml()).is_some(),
    }
}

/// Comprueba la conexión en `contenido`, una configuración de agente ya leída, como
/// `esta_conectado`.
fn esta_conectado_en(contenido: &str, formato: FormatoConfiguracion) -> bool {
    match formato {
        FormatoConfiguracion::Json => serde_json::from_str::<Value>(contenido)
            .ok()
            .and_then(|v| {
                v.get("mcpServers")
                    .and_then(Value::as_object)
                    .and_then(|m| m.get(NOMBRE_SERVIDOR))
                    .map(entrada_json_utilizable)
            })
            .unwrap_or(false),

        FormatoConfiguracion::Toml => {
            let cabecera = cabecera_toml();
            seccion_toml(contenido, &cabecera)
                .map(|lineas| seccion_toml_utilizable(&lineas))
                .unwrap_or(false)
        }
    }
}

/// Decide si una entrada `mmcelt` de un archivo JSON puede arrancar el servidor.
///
/// # Parámetros
/// - `entrada`: el valor asociado a la clave `mmcelt` dentro de `mcpServers`. Puede ser
///   cualquier cosa, porque el archivo pertenece a otro programa y pudo editarse a mano;
///   lo que no tenga la forma esperada se considera inservible en lugar de un error.
///
/// # Devuelve
/// `true` si el comando sigue existiendo y entre los argumentos está
/// [`ARGUMENTO_SERVIDOR`].
fn entrada_json_utilizable(entrada: &Value) -> bool {
    let comando = entrada
        .get("command")
        .and_then(Value::as_str)
        .unwrap_or_default();

    // Se comparan argumentos completos, no fragmentos de texto: `--mcp-server-antiguo`
    // empieza igual y no arrancaría nada.
    let arranca_el_servidor = entrada
        .get("args")
        .and_then(Value::as_array)
        .is_some_and(|args| args.iter().any(|a| a.as_str() == Some(ARGUMENTO_SERVIDOR)));

    es_el_ejecutable_en_curso(comando) && arranca_el_servidor
}

/// Devuelve las líneas de una sección del TOML, si la sección existe.
///
/// Se lee el texto tal cual, sin analizador de TOML, por la misma razón que en
/// [`conectar_toml`]: la operación es acotada y no justifica otra dependencia.
///
/// La sección termina en la siguiente cabecera, de modo que el contenido de otro servidor
/// no puede colarse en la lectura del de MMCelt. Una cabecera comentada no abre ninguna
/// sección, que es lo correcto: comentarla es la forma habitual de desactivarla.
///
/// # Parámetros
/// - `contenido`: el archivo entero.
/// - `cabecera`: la línea de cabecera que se busca, ya escrita entre corchetes.
///
/// # Devuelve
/// Las líneas que hay entre la cabecera y la siguiente sección, o `None` si la cabecera
/// no aparece en el archivo.
fn seccion_toml<'a>(contenido: &'a str, cabecera: &str) -> Option<Vec<&'a str>> {
    let mut lineas = Vec::new();
    let mut dentro_de_la_seccion = false;

    for linea in contenido.lines() {
        let limpia = linea.trim();

        if limpia == cabecera {
            dentro_de_la_seccion = true;
            continue;
        }

        if dentro_de_la_seccion {
            // Otra cabecera: aquí termina la sección de MMCelt.
            if limpia.starts_with('[') {
                break;
            }
            lineas.push(linea);
        }
    }

    dentro_de_la_seccion.then_some(lineas)
}

/// Decide si la sección `[mcp_servers.mmcelt]` puede arrancar el servidor.
///
/// # Parámetros
/// - `lineas`: las líneas de la sección, tal como las devuelve [`seccion_toml`].
///
/// # Devuelve
/// `true` si la sección define como `command` el ejecutable MMCelt en curso y unos
/// `args` que incluyen [`ARGUMENTO_SERVIDOR`].
fn seccion_toml_utilizable(lineas: &[&str]) -> bool {
    let comando = lineas
        .iter()
        .copied()
        .find_map(|linea| valor_de_texto_toml(linea, "command"))
        .unwrap_or_default();

    let arranca_el_servidor = lineas
        .iter()
        .copied()
        .find_map(|linea| valor_toml(linea, "args"))
        .is_some_and(|args| elementos_de_lista_toml(args).contains(&ARGUMENTO_SERVIDOR));

    es_el_ejecutable_en_curso(comando) && arranca_el_servidor
}

/// Devuelve lo que una línea de TOML asigna a una clave.
///
/// La clave tiene que coincidir entera: en `command_anterior = "…"` lo que sigue al
/// nombre buscado no es un `=`, así que la línea no define `command`.
///
/// # Parámetros
/// - `linea`: una línea del archivo, con la sangría que traiga.
/// - `clave`: el nombre exacto de la clave.
///
/// # Devuelve
/// El texto que sigue al `=`, o `None` si la línea no define esa clave.
fn valor_toml<'a>(linea: &'a str, clave: &str) -> Option<&'a str> {
    Some(
        linea
            .trim()
            .strip_prefix(clave)?
            .trim_start()
            .strip_prefix('=')?
            .trim_start(),
    )
}

/// Extrae el valor de una clave de TOML escrita entre comillas dobles.
///
/// El valor termina en la **primera** comilla de cierre, de modo que un comentario al
/// final de la línea no acaba dentro del valor por muchas comillas que lleve.
///
/// El texto se devuelve tal cual, sin deshacer las secuencias de escape. MMCelt registra
/// siempre la ruta con barras normales, así que ahí no hay ninguna que deshacer; una ruta
/// que sí las necesitara —solo posible si contuviera comillas o saltos de línea— se leerá
/// distinta de la real y la conexión constará como rota.
///
/// # Devuelve
/// El valor, o `None` si la línea no define esa clave o no la define como texto.
fn valor_de_texto_toml<'a>(linea: &'a str, clave: &str) -> Option<&'a str> {
    let interior = valor_toml(linea, clave)?.strip_prefix('"')?;
    let fin = interior.find('"')?;

    Some(&interior[..fin])
}

/// Devuelve los textos entrecomillados de una lista de TOML escrita en una sola línea.
///
/// Buscar `"--mcp-server"` como fragmento de la línea sería más corto y estaría mal: un
/// comentario al final que mencionara el argumento bastaría para dar por buena una
/// conexión que no puede funcionar. Por eso la lectura se detiene en el corchete de
/// cierre y solo cuenta lo que hay dentro de la lista.
///
/// MMCelt escribe siempre la lista en una sola línea. Una repartida en varias se leerá
/// incompleta y la conexión constará como rota, que es el error que sabemos reparar.
///
/// # Parámetros
/// - `valor`: el texto que sigue al `=`, tal como lo devuelve [`valor_toml`].
///
/// # Devuelve
/// Los elementos escritos entre comillas dobles, o una lista vacía si el texto no es una
/// lista cerrada en esa misma línea.
fn elementos_de_lista_toml(valor: &str) -> Vec<&str> {
    let Some(interior) = interior_de_lista_toml(valor) else {
        return Vec::new();
    };

    // Al partir por comillas, los elementos quedan en los trozos impares: el 0 es lo que
    // hay antes de la primera comilla, el 1 es el primer elemento, el 2 la coma que lo
    // separa del siguiente, y así sucesivamente.
    interior.split('"').skip(1).step_by(2).collect()
}

/// Devuelve el texto encerrado entre los corchetes de una lista de TOML.
///
/// # Devuelve
/// El interior de la lista, o `None` si el texto no empieza por `[` o la lista no se
/// cierra en la misma línea.
fn interior_de_lista_toml(valor: &str) -> Option<&str> {
    interior_delimitado_toml(valor, '[', ']')
}

/// Devuelve lo que una tabla de TOML escrita en una línea asigna a una clave.
///
/// Es la forma que tiene la línea `env = { MMCELT_WORKSPACE = "…" }` que escribe
/// [`conectar_toml`]. La clave se busca entre **todos** los pares de la tabla, no solo en
/// el primero: el archivo pertenece a otro programa y puede haber añadido variables suyas.
///
/// # Parámetros
/// - `valor`: el texto que sigue al `=`, tal como lo devuelve [`valor_toml`].
/// - `clave`: el nombre exacto de la variable que se busca dentro de la tabla.
///
/// # Devuelve
/// El valor entrecomillado de esa clave, o `None` si el texto no es una tabla cerrada en
/// la misma línea o la clave no aparece en ella.
fn valor_de_tabla_toml<'a>(valor: &'a str, clave: &str) -> Option<&'a str> {
    let interior = interior_delimitado_toml(valor, '{', '}')?;

    pares_de_tabla_toml(interior)
        .into_iter()
        .find_map(|par| valor_de_texto_toml(par, clave))
}

/// Parte el interior de una tabla de TOML por sus comas.
///
/// Las comas escritas **dentro** de las comillas no separan nada: forman parte del valor.
/// Sin esa distinción, una ruta con una coma partiría el par en dos y la clave dejaría de
/// leerse.
///
/// # Parámetros
/// - `interior`: lo que hay entre las llaves, ya sin ellas.
///
/// # Devuelve
/// Cada par `clave = valor`, con la sangría y los espacios que traiga.
fn pares_de_tabla_toml(interior: &str) -> Vec<&str> {
    let mut pares = Vec::new();
    let mut inicio = 0;
    let mut dentro_de_una_cadena = false;

    for (posicion, caracter) in interior.char_indices() {
        match caracter {
            '"' => dentro_de_una_cadena = !dentro_de_una_cadena,
            ',' if !dentro_de_una_cadena => {
                pares.push(&interior[inicio..posicion]);
                inicio = posicion + caracter.len_utf8();
            }
            _ => {}
        }
    }

    pares.push(&interior[inicio..]);
    pares
}

/// Devuelve el texto encerrado entre los delimitadores de una lista o una tabla de TOML.
///
/// El delimitador de cierre se busca **fuera** de las comillas, para que un `]` o un `}`
/// escritos dentro de un valor no den por terminada la estructura antes de tiempo.
///
/// # Parámetros
/// - `valor`: el texto que sigue al `=`, tal como lo devuelve [`valor_toml`].
/// - `apertura`: `[` para una lista, `{` para una tabla en línea.
/// - `cierre`: el delimitador que la termina.
///
/// # Devuelve
/// El interior, o `None` si el texto no empieza por `apertura` o no se cierra en la misma
/// línea.
fn interior_delimitado_toml(valor: &str, apertura: char, cierre: char) -> Option<&str> {
    let interior = valor.trim_start().strip_prefix(apertura)?;
    let mut dentro_de_una_cadena = false;

    for (posicion, caracter) in interior.char_indices() {
        if caracter == '"' {
            dentro_de_una_cadena = !dentro_de_una_cadena;
        } else if caracter == cierre && !dentro_de_una_cadena {
            return Some(&interior[..posicion]);
        }
    }

    None
}

/// Comprueba que el comando registrado sea el ejecutable MMCelt en curso.
///
/// No basta con que exista: los candidatos anteriores se conservan y sus rutas permanecen
/// válidas aunque la persona haya abierto una versión nueva. Se canonizan ambos extremos
/// para admitir enlaces y diferencias de representación sin confundir dos archivos
/// distintos. Ante un error se devuelve `false`, dejando disponible la acción reparadora.
///
/// # Parámetros
/// - `comando`: el comando tal como está escrito en la configuración.
fn es_el_ejecutable_en_curso(comando: &str) -> bool {
    let registrado = Path::new(comando);
    if comando.trim().is_empty() || !registrado.is_file() {
        return false;
    }

    let Ok(actual) = ruta_ejecutable() else {
        return false;
    };
    let (Ok(registrado), Ok(actual)) = (
        std::fs::canonicalize(registrado),
        std::fs::canonicalize(actual),
    ) else {
        return false;
    };

    registrado == actual
}

/// Devuelve la ruta del ejecutable de MMCelt en curso.
///
/// Es lo que se registra en los agentes, y la razón de que la conexión no necesite
/// ninguna otra cosa instalada.
///
/// # Errores
/// Devuelve error si el sistema no puede informar de la ruta del propio proceso, algo
/// muy poco habitual pero que impediría configurar nada.
pub fn ruta_ejecutable() -> AppResult<PathBuf> {
    std::env::current_exe().map_err(|e| AppError::lectura("el ejecutable de MMCelt", e))
}

/// Escribe una ruta tal como debe quedar dentro del archivo de configuración de un agente.
///
/// Siempre con barras normales: es lo que esperan estos archivos, también en Windows, y
/// además evita que el escape de las cadenas de TOML tenga que lidiar con `C:\Users\…`.
///
/// Existe como función porque la usan **los dos extremos**: [`conectar_con_permiso`] al
/// escribir y [`estado_de_la_conexion`] al comparar. Si cada uno normalizara por su cuenta, un cambio
/// en uno haría que todos los agentes aparecieran de golpe como pendientes de actualizar.
///
/// # Parámetros
/// - `ruta`: la ruta tal como la maneja el sistema operativo.
fn ruta_para_configuracion(ruta: &Path) -> String {
    ruta.display().to_string().replace('\\', "/")
}

/// Crea una copia de seguridad del archivo antes de modificarlo, junto al original y con el
/// nombre de siempre, y borra las más antiguas de ese archivo que pasen de las que conserva el
/// usuario.
///
/// # Devuelve
/// La ruta de la copia, o `None` si el archivo no existía todavía.
fn copia_de_seguridad(ruta: &Path) -> AppResult<Option<PathBuf>> {
    crate::respaldo::copiar_y_conservar_las_ultimas(ruta).map_err(|e| AppError::escritura(ruta, e))
}

/// Lee una configuración sin confundir «no existe» con «no puedo leerla».
///
/// # Parámetros
/// - `ruta`: archivo de configuración perteneciente al agente.
///
/// # Devuelve
/// `None` únicamente cuando el sistema operativo informa de que el archivo no existe. Un
/// archivo existente y vacío se devuelve como `Some("")` porque sí ha podido leerse.
///
/// # Errores
/// [`AppError::Lectura`] ante permisos insuficientes, rutas que no son archivos y cualquier
/// otro fallo. Quien conecta debe detenerse antes de crear una copia o escribir.
pub(crate) fn leer_configuracion(ruta: &Path) -> AppResult<Option<String>> {
    match std::fs::read_to_string(ruta) {
        Ok(contenido) => Ok(Some(contenido)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(AppError::lectura(ruta, error)),
    }
}

/// Registra MMCelt como servidor MCP en el agente indicado, sin aprobar sus herramientas.
///
/// Equivale a [`conectar_con_permiso`] con [`PermisoDeLasHerramientas::Preguntar`].
#[cfg(test)]
pub fn conectar(agente: &Agente, espacio_trabajo: &Path) -> AppResult<Option<PathBuf>> {
    conectar_con_permiso(agente, espacio_trabajo, PermisoDeLasHerramientas::Preguntar)
}

/// Registra MMCelt como servidor MCP en el agente indicado.
///
/// # Parámetros
/// - `agente`: agente a configurar.
/// - `espacio_trabajo`: carpeta dentro de la cual podrá leer y escribir el agente.
/// - `permiso`: si además se aprueban sus herramientas para que el agente no pregunte. En
///   Codex se escribe en su `config.toml`; en Claude Code, en
///   `<espacio_trabajo>/.claude/settings.local.json`; en agy no hace falta nada. Con
///   [`PermisoDeLasHerramientas::Preguntar`] se retira de esos mismos sitios la aprobación que
///   escribe MMCelt, salvo la confianza de Codex en la carpeta.
///
/// # Devuelve
/// La ruta de la copia de seguridad creada del archivo del agente, si hubo que crear alguna.
///
/// # Errores
/// - [`AppError::Formato`] si el archivo existe pero su contenido no es legible. En ese
///   caso **no se modifica nada**.
/// - [`AppError::Escritura`] si no se puede escribir el archivo o su copia.
/// - [`AppError::ConfianzaDeCodexEscritaAMano`] si, con la casilla, la configuración de Codex
///   ya nombra la carpeta de trabajo de una forma que MMCelt no reescribe. Tampoco entonces se
///   modifica nada.
pub fn conectar_con_permiso(
    agente: &Agente,
    espacio_trabajo: &Path,
    permiso: PermisoDeLasHerramientas,
) -> AppResult<Option<PathBuf>> {
    let motivo = if !es_carpeta_valida_para_espacio_trabajo(espacio_trabajo) {
        Some(MotivoCarpetaInvalida::RaizDeVolumenONoValida)
    } else if carpeta_contiene_otros_proyectos(espacio_trabajo) {
        Some(MotivoCarpetaInvalida::ContieneOtrosProyectos)
    } else {
        None
    };
    if let Some(motivo) = motivo {
        return Err(AppError::CarpetaProyectoInvalida {
            ruta: espacio_trabajo.to_path_buf(),
            motivo,
        });
    }

    let ejecutable = ruta_ejecutable()?;

    let ejecutable = ruta_para_configuracion(&ejecutable);
    let espacio = ruta_para_configuracion(espacio_trabajo);

    match agente.formato {
        FormatoConfiguracion::Json => {
            let respaldo = conectar_json(agente, &ejecutable, &espacio)?;
            if agente.id == IdAgente::ClaudeCode {
                match permiso {
                    PermisoDeLasHerramientas::SinPreguntar => {
                        permiso_de_las_herramientas::permitir_las_herramientas_en_claude_code(
                            espacio_trabajo,
                        )?
                    }
                    PermisoDeLasHerramientas::Preguntar => {
                        permiso_de_las_herramientas::retirar_las_herramientas_en_claude_code(
                            espacio_trabajo,
                        )?
                    }
                }
            }
            Ok(respaldo)
        }
        FormatoConfiguracion::Toml => {
            let proyecto = permiso_de_las_herramientas::clave_de_proyecto_para_codex(
                &crate::model::limpiar_ruta_para_interfaz(espacio_trabajo),
                sistema_actual(),
            );
            conectar_toml(
                agente,
                &ejecutable,
                &espacio,
                permiso,
                &proyecto,
                sistema_actual(),
            )
        }
    }
}

/// Clave de los servidores MCP en las configuraciones JSON de los agentes.
const CLAVE_SERVIDORES: &str = "mcpServers";

/// Registra el servidor en un archivo con estructura `{ "mcpServers": { … } }`.
fn conectar_json(agente: &Agente, ejecutable: &str, espacio: &str) -> AppResult<Option<PathBuf>> {
    let ruta = &agente.ruta_configuracion;

    // Se parte de lo que ya hubiera. Algunos clientes crean el archivo vacío antes del primer
    // servidor; tratarlo como error impediría configurarlos.
    let mut raiz: Value = match leer_configuracion(ruta)? {
        Some(texto) if !texto.trim().is_empty() => serde_json::from_str(&texto).map_err(|e| {
            AppError::formato(
                OperacionDeFormato::LeerConfiguracionDelAgente(ruta.clone()),
                e,
            )
        })?,
        Some(_) | None => Value::Object(Map::new()),
    };

    let Some(objeto) = raiz.as_object_mut() else {
        return Err(AppError::EstructuraInvalida {
            fallo: crate::error::FalloEstructural::RaizInexistente {
                root_id: format!("el archivo {} no contiene un objeto JSON", ruta.display()),
            },
        });
    };

    let respaldo = copia_de_seguridad(ruta)?;

    // Se conserva lo que hubiera: otros servidores MCP y, en el caso de Claude Code,
    // también el historial y las preferencias del usuario, que viven en este archivo. Un
    // «mcpServers» que no sea un objeto no se puede completar y se sustituye.
    let mut servidores = match objeto.remove(CLAVE_SERVIDORES) {
        Some(Value::Object(servidores)) => servidores,
        _ => Map::new(),
    };
    servidores.insert(
        NOMBRE_SERVIDOR.to_string(),
        json!({
            "command": ejecutable,
            "args": [ARGUMENTO_SERVIDOR],
            "env": { VARIABLE_ESPACIO_TRABAJO: espacio }
        }),
    );
    objeto.insert(CLAVE_SERVIDORES.to_string(), Value::Object(servidores));

    if let Some(carpeta) = ruta.parent() {
        std::fs::create_dir_all(carpeta).map_err(|e| AppError::escritura(carpeta, e))?;
    }

    let texto = serde_json::to_string_pretty(&raiz)
        .map_err(|e| AppError::formato(OperacionDeFormato::GenerarConfiguracionDelAgente, e))?;

    crate::storage::escribir_de_forma_atomica(ruta, texto.as_bytes())?;

    Ok(respaldo)
}

/// Registra el servidor en el `config.toml` de Codex.
///
/// No se usa un analizador de TOML —haría falta otra dependencia solo para esto— sino
/// que se trabaja sobre el texto: ver [`configuracion_toml_conectada`].
///
/// # Parámetros
/// - `ejecutable`, `espacio`: rutas ya normalizadas con [`ruta_para_configuracion`], sin escapar.
/// - `permiso`: si además se aprueban las herramientas y se confía en la carpeta.
/// - `proyecto`: la carpeta de trabajo tal como Codex la escribe en su tabla `projects`.
/// - `sistema`: el sistema en que se ejecuta Codex.
///
/// # Errores
/// Los de [`configuracion_toml_conectada`], antes de tocar el archivo ni hacer su copia, y los
/// de disco al hacer la copia o escribir.
fn conectar_toml(
    agente: &Agente,
    ejecutable: &str,
    espacio: &str,
    permiso: PermisoDeLasHerramientas,
    proyecto: &str,
    sistema: Sistema,
) -> AppResult<Option<PathBuf>> {
    let ejecutable = &escapar_cadena_toml(ejecutable);
    let espacio = &escapar_cadena_toml(espacio);
    let ruta = &agente.ruta_configuracion;

    let contenido = leer_configuracion(ruta)?.unwrap_or_default();
    // Primero se decide el texto nuevo: si no se puede, el archivo se queda como estaba y no se
    // deja una copia de seguridad de algo que no ha cambiado.
    let nuevo =
        configuracion_toml_conectada(&contenido, ejecutable, espacio, permiso, proyecto, sistema)?;
    let respaldo = copia_de_seguridad(ruta)?;

    if let Some(carpeta) = ruta.parent() {
        std::fs::create_dir_all(carpeta).map_err(|e| AppError::escritura(carpeta, e))?;
    }

    crate::storage::escribir_de_forma_atomica(ruta, nuevo.as_bytes())?;

    Ok(respaldo)
}

/// Escapa un texto para poder incrustarlo en una cadena de TOML entre comillas dobles.
///
/// Las rutas se normalizan antes con barras normales, así que el caso de Windows —donde
/// `C:\\Users\\...` haría que TOML leyera `\\U` como un escape Unicode inválido— ya está
/// resuelto de raíz. Queda el resto: en Linux un nombre de carpeta **puede**
/// contener comillas dobles o saltos de línea, y sin escapar romperían la sintaxis del
/// archivo de configuración del agente, que dejaría de arrancar.
///
/// # Parámetros
/// - `texto`: la ruta o el valor que se va a incrustar entre comillas.
///
/// # Devuelve
/// El texto con las barras invertidas, las comillas y los saltos de línea escapados.
fn escapar_cadena_toml(texto: &str) -> String {
    texto
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

/// Comienzo del comentario con que MMCelt anuncia su sección en el `config.toml` de Codex.
///
/// Al desconectar se retira cualquier línea que empiece así, de modo que el comentario se va
/// con la sección aunque su tema haya cambiado de una versión a otra.
const MARCA_DE_LA_SECCION_TOML: &str = "# --- MMCelt:";

/// Resto del comentario que anuncia la sección, detrás de [`MARCA_DE_LA_SECCION_TOML`].
const TEMA_DE_LA_SECCION_TOML: &str = " mapas mentales para dirigir modelos de IA ---";

/// Cabecera de la tabla de MMCelt en el `config.toml` de Codex.
fn cabecera_toml() -> String {
    format!("[mcp_servers.{NOMBRE_SERVIDOR}]")
}

/// La tabla de MMCelt completa, con su cabecera y un salto de línea al final de cada clave.
///
/// # Parámetros
/// - `cabecera`: la de [`cabecera_toml`].
/// - `ejecutable`, `espacio`: ya escapados con [`escapar_cadena_toml`].
fn tabla_toml_de_mmcelt(cabecera: &str, ejecutable: &str, espacio: &str) -> String {
    claves_toml_de_mmcelt(ejecutable, espacio).iter().fold(
        format!("{cabecera}\n"),
        |mut tabla, (_, linea)| {
            tabla.push_str(linea);
            tabla.push('\n');
            tabla
        },
    )
}

/// Las claves de la tabla de MMCelt que escribe siempre MMCelt al conectar, en su orden.
///
/// Cada una va con la línea que la asigna, sin salto de línea. Cualquier otra clave de la
/// tabla, y cualquier subtabla que no sea de estas, es de la persona o de Codex y se conserva
/// tal cual.
///
/// # Parámetros
/// - `ejecutable`, `espacio`: ya escapados con [`escapar_cadena_toml`].
fn claves_toml_de_mmcelt(ejecutable: &str, espacio: &str) -> [(&'static str, String); 3] {
    [
        ("command", format!("command = \"{ejecutable}\"")),
        ("args", format!("args = [\"{ARGUMENTO_SERVIDOR}\"]")),
        (
            "env",
            format!("env = {{ {VARIABLE_ESPACIO_TRABAJO} = \"{espacio}\" }}"),
        ),
    ]
}

/// Sustituye los valores de la tabla de MMCelt y conserva todo lo demás.
///
/// Solo se reescriben las claves de [`claves_toml_de_mmcelt`], cada una en el sitio que ya
/// ocupaba, con [`sustituir_claves_de_la_tabla_toml`]. Las demás claves de la tabla —por
/// ejemplo `default_tools_approval_mode` o `startup_timeout_sec`— y sus subtablas, como las
/// aprobaciones `[mcp_servers.mmcelt.tools.<herramienta>]`, se copian sin tocar un byte. La
/// subtabla `[mcp_servers.mmcelt.env]` sí se retira: MMCelt escribe `env` en línea, y
/// conservar las dos definiría la misma clave dos veces y dejaría todo el archivo inválido.
///
/// # Parámetros
/// - `contenido`: el texto del archivo.
/// - `cabecera`: la de la tabla que se sustituye, con sus corchetes.
/// - `ejecutable`, `espacio`: ya escapados con [`escapar_cadena_toml`].
pub(crate) fn reemplazar_seccion_toml(
    contenido: &str,
    cabecera: &str,
    ejecutable: &str,
    espacio: &str,
) -> String {
    sustituir_claves_de_la_tabla_toml(
        contenido,
        cabecera,
        &claves_toml_de_mmcelt(ejecutable, espacio),
    )
}

/// El `config.toml` de Codex con MMCelt registrado.
///
/// Si la tabla de MMCelt ya existe, se sustituyen sus valores con [`reemplazar_seccion_toml`];
/// si no, se añade al final con el comentario que la anuncia. Con
/// [`PermisoDeLasHerramientas::SinPreguntar`] se fija además la aprobación de las herramientas
/// y la confianza en la carpeta del proyecto. Con [`PermisoDeLasHerramientas::Preguntar`] no se
/// escribe ninguna de las dos, y se retira la aprobación `default_tools_approval_mode = "approve"`
/// que escribe MMCelt; un valor distinto puesto a mano y la confianza en la carpeta se quedan.
///
/// # Parámetros
/// - `contenido`: el archivo tal como estaba; vacío si no existía.
/// - `ejecutable`, `espacio`: ya escapados con [`escapar_cadena_toml`].
/// - `permiso`: si se aprueban las herramientas.
/// - `proyecto`: la carpeta de trabajo tal como la escribe Codex, sin escapar; ver
///   [`permiso_de_las_herramientas::clave_de_proyecto_para_codex`].
/// - `sistema`: el sistema en que se ejecuta Codex, que decide si las mayúsculas distinguen
///   carpetas al buscar la de trabajo.
///
/// # Devuelve
/// El texto completo que se escribirá en el archivo.
///
/// # Errores
/// Los de [`permiso_de_las_herramientas::confiar_en_el_proyecto_toml`], solo con
/// [`PermisoDeLasHerramientas::SinPreguntar`].
pub(crate) fn configuracion_toml_conectada(
    contenido: &str,
    ejecutable: &str,
    espacio: &str,
    permiso: PermisoDeLasHerramientas,
    proyecto: &str,
    sistema: Sistema,
) -> AppResult<String> {
    let cabecera = cabecera_toml();

    let conectado = if contenido.lines().any(|l| l.trim() == cabecera) {
        reemplazar_seccion_toml(contenido, &cabecera, ejecutable, espacio)
    } else {
        format!(
            "{contenido}\n{MARCA_DE_LA_SECCION_TOML}{TEMA_DE_LA_SECCION_TOML}\n{}",
            tabla_toml_de_mmcelt(&cabecera, ejecutable, espacio)
        )
    };

    match permiso {
        PermisoDeLasHerramientas::Preguntar => Ok(
            permiso_de_las_herramientas::retirar_la_aprobacion_de_mmcelt_toml(
                &conectado, &cabecera,
            ),
        ),
        PermisoDeLasHerramientas::SinPreguntar => {
            permiso_de_las_herramientas::confiar_en_el_proyecto_toml(
                &permiso_de_las_herramientas::aprobar_las_herramientas_toml(&conectado, &cabecera),
                proyecto,
                sistema,
            )
        }
    }
}

/// Parte del TOML en que está cada línea mientras se sustituyen claves de una tabla.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ZonaDeLaTablaToml {
    /// Fuera de la tabla: la línea se copia.
    Ajena,
    /// Dentro de la tabla: se omiten solo las claves que se sustituyen.
    Tabla,
    /// Dentro de una subtabla de una clave que se sustituye: se omite entera.
    SubtablaSustituida,
}

/// Recorre el TOML y sustituye en la tabla `cabecera` las claves de `sustitutas`.
///
/// Cada clave que ya estaba en la tabla se reescribe en su sitio: la línea de `sustitutas`
/// ocupa el lugar de la primera línea que la asignaba, y las demás que la asignaban se omiten,
/// también con clave con puntos (`env.VARIABLE = …`) y con valor de varias líneas. Las claves
/// que no estaban en la tabla se añaden, en el orden de `sustitutas`, justo detrás de la última
/// clave de la tabla, antes de las líneas en blanco o los comentarios que la cierran y de la
/// cabecera siguiente; en una tabla sin claves, justo debajo de su cabecera. En todo el
/// archivo se omiten las subtablas de esas claves (`[cabecera.env]`): la clave pasa a escribirse
/// en línea. Todo lo demás se copia tal cual.
///
/// Así, sustituir otra vez las mismas claves, o sustituir antes o después otras claves de la
/// misma tabla, no cambia el orden de ninguna línea.
///
/// Un valor de varias líneas (una lista, una tabla en línea o una cadena entre tres comillas)
/// se sigue hasta que se cierra, en cualquier tabla: una línea suya que empiece por `[` no es
/// una cabecera.
///
/// # Parámetros
/// - `contenido`: el texto del archivo.
/// - `cabecera`: la de la tabla, con sus corchetes.
/// - `sustitutas`: cada clave con la línea que la asigna, sin salto de línea.
fn sustituir_claves_de_la_tabla_toml(
    contenido: &str,
    cabecera: &str,
    sustitutas: &[(&str, String)],
) -> String {
    let propias: Vec<&str> = sustitutas.iter().map(|(clave, _)| *clave).collect();
    let mut escritas = vec![false; sustitutas.len()];
    let mut salida = String::new();
    let mut zona = ZonaDeLaTablaToml::Ajena;
    // Posición de `salida` tras la última clave de la tabla, donde van las que faltaban.
    let mut fin_de_las_claves = 0;
    // Corchetes y llaves abiertos de un valor que sigue en las líneas siguientes.
    let mut anidamiento = 0;
    // Comilla de la cadena de varias líneas que sigue abierta, si la hay.
    let mut cadena_larga: Option<char> = None;
    let mut omitiendo_el_valor = false;

    for linea in contenido.lines() {
        let limpia = linea.trim();

        if anidamiento > 0 || cadena_larga.is_some() {
            anidamiento += variacion_de_anidamiento_toml(limpia, &mut cadena_larga);
            if !omitiendo_el_valor {
                salida.push_str(linea);
                salida.push('\n');
            }
            if zona == ZonaDeLaTablaToml::Tabla {
                fin_de_las_claves = salida.len();
            }
            continue;
        }

        if limpia.starts_with('[') {
            if zona == ZonaDeLaTablaToml::Tabla {
                anadir_las_claves_que_faltan(
                    &mut salida,
                    fin_de_las_claves,
                    sustitutas,
                    &mut escritas,
                );
            }
            zona = if limpia == cabecera {
                ZonaDeLaTablaToml::Tabla
            } else if es_subtabla_de_una_clave(limpia, cabecera, &propias) {
                ZonaDeLaTablaToml::SubtablaSustituida
            } else {
                ZonaDeLaTablaToml::Ajena
            };
            if zona != ZonaDeLaTablaToml::SubtablaSustituida {
                salida.push_str(linea);
                salida.push('\n');
            }
            fin_de_las_claves = salida.len();
            continue;
        }

        let clave = primera_clave_toml(limpia);
        omitiendo_el_valor = match zona {
            ZonaDeLaTablaToml::Ajena => false,
            ZonaDeLaTablaToml::SubtablaSustituida => true,
            ZonaDeLaTablaToml::Tabla => {
                let indice = clave.and_then(|clave| propias.iter().position(|p| *p == clave));
                if let Some(indice) = indice {
                    escribir_la_clave_una_vez(&mut salida, indice, sustitutas, &mut escritas);
                }
                indice.is_some()
            }
        };
        anidamiento = variacion_de_anidamiento_toml(limpia, &mut cadena_larga).max(0);
        if !omitiendo_el_valor {
            salida.push_str(linea);
            salida.push('\n');
        }
        if zona == ZonaDeLaTablaToml::Tabla && clave.is_some() {
            fin_de_las_claves = salida.len();
        }
    }

    if zona == ZonaDeLaTablaToml::Tabla {
        anadir_las_claves_que_faltan(&mut salida, fin_de_las_claves, sustitutas, &mut escritas);
    }
    salida
}

/// Escribe al final de `salida` la línea de la clave `indice`, si aún no se había escrito.
///
/// # Parámetros
/// - `salida`: el texto que se va formando.
/// - `indice`: la posición de la clave en `sustitutas`.
/// - `sustitutas`: cada clave con la línea que la asigna, sin salto de línea.
/// - `escritas`: qué claves de `sustitutas` están ya en `salida`; se marca la escrita.
fn escribir_la_clave_una_vez(
    salida: &mut String,
    indice: usize,
    sustitutas: &[(&str, String)],
    escritas: &mut [bool],
) {
    let (Some((_, linea)), Some(escrita)) = (sustitutas.get(indice), escritas.get_mut(indice))
    else {
        return;
    };
    if !*escrita {
        salida.push_str(linea);
        salida.push('\n');
        *escrita = true;
    }
}

/// Inserta en `salida`, en la posición `posicion`, las claves de `sustitutas` que faltaban.
///
/// # Parámetros
/// - `salida`: el texto que se va formando.
/// - `posicion`: el byte de `salida` justo detrás de la última clave de la tabla.
/// - `sustitutas`: cada clave con la línea que la asigna, sin salto de línea.
/// - `escritas`: qué claves de `sustitutas` están ya en `salida`; se marcan todas.
fn anadir_las_claves_que_faltan(
    salida: &mut String,
    posicion: usize,
    sustitutas: &[(&str, String)],
    escritas: &mut [bool],
) {
    let mut faltan = String::new();
    for ((_, linea), escrita) in sustitutas.iter().zip(escritas.iter_mut()) {
        if !*escrita {
            faltan.push_str(linea);
            faltan.push('\n');
            *escrita = true;
        }
    }
    if salida.is_char_boundary(posicion) {
        salida.insert_str(posicion, &faltan);
    } else {
        salida.push_str(&faltan);
    }
}

/// Indica si una cabecera es la de la subtabla de una de `claves` dentro de la tabla `padre`.
///
/// # Parámetros
/// - `candidata`: línea recortada que empieza por `[`.
/// - `padre`: cabecera completa de la tabla padre, incluidos los corchetes.
/// - `claves`: las claves de la tabla padre cuyas subtablas se buscan.
///
/// # Devuelve
/// `true` para `[mcp_servers.mmcelt.env]` o `[mcp_servers.mmcelt.env.algo]` si `env` está entre
/// las claves, y `false` para `[mcp_servers.mmcelt.tools.algo]` si `tools` no lo está.
fn es_subtabla_de_una_clave(candidata: &str, padre: &str, claves: &[&str]) -> bool {
    let Some(ruta_padre) = padre.strip_suffix(']') else {
        return false;
    };
    let Some(resto) = candidata
        .strip_prefix(ruta_padre)
        .and_then(|resto| resto.strip_prefix('.'))
    else {
        return false;
    };
    let primera = resto
        .split(['.', ']'])
        .next()
        .unwrap_or_default()
        .trim()
        .trim_matches(['"', '\'']);

    claves.contains(&primera)
}

/// La primera parte de la clave que asigna una línea de TOML, sin comillas.
///
/// En `env.MMCELT_WORKSPACE = "…"` es `env`; en `command = "…"`, `command`.
///
/// # Parámetros
/// - `limpia`: una línea ya recortada.
///
/// # Devuelve
/// `None` para una línea vacía, un comentario, una cabecera o una línea sin `=`.
fn primera_clave_toml(limpia: &str) -> Option<&str> {
    if limpia.is_empty() || limpia.starts_with('#') || limpia.starts_with('[') {
        return None;
    }
    let (clave, _) = limpia.split_once('=')?;
    let clave = clave.trim();

    let primera = match clave.chars().next() {
        Some(comilla @ ('"' | '\'')) => clave[1..].split(comilla).next().unwrap_or_default(),
        _ => clave.split('.').next().unwrap_or_default().trim(),
    };
    Some(primera)
}

/// Largo del delimitador de una cadena de varias líneas de TOML: `"""` o `'''`.
const LARGO_DEL_DELIMITADOR_LARGO_TOML: usize = 3;

/// Cuántos corchetes y llaves deja abiertos una línea de TOML, fuera de cadenas y comentarios.
///
/// Sirve para seguir un valor de varias líneas, como una lista `args = [` escrita a mano en una
/// línea por elemento. Un resultado negativo cierra lo que abrieron líneas anteriores.
///
/// También sigue las cadenas de varias líneas (`"""…"""` y `'''…'''`), que pueden contener
/// corchetes, llaves, almohadillas o líneas que empiezan por `[` sin que sean nada de eso.
///
/// # Parámetros
/// - `limpia`: una línea ya recortada.
/// - `cadena_larga`: la comilla de la cadena de varias líneas que sigue abierta al empezar la
///   línea, o `None`; al volver, la que sigue abierta al acabarla.
fn variacion_de_anidamiento_toml(limpia: &str, cadena_larga: &mut Option<char>) -> i32 {
    let caracteres: Vec<char> = limpia.chars().collect();
    let es_triple = |posicion: usize, comilla: char| {
        caracteres
            .get(posicion..posicion + LARGO_DEL_DELIMITADOR_LARGO_TOML)
            .is_some_and(|trozo| trozo.iter().all(|caracter| *caracter == comilla))
    };
    let mut variacion = 0;
    let mut cadena: Option<char> = None;
    let mut escapado = false;
    let mut posicion = 0;

    while let Some(&caracter) = caracteres.get(posicion) {
        if let Some(comilla) = *cadena_larga {
            if escapado {
                escapado = false;
            } else if comilla == '"' && caracter == '\\' {
                escapado = true;
            } else if caracter == comilla && es_triple(posicion, comilla) {
                *cadena_larga = None;
                posicion += LARGO_DEL_DELIMITADOR_LARGO_TOML;
                continue;
            }
            posicion += 1;
            continue;
        }
        match cadena {
            Some('"') if escapado => escapado = false,
            Some('"') if caracter == '\\' => escapado = true,
            Some(cierre) if caracter == cierre => cadena = None,
            Some(_) => {}
            None => match caracter {
                '"' | '\'' if es_triple(posicion, caracter) => {
                    *cadena_larga = Some(caracter);
                    posicion += LARGO_DEL_DELIMITADOR_LARGO_TOML;
                    continue;
                }
                '"' | '\'' => cadena = Some(caracter),
                '#' => break,
                '[' | '{' => variacion += 1,
                ']' | '}' => variacion -= 1,
                _ => {}
            },
        }
        posicion += 1;
    }

    variacion
}

/// Retira del TOML una sección y el comentario con que MMCelt la anunció.
///
/// Copia las líneas, y al encontrar la cabecera buscada omite tanto esa tabla como sus
/// subsecciones hasta llegar a una tabla ajena. Retira además las líneas que empiezan por
/// [`MARCA_DE_LA_SECCION_TOML`] fuera de ella.
fn quitar_seccion_toml(contenido: &str, cabecera: &str) -> String {
    let mut salida = String::new();
    let mut dentro_de_la_seccion = false;

    for linea in contenido.lines() {
        let limpia = linea.trim();

        if limpia == cabecera {
            dentro_de_la_seccion = true;
            continue;
        }

        // Una subsección pertenece todavía a la tabla retirada y también se retira.
        if dentro_de_la_seccion && es_subseccion_toml_de(limpia, cabecera) {
            continue;
        }

        // Una cabecera ajena marca el final del árbol de tablas que se retira.
        if dentro_de_la_seccion && limpia.starts_with('[') {
            dentro_de_la_seccion = false;
        }

        let es_el_anuncio = limpia.starts_with(MARCA_DE_LA_SECCION_TOML);
        if !dentro_de_la_seccion && !es_el_anuncio {
            salida.push_str(linea);
            salida.push('\n');
        }
    }

    salida
}

/// Indica si una cabecera TOML es descendiente de otra tabla concreta.
///
/// # Parámetros
/// - `candidata`: línea recortada que podría contener una cabecera de tabla.
/// - `padre`: cabecera completa de la tabla padre, incluidos los corchetes.
///
/// # Devuelve
/// `true` únicamente cuando la candidata amplía la ruta del padre con un punto. Así,
/// `[mcp_servers.mmcelt.env]` pertenece a `[mcp_servers.mmcelt]`, pero
/// `[mcp_servers.otro]` y `[mcp_servers.mmcelt_otro]` no.
fn es_subseccion_toml_de(candidata: &str, padre: &str) -> bool {
    let Some(ruta_padre) = padre.strip_suffix(']') else {
        return false;
    };
    let Some(descendiente) = candidata.strip_prefix(ruta_padre) else {
        return false;
    };

    descendiente.starts_with('.') && descendiente.ends_with(']')
}

/// Elimina el registro de MMCelt del agente indicado.
///
/// # Parámetros
/// - `agente`: el agente del que hay que retirar la entrada de MMCelt. De él se toman la
///   ruta de su archivo de configuración y el formato en que está escrito.
///
/// # Devuelve
/// La ruta de la copia de seguridad creada, si hubo que crear alguna.
///
/// # Errores
/// Los mismos casos que [`conectar_con_permiso`].
pub fn desconectar(agente: &Agente) -> AppResult<Option<PathBuf>> {
    let ruta = &agente.ruta_configuracion;

    if !ruta.exists() {
        return Ok(None);
    }

    let respaldo = copia_de_seguridad(ruta)?;

    match agente.formato {
        FormatoConfiguracion::Json => {
            let texto = std::fs::read_to_string(ruta).map_err(|e| AppError::lectura(ruta, e))?;

            let mut raiz: Value = serde_json::from_str(&texto).map_err(|e| {
                AppError::formato(
                    OperacionDeFormato::LeerConfiguracionDelAgente(ruta.clone()),
                    e,
                )
            })?;

            if let Some(servidores) = raiz.get_mut("mcpServers").and_then(Value::as_object_mut) {
                servidores.remove(NOMBRE_SERVIDOR);
            }

            let nuevo = serde_json::to_string_pretty(&raiz).map_err(|e| {
                AppError::formato(OperacionDeFormato::GenerarConfiguracionDelAgente, e)
            })?;

            crate::storage::escribir_de_forma_atomica(ruta, nuevo.as_bytes())?;
        }

        FormatoConfiguracion::Toml => {
            let contenido =
                std::fs::read_to_string(ruta).map_err(|e| AppError::lectura(ruta, e))?;
            let salida = quitar_seccion_toml(&contenido, &cabecera_toml());
            crate::storage::escribir_de_forma_atomica(ruta, salida.as_bytes())?;
        }
    }

    Ok(respaldo)
}

/// Devuelve la carpeta de trabajo que se propone por defecto para los mapas.
///
/// Es `Documentos/MapasMentales` (o su equivalente), no la carpeta del programa: en una
/// instalación portable esta puede estar en una memoria USB o en una ruta sin permiso de
/// escritura.
pub fn espacio_trabajo_sugerido() -> PathBuf {
    let personal = carpeta_personal().unwrap_or_else(|| PathBuf::from(CARPETA_PERSONAL_DE_RESERVA));

    // No hay forma sin dependencias de localizar «Documentos» en cualquier idioma, así
    // que se prueba el nombre habitual y se recurre a la carpeta personal si no está.
    for candidata in CARPETAS_DE_DOCUMENTOS {
        let ruta = personal.join(candidata);
        if ruta.is_dir() {
            return ruta.join(CARPETA_DE_LOS_MAPAS);
        }
    }

    personal.join(CARPETA_DE_LOS_MAPAS)
}

/// Nombres habituales de la carpeta de documentos dentro de la carpeta personal.
///
/// `Documents` es el nombre real en disco en Windows y en la mayoría de los Linux, aunque el
/// explorador lo enseñe traducido; `Documentos` es el que crean los Linux instalados en
/// castellano. Se prueban en este orden.
const CARPETAS_DE_DOCUMENTOS: [&str; 2] = ["Documents", "Documentos"];

/// Carpeta que se propone para los mapas, dentro de la de documentos o de la personal.
const CARPETA_DE_LOS_MAPAS: &str = "MapasMentales";

/// Carpeta de partida si no se conoce la personal: la carpeta actual del proceso.
const CARPETA_PERSONAL_DE_RESERVA: &str = ".";

/// Comprueba si la carpeta contiene múltiples proyectos `.mmcelt` en subdirectorios,
/// o es una carpeta contenedora de otros proyectos sin ser la carpeta atómica del proyecto.
pub fn carpeta_contiene_otros_proyectos(carpeta: &Path) -> bool {
    // Si existe y no se puede mirar dentro, no se sabe si alberga otros proyectos: se da por no
    // apta. Antes cualquier fallo al leerla se tomaba por «no contiene nada» y se autorizaba, y
    // la carpeta temporal del sistema tenía una excepción que solo servía a las pruebas. Una
    // carpeta que todavía no existe no alberga nada.
    let entradas = match std::fs::read_dir(carpeta) {
        Ok(entradas) => entradas,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return false,
        Err(_) => return true,
    };

    let mut tiene_mapa_propio = false;
    let mut subcarpetas_con_mapa = 0;
    for entrada in entradas {
        let Ok(entrada) = entrada else {
            return true;
        };
        let ruta = entrada.path();
        if ruta.is_file() && crate::model::es_ruta_de_mapa(&ruta) {
            tiene_mapa_propio = true;
        } else if ruta.is_dir() {
            let Ok(sub_entradas) = std::fs::read_dir(&ruta) else {
                return true;
            };
            for sub in sub_entradas {
                let Ok(sub) = sub else {
                    return true;
                };
                if sub.path().is_file() && crate::model::es_ruta_de_mapa(&sub.path()) {
                    subcarpetas_con_mapa += 1;
                    break;
                }
            }
        }
    }

    subcarpetas_con_mapa > 1 || (subcarpetas_con_mapa > 0 && !tiene_mapa_propio)
}

/// Resuelve una ruta a su forma canónica cuando la carpeta existe; si no (por ejemplo, se borró
/// entre proponerla y fijarla), conserva la propuesta tal cual en vez de fallar.
///
/// Único punto de cálculo de canonicalización del espacio de trabajo: tanto sincronizar el
/// espacio de trabajo con el mapa abierto como crear un proyecto directamente en una carpeta
/// elegida pasan por aquí, para que una carpeta alcanzada por una unión de directorio no quede
/// canónica en un flujo y sin canonizar en el otro.
pub(crate) fn canonizar_o_conservar(ruta: PathBuf) -> PathBuf {
    ruta.canonicalize().unwrap_or(ruta)
}

/// Comprueba si una ruta representa una carpeta de trabajo válida para operar con agentes.
///
/// Rechaza nombres vacíos y raíces de volumen (como `O:\` en Windows o `/` en Unix)
/// que no contienen ningún componente normal propio. Una raíz de volumen es demasiado amplia
/// y dejaría a los agentes operar sobre el disco entero sin límite.
pub fn es_carpeta_valida_para_espacio_trabajo(ruta: &Path) -> bool {
    let ruta_limpia = crate::model::limpiar_ruta_para_interfaz(ruta);
    let path = Path::new(&ruta_limpia);
    !path.as_os_str().is_empty()
        && path
            .components()
            .any(|c| matches!(c, std::path::Component::Normal(_)))
}

/// Único punto que decide qué texto de la carpeta de trabajo válida se le muestra a la persona.
///
/// Antes de esto, «Proyecto e instrucciones» y «Conectar con mis IAs» decidían cada una por su
/// cuenta si limpiar el prefijo técnico de Windows y sobre qué copia de la ruta hacerlo; la
/// segunda ni siquiera lo hacía. Ahora las dos consumen esta función y ninguna vuelve a llamar a
/// [`crate::model::limpiar_ruta_para_interfaz`] por su cuenta.
///
/// El aviso de carpeta inválida (`ai_modal.rs`) queda fuera a propósito: su cometido es mostrar
/// precisamente la ruta que falló, que por definición puede no ser válida — lo que esta función,
/// con su [`None`] para esos casos, no puede ofrecer. Ese tercer sitio hereda la canonicalización
/// igualmente, pero desde el único punto donde se calcula el valor: sincronizar el espacio de
/// trabajo con el mapa abierto, no esta función.
///
/// # Devuelve
/// `None` cuando `ruta` no es una carpeta de trabajo válida; en ese caso la pantalla decide su
/// propio mensaje de «sin carpeta», que sí depende del contexto de cada una.
pub fn ruta_de_trabajo_para_interfaz(ruta: &Path) -> Option<String> {
    if !es_carpeta_valida_para_espacio_trabajo(ruta) {
        return None;
    }
    Some(crate::model::limpiar_ruta_para_interfaz(ruta))
}

/// Determina si un archivo de mapa reside directamente en la raíz de una unidad o volumen
/// (por ejemplo `O:\mapa.mmcelt` o `/mapa.mmcelt`), donde no existe una carpeta de proyecto
/// propia que delimite el alcance seguro de los agentes de IA.
pub fn es_mapa_en_raiz_de_volumen(ruta: &Path) -> bool {
    let ruta_limpia = crate::model::limpiar_ruta_para_interfaz(ruta);
    let path = Path::new(&ruta_limpia);
    let ruta_completa = if path.is_absolute() {
        path.to_path_buf()
    } else if let Ok(actual) = std::env::current_dir() {
        actual.join(path)
    } else {
        path.to_path_buf()
    };
    match ruta_completa.parent() {
        Some(padre) => !es_carpeta_valida_para_espacio_trabajo(padre),
        None => true,
    }
}

/// Propone la carpeta de trabajo del proyecto a partir de la preferencia guardada y del mapa activo.
///
/// Es la que se le propone al usuario en la ventana de conexión. Deducirla del mapa abierto no
/// es un adorno. En la prueba real con Claude Code, el mapa y el proyecto del usuario estaban en
/// una carpeta y MMCelt autorizó `Documentos/MapasMentales`, que es donde no había nada: el
/// agente recibió permiso para trabajar en el sitio equivocado y cada ruta que probó chocó contra
/// la valla del espacio de trabajo.
///
/// Si hay un mapa activo abierto:
/// - El espacio de trabajo del proyecto es siempre la carpeta donde reside dicho mapa.
/// - Si el mapa estuviera en la raíz de un volumen (o fuera de una carpeta válida),
///   no se adopta como espacio de trabajo ni se asocia a la preferencia de otro proyecto previo:
///   devuelve una ruta vacía (modo solo lectura / sin espacio de trabajo).
///
/// Si no hay ningún mapa activo:
/// - Se adopta la preferencia guardada si es válida, o se sugiere la carpeta por omisión.
pub fn espacio_trabajo_propuesto(preferencia: &str, mapa_activo: Option<&Path>) -> PathBuf {
    if let Some(mapa) = mapa_activo {
        return mapa
            .parent()
            .filter(|c| es_carpeta_valida_para_espacio_trabajo(c))
            .map_or_else(PathBuf::new, Path::to_path_buf);
    }

    let pref_limpia = preferencia.trim();
    if !pref_limpia.is_empty() {
        let ruta_pref = Path::new(pref_limpia);
        if es_carpeta_valida_para_espacio_trabajo(ruta_pref) {
            return ruta_pref.to_path_buf();
        }
    }

    espacio_trabajo_sugerido()
}

#[cfg(test)]
mod pruebas {
    use super::{esta_conectado, FormatoConfiguracion, ARGUMENTO_SERVIDOR};

    /// Devuelve otro ejecutable real del sistema para simular un candidato anterior que
    /// todavía existe en disco, pero no es el proceso de MMCelt que está comprobando la conexión.
    fn ejecutable_ajeno_existente() -> std::path::PathBuf {
        #[cfg(windows)]
        {
            std::env::var_os("ComSpec")
                .map(std::path::PathBuf::from)
                .expect("Windows debe declarar el intérprete de órdenes en ComSpec")
        }

        #[cfg(not(windows))]
        {
            std::path::PathBuf::from("/bin/sh")
        }
    }

    /// Un registro que apunta a otro binario existente no pertenece al MMCelt en curso.
    ///
    /// Reproduce un caso real: en un equipo quedaba instalado el ejecutable de una versión
    /// anterior, y la ventana de la nueva lo daba por conectado porque solo comprobaba que el
    /// archivo antiguo siguiera existiendo. Eso ocultaba el botón que podía actualizarlo.
    #[test]
    fn un_ejecutable_anterior_existente_no_cuenta_como_conexion_actual() {
        let ruta = std::env::temp_dir().join(format!(
            "mmcelt_registro_envejecido_{}.json",
            uuid::Uuid::new_v4()
        ));
        let comando = ejecutable_ajeno_existente()
            .display()
            .to_string()
            .replace('\\', "/");
        let contenido = serde_json::json!({
            "mcpServers": {
                "mmcelt": {
                    "command": comando,
                    "args": [ARGUMENTO_SERVIDOR]
                }
            }
        });
        std::fs::write(
            &ruta,
            serde_json::to_vec_pretty(&contenido).expect("serializar JSON"),
        )
        .expect("escribir configuración envejecida");

        let conectado = esta_conectado(&ruta, FormatoConfiguracion::Json);
        let _ = std::fs::remove_file(&ruta);

        assert!(
            !conectado,
            "otro ejecutable existente no debe ocultar la acción que registra el MMCelt actual"
        );
    }

    /// Dos ejecutables con el mismo nombre pero rutas distintas no son la misma versión.
    ///
    /// Es la reproducción fiel del hallazgo: `0.11.2/mmcelt.exe` seguía existiendo cuando
    /// se abrió `0.11.3/mmcelt.exe`. Comparar solo el nombre del archivo dejaría pasar el
    /// registro viejo y volvería a ocultar el botón reparador.
    #[test]
    fn una_copia_con_el_mismo_nombre_en_otra_ruta_no_es_la_conexion_actual() {
        let actual = std::env::current_exe().expect("localizar el ejecutable de pruebas");
        let carpeta =
            std::env::temp_dir().join(format!("mmcelt_otro_candidato_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&carpeta).expect("crear carpeta del candidato anterior");
        let anterior = carpeta.join(actual.file_name().expect("el ejecutable debe tener nombre"));
        std::fs::copy(&actual, &anterior).expect("copiar el ejecutable como candidato anterior");
        let ruta_configuracion = carpeta.join("mcp.json");
        let comando = anterior.display().to_string().replace('\\', "/");
        let contenido = serde_json::json!({
            "mcpServers": {
                "mmcelt": {
                    "command": comando,
                    "args": [ARGUMENTO_SERVIDOR]
                }
            }
        });
        std::fs::write(
            &ruta_configuracion,
            serde_json::to_vec_pretty(&contenido).expect("serializar JSON"),
        )
        .expect("escribir configuración del candidato anterior");

        let conectado = esta_conectado(&ruta_configuracion, FormatoConfiguracion::Json);
        std::fs::remove_dir_all(&carpeta).expect("limpiar candidato anterior de prueba");

        assert!(
            !conectado,
            "un mmcelt homónimo en otra ruta no debe contar como el ejecutable en curso"
        );
    }

    /// Sobre una carpeta real, la función limpia el prefijo técnico de Windows en vez
    /// de devolver la ruta cruda que entrega `canonicalize()`.
    #[test]
    fn ruta_de_trabajo_para_interfaz_limpia_una_carpeta_valida() {
        let carpeta =
            std::env::temp_dir().join(format!("mmcelt_c22b_ruta_valida_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&carpeta).expect("crear carpeta de prueba");
        let canonica = carpeta.canonicalize().expect("canonizar carpeta de prueba");

        let obtenida = super::ruta_de_trabajo_para_interfaz(&canonica)
            .expect("una carpeta existente y válida debe producir texto");

        assert!(
            !obtenida.starts_with(r"\\?\"),
            "debe limpiar el prefijo técnico de Windows: {obtenida}"
        );
        assert_eq!(
            obtenida,
            crate::model::limpiar_ruta_para_interfaz(&canonica),
            "debe coincidir exactamente con el limpiador de rutas del dominio"
        );

        std::fs::remove_dir_all(&carpeta).expect("limpiar carpeta de prueba");
    }

    /// Una raíz de volumen, que no delimita ningún proyecto, no produce texto: la
    /// pantalla debe caer a su propio mensaje de «sin carpeta».
    #[test]
    fn ruta_de_trabajo_para_interfaz_devuelve_nada_para_una_raiz_de_volumen() {
        #[cfg(windows)]
        let raiz = std::path::PathBuf::from(r"O:\");
        #[cfg(not(windows))]
        let raiz = std::path::PathBuf::from("/");

        assert_eq!(
            super::ruta_de_trabajo_para_interfaz(&raiz),
            None,
            "una raíz de volumen no es una carpeta de trabajo válida"
        );
    }

    /// Una carpeta personal que existe pero no se puede leer queda registrada, con su ruta y el
    /// error del sistema, y las cuentas encontradas por las otras vías siguen llegando. Sin
    /// fallo no se registra nada.
    #[test]
    fn la_carpeta_personal_ilegible_se_registra_y_las_cuentas_siguen() {
        let carpeta = std::path::PathBuf::from("carpeta-personal-sin-permiso");
        let cuenta = deteccion_agentes::Cuenta {
            herramienta: deteccion_agentes::Herramienta::ClaudeCode,
            carpeta: std::path::PathBuf::from("cuenta-por-variable"),
            origen: deteccion_agentes::OrigenDeLaCuenta::PorDefecto,
        };
        let con_fallo = deteccion_agentes::BusquedaDeCuentas {
            cuentas: vec![cuenta.clone()],
            carpeta_personal_ilegible: Some(deteccion_agentes::CarpetaIlegible {
                carpeta: carpeta.clone(),
                error: std::io::Error::from(std::io::ErrorKind::PermissionDenied),
            }),
        };
        let registrados = std::cell::RefCell::new(Vec::new());
        let registrar = |error: &crate::error::AppError| {
            registrados.borrow_mut().push(error.to_string());
        };

        let cuentas = super::cuentas_registrando_el_fallo(con_fallo, &registrar);
        assert_eq!(cuentas, vec![cuenta.clone()]);
        assert_eq!(registrados.borrow().len(), 1, "{:?}", registrados.borrow());
        assert!(
            registrados.borrow()[0].contains(&carpeta.display().to_string()),
            "el registro no dice qué carpeta: {:?}",
            registrados.borrow()
        );

        let sin_fallo = deteccion_agentes::BusquedaDeCuentas {
            cuentas: vec![cuenta.clone()],
            carpeta_personal_ilegible: None,
        };
        assert_eq!(
            super::cuentas_registrando_el_fallo(sin_fallo, &registrar),
            vec![cuenta]
        );
        assert_eq!(
            registrados.borrow().len(),
            1,
            "sin fallo no se registra nada"
        );
    }

    /// La búsqueda real conecta la carpeta personal ilegible con el registro de errores: le
    /// pasa a `cuentas_registrando_el_fallo` el registrador que escribe en `mmcelt-errores.log`,
    /// y ese registrador deja allí la línea con su contexto y la carpeta.
    #[test]
    fn la_busqueda_real_lleva_la_carpeta_ilegible_al_registro_de_errores() {
        let codigo = include_str!("conectores.rs");
        let inicio = codigo
            .find("pub fn detectar_agentes_con_rutas(")
            .expect("está la búsqueda real");
        let cuerpo = &codigo[inicio..];
        let cuerpo = &cuerpo[..cuerpo.find("\n}").expect("fin de la función")];
        assert!(
            cuerpo.contains(
                "cuentas_registrando_el_fallo(busqueda, &registrar_fallo_de_la_carpeta_personal)"
            ),
            "la búsqueda real no registra la carpeta personal ilegible"
        );

        let carpeta = std::env::temp_dir().join(format!(
            "mmcelt-carpeta-personal-ilegible-{}",
            uuid::Uuid::new_v4()
        ));
        super::registrar_fallo_de_la_carpeta_personal(&crate::error::AppError::Lectura {
            ruta: carpeta.clone(),
            origen: std::io::Error::from(std::io::ErrorKind::PermissionDenied),
        });
        let registro =
            crate::error::ruta_del_registro_de_errores().expect("hay archivo de registro");
        let contenido = std::fs::read(&registro).expect("leer el registro de errores");
        let contenido = String::from_utf8_lossy(&contenido);
        let nombre = carpeta.display().to_string();
        assert!(
            contenido.lines().any(|linea| {
                linea.contains(super::CONTEXTO_DE_LA_CARPETA_PERSONAL) && linea.contains(&nombre)
            }),
            "{nombre} no está en {}",
            registro.display()
        );
    }
}
