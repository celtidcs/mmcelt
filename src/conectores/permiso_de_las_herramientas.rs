//! Aprobación de las herramientas de MMCelt en cada agente, para que no pregunte en cada llamada.
//!
//! Es la parte de la conexión que sigue a la casilla de la ventana de conexión. Marcada
//! ([`PermisoDeLasHerramientas::SinPreguntar`]), en Claude Code se escribe la regla en los
//! ajustes locales de la carpeta de trabajo, y en Codex se fija la aprobación de las herramientas
//! en la tabla de MMCelt y la confianza en la carpeta. Desmarcada
//! ([`PermisoDeLasHerramientas::Preguntar`]), se retiran la regla de Claude Code y la aprobación
//! de Codex que escribe MMCelt; la confianza de Codex en la carpeta se queda. El registro del
//! servidor en sí sigue siendo de [`super`].

use super::{
    copia_de_seguridad, escapar_cadena_toml, leer_configuracion, primera_clave_toml,
    sustituir_claves_de_la_tabla_toml, variacion_de_anidamiento_toml, Sistema,
};
use crate::error::{AppError, AppResult, OperacionDeFormato};
use serde_json::{Map, Value};
use std::path::Path;

/// Si el agente puede usar las herramientas de MMCelt sin pedir permiso en cada llamada.
///
/// Lo decide la persona en la ventana de conexión, y por omisión el agente pregunta. Es un solo
/// ajuste para todos los agentes. Con [`Self::Preguntar`] la conexión no escribe ninguna
/// aprobación y retira las que escribe MMCelt con [`Self::SinPreguntar`]: la regla
/// `mcp__mmcelt__*` de Claude Code y `default_tools_approval_mode = "approve"` de la tabla de
/// MMCelt en Codex. No retira lo que la persona haya puesto a mano con otro valor ni la confianza
/// de Codex en la carpeta, que se quita a mano.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PermisoDeLasHerramientas {
    /// El agente pregunta como haga por omisión, y se retira la aprobación que escribe MMCelt.
    #[default]
    Preguntar,
    /// Se registra en el agente la aprobación de las herramientas de MMCelt: en Codex, además,
    /// la confianza en la carpeta de trabajo; en Claude Code, en los ajustes locales de esa
    /// carpeta.
    SinPreguntar,
}

impl PermisoDeLasHerramientas {
    /// El permiso que corresponde a la casilla de la ventana de conexión.
    ///
    /// # Parámetros
    /// - `sin_preguntar`: si la persona marcó la casilla.
    pub fn segun_la_casilla(sin_preguntar: bool) -> Self {
        if sin_preguntar {
            Self::SinPreguntar
        } else {
            Self::Preguntar
        }
    }
}

/// Carpeta de los ajustes de Claude Code dentro de un proyecto.
///
/// Origen: <https://code.claude.com/docs/en/settings.md>, ajustes de proyecto en `.claude/`.
const CARPETA_AJUSTES_CLAUDE: &str = ".claude";

/// Archivo de ajustes locales de Claude Code, que no se comparte con el resto del equipo.
///
/// Origen: <https://code.claude.com/docs/en/settings.md>, `.claude/settings.local.json`.
const ARCHIVO_AJUSTES_LOCALES_CLAUDE: &str = "settings.local.json";

/// Clave de los ajustes de Claude Code con las reglas de permisos.
///
/// Origen: <https://code.claude.com/docs/en/settings.md>, clave `permissions`.
const CLAVE_PERMISOS_CLAUDE: &str = "permissions";

/// Lista de [`CLAVE_PERMISOS_CLAUDE`] con las herramientas que se usan sin preguntar.
///
/// Origen: <https://code.claude.com/docs/en/settings.md>, clave `permissions.allow`.
const CLAVE_PERMITIDAS_CLAUDE: &str = "allow";

/// Regla de Claude Code que permite todas las herramientas del servidor MCP de MMCelt.
///
/// Origen: <https://code.claude.com/docs/en/permissions.md>, reglas `mcp__<servidor>__*`. El
/// servidor es [`NOMBRE_SERVIDOR`](super::NOMBRE_SERVIDOR).
const REGLA_HERRAMIENTAS_DE_MMCELT_CLAUDE: &str = "mcp__mmcelt__*";

/// Motivo del error cuando los ajustes de Claude Code no tienen la forma documentada.
const AJUSTES_CLAUDE_CON_OTRA_FORMA: &str =
    "permissions debe ser un objeto y permissions.allow una lista";

/// Aprueba las herramientas de MMCelt en los ajustes locales de Claude Code de la carpeta.
///
/// Escribe en `<espacio_trabajo>/.claude/settings.local.json`, creando la carpeta y el archivo
/// si faltan, y deja copia de seguridad del archivo anterior. Si la regla ya estaba, no escribe.
///
/// Al reescribirlo, las claves de cada objeto pueden quedar en otro orden, porque el JSON se
/// lee y se vuelve a escribir entero: ninguna se pierde ni cambia de valor, y Claude Code no
/// depende de ese orden. La copia de seguridad conserva el archivo tal como estaba.
///
/// # Errores
/// - [`AppError::Formato`] si el archivo existe y no es JSON o no tiene la forma documentada.
///   En ese caso no se modifica nada.
/// - [`AppError::Lectura`] o [`AppError::Escritura`] si falla el disco.
pub(super) fn permitir_las_herramientas_en_claude_code(espacio_trabajo: &Path) -> AppResult<()> {
    let ruta = ajustes_locales_de_claude_en(espacio_trabajo);
    let contenido = leer_configuracion(&ruta)?.unwrap_or_default();
    let nuevo = ajustes_de_claude_con_las_herramientas_permitidas(&contenido).map_err(|e| {
        AppError::formato(
            OperacionDeFormato::LeerConfiguracionDelAgente(ruta.clone()),
            e,
        )
    })?;
    if nuevo == contenido {
        return Ok(());
    }

    copia_de_seguridad(&ruta)?;
    if let Some(carpeta) = ruta.parent() {
        std::fs::create_dir_all(carpeta).map_err(|e| AppError::escritura(carpeta, e))?;
    }
    crate::storage::escribir_de_forma_atomica(&ruta, nuevo.as_bytes())
}

/// Ruta de los ajustes locales de Claude Code dentro de la carpeta de trabajo.
fn ajustes_locales_de_claude_en(espacio_trabajo: &Path) -> std::path::PathBuf {
    espacio_trabajo
        .join(CARPETA_AJUSTES_CLAUDE)
        .join(ARCHIVO_AJUSTES_LOCALES_CLAUDE)
}

/// Retira la regla de MMCelt de los ajustes locales de Claude Code de la carpeta.
///
/// Es lo que hace la conexión con la casilla desmarcada. Si el archivo no existe o no lleva la
/// regla, no escribe nada ni crea ninguna carpeta. Si la lleva, deja copia de seguridad del
/// archivo anterior y lo reescribe sin ella, con todo lo demás.
///
/// # Errores
/// - [`AppError::Formato`] si el archivo nombra la regla pero no es JSON. En ese caso no se
///   modifica nada.
/// - [`AppError::Lectura`] o [`AppError::Escritura`] si falla el disco.
pub(super) fn retirar_las_herramientas_en_claude_code(espacio_trabajo: &Path) -> AppResult<()> {
    let ruta = ajustes_locales_de_claude_en(espacio_trabajo);
    let Some(contenido) = leer_configuracion(&ruta)? else {
        return Ok(());
    };
    let nuevo = ajustes_de_claude_sin_las_herramientas_permitidas(&contenido).map_err(|e| {
        AppError::formato(
            OperacionDeFormato::LeerConfiguracionDelAgente(ruta.clone()),
            e,
        )
    })?;
    if nuevo == contenido {
        return Ok(());
    }

    copia_de_seguridad(&ruta)?;
    crate::storage::escribir_de_forma_atomica(&ruta, nuevo.as_bytes())
}

/// Los ajustes locales de Claude Code sin la regla [`REGLA_HERRAMIENTAS_DE_MMCELT_CLAUDE`].
///
/// Solo se quita esa regla, todas las veces que aparezca en `permissions.allow`. Las demás
/// reglas y claves se conservan, y la lista se queda aunque quede vacía. Un archivo que no nombra
/// la regla se devuelve tal cual, sin leerlo como JSON: así un archivo ajeno con otra forma no
/// impide conectar.
///
/// # Parámetros
/// - `contenido`: el archivo tal como estaba.
///
/// # Devuelve
/// El texto completo que se escribirá. Es igual a `contenido` si no había nada que quitar.
///
/// # Errores
/// Si `contenido` nombra la regla y no es JSON.
pub(crate) fn ajustes_de_claude_sin_las_herramientas_permitidas(
    contenido: &str,
) -> Result<String, serde_json::Error> {
    if !contenido.contains(REGLA_HERRAMIENTAS_DE_MMCELT_CLAUDE) {
        return Ok(contenido.to_string());
    }
    let mut raiz: Value = serde_json::from_str(contenido)?;
    let Some(permitidas) = raiz
        .get_mut(CLAVE_PERMISOS_CLAUDE)
        .and_then(|permisos| permisos.get_mut(CLAVE_PERMITIDAS_CLAUDE))
        .and_then(Value::as_array_mut)
    else {
        return Ok(contenido.to_string());
    };
    let antes = permitidas.len();
    permitidas.retain(|regla| regla.as_str() != Some(REGLA_HERRAMIENTAS_DE_MMCELT_CLAUDE));
    if permitidas.len() == antes {
        return Ok(contenido.to_string());
    }
    serde_json::to_string_pretty(&raiz)
}

/// Los ajustes locales de Claude Code con la regla [`REGLA_HERRAMIENTAS_DE_MMCELT_CLAUDE`].
///
/// Conserva todas las demás claves y reglas, y no repite la regla si ya estaba. Las claves de
/// cada objeto pueden cambiar de orden al volver a escribirlo; las listas, como la de reglas,
/// conservan el suyo.
///
/// # Parámetros
/// - `contenido`: el archivo tal como estaba; vacío si no existía.
///
/// # Devuelve
/// El texto completo que se escribirá. Es igual a `contenido` si no había nada que cambiar.
///
/// # Errores
/// Si `contenido` no es JSON, no es un objeto, o `permissions` o `permissions.allow` no tienen
/// la forma documentada.
pub(crate) fn ajustes_de_claude_con_las_herramientas_permitidas(
    contenido: &str,
) -> Result<String, serde_json::Error> {
    let forma_inesperada =
        || <serde_json::Error as serde::de::Error>::custom(AJUSTES_CLAUDE_CON_OTRA_FORMA);

    let mut raiz: Value = if contenido.trim().is_empty() {
        Value::Object(Map::new())
    } else {
        serde_json::from_str(contenido)?
    };
    let permitidas = raiz
        .as_object_mut()
        .ok_or_else(forma_inesperada)?
        .entry(CLAVE_PERMISOS_CLAUDE)
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or_else(forma_inesperada)?
        .entry(CLAVE_PERMITIDAS_CLAUDE)
        .or_insert_with(|| Value::Array(Vec::new()))
        .as_array_mut()
        .ok_or_else(forma_inesperada)?;

    if permitidas
        .iter()
        .any(|regla| regla.as_str() == Some(REGLA_HERRAMIENTAS_DE_MMCELT_CLAUDE))
    {
        return Ok(contenido.to_string());
    }
    permitidas.push(Value::String(
        REGLA_HERRAMIENTAS_DE_MMCELT_CLAUDE.to_string(),
    ));

    serde_json::to_string_pretty(&raiz)
}

/// Clave de Codex que fija cómo se aprueban por omisión las herramientas de un servidor MCP.
///
/// Origen: `mcp_servers.<id>.default_tools_approval_mode` en
/// <https://learn.chatgpt.com/docs/config-file/config-reference>, con los valores `auto`,
/// `prompt`, `writes` y `approve`.
const CLAVE_APROBACION_CODEX: &str = "default_tools_approval_mode";

/// Valor de [`CLAVE_APROBACION_CODEX`] con el que Codex usa las herramientas sin preguntar.
///
/// Origen: la misma referencia de [`CLAVE_APROBACION_CODEX`].
const APROBACION_SIN_PREGUNTAR_CODEX: &str = "approve";

/// Tabla de Codex con los ajustes de cada carpeta de proyecto.
///
/// Origen: `projects.<path>.trust_level` en
/// <https://learn.chatgpt.com/docs/config-file/config-reference>.
const TABLA_DE_PROYECTOS_CODEX: &str = "projects";

/// Clave de una carpeta de [`TABLA_DE_PROYECTOS_CODEX`] que dice si Codex confía en ella.
///
/// Origen: la misma referencia de [`TABLA_DE_PROYECTOS_CODEX`].
const CLAVE_CONFIANZA_CODEX: &str = "trust_level";

/// Valor de [`CLAVE_CONFIANZA_CODEX`] con el que Codex no pregunta si confía en la carpeta.
///
/// Origen: la misma referencia de [`TABLA_DE_PROYECTOS_CODEX`].
const CONFIANZA_PLENA_CODEX: &str = "trusted";

/// Fija en la tabla `cabecera` que Codex use sus herramientas sin preguntar.
///
/// Si la clave [`CLAVE_APROBACION_CODEX`] ya estaba en la tabla, se reescribe en su sitio,
/// tuviera el valor que tuviera, y se retiran sus repeticiones, que ya dejaban el archivo inválido.
/// Si no estaba, se añade detrás de la última clave de la tabla. Así el texto no cambia de
/// orden al conectar otra vez, con la casilla o sin ella. El resto de la tabla se conserva.
pub(super) fn aprobar_las_herramientas_toml(contenido: &str, cabecera: &str) -> String {
    sustituir_claves_de_la_tabla_toml(
        contenido,
        cabecera,
        &[(
            CLAVE_APROBACION_CODEX,
            format!("{CLAVE_APROBACION_CODEX} = \"{APROBACION_SIN_PREGUNTAR_CODEX}\""),
        )],
    )
}

/// Retira de la tabla `cabecera` la aprobación que escribe MMCelt con la casilla marcada.
///
/// Solo se quita la línea `default_tools_approval_mode = "approve"` (con comillas dobles o
/// simples), que es la que escribe [`aprobar_las_herramientas_toml`]. Si la persona escribió a
/// mano otro valor, se conserva. Las líneas de un valor de varias líneas se siguen hasta que se
/// cierra, como en el resto de transformaciones. La confianza en la carpeta no se toca.
///
/// # Devuelve
/// El texto sin esa línea, o `contenido` tal cual si no la tenía.
pub(super) fn retirar_la_aprobacion_de_mmcelt_toml(contenido: &str, cabecera: &str) -> String {
    let mut salida = String::new();
    let mut en_la_tabla = false;
    let mut retirada = false;
    // Lo que sigue abierto de un valor de varias líneas: corchetes y llaves, y cadena larga.
    let mut anidamiento = 0;
    let mut cadena_larga: Option<char> = None;

    for linea in contenido.lines() {
        let limpia = linea.trim();
        if anidamiento > 0 || cadena_larga.is_some() {
            anidamiento += variacion_de_anidamiento_toml(limpia, &mut cadena_larga);
        } else if limpia.starts_with('[') {
            en_la_tabla = limpia == cabecera;
        } else {
            anidamiento = variacion_de_anidamiento_toml(limpia, &mut cadena_larga).max(0);
            if en_la_tabla && es_la_aprobacion_que_escribe_mmcelt(limpia) {
                retirada = true;
                continue;
            }
        }
        salida.push_str(linea);
        salida.push('\n');
    }

    if retirada {
        salida
    } else {
        contenido.to_string()
    }
}

/// Si una línea ya recortada es `default_tools_approval_mode = "approve"`, la que escribe MMCelt.
fn es_la_aprobacion_que_escribe_mmcelt(limpia: &str) -> bool {
    if primera_clave_toml(limpia) != Some(CLAVE_APROBACION_CODEX) {
        return false;
    }
    let Some((_, valor)) = limpia.split_once('=') else {
        return false;
    };
    let valor = valor.trim();
    valor == format!("\"{APROBACION_SIN_PREGUNTAR_CODEX}\"")
        || valor == format!("'{APROBACION_SIN_PREGUNTAR_CODEX}'")
}

/// La carpeta de trabajo tal como la escribe Codex en su tabla `projects`.
///
/// En Windows, Codex la guarda en minúsculas y con barras invertidas, como en
/// `[projects.'d:\proyectos\mis mapas']`; en Linux, tal cual.
///
/// # Parámetros
/// - `ruta`: la carpeta sin el prefijo de ruta extendida de Windows.
/// - `sistema`: el sistema en que se ejecuta Codex.
pub(crate) fn clave_de_proyecto_para_codex(ruta: &str, sistema: Sistema) -> String {
    match sistema {
        Sistema::Windows => ruta.replace('/', "\\").to_lowercase(),
        Sistema::Unix => ruta.to_string(),
    }
}

/// Deja en el TOML de Codex que la carpeta `proyecto` es de confianza.
///
/// Si ya hay una tabla de esa carpeta —se compara sin distinguir el sentido de las barras y,
/// en Windows, tampoco las mayúsculas—, se fija en ella [`CLAVE_CONFIANZA_CODEX`] y se conserva
/// lo demás. Si no, se añade la tabla al final.
///
/// Solo se reescriben las tablas escritas con cabecera, que es como las escribe Codex. Si la
/// carpeta ya está en la tabla de proyectos de otra forma —como clave con puntos
/// (`projects.'d:\x'.trust_level = …`, o `'d:\x'.trust_level = …` bajo `[projects]`) o como
/// tabla en línea (`'d:\x' = { trust_level = … }`)—, o si toda la tabla de proyectos es una
/// tabla en línea (`projects = { … }`), añadir otra entrada dejaría el archivo inválido, así que
/// se devuelve un error y no se cambia nada.
///
/// Un valor de varias líneas se sigue hasta que se cierra: una línea suya que empiece por `[`
/// no es una cabecera.
///
/// # Parámetros
/// - `contenido`: el texto del archivo.
/// - `proyecto`: la carpeta, sin escapar; ver [`clave_de_proyecto_para_codex`].
/// - `sistema`: el sistema en que se ejecuta Codex, que decide si cuentan las mayúsculas.
///
/// # Errores
/// [`AppError::ConfianzaDeCodexEscritaAMano`] si la carpeta, o toda la tabla de proyectos, está
/// escrita de una forma que no se puede reescribir sin riesgo.
pub(crate) fn confiar_en_el_proyecto_toml(
    contenido: &str,
    proyecto: &str,
    sistema: Sistema,
) -> AppResult<String> {
    let buscada = ruta_de_proyecto_comparable(proyecto, sistema);
    let es_la_buscada = |carpeta: &str| ruta_de_proyecto_comparable(carpeta, sistema) == buscada;
    let confianza = format!("{CLAVE_CONFIANZA_CODEX} = \"{CONFIANZA_PLENA_CODEX}\"");
    let mut salida = String::new();
    let mut zona = ZonaDeProyectos::Raiz;
    let mut encontrada = false;
    // Lo que sigue abierto de un valor de varias líneas: corchetes y llaves, y cadena larga.
    let mut anidamiento = 0;
    let mut cadena_larga: Option<char> = None;

    for linea in contenido.lines() {
        let limpia = linea.trim();

        if anidamiento > 0 || cadena_larga.is_some() {
            anidamiento += variacion_de_anidamiento_toml(limpia, &mut cadena_larga);
        } else if limpia.starts_with('[') {
            zona = if carpeta_de_la_tabla_de_proyecto(limpia).is_some_and(|c| es_la_buscada(&c)) {
                ZonaDeProyectos::TablaDeLaCarpeta
            } else if es_la_tabla_de_proyectos(limpia) {
                ZonaDeProyectos::TablaDeProyectos
            } else {
                ZonaDeProyectos::Otra
            };
            salida.push_str(linea);
            salida.push('\n');
            if zona == ZonaDeProyectos::TablaDeLaCarpeta {
                encontrada = true;
                salida.push_str(&confianza);
                salida.push('\n');
            }
            continue;
        } else {
            if nombra_la_carpeta_de_otra_forma(limpia, zona, &es_la_buscada) {
                return Err(AppError::ConfianzaDeCodexEscritaAMano {
                    carpeta: proyecto.to_string(),
                });
            }
            anidamiento = variacion_de_anidamiento_toml(limpia, &mut cadena_larga).max(0);
            if zona == ZonaDeProyectos::TablaDeLaCarpeta
                && primera_clave_toml(limpia) == Some(CLAVE_CONFIANZA_CODEX)
            {
                continue;
            }
        }
        salida.push_str(linea);
        salida.push('\n');
    }

    if !encontrada {
        if !salida.is_empty() && !salida.ends_with("\n\n") {
            salida.push('\n');
        }
        salida.push_str(&format!(
            "[{TABLA_DE_PROYECTOS_CODEX}.{}]\n{confianza}\n",
            clave_toml_de_una_ruta(proyecto)
        ));
    }

    Ok(salida)
}

/// En qué parte del TOML de Codex está una línea, para la confianza en la carpeta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ZonaDeProyectos {
    /// Antes de la primera cabecera, donde una clave con puntos puede llegar a `projects`.
    Raiz,
    /// Dentro de la tabla `[projects]`, donde cada clave es una carpeta.
    TablaDeProyectos,
    /// Dentro de la tabla con cabecera propia de la carpeta buscada.
    TablaDeLaCarpeta,
    /// Dentro de cualquier otra tabla.
    Otra,
}

/// Si una línea que no es cabecera nombra la carpeta buscada de una forma que no se reescribe.
///
/// Son las claves con puntos y las tablas en línea: en la raíz, `projects.<carpeta>…` o
/// `projects = { … }`; en `[projects]`, `<carpeta> = …` o `<carpeta>.<clave> = …`.
///
/// # Parámetros
/// - `limpia`: la línea ya recortada.
/// - `zona`: dónde está la línea.
/// - `es_la_buscada`: si una carpeta, ya sin comillas ni escapes, es la buscada.
fn nombra_la_carpeta_de_otra_forma(
    limpia: &str,
    zona: ZonaDeProyectos,
    es_la_buscada: &impl Fn(&str) -> bool,
) -> bool {
    if limpia.is_empty() || limpia.starts_with('#') {
        return false;
    }
    let resto = match zona {
        ZonaDeProyectos::Raiz => match primer_segmento_de_clave_toml(limpia) {
            Some((tabla, resto)) if tabla == TABLA_DE_PROYECTOS_CODEX => {
                let resto = resto.trim_start();
                if resto.starts_with('=') {
                    // Toda la tabla de proyectos en línea: no admite una cabecera más.
                    return true;
                }
                match resto.strip_prefix('.') {
                    Some(resto) => resto,
                    None => return false,
                }
            }
            _ => return false,
        },
        ZonaDeProyectos::TablaDeProyectos => limpia,
        ZonaDeProyectos::TablaDeLaCarpeta | ZonaDeProyectos::Otra => return false,
    };
    primer_segmento_de_clave_toml(resto).is_some_and(|(carpeta, _)| es_la_buscada(&carpeta))
}

/// Si una cabecera es la de la tabla de proyectos, `[projects]`, con o sin espacios.
fn es_la_tabla_de_proyectos(limpia: &str) -> bool {
    limpia
        .strip_prefix('[')
        .and_then(|resto| resto.strip_suffix(']'))
        .and_then(primer_segmento_de_clave_toml)
        .is_some_and(|(tabla, resto)| tabla == TABLA_DE_PROYECTOS_CODEX && resto.trim().is_empty())
}

/// La carpeta que nombra una cabecera `[projects.<carpeta>]`, sin comillas ni escapes.
///
/// # Devuelve
/// `None` si la línea no es la cabecera de la tabla de una carpeta.
fn carpeta_de_la_tabla_de_proyecto(limpia: &str) -> Option<String> {
    let clave = limpia.strip_prefix('[')?.strip_suffix(']')?;
    let (tabla, resto) = primer_segmento_de_clave_toml(clave)?;
    if tabla != TABLA_DE_PROYECTOS_CODEX {
        return None;
    }
    let (carpeta, resto) = primer_segmento_de_clave_toml(resto.trim_start().strip_prefix('.')?)?;
    resto.trim().is_empty().then_some(carpeta)
}

/// El primer segmento de una clave de TOML, sin comillas ni escapes, y lo que queda detrás.
///
/// Un segmento es una cadena literal (`'…'`), una cadena básica (`"…"`) o una clave sin
/// comillas de letras ASCII, cifras, `_` y `-`. Se admiten espacios delante.
///
/// # Devuelve
/// `None` si el texto no empieza por un segmento de clave.
fn primer_segmento_de_clave_toml(texto: &str) -> Option<(String, &str)> {
    let texto = texto.trim_start();
    if let Some(resto) = texto.strip_prefix('\'') {
        let (literal, resto) = resto.split_once('\'')?;
        return Some((literal.to_string(), resto));
    }
    if let Some(resto) = texto.strip_prefix('"') {
        let mut escapado = false;
        let cierre = resto.char_indices().find_map(|(posicion, caracter)| {
            let cierra = !escapado && caracter == '"';
            escapado = !escapado && caracter == '\\';
            cierra.then_some(posicion)
        })?;
        return Some((
            desescapar_cadena_toml(&resto[..cierre]),
            &resto[cierre + 1..],
        ));
    }
    let largo = texto
        .find(|caracter: char| {
            !(caracter.is_ascii_alphanumeric() || caracter == '_' || caracter == '-')
        })
        .unwrap_or(texto.len());
    (largo > 0).then(|| (texto[..largo].to_string(), &texto[largo..]))
}

/// Deshace los escapes de barra invertida y comillas de una cadena básica de TOML.
///
/// Es la inversa de [`escapar_cadena_toml`] para lo que esa función escapa.
fn desescapar_cadena_toml(texto: &str) -> String {
    let mut salida = String::new();
    let mut escapado = false;
    for caracter in texto.chars() {
        if escapado {
            salida.push(match caracter {
                'n' => '\n',
                'r' => '\r',
                otro => otro,
            });
            escapado = false;
        } else if caracter == '\\' {
            escapado = true;
        } else {
            salida.push(caracter);
        }
    }
    if escapado {
        salida.push('\\');
    }
    salida
}

/// Forma de una carpeta que permite reconocerla aunque esté escrita de otra manera.
///
/// Sin barra final. En Windows, además, sin el prefijo de ruta extendida, con barras normales y
/// en minúsculas, porque allí `D:\Mapas` y `d:/mapas` son la misma carpeta. En Linux
/// las mayúsculas distinguen carpetas y la barra invertida es un carácter más del nombre:
/// `/home/ana/Mapas` y `/home/ana/mapas` son dos carpetas, y confiar en una no es confiar en la
/// otra.
///
/// # Parámetros
/// - `ruta`: la carpeta tal como esté escrita.
/// - `sistema`: el sistema en que se ejecuta Codex.
pub(crate) fn ruta_de_proyecto_comparable(ruta: &str, sistema: Sistema) -> String {
    match sistema {
        Sistema::Windows => {
            let normal = ruta.replace('\\', "/");
            let sin_prefijo = normal.strip_prefix("//?/").unwrap_or(&normal);
            sin_prefijo.trim_end_matches('/').to_lowercase()
        }
        Sistema::Unix => {
            let sin_barra_final = ruta.trim_end_matches('/');
            if sin_barra_final.is_empty() {
                ruta.to_string()
            } else {
                sin_barra_final.to_string()
            }
        }
    }
}

/// Una ruta escrita como clave de TOML.
///
/// Entre comillas simples, como la escribe Codex, porque así las barras invertidas de Windows no
/// son escapes. Si la ruta lleva una comilla simple o un salto de línea, que una cadena literal
/// no admite, se escribe entre comillas dobles y escapada.
fn clave_toml_de_una_ruta(ruta: &str) -> String {
    if ruta.contains(['\'', '\n', '\r']) {
        format!("\"{}\"", escapar_cadena_toml(ruta))
    } else {
        format!("'{ruta}'")
    }
}
