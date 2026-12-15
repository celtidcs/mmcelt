//! # Textos de la interfaz (`textos.rs`)
//!
//! Todo lo que la aplicación le dice al usuario vive aquí, y no repartido por el código que
//! dibuja la pantalla.
//!
//! ## Por qué
//!
//! Por dos razones, y la segunda no es la evidente.
//!
//! 1. **Para poder hablar otros idiomas.** Con los textos centralizados, añadir uno es
//!    escribir una columna más; con los textos incrustados en cada botón, es recorrer el
//!    programa entero.
//!
//! 2. **Para que renombrar código no toque lo que lee el usuario.** Esta es la que costó
//!    caro. Un renombrado masivo de identificadores al español alcanzó a `content` —la clave
//!    con la que el protocolo MCP devuelve el resultado de una llamada— porque estaba escrita
//!    dentro de una cadena, igual que los rótulos de los botones. El servidor quedó
//!    inservible y las pruebas siguieron en verde, porque el mismo cambio volteó también sus
//!    literales.
//!
//! ## Por qué hay seis funciones de quinientas líneas, y por qué se quedan así
//!
//! Las funciones [`Texto::espanol`], [`Texto::ingles`] y las otras cuatro miden entre 526 y
//! 577 líneas, muy por encima de lo que se espera de una función. Es
//! deliberado, y estas son las razones, medidas el 2026-09-06.
//!
//! **No son lógica: son una tabla.** Un `match` de mapeo puro no tiene ninguna decisión
//! dentro; su complejidad ciclomática real es 1. Lo que crece con el tamaño no es la
//! dificultad de entenderlo, sino el número de textos de la aplicación, que hoy son 493 en
//! seis idiomas. Partirlo en trozos no lo haría más fácil de seguir: haría falta buscar en
//! qué trozo cayó cada texto.
//!
//! **La forma actual la vigila el compilador.** Al añadir una variante a [`Texto`] sin
//! traducirla, `cargo build` falla con **seis errores** `E0004`, uno por idioma, diciendo
//! exactamente cuál falta. Comprobado introduciendo una variante de prueba: seis errores,
//! ninguno evitable.
//!
//! **La alternativa perdería esa garantía.** Trocear cada idioma en funciones más pequeñas
//! obliga a que devuelvan `Option<&str>` y se encadenen, y en cuanto hay un `_ =>` o un
//! `None` de reserva, el compilador deja de exigir nada: un texto sin traducir compilaría, y
//! el fallo aparecería en la pantalla de un usuario que hable ese idioma. Se cambiaría una
//! garantía de compilación por una de prueba, que es un grado menos.
//!
//! Cuando cumplir la letra de una norma empeora lo que la norma protege, se anota y se deja
//! como está. Lo mismo vale para [`crate::ui::ayuda_textos`], por el mismo motivo.
//!
//!    Mientras el texto de la interfaz y las claves de un protocolo convivan como cadenas
//!    sueltas en los mismos archivos, cualquier búsqueda y reemplazo puede confundirlos. Aquí
//!    están separados: en este módulo hay **solo** cosas que lee una persona, y lo que hay
//!    fuera no se traduce nunca.
//!
//! ## Cómo se usa
//!
//! ```ignore
//! ui.button(Texto::MenuArchivoNuevo.en(app.idioma));
//! ```
//!
//! La traducción de cada clave es un `match` exhaustivo por idioma. Añadir un idioma no
//! compila hasta que **todas** las claves lo tienen, y añadir una clave no compila hasta que
//! la tienen todos los idiomas: no se puede olvidar ninguna traducción a medias.
//!
//! ## Qué NO va aquí
//!
//! - Las claves de los protocolos y de los archivos (`content`, `root_node`, `file_path`…).
//!   No las lee una persona: son contrato, y traducirlas rompe la compatibilidad.
//! - Los nombres canónicos con los que las enumeraciones se guardan en disco.
//! - Las guías de la ayuda, que son documentos largos y viven en su propio módulo.

use crate::error::{
    CampoEntrada, ClaveError, FalloEsquemaMarkdown, FalloEstructural, FalloJsonIa,
    MotivoAgenteNoDisponible, MotivoCarpetaInvalida, MotivoEntradaInvalida, MotivoSesionInvalida,
    NodoSenalado, OperacionDeFormato,
};
use serde::{Deserialize, Serialize};

/// Idiomas en los que la aplicación sabe hablar.
///
/// Se guarda en las preferencias, así que los **nombres de las variantes** son contrato del
/// archivo `preferencias.json` y no se traducen ni se cambian.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Idioma {
    /// Castellano. Es el idioma en que se escribió el programa.
    #[default]
    Espanol,
    /// Inglés.
    Ingles,
    /// Francés.
    Frances,
    /// Alemán.
    Aleman,
    /// Ruso.
    Ruso,
    /// Chino simplificado.
    ChinoSimplificado,
}

impl Idioma {
    /// Todos los idiomas, en el orden en que se ofrecen en el menú.
    ///
    /// El castellano y el inglés van primero por ser los dos con los que nació el programa;
    /// el resto, en el orden en que se tradujeron.
    pub const TODOS: [Idioma; 6] = [
        Idioma::Espanol,
        Idioma::Ingles,
        Idioma::Frances,
        Idioma::Aleman,
        Idioma::Ruso,
        Idioma::ChinoSimplificado,
    ];

    /// Cómo se llama el idioma **en ese mismo idioma**.
    ///
    /// Es lo que espera quien va a elegirlo: alguien que busca el inglés reconoce «English»
    /// aunque no entienda el resto de la pantalla.
    pub fn nombre_para_interfaz(self) -> &'static str {
        match self {
            Idioma::Espanol => "Español",
            Idioma::Ingles => "English",
            Idioma::Frances => "Français",
            Idioma::Aleman => "Deutsch",
            Idioma::Ruso => "Русский",
            Idioma::ChinoSimplificado => "简体中文",
        }
    }

    /// Bandera con la que se acompaña al nombre en el menú.
    pub fn bandera(self) -> &'static str {
        match self {
            Idioma::Espanol => "🇪🇸",
            Idioma::Ingles => "🇬🇧",
            Idioma::Frances => "🇫🇷",
            Idioma::Aleman => "🇩🇪",
            Idioma::Ruso => "🇷🇺",
            Idioma::ChinoSimplificado => "🇨🇳",
        }
    }

    /// Traduce al idioma de la interfaz la etiqueta que declara el sistema operativo.
    ///
    /// Acepta las dos notaciones que llegan en la práctica, porque cada sistema usa la suya:
    ///
    /// - **BCP 47**, la de Windows: `es-ES`, `zh-Hans-CN`.
    /// - **POSIX**, la de las variables `LANG` y `LC_*`: `es_ES.UTF-8`, `de_AT@euro`.
    ///
    /// Se compara el **subtag primario entero**, nunca un prefijo: `et` (estonio) empieza
    /// por `e` igual que `es`, y confundirlos abriría el programa en un idioma ajeno.
    ///
    /// # Parámetros
    /// - `etiqueta`: lo que declara el sistema, tal cual, con codificación y modificador
    ///   si los trae.
    ///
    /// # Devuelve
    /// El idioma correspondiente, o `None` si no es ninguno de los seis. Qué hacer entonces
    /// lo decide quien llama: aquí no se elige un sustituto por cuenta propia.
    pub fn desde_etiqueta_del_sistema(etiqueta: &str) -> Option<Idioma> {
        // Ni la codificación ni el modificador dicen nada del idioma: en `es_ES.UTF-8@euro`
        // sobra todo lo que va del primer punto o arroba en adelante.
        let sin_adornos = etiqueta.split(['.', '@']).next().unwrap_or_default();
        let normalizada = sin_adornos.replace('_', "-").to_lowercase();

        let mut partes = normalizada.split('-');
        let primario = partes.next().unwrap_or_default();
        let resto: Vec<&str> = partes.collect();

        match primario {
            "es" => Some(Idioma::Espanol),
            "en" => Some(Idioma::Ingles),
            "fr" => Some(Idioma::Frances),
            "de" => Some(Idioma::Aleman),
            "ru" => Some(Idioma::Ruso),
            // El programa solo habla chino simplificado. A quien tenga el sistema en
            // tradicional se le responde que no: mostrarle simplificado no sería traducirle,
            // sería darle un texto que no es el suyo fingiendo que sí lo es.
            "zh" => {
                let es_tradicional = resto
                    .iter()
                    .any(|subtag| matches!(*subtag, "hant" | "tw" | "hk" | "mo"));
                (!es_tradicional).then_some(Idioma::ChinoSimplificado)
            }
            _ => None,
        }
    }

    /// El idioma en el que está configurado el sistema, si el programa lo habla.
    ///
    /// Se usa **solo en el primer arranque**, cuando todavía no hay preferencias guardadas.
    /// A partir de ahí manda lo que el usuario haya elegido en el menú.
    ///
    /// # Devuelve
    /// El idioma del sistema, o el castellano si el sistema no lo dice o si es uno de los
    /// que el programa no habla. El castellano es el idioma en que se escribió MMCelt y
    /// sigue siendo el respaldo.
    ///
    /// En las pruebas no pregunta al sistema: usa la etiqueta fija de las pruebas, o la que una
    /// prueba simule, para que el resultado de la batería no dependa del idioma del equipo que
    /// la ejecuta.
    pub fn del_sistema() -> Idioma {
        etiqueta_declarada_por_el_sistema()
            .as_deref()
            .and_then(Idioma::desde_etiqueta_del_sistema)
            .unwrap_or(Idioma::Espanol)
    }
}

/// Pregunta al sistema operativo en qué idioma está configurado.
///
/// Windows no publica el idioma en ninguna variable de entorno, así que hay que
/// preguntárselo: `GetUserDefaultLocaleName` devuelve la etiqueta BCP 47 del usuario
/// —«es-ES»—, que es la misma que muestra la configuración regional.
///
/// # Devuelve
/// La etiqueta, o `None` si el sistema no la facilita.
#[cfg(windows)]
pub(crate) fn etiqueta_del_sistema() -> Option<String> {
    /// Tamaño máximo de una etiqueta de configuración regional, contando el terminador
    /// nulo. Lo fija la propia API de Windows en `LOCALE_NAME_MAX_LENGTH`.
    const LONGITUD_MAXIMA: usize = 85;

    #[link(name = "kernel32")]
    extern "system" {
        /// Devuelve la configuración regional del usuario, como `es-ES` o `zh-CN`.
        ///
        /// Es la función de `kernel32` de Windows, declarada aquí en vez de arrastrar una
        /// dependencia entera solo para leer un idioma.
        ///
        /// # Parámetros
        /// - `lp_locale_name`: búfer donde escribe el nombre, en UTF-16.
        /// - `cch_locale_name`: capacidad real de ese búfer, en caracteres.
        ///
        /// # Devuelve
        /// Cuántos caracteres ha escrito, contando el terminador nulo, o `0` si falla.
        fn GetUserDefaultLocaleName(lp_locale_name: *mut u16, cch_locale_name: i32) -> i32;
    }

    let mut destino = [0u16; LONGITUD_MAXIMA];

    // SEGURIDAD: se le pasa la capacidad real del búfer, así que la función no puede
    // escribir más allá de él. Devuelve cuántos caracteres escribió contando el terminador
    // nulo, o 0 si falla; después solo se lee lo que ella misma declara haber escrito.
    let escritos =
        unsafe { GetUserDefaultLocaleName(destino.as_mut_ptr(), LONGITUD_MAXIMA as i32) };

    // Un solo carácter es la cadena vacía con su terminador: no dice nada.
    if escritos <= 1 {
        return None;
    }

    let sin_terminador = &destino[..(escritos as usize - 1)];
    Some(String::from_utf16_lossy(sin_terminador))
}

/// Pregunta al sistema operativo en qué idioma está configurado.
///
/// En Linux el idioma viaja en las variables POSIX. Se miran en su orden de
/// precedencia: `LC_ALL` manda sobre todas, `LC_MESSAGES` rige los textos del programa y
/// `LANG` es el valor general.
///
/// # Devuelve
/// La primera variable que traiga algo, o `None` si ninguna está definida.
#[cfg(not(windows))]
pub(crate) fn etiqueta_del_sistema() -> Option<String> {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|nombre| std::env::var(nombre).ok())
        .filter(|valor| !valor.is_empty())
}

/// La etiqueta con que [`Idioma::del_sistema`] decide el idioma: la que declara el sistema
/// operativo.
#[cfg(not(test))]
fn etiqueta_declarada_por_el_sistema() -> Option<String> {
    etiqueta_del_sistema()
}

/// En las pruebas, la etiqueta de [`idioma_en_las_pruebas`] y nunca la del equipo: así el
/// idioma de primer arranque, y todo lo que se compone con él, sale igual en cualquier máquina.
#[cfg(test)]
fn etiqueta_declarada_por_el_sistema() -> Option<String> {
    idioma_en_las_pruebas::etiqueta_del_hilo()
}

/// El idioma de la batería de pruebas, independiente del idioma del equipo que la ejecuta.
///
/// Sin esto, la batería daba resultados distintos según la configuración regional de la máquina:
/// sin preferencias guardadas, la aplicación y el servidor MCP hablan el idioma del sistema, y
/// las pruebas escritas con los textos en castellano fallaban en un equipo en inglés.
///
/// Las pruebas hablan siempre [`IDIOMA`]. Una prueba puede simular, solo en su propio hilo, que
/// el sistema declara otra etiqueta con [`simular_sistema_en`]; las que corren a la vez no se
/// enteran, porque no se toca el entorno del proceso.
#[cfg(test)]
pub(crate) mod idioma_en_las_pruebas {
    use super::Idioma;
    use std::cell::Cell;

    /// El idioma en que se escribieron las pruebas: el castellano, idioma de origen de MMCelt y
    /// respaldo de [`Idioma::del_sistema`].
    pub(crate) const IDIOMA: Idioma = Idioma::Espanol;

    /// La etiqueta del sistema que corresponde a [`IDIOMA`].
    pub(crate) const ETIQUETA: &str = "es-ES";

    thread_local! {
        /// La etiqueta que el «sistema» declara al hilo actual. Si faltara, se preguntaría al
        /// sistema de verdad; cada hilo empieza con [`ETIQUETA`].
        static ETIQUETA_DEL_HILO: Cell<Option<&'static str>> = const { Cell::new(Some(ETIQUETA)) };
    }

    /// La etiqueta que el «sistema» declara al hilo actual.
    pub(super) fn etiqueta_del_hilo() -> Option<String> {
        ETIQUETA_DEL_HILO
            .with(Cell::get)
            .map(str::to_owned)
            .or_else(super::etiqueta_del_sistema)
    }

    /// Simula, solo en el hilo actual, que el sistema operativo declara `etiqueta`.
    ///
    /// # Devuelve
    /// La simulación: mientras viva, [`Idioma::del_sistema`] decide con `etiqueta`; al soltarla,
    /// el hilo vuelve a la etiqueta que tenía, también si la prueba falla.
    pub(crate) fn simular_sistema_en(etiqueta: &'static str) -> SistemaSimulado {
        SistemaSimulado {
            anterior: ETIQUETA_DEL_HILO.with(|actual| actual.replace(Some(etiqueta))),
        }
    }

    /// Una etiqueta del sistema simulada en el hilo actual; al soltarse, vuelve la anterior.
    #[must_use = "la simulación acaba en cuanto se suelta"]
    pub(crate) struct SistemaSimulado {
        /// La etiqueta que declaraba el hilo antes de la simulación.
        anterior: Option<&'static str>,
    }

    impl Drop for SistemaSimulado {
        fn drop(&mut self) {
            ETIQUETA_DEL_HILO.with(|actual| actual.set(self.anterior));
        }
    }
}

/// Marcador del intervalo de autoguardado en los textos de la ayuda.
///
/// Las guías y los resúmenes lo llevan donde citan cada cuántos minutos se guarda la copia, y
/// la interfaz lo cambia por el intervalo que el usuario tiene elegido.
pub const MARCADOR_DE_MINUTOS_DE_AUTOGUARDADO: &str = "{minutos}";

/// Cada cosa que la aplicación le dice al usuario.
///
/// Los nombres de las variantes describen **dónde** aparece el texto, no lo que dice: así
/// siguen valiendo aunque el texto cambie de redacción.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Texto {
    // -- Menú Archivo --
    MenuArchivo,
    ArchivoNuevoMapa,
    ArchivoEjemplos,
    ArchivoPlantillas,
    ArchivoEscanearCarpeta,
    ArchivoEscanearCarpetaAyuda,
    ArchivoAbrirMapa,
    ArchivoGuardar,
    ArchivoGuardarComo,

    // -- Menú Edición --
    MenuEdicion,
    EdicionDeshacer,
    EdicionRehacer,
    PanelBuscarNodo,
    PanelBusquedaSinResultados,
    /// Opcion del filtro del buscador que no filtra por estado.
    PanelFiltroTodosLosEstados,
    /// Opcion del filtro del buscador que no filtra por prioridad.
    PanelFiltroTodasLasPrioridades,
    VerAutoguardado,
    AutoguardadoDesactivado,
    AutoguardadoCadaMinuto,
    AutoguardadoCadaNMinutos,
    EdicionAnadirHijo,
    EdicionAnadirHermano,
    EdicionEliminarNodo,
    EdicionCrearConexionCruzada,

    // -- Avisos de la barra de estado --
    AvisoProyectoNuevo,
    AvisoSeleccionaNodoDeOrigen,
    AvisoMapaImportado,
    AvisoCopiaDelAnterior,
    AvisoSinCopiaDelAnterior,
    AvisoRelacionAnadida,
    AvisoRelacionNoCreada,
    AvisoNodosReorganizados,
    AvisoReorganizarNoAplica,
    AvisoEligeUnDestino,
    AvisoSeleccionaUnNodo,
    /// Modo automático activo: cambia a Posición Libre Manual para fijar posiciones a mano
    ///
    /// Se dice al arrastrar un nodo con la colocación automática puesta. El gesto se
    /// acepta y la siguiente recolocación lo deshace, así que sin este aviso parece que
    /// el programa ignora el arrastre.
    ///
    /// **Nombra una opción del menú**, así que su traducción tiene que citar
    /// literalmente lo que devuelve `ModoDisposicion::FreeDrag.nombre_para_interfaz`
    /// en ese mismo idioma. Una prueba lo comprueba en los seis.
    AvisoArrastreEnModoAutomatico,

    // -- Ejemplos y plantillas --
    EjemploAhorcado,
    EjemploAhorcadoAyuda,
    EjemploNegocio,
    EjemploNegocioAyuda,
    AvisoEjemploTecnicoCargado,
    AvisoEjemploNegocioCargado,
    PlantillaArquitecturaLimpia,
    PlantillaFullstack,
    AvisoPlantillaArquitecturaCargada,
    AvisoPlantillaFullstackCargada,
    AvisoRepositorioMapeado,
    AvisoRepositorioMapeadoConOmisiones,
    AvisoArchivoAbierto,

    // -- Botones que aparecen en varios sitios --
    BotonCancelar,
    BotonCerrar,
    BotonEntendido,

    // -- Vista previa de una sesión de agente --
    SesionAgenteTitulo,
    SesionAgenteContrato,
    SesionAgenteReglas,
    SesionAgenteContexto,
    SesionAgenteEncargo,
    SesionAgenteFuentes,
    SesionAgenteGuardarReglas,
    SesionAgenteIniciar,
    SesionAgenteEjecutable,
    SesionAgenteSoloMcpAviso,
    SesionAgenteEncargoVacioAviso,
    SesionAgenteBotonConfigurarEncargo,
    SesionAgentePrepararMcp,
    SesionAgentePreparando,

    // -- Barra de menús: rótulos de los menús y de la esquina derecha --
    MenuInteligenciaArtificial,
    MenuVerYDiseno,
    MenuAyuda,
    BarraCerrarAyudaDetallada,
    BarraAbrirAyudaDetallada,
    BarraSinGuardar,
    BarraMapaSinNombre,

    // -- Barra de galletas de ayuda --
    GalletaGuiaRapida,
    GalletaMasInfo,
    GalletaMasInfoAyuda,
    GalletaOcultarAyuda,

    // -- Menú Archivo (lo que faltaba) --
    ArchivoExportarMarkdown,
    ArchivoDialogoSeleccionarCarpeta,

    // -- Menú Archivo: exportar e importar OPML --
    ArchivoExportarOpml,
    ArchivoImportarOpml,
    ModalOpmlEsquemaOpml,
    AvisoOpmlExportado,
    AvisoOpmlImportado,
    AvisoOpmlImportadoSinMetadatos,
    AvisoOpmlNoSePudoInterpretar,
    ContextoExportarOpml,
    ContextoImportarOpml,

    // -- Menú Archivo: exportar e importar .mm de FreeMind/Freeplane --
    ArchivoExportarFreemind,
    ArchivoImportarFreemind,
    ModalFreemindEsquemaMm,
    AvisoFreemindExportado,
    AvisoFreemindImportado,
    AvisoFreemindImportadoSinMetadatos,
    AvisoFreemindNoSePudoInterpretar,
    ContextoExportarFreemind,
    ContextoImportarFreemind,

    // -- Submenú de ejemplos --
    EjemplosEncabezado,

    // -- Menú Edición (lo que faltaba) --
    EdicionEditarTextoDelNodo,

    // -- Teclas que se anuncian junto a los atajos --
    //
    // Solo están las que cambian de nombre entre idiomas. `Tab`, `Enter` y las
    // combinaciones con `Ctrl` se escriben igual en los dos y no necesitan clave.
    TeclaSuprimir,
    TeclaEspacio,
    /// La tecla que centra la vista. Se nombra como la rotula el teclado o la guía de estilo
    /// de Microsoft de cada idioma: «Origine» en francés, «Pos1» en alemán.
    TeclaInicio,
    /// La tecla `Insert`, alias de `Tab` para añadir un hijo. Nombre según la guía de estilo de
    /// Microsoft de cada idioma donde existe (es, fr, zh) y la rotulación del teclado en el resto.
    TeclaInsertar,
    /// Aviso en la barra de que hay una versión publicada más nueva.
    BarraVersionNuevaDisponible,
    /// Opción del menú «Ver y Diseño» que activa o desactiva la comprobación al arrancar.
    VerComprobarVersionNueva,
    /// Opción del menú de suelta: colgar el nodo arrastrado del nodo destino.
    SueltaHacerHijo,
    /// Opción del menú de suelta: crear una conexión cruzada hacia el destino.
    SueltaConectar,
    /// Opción del menú de suelta: dejarlo junto al destino sin taparlo y, si es su hermano,
    /// ponerlo detrás de él en el orden.
    SueltaMoverSinTapar,
    /// Opción del menú de suelta: deshacer el arrastre.
    SueltaCancelar,
    /// Opción del menú de suelta: colgar el nodo arrastrado del padre del destino, detrás de él.
    SueltaHacerHermano,
    /// Por qué «Conectar con enlace» no está disponible en el menú de suelta.
    SueltaNoSePuedeConectar,
    /// Por qué «Hacer hijo» no está disponible en el menú de suelta.
    SueltaNoSePuedeHacerHijo,
    /// Por qué «Hacer hermano» no está disponible en el menú de suelta: el destino es la raíz, ya
    /// son hermanos o se formaría un bucle.
    SueltaNoSePuedeHacerHermano,
    /// Por qué no se pudo «Mover aquí sin tapar»: ya no son hermanos o falta uno de los nodos.
    SueltaNoSePuedeMover,
    /// Título del menú contextual que abre el clic derecho sobre un nodo.
    MenuContextualTitulo,
    /// Texto emergente del icono 📝 de una tarjeta que tiene notas.
    IconoTieneNotas,

    // -- Menú Inteligencia Artificial --
    IaConectarConMisIas,
    IaConectarConMisIasAyuda,
    IaMenuEnviarA,
    IaMenuEnviarAAyuda,
    IaSinAgentesDetectados,
    IaDetenerSeguimiento,
    IaVigilandoCambios,
    BloqueoAgenteTrabajando,
    BloqueoRecuperarControl,
    AvisoBloqueoEdicionRechazada,
    AvisoBloqueoCierreEnEspera,
    AvisoIaNodosDemasiadoHondos,
    AvisoIaConexionSinExtremo,
    AvisoIaConexionAmbigua,
    AvisoIaRelacionDesconocida,
    AvisoMapaDelAgenteNoValido,
    AvisoImportacionVariasRaices,
    ContextoImportarOpmlVariasRaicesAlTope,
    ContextoImportarFreemindVariasRaicesAlTope,
    AvisoIaYMas,
    /// Cierre de las plantillas A, B y C: el agente trabaja solo sobre el mapa.
    MdAlcanceSoloElMapa,
    /// Sección 4 del documento cuando no hay correcciones ni ramas aprobadas.
    MdSinCorrecciones,
    /// Sección 6 del documento cuando no hay dudas, hipótesis ni bloqueos.
    MdSinDudas,
    /// Alcance del trabajo del agente dentro del contrato MMCelt.
    ContratoAlcance,
    /// Orden de responder y de escribir en el mapa en el idioma del documento.
    ContratoIdioma,
    /// Presenta la lista de valores canónicos del contrato, que no se traducen.
    ContratoValoresCanonicos,
    /// Cabecera del bloque del contrato en el encargo de una sesión.
    PromptCabeceraContrato,
    /// Orden de precedencia entre los bloques del encargo de una sesión.
    PromptPrecedencia,
    /// Cabecera del bloque de reglas comunes en el encargo de una sesión.
    PromptCabeceraReglas,
    /// Cabecera del bloque del mapa en el encargo de una sesión.
    PromptCabeceraContexto,
    /// Cabecera del bloque del encargo en el encargo de una sesión.
    PromptCabeceraEncargo,
    /// Cabecera de cada fuente nativa aceptada; le sigue su nombre.
    PromptCabeceraFuenteNativa,
    /// Opción D: Programar la aplicación a partir del mapa (título limpio para interfaz)
    PlantillaEncargoOpcionD,
    /// ### Opción D: Programar la aplicación a partir del mapa
    MdOpcionDProgramar,
    /// Quiero programar la aplicación que describe mi mapa mental «{}» de MMCelt. Escribe el...
    MdProgramarAPartirDelMapa,
    /// Visión paso a paso (opción del menú «Ver y Diseño»)
    VerVisionPasoAPaso,
    /// Visión paso a paso: pulsa una tarjeta para recorrer el mapa; Esc o un clic en el fondo...
    BarraVisionPasoAPasoActiva,
    AvisoAgenteTermino,
    /// Encabezado del historial de encargos, al crear el archivo
    HistorialEncargosTitulo,
    /// Entrada del historial por cada envío: fecha, agente, mapa, estado y encargo citado
    HistorialEncargoEnviado,
    /// Línea del historial cuando el agente termina: fecha, agente y mapa
    HistorialEncargoTerminado,
    /// Estado de un envío preparado sin abrir consola, en el historial
    HistorialEstadoPreparado,
    /// Estado de un envío con la consola abierta, en el historial
    HistorialEstadoIniciado,
    /// Estado de un envío cuya consola no se pudo abrir, en el historial
    HistorialEstadoFallido,
    /// Estado de un envío cuyo agente ya terminó, en el historial
    HistorialEstadoTerminado,
    /// Carpeta que MMCelt deja en la carpeta de trabajo para la persona
    CarpetaTrabajoConAgentes,
    /// Nombre del léame de la carpeta de trabajo con agentes
    NombreDelLeemeDeLaCarpeta,
    /// Nombre del archivo con el historial de encargos
    NombreDelHistorialDeEncargos,
    /// Nombre de la carpeta con un envío a un agente por subcarpeta
    CarpetaDeLosEnvios,
    /// Nombre de la carpeta de las copias de seguridad de los mapas
    CarpetaDeLasCopiasDeSeguridad,
    /// Nombre del archivo con el encargo de un envío, tal como lo escribió la persona
    NombreDelEncargoDelEnvio,
    /// Nombre del archivo con las instrucciones completas que lee el agente
    NombreDeLasInstruccionesDelEnvio,
    /// Nombre del archivo con los datos técnicos de un envío
    NombreDeLosDatosDelEnvio,
    /// Léame de la carpeta de trabajo con agentes. Marcadores: `{historial}`, `{envios}`,
    /// `{encargo}`, `{instrucciones}`, `{datos}`, `{copias}` y `{copias_por_archivo}`
    LeemeDeLaCarpetaDeTrabajo,
    IaImportarDesdeIa,
    IaCopiarPromptMaestro,
    IaEnviarCorrecciones,
    IaPrevisualizarMarkdown,
    IaExportarArchivoMd,
    AvisoMapaActualizadoPorIA,
    AvisoCambioExternoConCambiosLocales,
    AvisoSeguimientoIniciado,
    AvisoSeguimientoDetenido,

    // -- Menú Ver y Diseño --
    VerTamanoDeLaInterfaz,
    VerEscalaCompacto,
    VerEscalaNormal,
    VerEscalaComodo,
    VerEscalaGrande,
    VerEscalaTelevisor,
    VerReducirTamanoAyuda,
    VerAumentarTamanoAyuda,
    VerTamanoSeRecuerda,
    VerDisposicionEspacial,
    VerCentrarVista,
    VerReorganizarLosNodos,
    VerIdioma,
    VerTemaVisual,

    // -- Menú Ayuda --
    AyudaAcercaDe,
    AyudaAcercaDeAyuda,
    AyudaGalletasPrincipiantes,
    AyudaGuiasRapidas,
    AyudaPrimerosPasos,
    AyudaAtajosYCreacion,
    AyudaVisionDelCreador,
    AyudaMapeoDeArchivos,
    AyudaControlHumano,
    AyudaExportarMarkdown,
    AyudaImportarDesdeIa,
    AyudaIntegracionesConIas,
    AyudaServidorMcp,
    AyudaClaudeCode,
    AyudaChatGpt,
    AyudaGemini,
    AyudaVerTodosLosAtajos,

    // --- Las ventanas: importar, prompt maestro, vista previa, correcciones, ficha del
    // proyecto, atajos, acerca de, recuperación y conexión con agentes.
    //
    // Siete de estas claves llevan huecos, y **los que van con nombre se rellenan por ese
    // nombre**: cambiarlo en una traducción rompe el formateo. Los anónimos se rellenan
    // por posición, así que tampoco se pueden reordenar. Una prueba lo vigila.
    /// 🛟 Se encontró trabajo sin guardar
    ModalSeEncontroTrabajoSin,
    /// La sesión anterior terminó sin guardar los cambios.
    ModalLaSesionAnteriorTermino,
    /// Hay una copia automática {descripcion}.
    ModalHayUnaCopiaAutomatica,
    /// Contiene «{titulo_mapa}», con {total_nodos} nodos.
    ModalContieneTitulomapaConTotalnodos,
    /// 🛟 Recuperar ese trabajo
    ModalRecuperarEseTrabajo,
    /// Carga la copia automática y descarta el mapa de ejemplo
    ModalCargaLaCopiaAutomatica,
    /// Descartarla y empezar de cero
    ModalDescartarlaYEmpezarDe,
    /// Borra la copia automática. Esta acción no se puede deshacer
    ModalBorraLaCopiaAutomatica,
    /// La copia se guarda en la carpeta de datos de MMCelt, no junto a tus archivos.
    ModalLaCopiaSeGuarda,
    /// ℹ️ Acerca de MMCelt
    ModalAcercaDeMmcelt,
    /// 🧠 MMCelt
    ModalMmcelt,
    /// Mapas mentales para dirigir modelos de IA
    ModalMapasMentalesParaDirigir,
    /// Versión
    ModalVersion,
    /// Compilado
    ModalCompilado,
    /// Rama
    ModalRama,
    /// sí
    /// ⚠️ Se compiló con cambios sin guardar en el repositorio: este ejecutable no corresponde exac...
    ModalSeCompiloConCambios,
    /// Ejecutable en uso
    ModalEjecutableEnUso,
    /// (no se pudo determinar)
    ModalNoSePudoDeterminar,
    /// 📋 Copiar estos datos
    ModalCopiarEstosDatos,
    /// Útil para incluirlos al informar de un problema
    ModalUtilParaIncluirlosAl,
    /// También puedes comprobarlo sin abrir el programa, ejecutando «mmcelt --version» en la terminal.
    ModalTambienPuedesComprobarloSin,
    /// Datos de la compilación copiados al portapapeles
    ModalDatosDeLaCompilacion,
    /// 📥 Importar Mapa Mental desde IA (ChatGPT, Claude, Gemini)
    ModalImportarMapaMentalDesde,
    /// Pega a continuación el texto o bloque JSON generado por cualquier modelo de IA:
    ModalPegaAContinuacionEl,
    /// MMCelt interpretará automáticamente la estructura jerárquica, notas, estados, prioridades y ...
    ModalMmceltInterpretaraAutomaticamenteLa,
    /// ⚠️ Esto sustituye el mapa que tienes abierto, no lo añade. Antes de sustituirlo se guarda un...
    ModalEstoSustituyeElMapa,
    /// Pega aquí el JSON o esquema devuelto por la IA...
    ModalPegaAquiElJson,
    /// ✨ Sustituir el mapa por el de la IA
    ModalSustituirElMapaPor,
    /// importación desde IA
    ModalImportacionDesdeIa,
    /// Pega aquí con Ctrl + V la respuesta del modelo.
    ModalPegaAquiConCtrl,
    /// 📋 Instrucción Maestra para Modelos de IA
    ModalInstruccionMaestraParaModelos,
    /// Usa esta instrucción para que ChatGPT, Claude o Gemini conviertan cualquier conversación, pr...
    ModalUsaEstaInstruccionPara,
    /// 📋 Copiar Prompt al Portapapeles
    ModalCopiarPromptAlPortapapeles,
    /// Prompt maestro copiado al portapapeles
    ModalPromptMaestroCopiadoAl,
    /// 👁️ Vista Previa del Archivo .md para IA
    ModalVistaPreviaDelArchivo,
    /// Este es el documento estructurado con ingeniería de prompts que recibirá la IA:
    ModalEsteEsElDocumento,
    /// 📋 Copiar Todo el Markdown
    ModalCopiarTodoElMarkdown,
    /// Markdown copiado al portapapeles
    ModalMarkdownCopiadoAlPortapapeles,
    /// 💾 Guardar como Archivo .md
    ModalGuardarComoArchivoMd,
    /// Guardado en {}
    ModalGuardadoEn,
    /// Guardando el mapa…
    EstadoGuardandoElMapa,
    /// Abriendo el mapa…
    EstadoAbriendoElMapa,
    /// Buscando agentes…
    EstadoBuscandoAgentes,
    /// Preparando la sesión…
    EstadoPreparandoLaSesion,
    /// exportar el Markdown para IA
    ModalExportarElMarkdownPara,
    /// 🛑 Directivas de Corrección y Feedback para la IA
    ModalDirectivasDeCorreccionY,
    /// Usa este documento para devolverle a la IA el control del proyecto con tus correcciones exig...
    ModalUsaEsteDocumentoPara,
    /// Resalta automáticamente los nodos descartados, notas de corrección y decisiones validadas.
    ModalResaltaAutomaticamenteLosNodos,
    /// 📋 Copiar Directivas de Corrección
    ModalCopiarDirectivasDeCorreccion,
    /// Directivas de corrección copiadas al portapapeles
    ModalDirectivasDeCorreccionCopiadas,
    /// 💾 Guardar como Archivo
    ModalGuardarComoArchivo,
    /// guardar las directivas de corrección
    ModalGuardarLasDirectivasDe,
    /// 🧭 Visión del Creador y Metas del Proyecto (Para la IA)
    ModalVisionDelCreadorY,
    /// Proyecto e instrucciones para la IA
    ModalProyectoEInstruccionesIa,
    /// Proyecto
    PestanaProyectoIaProyecto,
    /// Instrucciones
    PestanaProyectoIaInstrucciones,
    /// Plantillas de encargo
    PestanaProyectoIaPlantillas,
    /// Vista completa
    PestanaProyectoIaVistaCompleta,
    /// Para empezar solo necesitas describir el proyecto.
    ProyectoIaAyudaInicial,
    /// Guardar el encargo actual como plantilla
    ProyectoIaGuardarComoPlantilla,
    /// Aplicar
    ProyectoIaAplicarPlantilla,
    /// Opción A: Desarrollo Estratégico y Plan de Acción (título limpio para interfaz)
    PlantillaEncargoOpcionA,
    /// Opción B: Aplicación de Correcciones y Reajuste de Rumbo (título limpio para interfaz)
    PlantillaEncargoOpcionB,
    /// Opción C: Resolución de Dudas y Auditoría de Riesgos (título limpio para interfaz)
    PlantillaEncargoOpcionC,
    /// Nombre de la plantilla...
    ProyectoIaNombrePlantillaHint,
    /// Plantilla guardada correctamente
    ProyectoIaPlantillaGuardadaAviso,
    /// Aviso de que las reglas o el encargo propios no se traducen al cambiar el idioma del
    /// documento.
    ProyectoIaTextosPropiosSinTraducir,
    /// Restaurar plantilla recomendada
    ProyectoIaRestaurarPlantilla,
    /// Contenido de la plantilla recomendada
    ProyectoIaPlantillaRecomendadaContenido,
    /// Idioma del documento para la IA
    ProyectoIaIdiomaDocumento,
    /// Carpeta de trabajo del proyecto
    ProyectoIaCarpetaTrabajo,
    /// Explicación sobre la carpeta de trabajo del proyecto y cómo cambiarla
    ProyectoIaExplicacionCarpetaTrabajo,
    /// No se han encontrado instrucciones nativas; explica dónde crearlas manualmente.
    ProyectoIaFuentesVacias,
    /// Fuente nueva
    ProyectoIaFuenteNueva,
    /// Fuente aceptada sin cambios
    ProyectoIaFuenteAceptada,
    /// Fuente modificada; requiere otra revisión
    ProyectoIaFuenteModificada,
    /// Aceptar esta versión
    ProyectoIaAceptarFuente,
    /// Versión aceptada anterior
    ProyectoIaVersionAnterior,
    /// Versión actual
    ProyectoIaVersionActual,
    /// La confirmación ha caducado
    ProyectoIaConfirmacionCaducada,
    /// No se pudo abrir «Proyecto e instrucciones» porque la carpeta de trabajo no es válida o no existe
    ProyectoIaErrorAlAbrir,
    /// Seleccione o confirme una carpeta de trabajo válida desde el menú «Inteligencia Artificial» -> «Conectar con mis IAs»
    ProyectoIaErrorAccionRecomendada,
    /// Aviso sobre la carpeta de trabajo
    ModalErrorAperturaProyectoTitulo,
    /// Conectar con mis IAs...
    BotonIrAConexiones,
    /// Aviso sobre mapa mental en la raíz de una unidad
    ModalMapaEnRaizTitulo,
    /// Explicación sobre por qué un mapa en raíz no puede ser un espacio de trabajo de IA
    ModalMapaEnRaizExplicacion,
    /// Mover este mapa a una carpeta de proyecto...
    BotonMoverMapaACarpeta,
    /// Crear un mapa nuevo dentro de una carpeta...
    BotonCrearNuevoEnCarpeta,
    /// Mantener en la raíz (sin funciones de IA)
    BotonMantenerEnRaizSinIa,
    /// Mapa mental trasladado correctamente a la carpeta de proyecto
    AvisoMapaMovidoConExito,
    /// Ya existe un archivo con el mismo nombre en la carpeta de destino
    ErrorDestinoYaExiste,
    /// No se pudo mover el archivo del mapa mental a la carpeta seleccionada
    ErrorNoSePudoMoverMapa,
    /// no se ha podido crear la carpeta de mapas que MMCelt usa por omisión
    MotivoNoSePudoCrearLaCarpetaPorDefecto,
    /// ¿Deseas trasladar el proyecto o guardar una copia?
    ModalGuardarComoOtraCarpetaTitulo,
    /// Explicación del diálogo al guardar como en una carpeta distinta
    ModalGuardarComoOtraCarpetaExplicacion,
    /// Guardar una copia aquí
    BotonGuardarCopiaAqui,
    /// Guardar y trabajar en la carpeta nueva
    BotonGuardarYTrabajarEnNueva,
    /// Título de la ventana que pregunta al cerrar con cambios sin guardar
    CierreConCambiosTitulo,
    /// Explicación de la ventana del cierre con cambios sin guardar
    CierreConCambiosExplicacion,
    /// Botón «Guardar» de la ventana del cierre
    CierreBotonGuardar,
    /// Botón «No guardar» de la ventana del cierre
    CierreBotonNoGuardar,
    /// Botón «Cancelar» de la ventana del cierre
    CierreBotonCancelar,
    /// (Sin carpeta de proyecto)
    ModalSinCarpetaDeProyecto,
    /// Esta información se colocará en la sección principal del Markdown para que la IA entienda co...
    ModalEstaInformacionSeColocara,
    /// 🎯 ¿Qué has intentado plasmar en este mapa? (Visión del Creador):
    ModalQueHasIntentadoPlasmar,
    /// Explica con tus propias palabras la esencia del proyecto, el problema que resuelves y por qu...
    ModalExplicaConTusPropias,
    /// 🏁 ¿Qué objetivos y resultados quieres conseguir con esta idea?:
    ModalQueObjetivosYResultados,
    /// Entregables esperados, métricas de éxito, hitos que la IA debe ayudarte a planificar...
    ModalEntregablesEsperadosMetricasDe,
    /// 👥 Público Objetivo / Contexto de Aplicación:
    ModalPublicoObjetivoContextoDe,
    /// Ej. Desarrolladores Rust, Emprendedores, Clientes B2B, Uso personal...
    ModalEjDesarrolladoresRustEmprendedores,
    /// 👤 Autor / Creador:
    ModalAutorCreador,
    /// ✅ Guardar Metadatos del Proyecto
    ModalGuardarMetadatosDelProyecto,
    /// Metadatos y visión del proyecto actualizados
    ModalMetadatosYVisionDel,
    /// ❓ Atajos de Teclado y Ayuda MMCelt
    ModalAtajosDeTecladoY,
    /// Atajos de Creación y Navegación
    ModalAtajosDeCreacionY,
    /// Añadir nodo hijo al nodo seleccionado
    ModalAnadirNodoHijoAl,
    /// Añadir nodo hermano (mismo nivel)
    ModalAnadirNodoHermanoMismo,
    /// Eliminar el nodo seleccionado y sus subramas
    ModalEliminarElNodoSeleccionado,
    /// Editar texto del nodo seleccionado
    ModalEditarTextoDelNodo,
    /// Arrastrar con Clic Central / Derecho
    ModalArrastrarConClicCentral,
    /// Moverse por el lienzo infinito (Paneo)
    ModalMoversePorElLienzo,
    /// Rueda del Ratón
    ModalRuedaDelRaton,
    /// Zoom In / Zoom Out
    ModalZoomInZoomOut,
    /// Empezar un mapa nuevo (del anterior queda copia)
    ModalEmpezarUnMapaNuevo,
    /// Guardar mapa mental (.mmcelt)
    ModalGuardarMapaMentalMmcelt,
    /// Exportar archivo Markdown (.md) para IA
    ModalExportarArchivoMarkdownMd,
    /// Centrar la vista en el nodo principal
    ModalCentrarLaVistaEn,
    /// Buscar un nodo por título o etiqueta
    ModalBuscarUnNodo,
    ModalDeshacerElUltimoCambio,
    ModalRehacerLoDeshecho,
    /// Agrandar o reducir toda la interfaz (letras, botones y paneles)
    ModalAgrandarOReducirToda,
    /// Devolver la interfaz a su tamaño normal
    ModalDevolverLaInterfazA,
    /// ¿Ves la aplicación pequeña en un televisor o una pantalla grande? Usa Ctrl + para agrandarla...
    ModalVesLaAplicacionPequena,
    /// Interoperabilidad con IA
    ModalInteroperabilidadConIa,
    /// Consejo que cita el rótulo completo para exportar Markdown desde el menú Archivo.
    ModalUsaElBotonExportar,
    /// Consejo que cita el rótulo completo para copiar el prompt maestro.
    ModalUsaPromptParaIa,
    /// Consejo que cita el rótulo completo para importar la respuesta de una IA.
    ModalUsaImportarDesdeIa,
    /// 🔗 Crear Relación Cruzada Transversal
    ModalCrearRelacionCruzadaTransversal,
    /// Desde el nodo: `{}`
    ModalDesdeElNodo,
    /// Seleccionar Nodo Destino:
    ModalSeleccionarNodoDestino,
    /// -- Elige nodo de destino --
    ModalEligeNodoDeDestino,
    /// Tipo de relación:
    ModalTipoDeRelacion,
    /// Motivo / Explicación del Vínculo:
    ModalMotivoExplicacionDelVinculo,
    /// Crear Relación
    ModalCrearRelacion,
    /// {}: {nombre_de_la_relacion}
    ModalNombredelarelacion,
    /// 🔌 Conectar MMCelt con mis IAs
    ModalConectarMmceltConMis,
    /// Registra MMCelt en tus agentes de IA para que puedan leer y escribir tus mapas mentales dire...
    ModalRegistraMmceltEnTus,
    /// No hace falta instalar nada más: se registra este mismo programa.
    ModalNoHaceFaltaInstalar,
    /// Carpeta de trabajo
    ModalCarpetaDeTrabajo,
    /// Los agentes solo podrán leer y escribir dentro de esta carpeta. Cualquier ruta fuera de ella...
    ModalLosAgentesSoloPodran,
    /// No se encontró ningún agente de IA en este equipo.
    ModalNoSeEncontroNingun,
    /// MMCelt reconoce Claude Code, Codex CLI y Antigravity CLI (agy).
    ModalMmceltReconoceClaudeCode,
    /// Instala alguno y pulsa «Volver a buscar»: no hace falta reiniciar MMCelt.
    ModalInstalaAlgunoYPulsa,
    /// Agentes encontrados
    ModalAgentesEncontrados,
    /// 🔄 Volver a buscar
    ModalVolverABuscar,
    /// Busca de nuevo, por si has instalado algún agente
    ModalBuscaDeNuevoPor,
    /// ⚠️ Después de conectar o desconectar, cierra y vuelve a abrir el agente: ninguno relee su co...
    ModalDespuesDeConectarO,
    /// Búsqueda de agentes actualizada
    ModalBusquedaDeAgentesActualizada,
    /// El archivo se creará al conectar.
    ModalElArchivoSeCreara,
    /// Desconectar
    ModalDesconectar,
    /// Quita MMCelt de este agente
    ModalQuitaMmceltDeEste,
    /// 🔌 Conectar
    ModalConectar,
    /// Registra MMCelt en este agente
    ModalRegistraMmceltEnEste,
    /// crear la carpeta de trabajo
    ModalCrearLaCarpetaDe,
    /// conectado con
    ModalConectadoCon,
    /// conectado
    ModalConectado,
    /// ⚠ conectado a otra carpeta
    ModalConectadoAOtraCarpeta,
    /// La configuración del agente tiene una entrada de otra copia de MMCelt.
    ModalRegistradoPorOtraCopia,
    /// Botón que vuelve a registrar MMCelt cuando lo registró otra copia.
    ModalActualizarLaConexion,
    /// Su configuración autoriza esta otra carpeta:
    ModalApuntaALaCarpeta,
    /// 🔄 Actualizar la carpeta
    ModalActualizarLaCarpeta,
    /// Programa: {}
    ModalProgramaDelAgente,
    /// detectado automáticamente
    ModalProgramaDetectado,
    /// elegido a mano
    ModalProgramaElegidoAMano,
    /// No se ha encontrado el programa de este agente.
    ModalProgramaNoEncontrado,
    /// 📂 Cambiar ruta...
    ModalCambiarRuta,
    /// Elige a mano el programa de este agente si está instalado en otra carpeta
    ModalCambiarRutaAyuda,
    /// Usar la detección
    ModalUsarLaDeteccion,
    ModalCuentaDelAgente,
    ModalAnadirCuenta,
    ModalAnadirCuentaAyuda,
    ModalElegirCarpetaDeCuenta,
    /// Motivo de no añadir una cuenta a mano: la herramienta no lo admite
    ModalAltaNoAdmitida,
    /// Motivo de no añadir una cuenta a mano: la carpeta ya es una cuenta
    ModalAltaCarpetaYaUsada,
    ModalQuitarCuenta,
    ModalQuitarCuentaAyuda,
    /// Descripción de Claude Code en su ficha
    AgenteDescripcionClaudeCode,
    /// Descripción de Codex CLI en su ficha
    AgenteDescripcionCodexCli,
    /// Descripción de Antigravity CLI en su ficha
    AgenteDescripcionAgy,
    /// Título del error al guardar las preferencias
    ModalPreferenciasNoGuardadas,
    /// Documento para la IA: título e introducción de cómo devolver el trabajo
    ContratoDevolverIntroduccion,
    /// Documento para la IA: herramientas en orden y reglas de identidad
    ContratoDevolverFlujo,
    /// La ruta elegida «{}» no existe o no es un programa; se usa la detección automática.
    ModalRutaElegidaNoValida,
    /// Elige el programa de {}
    ModalElegirProgramaDe,
    /// desconectado de
    ModalDesconectadoDe,
    /// MMCelt {accion} {}. Reinícialo para que surta efecto.
    ModalMmceltAccionReinicialoPara,
    /// Copia de seguridad: {}
    ModalCopiaDeSeguridad,
    /// conectar con un agente de IA
    ModalConectarConUnAgente,
    /// desconectar de un agente de IA
    ModalDesconectarDeUnAgente,
    /// Mapa Mental MMCelt (*.mmcelt, *.json)
    ModalMapaMentalMmceltMmcelt,
    /// Guardar Mapa Mental
    ModalGuardarMapaMental,
    /// Abrir Mapa Mental
    ModalAbrirMapaMental,
    /// Exportar Markdown Optimizado para IA
    ModalExportarMarkdownOptimizadoPara,
    /// Archivo Markdown (*.md)
    ModalArchivoMarkdownMd,

    // --- El inspector de nodo (panel lateral derecho) ---
    //
    // Tres de estas claves NO llevan el nombre de la tecla dentro del texto:
    // `InspectorBotonHijoAyuda`, `InspectorBotonHermanoAyuda` e
    // `InspectorBotonEliminarAyuda` se muestran componiendo el paréntesis en
    // `sidebar.rs`, para que la tecla no pueda quedar en un idioma distinto del rótulo.
    /// 👈 Selecciona un nodo
    InspectorSeleccionaUnNodo,
    /// Haz clic en cualquier nodo del mapa mental para editar sus detalles, notas para la IA, etiquetas y estado.
    InspectorSeleccionaUnNodoDetalle,
    /// 📝 Inspector de Nodo
    InspectorTitulo,
    /// Título del Concepto:
    InspectorTituloDelConcepto,
    /// Rol:
    InspectorRol,
    /// Ver guía sobre roles arquitectónicos
    InspectorRolAyuda,
    /// 📁 Archivo/Ruta:
    InspectorArchivoRuta,
    /// ej. src/auth/jwt.rs
    InspectorArchivoRutaPista,
    /// Ver cómo vincular archivos de código
    InspectorArchivoRutaAyuda,
    /// Estado:
    InspectorEstado,
    /// Ver guía sobre estados y progreso
    InspectorEstadoAyuda,
    /// Control Humano:
    InspectorControlHumano,
    /// Ver guía sobre control humano y correcciones a la IA
    InspectorControlHumanoAyuda,
    /// 🛑 Corrección / Instrucción Exigida a la IA:
    InspectorCorreccionExigida,
    /// Explica aquí qué debe cambiar o corregir la IA en su trabajo...
    InspectorCorreccionExigidaPista,
    /// Prioridad:
    InspectorPrioridad,
    /// 🏷️ Etiquetas / Tags:
    InspectorEtiquetas,
    /// Clic para eliminar tag
    InspectorEliminarTagAyuda,
    /// Añadir tag (ej. frontend)...
    InspectorAnadirTagPista,
    /// 📝 Explicación y Contexto para la IA:
    InspectorExplicacionParaLaIa,
    /// Estas notas serán leídas por el modelo de IA para expandir la idea.
    InspectorNotasLeidasPorLaIa,
    /// Escribe aquí el contexto a fondo, requisitos, dudas, o detalles técnicos que quieres que la IA analice y desarrolle...
    InspectorNotasPista,
    /// ➕ Hijo
    InspectorBotonHijo,
    /// Añadir hijo
    InspectorBotonHijoAyuda,
    /// ➕ Hermano
    InspectorBotonHermano,
    /// Añadir hermano
    InspectorBotonHermanoAyuda,
    /// 🔗 Conexión
    InspectorBotonConexion,
    /// Crear conexión cruzada
    InspectorBotonConexionAyuda,
    /// 🗑️ Eliminar
    InspectorBotonEliminar,
    /// Eliminar nodo
    InspectorBotonEliminarAyuda,
    /// 🔗 Relaciones Cruzadas:
    InspectorRelacionesCruzadas,
    /// Ver guía sobre dependencias cruzadas
    InspectorRelacionesCruzadasAyuda,
    /// Motivo:
    InspectorMotivo,
    /// 💡 Consejos y Acciones Rápidas:
    InspectorConsejosYAcciones,
    /// 🎯 Centrar Vista
    InspectorCentrarVista,
    /// ✨ Reorganizar
    InspectorReorganizar,
    /// 🧭 Editar Visión
    InspectorEditarVision,
    /// Cambiar tema de ayuda:
    AyudaCambiarTema,
    /// 🧭 Ficha del Proyecto
    FichaProyectoTitulo,
    /// Ver guía sobre la visión del creador
    FichaProyectoAyuda,
    /// Título del Proyecto:
    FichaProyectoTituloDelProyecto,
    /// Visión del Creador:
    FichaProyectoVisionDelCreador,
    /// ⚠️ Sin visión explicada aún. Haz clic abajo para detallarla.
    FichaProyectoSinVision,
    /// ✏️ Editar Visión y Objetivos
    FichaProyectoEditarVisionYObjetivos,
    /// Abrir panel completo de metas para la IA
    FichaProyectoEditarVisionAyuda,

    /// ### 🛑 INSTRUCCIÓN DE CORRECCIÓN Y REAJUSTE DE PROYECTO PARA LA IA
    MdInstruccionDeCorreccionY,
    /// He revisado el mapa mental del proyecto **\"{}\"** en MMCelt y he introducido modificaciones...
    MdHeRevisadoElMapa,
    /// Todo el mapa mental ha sido validado satisfactoriamente. Procede con el siguiente hito de de...
    MdTodoElMapaMental,
    /// Por favor, acata estrictamente los siguientes cambios en tu código/desarrollo:
    MdPorFavorAcataEstrictamente,
    /// - **Sobre `{}`**:
    MdSobreN,
    /// 👉 **Mi corrección:** {}
    MdMiCorreccionN,
    /// ⛔ **Esta opción está totalmente descartada.**
    MdEstaOpcionEstaTotalmente,
    /// Adjunto el mapa mental completo actualizado para tu contexto a continuación:  ---
    MdNadjuntoElMapaMental,
    /// ### 🎯 NODO CENTRAL: {}{}
    MdNodoCentralNN,
    /// #### 🏛️ Pilar: {} {} [{}] [Prioridad: {}]{}{}
    MdPilarPrioridadNN,
    /// {}- **Elemento:** `{}` {} [{}] [Prioridad: {}]{}{}
    MdElementoPrioridadN,
    /// {}> 📝 **Notas:** {}
    MdNotasNN,
    /// DOCUMENTO DE MAPA MENTAL ESTRUCTURADO PARA PROCESAMIENTO CON INTELIGENCIA ARTIFICIAL
    MdDocumentoDeMapaMental,
    /// Generado por: MMCelt MindMap Engine
    MdGeneradoPorMmceltMindmap,
    /// Objetivo: Servir como especificación semántica completa para que un LLM (Claude, GPT, Gemini...
    MdObjetivoServirComoEspecificacion,
    /// comprenda a fondo la idea del creador, analice su viabilidad y asista en su desarrollo.
    MdComprendaAFondoLa,
    /// # 🧠 MAPA MENTAL DEL PROYECTO: {}
    MdMapaMentalDelProyecto,
    /// ## 🧭 1. VISIÓN DEL CREADOR Y CONTEXTO DEL PROYECTO
    MdVisionDelCreadorY,
    /// > **INSTRUCCIÓN PARA LA IA:** Lee detenidamente esta sección. Representa la intención genuin...
    MdInstruccionParaLaIa,
    /// ### 🎯 Lo que el Creador ha Intentado Plasmar (Visión):
    MdLoQueElCreador,
    /// *No especificado explícitamente en los metadatos globales. Consulta la jerarquía del mapa me...
    MdNoEspecificadoExplicitamenteEn,
    /// ### 🏁 Objetivos y Resultados Deseados:
    MdObjetivosYResultadosDeseados,
    /// ### 👥 Contexto de Aplicación / Público Objetivo:
    MdContextoDeAplicacionPublico,
    /// ## 📊 2. RESUMEN EJECUTIVO Y MÉTRICAS DEL MAPA
    MdResumenEjecutivoYMetricas,
    /// (sin nodo raíz)
    MdSinNodoRaiz,
    /// - **Idea / Nodo Raíz:** `{}`
    MdIdeaNodoRaizN,
    /// - **Total de Nodos / Ramas:** {}
    MdTotalDeNodosRamas,
    /// - **Pilares Estratégicos Principales:** {}
    MdPilaresEstrategicosPrincipalesN,
    /// - **Relaciones Cruzadas (Transversales):** {}
    MdRelacionesCruzadasTransversalesN,
    /// - **Última Actualización:** {}
    MdUltimaActualizacionN,
    /// - **Etiquetas Globales:** {}
    MdEtiquetasGlobalesN,
    /// **Desglose por Estado:**
    MdNDesglosePorEstado,
    /// - 💡 Ideas por madurar: {}
    MdIdeasPorMadurarN,
    /// - 🔍 En investigación: {}
    MdEnInvestigacionN,
    /// - ⏳ En progreso / desarrollo: {}
    MdEnProgresoDesarrolloN,
    /// - ❓ Dudas o bloqueos: {}
    MdDudasOBloqueosN,
    /// - ✅ Completados / validados: {}
    MdCompletadosValidadosNN,
    /// ## 🌳 3. ESTRUCTURA JERÁRQUICA DETALLADA
    MdEstructuraJerarquicaDetalladaN,
    /// > La siguiente jerarquía refleja la descomposición paso a paso de los conceptos, con sus not...
    MdLaSiguienteJerarquiaRefleja,
    /// ## 🛡️ 4. CONTROL Y DIRECTIVAS DE CORRECCIÓN DEL USUARIO (HUMAN-IN-THE-LOOP)
    MdNControlYDirectivas,
    /// > **OBLIGATORIO PARA LA IA:** El usuario ha revisado este mapa mental y ha establecido las s...
    MdObligatorioParaLaIa,
    /// ### ⚠️ CORRECCIONES Y CAMBIOS EXIGIDOS POR EL USUARIO:
    MdCorreccionesYCambiosExigidos,
    /// - **Nodo afectado:** `{}`
    MdNodoAfectadoN,
    /// - **Estado de revisión:** {}
    MdEstadoDeRevisionN,
    /// - 🛑 **Instrucción de corrección del usuario:**     > {}
    MdInstruccionDeCorreccionDel,
    /// - ⛔ **Atención:** Este enfoque ha sido **DESCARTADO** por el usuario. No insistas en esta vía.
    MdAtencionEsteEnfoqueHa,
    /// ### 🤖 DESCARTADOS POR LA IA, PENDIENTES DE REVISIÓN HUMANA: (y su aviso)
    MdDescartadosPorLaIaPendientes,
    /// - `{}`: descartado por la IA, pendiente de revisión humana.
    MdDescartadoPorLaIaN,
    /// ### ⏳ CORRECCIONES YA ATENDIDAS, PENDIENTES DE REVISIÓN: (y su aviso)
    MdCorreccionesAtendidasPendientes,
    /// - `{}`: corrección atendida, pendiente de revisión.
    MdCorreccionAtendidaN,
    /// ### ✅ RAMAS Y DECISIONES APROBADAS POR EL USUARIO:
    MdRamasYDecisionesAprobadas,
    /// - `{}`: Validado y autorizado para proceder.
    MdValidadoYAutorizadoPara,
    /// ## 🔗 5. MATRIZ DE RELACIONES CRUZADAS Y DEPENDENCIAS
    MdNMatrizDeRelaciones,
    /// | Nodo Origen | Relación | Nodo Destino | Motivo / Detalle |
    MdNodoOrigenRelacionNodo,
    /// Desconocido
    MdDesconocido,
    /// ➡️ **Depende de**
    MdDependeDe,
    /// 💡 *Inspirado por*
    MdInspiradoPor,
    /// ⛔ **Bloquea a**
    MdBloqueaA,
    /// 🔀 *Alternativa a*
    MdAlternativaA,
    /// ✨ *Sinergia con*
    MdSinergiaCon,
    /// ## ❓ 6. PUNTOS DE DECISIÓN, DUDAS Y BLOQUEOS A RESOLVER
    MdPuntosDeDecisionDudas,
    /// > **ÁREA DE ATENCIÓN PRIORITARIA PARA LA IA:** El usuario ha señalado las siguientes incógni...
    MdAreaDeAtencionPrioritaria,
    /// - **Prioridad:** {}
    MdPrioridadN,
    /// - **Perteneciente al pilar:** `{}`
    MdPertenecienteAlPilarN,
    /// - **Detalles / Pregunta formulada:**   > {}
    MdDetallesPreguntaFormuladaN,
    /// - **Detalles:** *Sin notas adicionales registradas.*
    MdDetallesSinNotasAdicionales,
    /// ## 📐 7. DIAGRAMA VISUAL MERMAID (GRAFO)
    MdDiagramaVisualMermaidGrafo,
    /// ## 💡 8. PROMPTS DE ACCIÓN SUGERIDOS PARA LA IA
    MdPromptsDeAccionSugeridos,
    /// Copia y pega cualquiera de las siguientes instrucciones para comenzar a trabajar directament...
    MdCopiaYPegaCualquiera,
    /// ### Opción A: Desarrollo Estratégico y Plan de Acción
    MdOpcionADesarrolloEstrategico,
    /// Actúa como un Consultor Estratégico y Arquitecto Principal. He compartido contigo el mapa me...
    MdActuaComoUnConsultor,
    /// Basándote en mi visión y en los pilares definidos, elabora un Plan de Ejecución detallado di...
    MdBasandoteEnMiVision,
    /// ### Opción B: Aplicación de Correcciones y Reajuste de Rumbo
    MdOpcionBAplicacionDe,
    /// He revisado el mapa mental de \"{}\" en MMCelt y he marcado correcciones en la sección 4 '...
    MdHeRevisadoElMapa2,
    /// ### Opción C: Resolución de Dudas y Auditoría de Riesgos
    MdOpcionCResolucionDe,
    /// Revisa específicamente la sección '6. PUNTOS DE DECISIÓN, DUDAS Y BLOQUEOS A RESOLVER' de mi...
    MdRevisaEspecificamenteLaSeccion,
    // --- Claves del barrido COD-011: mapa inicial, plantillas, ejemplos y avisos ---
    /// Título del mapa inicial por defecto
    MapaInicialTitulo,
    /// Nombre del proyecto por defecto
    MapaInicialNombreProyecto,
    /// Título del nodo raíz en el mapa inicial
    MapaInicialIdeaCentral,
    /// Pilar de arquitectura en el mapa inicial
    MapaInicialPilarArquitectura,
    /// Notas del pilar de arquitectura
    MapaInicialNotaArquitectura,
    /// Pilar de objetivos en el mapa inicial
    MapaInicialPilarObjetivos,
    /// Etiqueta temática para arquitectura/tecnología en el mapa inicial
    MapaInicialTagTech,
    /// Etiqueta temática para objetivos en el mapa inicial
    MapaInicialTagObjetivo,
    /// Pilar de dudas en el mapa inicial
    MapaInicialPilarDudas,
    /// Notas del pilar de dudas
    MapaInicialNotaDudas,
    /// Título por omisión al crear un nodo hijo
    NodoNuevaIdea,
    /// Título por omisión al crear un nodo hermano
    NodoNuevoHermano,
    /// Nombre por omisión al crear un nuevo proyecto vacío
    ArchivoNuevoProyectoDefecto,
    /// Mensaje inicial en la barra de estado al arrancar
    MensajeBienvenida,
    /// Aviso de trabajo sin guardar previo
    MensajeTrabajoPrevioEncontrado,
    /// Aviso al autoajustar escala por resolución de pantalla
    AvisoSugerenciaEscalaInicial,
    /// Mensaje de estado al cambiar escala
    AvisoTamanoInterfazAjustado,
    /// Aviso de autoguardado satisfactorio
    AvisoAutoguardadoOk,
    /// Aviso de error en autoguardado
    AvisoAutoguardadoError,
    /// Mensaje al recuperar trabajo
    AvisoTrabajoRecuperado,
    /// Mensaje al descartar recuperación
    AvisoRecuperacionDescartada,
    /// Mensaje al añadir hijo
    AvisoNodoHijoAnadido,
    /// Mensaje al añadir hermano
    AvisoNodoHermanoAnadido,
    /// Aviso de que la raíz no se elimina
    AvisoNoEliminarRaiz,
    /// Mensaje al eliminar un nodo
    AvisoNodoEliminado,
    /// Métricas en la barra de estado
    BarraMetricasEstado,
    /// Etiqueta de commit en la ventana Acerca De
    ModalCommit,
    /// Contexto de error para guardar el mapa mental
    ContextoGuardarMapaMental,
    /// Contexto de error para abrir el mapa mental
    ContextoAbrirMapaMental,
    /// Contexto de error para escanear la carpeta de código
    ContextoEscanearCarpeta,
    /// Nombre por defecto del repositorio escaneado
    EscaneoRepositorioDefecto,
    /// Título del mapa generado por escaneo
    EscaneoEstructuraDe,
    /// Visión generada para el escaneo
    EscaneoVision,
    /// Objetivos generados para el escaneo
    EscaneoObjetivos,
    /// Título del proyecto de arquitectura limpia
    PlantillaLimpiaTituloDefecto,
    /// Capa de dominio
    PlantillaLimpiaCapaDominio,
    /// Notas de la capa de dominio
    PlantillaLimpiaNotaDominio,
    /// Entidades y modelos de dominio
    PlantillaLimpiaEntidades,
    /// Reglas de negocio de dominio
    PlantillaLimpiaReglasNegocio,
    /// Capa de aplicación
    PlantillaLimpiaCapaAplicacion,
    /// Notas de la capa de aplicación
    PlantillaLimpiaNotaAplicacion,
    /// Servicios de aplicación
    PlantillaLimpiaServiciosApp,
    /// Puertos e interfaces
    PlantillaLimpiaPuertosApp,
    /// Capa de infraestructura
    PlantillaLimpiaCapaInfraestructura,
    /// Notas de infraestructura
    PlantillaLimpiaNotaInfraestructura,
    /// Repositorios SQL
    PlantillaLimpiaRepositoriosSql,
    /// Clientes HTTP externos
    PlantillaLimpiaClientesExternos,
    /// Capa de presentación
    PlantillaLimpiaCapaPresentacion,
    /// Notas de presentación
    PlantillaLimpiaNotaPresentacion,
    /// Rutas HTTP
    PlantillaLimpiaRutasHttp,
    /// Middlewares de presentación
    PlantillaLimpiaMiddlewares,
    /// Motivo de relación repositorio
    PlantillaLimpiaRelacionRepo,
    /// Motivo de relación caso de uso
    PlantillaLimpiaRelacionCasoUso,
    /// Título del proyecto fullstack
    PlantillaFullstackTituloDefecto,
    /// Bloque frontend
    PlantillaFullstackFrontend,
    /// Componentes UI
    PlantillaFullstackComponentesUi,
    /// Gestión de estado
    PlantillaFullstackEstadoCache,
    /// Cliente API
    PlantillaFullstackClienteApi,
    /// Bloque backend
    PlantillaFullstackBackend,
    /// Endpoints backend
    PlantillaFullstackEndpoints,
    /// Autenticación
    PlantillaFullstackAutenticacion,
    /// Bloque base de datos
    PlantillaFullstackBaseDatos,
    /// Esquemas de tablas
    PlantillaFullstackEsquemasTablas,
    /// Migraciones e índices
    PlantillaFullstackMigraciones,
    /// Bloque devops
    PlantillaFullstackDevOps,
    /// Docker
    PlantillaFullstackDockerfile,
    /// CI/CD Pipeline
    PlantillaFullstackCiCd,
    /// Motivo relación endpoints
    PlantillaFullstackRelacionEndpoints,
    /// Motivo relación DB
    PlantillaFullstackRelacionDb,
    /// Autor del ejemplo ahorcado
    EjemploAhorcadoAutor,
    /// Visión del ejemplo ahorcado
    EjemploAhorcadoVision,
    /// Metas del ejemplo ahorcado
    EjemploAhorcadoMetas,
    /// Contexto del ejemplo ahorcado
    EjemploAhorcadoContexto,
    /// Título del nodo raíz del ahorcado
    EjemploAhorcadoRaizTitulo,
    /// Notas del nodo raíz del ahorcado
    EjemploAhorcadoRaizNotas,
    /// Lógica del juego
    EjemploAhorcadoLogica,
    /// Notas de lógica
    EjemploAhorcadoLogicaNotas,
    /// Estado de la partida
    EjemploAhorcadoEstado,
    /// Notas del estado
    EjemploAhorcadoEstadoNotas,
    /// Procesar un intento
    EjemploAhorcadoIntento,
    /// Notas de intento
    EjemploAhorcadoIntentoNotas,
    /// Fin de partida
    EjemploAhorcadoFin,
    /// Notas fin de partida
    EjemploAhorcadoFinNotas,
    /// Interfaz del juego
    EjemploAhorcadoInterfaz,
    /// Notas de interfaz
    EjemploAhorcadoInterfazNotas,
    /// Dibujo del ahorcado
    EjemploAhorcadoDibujo,
    /// Notas del dibujo
    EjemploAhorcadoDibujoNotas,
    /// Entrada del jugador
    EjemploAhorcadoEntrada,
    /// Notas de entrada
    EjemploAhorcadoEntradaNotas,
    /// Versión gráfica
    EjemploAhorcadoGrafica,
    /// Notas versión gráfica
    EjemploAhorcadoGraficaNotas,
    /// Banco de palabras
    EjemploAhorcadoPalabras,
    /// Notas banco palabras
    EjemploAhorcadoPalabrasNotas,
    /// Origen de las palabras
    EjemploAhorcadoOrigen,
    /// Notas origen palabras
    EjemploAhorcadoOrigenNotas,
    /// Niveles de dificultad
    EjemploAhorcadoDificultad,
    /// Notas dificultad
    EjemploAhorcadoDificultadNotas,
    /// Estadísticas del juego
    EjemploAhorcadoEstadisticas,
    /// Notas estadísticas
    EjemploAhorcadoEstadisticasNotas,
    /// Pruebas del juego
    EjemploAhorcadoPruebas,
    /// Notas pruebas
    EjemploAhorcadoPruebasNotas,
    /// Relación lógica pruebas
    EjemploAhorcadoRelacionLogica,
    /// Relación dibujos fin
    EjemploAhorcadoRelacionDibujos,
    /// Relación dificultad origen
    EjemploAhorcadoRelacionDificultad,
    /// Visión negocio comida
    EjemploNegocioVision,
    /// Metas negocio comida
    EjemploNegocioMetas,
    /// Contexto negocio comida
    EjemploNegocioContexto,
    /// Título raíz negocio comida
    EjemploNegocioRaizTitulo,
    /// Notas raíz negocio comida
    EjemploNegocioRaizNotas,
    /// Producto
    EjemploNegocioProducto,
    /// Notas producto
    EjemploNegocioProductoNotas,
    /// Carta semanal
    EjemploNegocioCarta,
    /// Notas carta semanal
    EjemploNegocioCartaNotas,
    /// Raciones individual o familiar
    EjemploNegocioRaciones,
    /// Notas raciones
    EjemploNegocioRacionesNotas,
    /// Envases
    EjemploNegocioEnvases,
    /// Notas envases
    EjemploNegocioEnvasesNotas,
    /// Legalidad y permisos
    EjemploNegocioLegal,
    /// Notas legal
    EjemploNegocioLegalNotas,
    /// Cocina propia o alquiler
    EjemploNegocioCocinaPropia,
    /// Notas cocina propia
    EjemploNegocioCocinaPropiaNotas,
    /// Carné manipulador
    EjemploNegocioManipulador,
    /// Notas manipulador
    EjemploNegocioManipuladorNotas,
    /// Alta como autónomo
    EjemploNegocioAutonomo,
    /// Notas autónomo
    EjemploNegocioAutonomoNotas,
    /// Números y costes
    EjemploNegocioFinanzas,
    /// Notas finanzas
    EjemploNegocioFinanzasNotas,
    /// Coste por ración
    EjemploNegocioCosteRacion,
    /// Notas coste por ración
    EjemploNegocioCosteRacionNotas,
    /// Precio de venta
    EjemploNegocioPrecioVenta,
    /// Notas precio venta
    EjemploNegocioPrecioVentaNotas,
    /// Inversión inicial
    EjemploNegocioInversionInicial,
    /// Notas inversión inicial
    EjemploNegocioInversionInicialNotas,
    /// Cómo llegar a los clientes
    EjemploNegocioClientes,
    /// Notas clientes
    EjemploNegocioClientesNotas,
    /// Canal de clientes
    EjemploNegocioCanalClientes,
    /// Notas canal clientes
    EjemploNegocioCanalClientesNotas,
    /// Cómo se hacen los pedidos
    EjemploNegocioPedidos,
    /// Notas pedidos
    EjemploNegocioPedidosNotas,
    /// Plataformas de reparto
    EjemploNegocioPlataformas,
    /// Notas plataformas
    EjemploNegocioPlataformasNotas,
    /// Preparación y reparto
    EjemploNegocioOperaciones,
    /// Notas operaciones
    EjemploNegocioOperacionesNotas,
    /// Relación cocina coste
    EjemploNegocioRelacionCocinaCoste,
    /// Relación ración precio
    EjemploNegocioRelacionRacionPrecio,
    /// Relación precio coste
    EjemploNegocioRelacionPrecioCoste,
    /// Relación plataforma margen
    EjemploNegocioRelacionPlataformaMargen,
    /// Relación pedidos canal
    EjemploNegocioRelacionPedidosCanal,

    // -- Nombres de los temas visuales --
    /// Tema de fondo oscuro.
    TemaOscuro,
    /// Tema de fondo claro.
    TemaClaro,
    /// Tema de alto contraste.
    TemaAltoContraste,

    // -- Título de la ventana y ventana «Acerca de» --
    /// Título de la ventana principal; el hueco `{}` es la versión.
    TituloDeLaVentana,
    /// Rótulo de la fecha de compilación.
    VersionCompilado,
    /// Rótulo de la rama de git desde la que se compiló.
    VersionRama,
    /// Aviso de que el ejecutable se compiló con cambios sin confirmar.
    VersionArbolSucio,
    /// Rótulo de la ruta del ejecutable que se está ejecutando.
    VersionEjecutable,

    // -- Nombres de archivo propuestos al exportar --
    /// Sufijo del archivo de correcciones para la IA.
    SufijoArchivoCorrecciones,

    // -- Nombres de tecla que cambian con el idioma --
    /// La tecla del tabulador.
    TeclaTabulador,
    /// La tecla de confirmar.
    TeclaIntro,

    /// Nombre del proyecto cuando su carpeta no tiene nombre propio.
    ProyectoSinNombreDeCarpeta,

    // -- Qué se estaba haciendo cuando un archivo no tenía el formato esperado --
    /// Al preparar el mapa para guardarlo.
    FormatoAlSerializarProyecto,
    /// Al interpretar el mapa leído del disco.
    FormatoAlInterpretarMapa,
    /// Al preparar la copia de recuperación.
    FormatoAlSerializarRecuperacion,
    /// Al leer la copia de recuperación.
    FormatoAlLeerRecuperacion,
    /// Al leer la configuración de agentes del proyecto.
    FormatoAlLeerConfiguracionAgentes,
    /// Al guardar la configuración de agentes del proyecto.
    FormatoAlGuardarConfiguracionAgentes,
    /// Al preparar las preferencias para guardarlas.
    FormatoAlSerializarPreferencias,
    /// Al leer la identidad del proyecto.
    FormatoAlLeerIdentidadProyecto,
    /// Al guardar la identidad del proyecto.
    FormatoAlGuardarIdentidadProyecto,
    /// Al interpretar el mapa que otro programa cambió en el disco.
    FormatoAlInterpretarCambioExterno,
    /// Al leer el archivo de configuración de un agente; `{}` es su ruta.
    FormatoAlLeerConfiguracionDelAgente,
    /// Al preparar la configuración de un agente para escribirla.
    FormatoAlGenerarConfiguracionDelAgente,
    /// Al preparar el expediente de una sesión para guardarlo.
    FormatoAlSerializarExpedienteSesion,
    /// Al preparar el estado de una sesión para guardarlo.
    FormatoAlSerializarEstadoSesion,
    /// Al releer el expediente de una sesión para comprobar que no ha cambiado.
    FormatoAlValidarExpedienteSesion,
    /// Al preparar los datos de un nodo para exportarlo.
    FormatoAlPrepararDatosDeNodo,
    /// Al preparar los datos del proyecto para exportarlo.
    FormatoAlPrepararDatosDeProyecto,
    /// Al leer el recibo que deja un agente al devolver su trabajo; `{}` es su ruta.
    FormatoAlLeerReciboDevolucion,
    /// Qué se intentaba cuando no se pudo abrir el proyecto y sus instrucciones para la IA.
    ContextoAbrirProyectoIa,

    // -- Copia de recuperación --
    /// Copia de un mapa con archivo; huecos `{fecha}`, `{hora}` y `{nombre}`.
    RecuperacionDelArchivo,
    /// Copia de un mapa que nunca se guardó; huecos `{fecha}` y `{hora}`.
    RecuperacionSinArchivo,
    /// Frase de la ayuda que sustituye a la que cita el intervalo cuando el autoguardado está
    /// desactivado.
    AyudaAutoguardadoDesactivado,

    // -- Etiquetas de los nodos de los ejemplos --
    /// Etiqueta «núcleo» del ejemplo del ahorcado.
    EtiquetaEjemploNucleo,
    /// Etiqueta «datos» del ejemplo del ahorcado.
    EtiquetaEjemploDatos,
    /// Etiqueta «calidad» del ejemplo del ahorcado.
    EtiquetaEjemploCalidad,
    /// Etiqueta «producto» del ejemplo del negocio.
    EtiquetaEjemploProducto,
    /// Etiqueta «finanzas» del ejemplo del negocio.
    EtiquetaEjemploFinanzas,
    /// Etiqueta «operaciones» del ejemplo del negocio.
    EtiquetaEjemploOperaciones,

    // -- Nodos que un fallo estructural no puede nombrar --
    /// No se sabe qué nodo es.
    NodoDesconocido,
    /// No hay ningún nodo: el nodo no declara padre.
    NodoNinguno,

    // -- Nombres visibles del estado de revisión de un nodo --
    /// El nodo no tiene ninguna marca de revisión.
    RevisionSinMarcar,
    /// El nodo lo escribió una IA y nadie lo ha revisado.
    RevisionGeneradaPorIa,
    /// El nodo espera la revisión de la persona.
    RevisionPendiente,
    /// La persona aprobó el nodo.
    RevisionAprobadaPorHumano,
    /// La persona exige corregir el nodo.
    RevisionRequiereCorreccion,

    // -- Nombres visibles de los modos de disposición del lienzo --
    /// Árbol equilibrado a izquierda y derecha de la raíz.
    DisposicionArbolBalanceado,
    /// Disposición radial alrededor de la raíz.
    DisposicionRadial,
    /// Posición libre: cada nodo queda donde lo deja la persona. El aviso del arrastre cita
    /// este nombre dentro de una frase, así que tiene que coincidir con él en cada idioma.
    DisposicionLibre,

    // -- Nombres visibles del estado de trabajo de un nodo --
    /// Concepto incipiente o propuesta inicial.
    EstadoNodoIdea,
    /// En análisis o estudio de viabilidad.
    EstadoNodoInvestigando,
    /// En desarrollo activo.
    EstadoNodoEnProgreso,
    /// Bloqueo o duda que pide una decisión.
    EstadoNodoDudaBloqueo,
    /// Trabajo terminado.
    EstadoNodoCompletado,
    /// Opción descartada.
    EstadoNodoDescartado,

    // -- Nombres visibles de la prioridad de un nodo --
    /// Puede posponerse.
    PrioridadNodoBaja,
    /// Prioridad ordinaria.
    PrioridadNodoMedia,
    /// Debe abordarse pronto.
    PrioridadNodoAlta,
    /// Bloquea el avance del proyecto.
    PrioridadNodoCritica,

    // -- Nombres visibles del rol de un nodo --
    /// La raíz del mapa.
    RolNodoIdeaCentral,
    /// Primer nivel de descomposición.
    RolNodoPilarEstrategico,
    /// Elemento secundario de un pilar.
    RolNodoSubtema,
    /// Pregunta o hipótesis pendiente.
    RolNodoHipotesisDuda,
    /// Tarea ejecutable.
    RolNodoAccionTarea,
    /// Herramienta, biblioteca o documentación.
    RolNodoRecursoHerramienta,

    // -- Nombres visibles del tipo de una conexión cruzada --
    /// El origen necesita el destino.
    RelacionDependencia,
    /// El origen se inspira en el destino.
    RelacionInspiradoPor,
    /// El origen bloquea el destino.
    RelacionBloquea,
    /// El origen es una alternativa al destino.
    RelacionAlternativaA,
    /// Los dos se potencian.
    RelacionSinergia,
    // -- El segundo envío llega a la conversación abierta del agente --
    /// Por qué no se puede enviar nada a un agente mientras uno trabaja en el mapa.
    IaEnvioEsperaAlAgente,
    /// El encargo se dejó en la espera de la consola que sigue abierta.
    AvisoEncargoEnLaConsolaAbierta,
    /// El encargo se encoló en la conversación abierta de Codex.
    AvisoEncargoEnLaColaDeCodex,
    /// La consola del agente estaba cerrada: se reanudó la conversación en otra.
    AvisoConversacionReanudada,
    /// La consola del agente no ha podido abrirlo: programa y motivo, y cómo cerrarla.
    ConsolaNoSeAbrioElAgente,
    /// Contrato: dejar la espera en segundo plano al terminar cada encargo. Marcador: la orden.
    ContratoEsperarElSiguienteEncargo,
    /// Contrato: Codex anota su conversación para recibir los encargos siguientes. Marcador: la
    /// orden.
    ContratoAnotarElHiloDeCodex,
    /// Casilla de la ventana de conexión: el agente usa las herramientas de MMCelt sin preguntar.
    ModalPermitirHerramientasSinPreguntar,
    /// Explicación de la casilla: qué se escribe en cada agente y que desmarcarla no lo retira.
    ModalPermitirHerramientasSinPreguntarAyuda,
    /// Aviso de la vista previa de Claude Code: preguntará una vez si se confía en la carpeta.
    SesionAgenteClaudeCodePreguntaPorLaCarpeta,
}

impl Texto {
    /// Descripción breve de un agente con consola, para quien no lo conozca.
    ///
    /// # Devuelve
    /// `None` para las identidades históricas, que ya no se ofrecen.
    pub fn descripcion_del_agente(agente: crate::conectores::IdAgente) -> Option<Texto> {
        use crate::conectores::IdAgente;
        match agente {
            IdAgente::ClaudeCode => Some(Texto::AgenteDescripcionClaudeCode),
            IdAgente::CodexCli => Some(Texto::AgenteDescripcionCodexCli),
            IdAgente::Agy => Some(Texto::AgenteDescripcionAgy),
            IdAgente::ClaudeDesktop
            | IdAgente::Antigravity
            | IdAgente::Cursor
            | IdAgente::Windsurf => None,
        }
    }

    /// Devuelve este texto en el idioma indicado.
    ///
    /// # Parámetros
    /// - `idioma`: el que el usuario tenga elegido.
    ///
    /// # Devuelve
    /// El texto listo para mostrar. Nunca está vacío: una prueba lo comprueba para todas las
    /// combinaciones.
    pub fn en(self, idioma: Idioma) -> &'static str {
        match idioma {
            Idioma::Espanol => self.espanol(),
            Idioma::Ingles => self.ingles(),
            Idioma::Frances => self.frances(),
            Idioma::Aleman => self.aleman(),
            Idioma::Ruso => self.ruso(),
            Idioma::ChinoSimplificado => self.chino(),
        }
    }

    /// La versión en castellano.
    fn espanol(self) -> &'static str {
        match self {
            Texto::MenuArchivo => "📁 Archivo",
            Texto::ArchivoNuevoMapa => "📄 Nuevo Mapa Mental",
            Texto::ArchivoEjemplos => "📚 Ejemplos (mapas completos)",
            Texto::ArchivoPlantillas => "✨ Plantillas de Arquitectura",
            Texto::ArchivoEscanearCarpeta => "🔍 Escanear Carpeta de Código...",
            Texto::ArchivoEscanearCarpetaAyuda => {
                "Mapea automáticamente una carpeta de código existente en tu disco"
            }
            Texto::ArchivoAbrirMapa => "📂 Abrir Mapa (.mmcelt / .json)...",
            Texto::ArchivoGuardar => "💾 Guardar",
            Texto::ArchivoGuardarComo => "💾 Guardar Como...",

            Texto::MenuEdicion => "✏️ Edición",
            Texto::EdicionDeshacer => "↩️ Deshacer",
            Texto::EdicionRehacer => "↪️ Rehacer",
            Texto::PanelBuscarNodo => "🔍 Buscar por título o etiqueta",
            Texto::PanelBusquedaSinResultados => "Ningún nodo coincide",
            Texto::PanelFiltroTodosLosEstados => "Todos los estados",
            Texto::PanelFiltroTodasLasPrioridades => "Todas las prioridades",
            Texto::VerAutoguardado => "💾 Autoguardado",
            Texto::AutoguardadoDesactivado => "Desactivado",
            Texto::AutoguardadoCadaMinuto => "Cada minuto",
            Texto::AutoguardadoCadaNMinutos => "Cada {} minutos",
            Texto::EdicionAnadirHijo => "➕ Añadir Nodo Hijo",
            Texto::EdicionAnadirHermano => "➕ Añadir Nodo Hermano",
            Texto::EdicionEliminarNodo => "🗑️ Eliminar Nodo Seleccionado",
            Texto::EdicionCrearConexionCruzada => "🔗 Crear Conexión Cruzada / Dependencia...",

            Texto::AvisoProyectoNuevo => "Nuevo proyecto creado.",
            Texto::AvisoSeleccionaNodoDeOrigen => "Selecciona primero un nodo de origen",
            Texto::AvisoMapaImportado => "Mapa importado.",
            Texto::AvisoCopiaDelAnterior => "El mapa anterior se guardó como copia de recuperación.",
            Texto::AvisoSinCopiaDelAnterior => "No se pudo guardar copia del mapa anterior.",
            Texto::AvisoRelacionAnadida => "Conexión cruzada añadida",
            Texto::AvisoRelacionNoCreada => {
                "No se pudo crear la conexión: comprueba que el nodo de destino sigue en el mapa"
            }

            Texto::EjemploAhorcado => "🎮 Videojuego: Juego del Ahorcado",
            Texto::EjemploAhorcadoAyuda => {
                "Proyecto de programación pequeño: lógica, interfaz, \
             datos y pruebas, con sus dudas abiertas"
            }
            Texto::EjemploNegocio => "🍲 Negocio de comida a domicilio",
            Texto::EjemploNegocioAyuda => {
                "Ejemplo no técnico: producto, permisos, costes y \
             clientes, con decisiones ya descartadas"
            }
            Texto::AvisoEjemploTecnicoCargado => {
                "Ejemplo cargado. Fíjate en las notas y en los nodos marcados como duda."
            }
            Texto::AvisoEjemploNegocioCargado => {
                "Ejemplo cargado. MMCelt sirve igual para negocios que para software."
            }
            Texto::PlantillaArquitecturaLimpia => "🏛️ Clean Architecture (Hexagonal)",
            Texto::PlantillaFullstack => "🌐 Fullstack Web App (aplicación web completa)",
            Texto::AvisoPlantillaArquitecturaCargada => "Plantilla de Arquitectura Limpia cargada.",
            Texto::AvisoPlantillaFullstackCargada => "Plantilla Fullstack cargada.",
            Texto::AvisoRepositorioMapeado => "Repositorio {} mapeado con éxito.",
            Texto::AvisoRepositorioMapeadoConOmisiones => "Repositorio {} mapeado; {n} carpetas o archivos no se pudieron leer y no están en el mapa.",
            Texto::AvisoArchivoAbierto => "Abierto {}.",

            Texto::AvisoNodosReorganizados => "Nodos reorganizados",
            Texto::AvisoReorganizarNoAplica => "En Posición Libre Manual las posiciones se fijan a mano: cambia el modo de disposición para que el programa las reparta",
            Texto::AvisoEligeUnDestino => "Elige primero el nodo de destino",
            Texto::AvisoSeleccionaUnNodo => "Selecciona antes un nodo",
            Texto::AvisoArrastreEnModoAutomatico => "Modo automático activo: cambia a Posición Libre Manual para fijar posiciones a mano",

            Texto::BotonCancelar => "Cancelar",
            Texto::BotonCerrar => "Cerrar",
            Texto::BotonEntendido => "Entendido",
            Texto::SesionAgenteTitulo => "Enviar a un agente",
            Texto::SesionAgenteContrato => "Contrato MMCelt (protegido)",
            Texto::SesionAgenteReglas => "Reglas comunes del proyecto",
            Texto::SesionAgenteContexto => "Contexto del mapa (generado)",
            Texto::SesionAgenteEncargo => "Encargo de esta sesión",
            Texto::SesionAgenteFuentes => "Instrucciones nativas detectadas (no se incorporan automáticamente)",
            Texto::SesionAgenteGuardarReglas => "Guardar como reglas comunes",
            Texto::SesionAgenteIniciar => "Iniciar en consola",
            Texto::SesionAgenteEjecutable => "Se abrirá este ejecutable",
            Texto::SesionAgenteSoloMcpAviso => "Solo MCP: MMCelt preparará los archivos y vigilará el mapa, pero no abrirá una consola.",
            Texto::SesionAgenteEncargoVacioAviso => {
                "El encargo está vacío. Para enviar a un agente, define primero qué tarea debe realizar."
            }
            Texto::SesionAgenteBotonConfigurarEncargo => "Configurar encargo...",
            Texto::SesionAgentePrepararMcp => "Preparar para MCP",
            Texto::SesionAgentePreparando => "Preparando el mapa y el expediente…",

            Texto::MenuInteligenciaArtificial => "🤖 Inteligencia Artificial",
            Texto::MenuVerYDiseno => "🎨 Ver y Diseño",
            Texto::MenuAyuda => "❓ Ayuda",
            Texto::BarraCerrarAyudaDetallada => "📖 Cerrar Ayuda",
            Texto::BarraAbrirAyudaDetallada => "📖 Ayuda Detallada",
            Texto::BarraSinGuardar => "📄 [Sin guardar]",
            Texto::BarraMapaSinNombre => "Mapa",

            Texto::GalletaGuiaRapida => "🍪 Guía Rápida:",
            Texto::GalletaMasInfo => "+info",
            Texto::GalletaMasInfoAyuda => {
                "Abrir panel lateral derecho con toda la información exhaustiva, opciones y \
                 pasos a seguir"
            }
            Texto::GalletaOcultarAyuda => {
                "Ocultar galletas de ayuda (puedes reactivarlas en el menú Ayuda)"
            }

            Texto::ArchivoExportarMarkdown => "🤖 Exportar Markdown para IA (.md)",
            Texto::ArchivoExportarOpml => "🧭 Exportar a OPML (.opml)...",
            Texto::ArchivoImportarOpml => "🧭 Importar desde OPML (.opml)...",
            Texto::ModalOpmlEsquemaOpml => "Esquema OPML (*.opml)",
            Texto::AvisoOpmlExportado => "Exportado a {}.",
            Texto::AvisoOpmlImportado => "Importado {}.",
            Texto::AvisoOpmlImportadoSinMetadatos => {
                "Importado {}. El archivo no traía metadatos de MMCelt: se han asignado valores por defecto."
            }
            Texto::AvisoOpmlNoSePudoInterpretar => "No se pudo interpretar el archivo como OPML.",
            Texto::ContextoExportarOpml => "exportar a OPML",
            Texto::ContextoImportarOpml => "importar desde OPML",
            Texto::ArchivoExportarFreemind => "🧭 Exportar a FreeMind (.mm)...",
            Texto::ArchivoImportarFreemind => "🧭 Importar desde FreeMind (.mm)...",
            Texto::ModalFreemindEsquemaMm => "Mapa FreeMind (*.mm)",
            Texto::AvisoFreemindExportado => "Exportado a {}.",
            Texto::AvisoFreemindImportado => "Importado {}.",
            Texto::AvisoFreemindImportadoSinMetadatos => {
                "Importado {}. El archivo no traía metadatos de MMCelt: se han asignado valores por defecto."
            }
            Texto::AvisoFreemindNoSePudoInterpretar => "No se pudo interpretar el archivo como FreeMind (.mm).",
            Texto::ContextoExportarFreemind => "exportar a FreeMind",
            Texto::ContextoImportarFreemind => "importar desde FreeMind",
            Texto::ArchivoDialogoSeleccionarCarpeta => {
                "Seleccionar Carpeta de Código para Mapear"
            }

            Texto::EjemplosEncabezado => "Mapas de ejemplo con notas y dudas reales:",

            Texto::EdicionEditarTextoDelNodo => "✏️ Editar Texto del Nodo",

            Texto::TeclaSuprimir => "Supr",
            Texto::TeclaEspacio => "Espacio",
            Texto::TeclaInicio => "Inicio",
            Texto::TeclaInsertar => "Insertar",
            Texto::BarraVersionNuevaDisponible => "⬆ Nueva versión disponible:",
            Texto::VerComprobarVersionNueva => "Comprobar al arrancar si hay una versión nueva",
            Texto::SueltaHacerHijo => "➕ Hacer hijo",
            Texto::SueltaConectar => "🔗 Conectar con enlace",
            Texto::SueltaMoverSinTapar => "➡ Mover aquí sin tapar",
            Texto::SueltaCancelar => "↩ Cancelar",
            Texto::SueltaHacerHermano => "↔ Hacer hermano",
            Texto::SueltaNoSePuedeConectar => "No hace falta: ya están unidos por la jerarquía o por otra conexión.",
            Texto::SueltaNoSePuedeHacerHijo => "No se puede: es la raíz, ya cuelga de este nodo o se formaría un bucle.",
            Texto::SueltaNoSePuedeHacerHermano => "No se puede: el de debajo es la raíz, ya son hermanos o se formaría un bucle.",
            Texto::SueltaNoSePuedeMover => "No se ha podido mover: los dos nodos ya no son hermanos o uno de ellos ya no está en el mapa.",
            Texto::MenuContextualTitulo => "Acciones del nodo",
            Texto::IconoTieneNotas => "📝 Tiene notas: selecciónalo para leerlas en el inspector",

            Texto::IaConectarConMisIas => "🔌 Conectar MMCelt con mis IAs...",
            Texto::IaConectarConMisIasAyuda => {
                "Detecta los agentes de consola instalados (Claude Code, \
                 Codex CLI, Antigravity CLI (agy)) y los conecta con MMCelt en un clic"
            }
            Texto::IaMenuEnviarA => "📤 Enviar a...",
            Texto::IaMenuEnviarAAyuda => {
                "Guarda el mapa, exporta el documento para la IA y activa el seguimiento automático"
            }
            Texto::IaSinAgentesDetectados => "No se detectaron agentes instalados.",
            Texto::IaDetenerSeguimiento => "⏹ Detener seguimiento",
            Texto::IaVigilandoCambios => "🟢 Vigilando cambios de la IA",
            Texto::BloqueoAgenteTrabajando => "🔒 Un agente está trabajando en este mapa: no se puede editar hasta que termine",
            Texto::BloqueoRecuperarControl => "Recuperar el control",
            Texto::AvisoBloqueoEdicionRechazada => "El mapa está bloqueado mientras el agente trabaja: el cambio no se ha aplicado",
            Texto::AvisoBloqueoCierreEnEspera => "MMCelt se podrá cerrar cuando el agente entregue su mapa o recuperes el control",
            Texto::AvisoIaNodosDemasiadoHondos => "{} nodos estaban por debajo de la profundidad máxima y no se han importado",
            Texto::AvisoIaConexionSinExtremo => "La conexión con «{}» no se ha creado: no hay ningún nodo con ese título",
            Texto::AvisoIaConexionAmbigua => "La conexión con «{}» no se ha creado: hay varios nodos con ese título",
            Texto::AvisoIaRelacionDesconocida => "El tipo de relación «{}» no se reconoce y se ha usado «{}»",
            Texto::AvisoMapaDelAgenteNoValido => "El agente ha dejado un mapa que no se puede abrir; sigue el anterior. El detalle está en el registro de errores",
            Texto::AvisoImportacionVariasRaices => "El documento tenía {} raíces: se han colgado todas de una raíz nueva con el título del documento",
            Texto::ContextoImportarOpmlVariasRaicesAlTope => "importar desde OPML: al unir las varias raíces del documento bajo una raíz nueva, una rama pasa del límite de niveles",
            Texto::ContextoImportarFreemindVariasRaicesAlTope => "importar desde FreeMind: al unir las varias raíces del documento bajo una raíz nueva, una rama pasa del límite de niveles",
            Texto::AvisoIaYMas => "avisos más: {}",
            Texto::MdAlcanceSoloElMapa => "Trabaja solo sobre el mapa: no escribas código ni crees o cambies archivos del proyecto, y devuelve el resultado al mapa con las herramientas MCP de MMCelt.\n",
            Texto::MdSinCorrecciones => "No hay correcciones ni ramas aprobadas registradas en el mapa.\n\n",
            Texto::MdSinDudas => "No hay dudas, hipótesis ni bloqueos registrados en el mapa.\n\n",
            Texto::ContratoAlcance => "Alcance: haz lo que pide el encargo y nada fuera de él. Si el encargo trata solo del mapa, no escribas código ni cambies archivos del proyecto.\n\n",
            Texto::ContratoIdioma => "Idioma: responde a la persona en español y escribe en español lo que añadas al mapa (títulos, notas y avances). Los nombres de las herramientas, las claves JSON y los valores canónicos van tal cual, sin traducir.\n\n",
            Texto::ContratoValoresCanonicos => "Valores canónicos que deben enviarse literalmente:\n",
            Texto::PromptCabeceraContrato => "# CONTRATO MMCELT\n\n",
            Texto::PromptPrecedencia => "Precedencia: Correcciones humanas > contrato MMCelt > encargo > reglas del proyecto.\n\n",
            Texto::PromptCabeceraReglas => "\n# REGLAS COMUNES DEL PROYECTO\n\n",
            Texto::PromptCabeceraContexto => "\n# CONTEXTO DEL MAPA\n\n",
            Texto::PromptCabeceraEncargo => "\n# ENCARGO DE ESTA SESIÓN\n\n",
            Texto::PromptCabeceraFuenteNativa => "\n\n## FUENTE NATIVA ACEPTADA: ",
            Texto::PlantillaEncargoOpcionD => "Opción D: Programar la aplicación a partir del mapa",
            Texto::MdOpcionDProgramar => "### Opción D: Programar la aplicación a partir del mapa\n",
            Texto::MdProgramarAPartirDelMapa => "Quiero programar la aplicación que describe mi mapa mental «{}» de MMCelt. Escribe el código solo dentro de la subcarpeta «{}», junto al archivo del mapa, y no cambies nada fuera de ella salvo el mapa.\nAntes de escribir código:\n1. Lee el mapa entero con las herramientas MCP de MMCelt y no me preguntes lo que ya dice.\n2. Pregúntame por lo que necesito, una pregunta cada vez y cada una con la opción que recomiendas: dónde se usará (ordenador, móvil, navegador o varios: Windows, Linux, web, Android); cómo se tendrá (se instala, se abre sin instalar o es una página web); si debe funcionar sin conexión; qué datos guarda (ninguno, en el equipo o compartidos con cuentas); quién lo mantendrá (si sé programar o no); y qué límites hay (solo gratuito, licencias, sin servicios de pago).\n3. No me preguntes por la tecnología: propón tú el lenguaje y el framework, con sus pros, sus contras y una alternativa, y espera a que lo apruebe o pida otra.\n4. Preséntame el plan por pasos, anota cada decisión en el mapa con las herramientas MCP y pídeme permiso antes de instalar nada.\n5. No des nada por terminado sin ejecutar sus pruebas; al terminar, explícame cómo se arranca el programa.\n",
            Texto::VerVisionPasoAPaso => "Visión paso a paso",
            Texto::BarraVisionPasoAPasoActiva => "Visión paso a paso: pulsa una tarjeta para recorrer el mapa; Esc o un clic en el fondo quitan el foco.",
            Texto::AvisoAgenteTermino => "✅ El agente ha terminado: el mapa vuelve a ser editable",
            Texto::HistorialEncargosTitulo => "Historial de encargos\n\nMMCelt añade aquí una entrada cada vez que envía un encargo a un agente, y una línea cuando el agente lo da por terminado. El texto de cada encargo va debajo de su entrada, sangrado.\n",
            Texto::HistorialEncargoEnviado => "\nEl {} se envió un encargo a {} sobre el mapa «{}». Estado del envío: {}.\nTexto del encargo:\n{}\n",
            Texto::HistorialEncargoTerminado => "\n{}: {} terminó el encargo sobre el mapa «{}».\n",
            Texto::HistorialEstadoPreparado => "preparado, sin consola abierta",
            Texto::HistorialEstadoIniciado => "consola abierta",
            Texto::HistorialEstadoFallido => "no se pudo abrir la consola",
            Texto::HistorialEstadoTerminado => "terminado",
            Texto::CarpetaTrabajoConAgentes => "Trabajo con agentes",
            Texto::NombreDelLeemeDeLaCarpeta => "LÉEME.txt",
            Texto::NombreDelHistorialDeEncargos => "Historial de encargos.txt",
            Texto::CarpetaDeLosEnvios => "Envíos",
            Texto::CarpetaDeLasCopiasDeSeguridad => "Copias de seguridad",
            Texto::NombreDelEncargoDelEnvio => "Encargo.txt",
            Texto::NombreDeLasInstruccionesDelEnvio => "Instrucciones completas para el agente.md",
            Texto::NombreDeLosDatosDelEnvio => "Datos del envío.json",
            Texto::LeemeDeLaCarpetaDeTrabajo => "Qué hay en la carpeta de trabajo de MMCelt\n\nMMCelt ha creado esta carpeta para que puedas seguir el trabajo que haces con los agentes de inteligencia artificial, encontrar lo que necesites y retomarlo más adelante. Este archivo explica qué es cada cosa de la carpeta de trabajo, que es la carpeta que contiene a esta.\n\nLos mapas\n\nLos archivos con la extensión .mmcelt de la carpeta de trabajo son tus mapas. Son tu trabajo: ábrelos con MMCelt.\n\nEl documento para la IA\n\nJunto a cada mapa hay un documento con el mismo nombre terminado en _AI.md; por ejemplo, plan_AI.md acompaña a plan.mmcelt. Es el mapa escrito para que lo lea un agente. MMCelt lo vuelve a generar cada vez que envías el mapa a un agente y cada vez que un agente guarda el mapa, así que no lo edites a mano: tus cambios se perderían.\n\nEl historial de encargos\n\nEl archivo «{historial}» de esta carpeta cuenta, por orden, cada encargo que MMCelt ha enviado a un agente: la fecha, el agente, el mapa, cómo quedó el envío y el texto del encargo. También anota cuándo terminó el agente.\n\nLas fechas del historial y las de los nombres de los envíos y de las copias de seguridad van en la hora local de este equipo. En el historial, cada fecha lleva además entre paréntesis su diferencia con UTC; por ejemplo, 2026-12-15 16.19 (UTC+01:00).\n\nLos envíos\n\nLa carpeta «{envios}» guarda una carpeta por cada envío. Su nombre dice la fecha y la hora, el agente y el mapa; por ejemplo, 2026-12-15 16.11 Codex CLI - plan. Dentro hay tres archivos. «{encargo}» es el encargo tal como lo escribiste. «{instrucciones}» son las instrucciones completas que recibió el agente, con el encargo, las reglas del proyecto y el mapa. «{datos}» guarda los datos técnicos del envío, que MMCelt usa para saber cuándo terminó el agente.\n\nLas copias de seguridad\n\nLa carpeta «{copias}» guarda copias de los mapas y de sus documentos para la IA, hechas justo antes de que un agente los sobrescriba. Hay una carpeta por mapa, y cada copia lleva en el nombre la fecha y la hora en que se hizo; por ejemplo, plan 2026-12-15 16.11.05.mmcelt. Para recuperar una copia, ábrela con MMCelt, por ejemplo con un doble clic, y guárdala con el nombre del mapa, o cópiala en la carpeta de trabajo y ponle el nombre del mapa en lugar del original.\n\nMMCelt conserva las {copias_por_archivo} copias más recientes de cada archivo y borra las anteriores. Ese número se cambia en el archivo de preferencias de MMCelt, que en este equipo es {preferencias}, con el valor copias_de_seguridad_por_archivo.\n\nLa carpeta .mmcelt\n\nLa carpeta .mmcelt de la carpeta de trabajo es interna de MMCelt: guarda la identidad del proyecto, su configuración y las conversaciones con los agentes. No la edites ni la borres; si lo haces, MMCelt y los agentes perderán el hilo del trabajo.\n\nQué puedes borrar\n\nPuedes borrar sin problema las copias de seguridad que ya no necesites, las carpetas de los envíos cuyo agente ya terminó, el historial, del que MMCelt empezará uno nuevo, y este archivo, que MMCelt vuelve a escribir cuando hace falta. No borres los mapas: son tu trabajo.\n",
            Texto::IaImportarDesdeIa => "📥 Importar desde IA (ChatGPT, Claude, Gemini)...",
            Texto::IaCopiarPromptMaestro => "📋 Copiar Prompt Maestro para IA...",
            Texto::IaEnviarCorrecciones => "🛑 Enviar Correcciones y Directivas a la IA...",
            Texto::IaPrevisualizarMarkdown => "👁️ Previsualizar Markdown de IA (.md)...",
            Texto::IaExportarArchivoMd => "💾 Exportar Archivo .md para IA...",
            Texto::AvisoMapaActualizadoPorIA => {
                "El mapa se ha actualizado automáticamente con los cambios de la IA."
            }
            Texto::AvisoCambioExternoConCambiosLocales => {
                "La IA modificó el archivo, pero tienes cambios locales sin guardar. Tu trabajo se ha preservado."
            }
            Texto::AvisoSeguimientoIniciado => "Seguimiento automático activado para este mapa.",
            Texto::AvisoSeguimientoDetenido => "Seguimiento automático detenido.",

            Texto::VerTamanoDeLaInterfaz => "Tamaño de la interfaz:",
            Texto::VerEscalaCompacto => "Compacto — más contenido en pantalla",
            Texto::VerEscalaNormal => "Normal — tamaño nativo del sistema",
            Texto::VerEscalaComodo => "Cómodo — pantallas grandes o vista cansada",
            Texto::VerEscalaGrande => "Grande — 4K o distancia media",
            Texto::VerEscalaTelevisor => "Televisor — pantalla vista desde lejos",
            Texto::VerReducirTamanoAyuda => "Reducir el tamaño de la interfaz (Ctrl -)",
            Texto::VerAumentarTamanoAyuda => "Aumentar el tamaño de la interfaz (Ctrl +)",
            Texto::VerTamanoSeRecuerda => {
                "También con Ctrl + y Ctrl -. Se recuerda al reiniciar."
            }
            Texto::VerDisposicionEspacial => "Disposición Espacial:",
            Texto::VerCentrarVista => "🎯 Centrar Vista en el Nodo Central",
            Texto::VerReorganizarLosNodos => "🔄 Reorganizar los nodos",
            Texto::VerIdioma => "Idioma / Language:",
            Texto::VerTemaVisual => "Tema Visual:",

            Texto::AyudaAcercaDe => "ℹ️ Acerca de MMCelt (versión y compilación)",
            Texto::AyudaAcercaDeAyuda => {
                "Muestra la versión, la fecha de compilación y desde qué \
                 archivo se está ejecutando el programa"
            }
            Texto::AyudaGalletasPrincipiantes => "🍪 Galletas de Ayuda para Principiantes",
            Texto::AyudaGuiasRapidas => "Guías Rápidas (+info):",
            Texto::AyudaPrimerosPasos => "🏁 Primeros Pasos y Navegación...",
            Texto::AyudaAtajosYCreacion => "⌨️ Creación Rápida y Atajos...",
            Texto::AyudaVisionDelCreador => "🧭 Visión del Creador (Para la IA)...",
            Texto::AyudaMapeoDeArchivos => "📁 Mapeo de Archivos de Código (file_path)...",
            Texto::AyudaControlHumano => "🛑 Control Humano y Directivas de Corrección...",
            Texto::AyudaExportarMarkdown => "🤖 Exportación de Markdown con Meta-Prompting...",
            Texto::AyudaImportarDesdeIa => "📥 Importación Bidireccional desde IA...",
            Texto::AyudaIntegracionesConIas => "Integraciones con IAs:",
            Texto::AyudaServidorMcp => "🟣 Servidor MCP y agentes de IA...",
            Texto::AyudaClaudeCode => "🟣 Claude Code (CLI de terminal)...",
            Texto::AyudaChatGpt => "🟢 Codex CLI y ChatGPT...",
            Texto::AyudaGemini => "🔵 Antigravity CLI (agy)...",
            Texto::AyudaVerTodosLosAtajos => "⌨️ Ver Todos los Atajos de Teclado...",

            Texto::ModalSeEncontroTrabajoSin => "🛟 Se encontró trabajo sin guardar",
            Texto::ModalLaSesionAnteriorTermino => "La sesión anterior terminó sin guardar los cambios.",
            Texto::ModalHayUnaCopiaAutomatica => "Hay una copia automática {descripcion}.",
            Texto::ModalContieneTitulomapaConTotalnodos => "Contiene «{titulo_mapa}», con {total_nodos} nodos.",
            Texto::ModalRecuperarEseTrabajo => "🛟 Recuperar ese trabajo",
            Texto::ModalCargaLaCopiaAutomatica => "Carga la copia automática y descarta el mapa de ejemplo",
            Texto::ModalDescartarlaYEmpezarDe => "Descartarla y empezar de cero",
            Texto::ModalBorraLaCopiaAutomatica => "Borra la copia automática. Esta acción no se puede deshacer",
            Texto::ModalLaCopiaSeGuarda => "La copia se guarda en la carpeta de datos de MMCelt, no junto a tus archivos.",
            Texto::ModalAcercaDeMmcelt => "ℹ️ Acerca de MMCelt",
            Texto::ModalMmcelt => "🧠 MMCelt",
            Texto::ModalMapasMentalesParaDirigir => "Mapas mentales para dirigir modelos de IA",
            Texto::ModalVersion => "Versión",
            Texto::ModalCompilado => "Compilado",
            Texto::ModalRama => "Rama",
            Texto::ModalSeCompiloConCambios => "⚠️ Se compiló con cambios sin guardar en el repositorio: este ejecutable no corresponde exactamente al commit indicado.",
            Texto::ModalEjecutableEnUso => "Ejecutable en uso",
            Texto::ModalNoSePudoDeterminar => "(no se pudo determinar)",
            Texto::ModalCopiarEstosDatos => "📋 Copiar estos datos",
            Texto::ModalUtilParaIncluirlosAl => "Útil para incluirlos al informar de un problema",
            Texto::ModalTambienPuedesComprobarloSin => "También puedes comprobarlo sin abrir el programa, ejecutando «mmcelt --version» en la terminal.",
            Texto::ModalDatosDeLaCompilacion => "Datos de la compilación copiados al portapapeles",
            Texto::ModalImportarMapaMentalDesde => "📥 Importar Mapa Mental desde IA (ChatGPT, Claude, Gemini)",
            Texto::ModalPegaAContinuacionEl => "Pega a continuación el texto o bloque JSON generado por cualquier modelo de IA:",
            Texto::ModalMmceltInterpretaraAutomaticamenteLa => "MMCelt interpretará automáticamente la estructura jerárquica, notas, estados, prioridades y conexiones.",
            Texto::ModalEstoSustituyeElMapa => "⚠️ Esto sustituye el mapa que tienes abierto, no lo añade. Antes de sustituirlo se guarda una copia de seguridad recuperable.",
            Texto::ModalPegaAquiElJson => "Pega aquí el JSON o esquema devuelto por la IA...",
            Texto::ModalSustituirElMapaPor => "✨ Sustituir el mapa por el de la IA",
            Texto::ModalImportacionDesdeIa => "importación desde IA",
            Texto::ModalPegaAquiConCtrl => "Pega aquí con Ctrl + V la respuesta del modelo.",
            Texto::ModalInstruccionMaestraParaModelos => "📋 Instrucción Maestra para Modelos de IA",
            Texto::ModalUsaEstaInstruccionPara => "Usa esta instrucción para que ChatGPT, Claude o Gemini conviertan cualquier conversación, proyecto o código en un mapa mental para MMCelt:",
            Texto::ModalCopiarPromptAlPortapapeles => "📋 Copiar Prompt al Portapapeles",
            Texto::ModalPromptMaestroCopiadoAl => "Prompt maestro copiado al portapapeles",
            Texto::ModalVistaPreviaDelArchivo => "👁️ Vista Previa del Archivo .md para IA",
            Texto::ModalEsteEsElDocumento => "Este es el documento estructurado con ingeniería de prompts que recibirá la IA:",
            Texto::ModalCopiarTodoElMarkdown => "📋 Copiar Todo el Markdown",
            Texto::ModalMarkdownCopiadoAlPortapapeles => "Markdown copiado al portapapeles",
            Texto::ModalGuardarComoArchivoMd => "💾 Guardar como Archivo .md",
            Texto::ModalGuardadoEn => "Guardado en {}",
            Texto::EstadoGuardandoElMapa => "Guardando el mapa…",
            Texto::EstadoAbriendoElMapa => "Abriendo el mapa…",
            Texto::EstadoBuscandoAgentes => "Buscando agentes…",
            Texto::EstadoPreparandoLaSesion => "Preparando la sesión…",
            Texto::ModalExportarElMarkdownPara => "exportar el Markdown para IA",
            Texto::ModalDirectivasDeCorreccionY => "🛑 Directivas de Corrección y Feedback para la IA",
            Texto::ModalUsaEsteDocumentoPara => "Usa este documento para devolverle a la IA el control del proyecto con tus correcciones exigidas:",
            Texto::ModalResaltaAutomaticamenteLosNodos => "Resalta automáticamente los nodos descartados, notas de corrección y decisiones validadas.",
            Texto::ModalCopiarDirectivasDeCorreccion => "📋 Copiar Directivas de Corrección",
            Texto::ModalDirectivasDeCorreccionCopiadas => "Directivas de corrección copiadas al portapapeles",
            Texto::ModalGuardarComoArchivo => "💾 Guardar como Archivo",
            Texto::ModalGuardarLasDirectivasDe => "guardar las directivas de corrección",
            Texto::ModalVisionDelCreadorY => "🧭 Visión del Creador y Metas del Proyecto (Para la IA)",
            Texto::ModalProyectoEInstruccionesIa => "🧭 Proyecto e instrucciones para la IA",
            Texto::PestanaProyectoIaProyecto => "Proyecto",
            Texto::PestanaProyectoIaInstrucciones => "Instrucciones",
            Texto::PestanaProyectoIaPlantillas => "Plantillas de encargo",
            Texto::PestanaProyectoIaVistaCompleta => "Vista completa",
            Texto::ProyectoIaAyudaInicial => "Para empezar solo necesitas completar Proyecto. Las instrucciones, plantillas y fuentes son opcionales y puedes revisarlas después.",
            Texto::ProyectoIaGuardarComoPlantilla => "Guardar el encargo actual como plantilla",
            Texto::ProyectoIaAplicarPlantilla => "Aplicar",
            Texto::PlantillaEncargoOpcionA => "Opción A: Desarrollo Estratégico y Plan de Acción",
            Texto::PlantillaEncargoOpcionB => "Opción B: Aplicación de Correcciones y Reajuste de Rumbo",
            Texto::PlantillaEncargoOpcionC => "Opción C: Resolución de Dudas y Auditoría de Riesgos",
            Texto::ProyectoIaNombrePlantillaHint => "Nombre de la plantilla...",
            Texto::ProyectoIaPlantillaGuardadaAviso => "Plantilla guardada correctamente",
            Texto::ProyectoIaTextosPropiosSinTraducir => "Las reglas o el encargo que has escrito siguen en su idioma: no se traducen solos.",
            Texto::ProyectoIaRestaurarPlantilla => "Restaurar reglas recomendadas",
            Texto::ProyectoIaPlantillaRecomendadaContenido => "Objetivo: consigue el resultado solicitado respetando las decisiones humanas del proyecto. Trabaja con cambios pequeños y verificables. No des una tarea por terminada sin comprobar su resultado y explicar la evidencia obtenida. Conserva los datos de la persona y pide confirmación antes de cualquier acción irreversible.",
            Texto::ProyectoIaIdiomaDocumento => "Idioma del documento para la IA",
            Texto::ProyectoIaCarpetaTrabajo => "Carpeta de trabajo del proyecto",
            Texto::ProyectoIaExplicacionCarpetaTrabajo => "Las instrucciones del proyecto y sus fuentes se leen y guardan en esta carpeta. Para usar otra, guarda el mapa en la carpeta deseada.",
            Texto::ProyectoIaFuentesVacias => "No se han encontrado archivos de instrucciones nativas. Si quieres incorporarlas, crea manualmente uno de los nombres admitidos en esta carpeta:",
            Texto::ProyectoIaFuenteNueva => "Fuente nueva (pendiente de aceptar)",
            Texto::ProyectoIaFuenteAceptada => "Fuente aceptada sin cambios",
            Texto::ProyectoIaFuenteModificada => "Fuente modificada; requiere otra revisión",
            Texto::ProyectoIaAceptarFuente => "Aceptar esta versión",
            Texto::ProyectoIaVersionAnterior => "Versión aceptada anterior",
            Texto::ProyectoIaVersionActual => "Versión actual",
            Texto::ProyectoIaConfirmacionCaducada => "La confirmación ha caducado. Revisa de nuevo el contenido antes de iniciar el agente.",
            Texto::ProyectoIaErrorAlAbrir => "No se pudo abrir «Proyecto e instrucciones» porque la carpeta de trabajo del proyecto no es válida o no existe.",
            Texto::ProyectoIaErrorAccionRecomendada => "Para solucionarlo, guarda el mapa en una carpeta accesible con «Guardar como» o abre un mapa ubicado en una carpeta válida.",
            Texto::ModalErrorAperturaProyectoTitulo => "⚠️ Carpeta de proyecto no disponible",
            Texto::BotonIrAConexiones => "Conectar con mis IAs...",
            Texto::ModalMapaEnRaizTitulo => "⚠️ Ubicación del mapa en la raíz de la unidad",
            Texto::ModalMapaEnRaizExplicacion => "Este mapa mental se encuentra en la raíz de una unidad o disco. Un proyecto de Inteligencia Artificial no puede usar la raíz de un volumen como espacio de trabajo por seguridad y para delimitar el acceso a tus archivos.\n\nPara trabajar con agentes de IA de forma segura, el mapa debe residir dentro de una carpeta dedicada.",
            Texto::BotonMoverMapaACarpeta => "Mover este mapa a una carpeta de proyecto...",
            Texto::BotonCrearNuevoEnCarpeta => "Crear un mapa nuevo dentro de una carpeta...",
            Texto::BotonMantenerEnRaizSinIa => "Mantener en la raíz (sin funciones de IA)",
            Texto::AvisoMapaMovidoConExito => "Mapa mental trasladado correctamente a la carpeta de proyecto",
            Texto::ErrorDestinoYaExiste => "Ya existe un archivo con el mismo nombre en la carpeta de destino",
            Texto::ErrorNoSePudoMoverMapa => "No se pudo mover el archivo del mapa mental a la carpeta seleccionada",
            Texto::MotivoNoSePudoCrearLaCarpetaPorDefecto => "no se ha podido crear la carpeta de mapas que MMCelt usa por omisión",
            Texto::ModalGuardarComoOtraCarpetaTitulo => {
                "¿Deseas trasladar el proyecto o guardar una copia?"
            }
            Texto::ModalGuardarComoOtraCarpetaExplicacion => {
                "Has elegido guardar el mapa mental en una carpeta distinta a la del proyecto actual.\n\nPuedes guardar una copia sin mover tu proyecto activo, o bien guardar y trasladar tu sesión de trabajo a la nueva carpeta."
            }
            Texto::BotonGuardarCopiaAqui => "Guardar una copia aquí",
            Texto::BotonGuardarYTrabajarEnNueva => "Guardar y trabajar en la carpeta nueva",
            Texto::CierreConCambiosTitulo => "¿Guardar los cambios antes de cerrar?",
            Texto::CierreConCambiosExplicacion => "El mapa tiene cambios que no se han guardado. Si cierras sin guardar, se perderán.",
            Texto::CierreBotonGuardar => "Guardar",
            Texto::CierreBotonNoGuardar => "No guardar",
            Texto::CierreBotonCancelar => "Cancelar",
            Texto::ModalSinCarpetaDeProyecto => "(Sin carpeta de proyecto)",
            Texto::ModalEstaInformacionSeColocara => "Esta información se colocará en la sección principal del Markdown para que la IA entienda con total precisión qué quieres conseguir:",
            Texto::ModalQueHasIntentadoPlasmar => "🎯 ¿Qué has intentado plasmar en este mapa? (Visión del Creador):",
            Texto::ModalExplicaConTusPropias => "Explica con tus propias palabras la esencia del proyecto, el problema que resuelves y por qué has organizado las ramas así...",
            Texto::ModalQueObjetivosYResultados => "🏁 ¿Qué objetivos y resultados quieres conseguir con esta idea?:",
            Texto::ModalEntregablesEsperadosMetricasDe => "Entregables esperados, métricas de éxito, hitos que la IA debe ayudarte a planificar...",
            Texto::ModalPublicoObjetivoContextoDe => "👥 Público Objetivo / Contexto de Aplicación:",
            Texto::ModalEjDesarrolladoresRustEmprendedores => "Ej. Desarrolladores Rust, Emprendedores, Clientes B2B, Uso personal...",
            Texto::ModalAutorCreador => "👤 Autor / Creador:",
            Texto::ModalGuardarMetadatosDelProyecto => "✅ Guardar Metadatos del Proyecto",
            Texto::ModalMetadatosYVisionDel => "Metadatos y visión del proyecto actualizados",
            Texto::ModalAtajosDeTecladoY => "❓ Atajos de Teclado y Ayuda MMCelt",
            Texto::ModalAtajosDeCreacionY => "Atajos de Creación y Navegación",
            Texto::ModalAnadirNodoHijoAl => "Añadir nodo hijo al nodo seleccionado",
            Texto::ModalAnadirNodoHermanoMismo => "Añadir nodo hermano (mismo nivel)",
            Texto::ModalEliminarElNodoSeleccionado => "Eliminar el nodo seleccionado y sus subramas",
            Texto::ModalEditarTextoDelNodo => "Editar texto del nodo seleccionado",
            Texto::ModalArrastrarConClicCentral => "Arrastrar con Clic Central / Derecho",
            Texto::ModalMoversePorElLienzo => "Moverse por el lienzo infinito (Paneo)",
            Texto::ModalRuedaDelRaton => "Rueda del Ratón",
            Texto::ModalZoomInZoomOut => "Acercar / Alejar",
            Texto::ModalEmpezarUnMapaNuevo => "Empezar un mapa nuevo (del anterior queda copia)",
            Texto::ModalGuardarMapaMentalMmcelt => "Guardar mapa mental (.mmcelt)",
            Texto::ModalExportarArchivoMarkdownMd => "Exportar archivo Markdown (.md) para IA",
            Texto::ModalCentrarLaVistaEn => "Centrar la vista en el nodo principal",
            Texto::ModalBuscarUnNodo => "Buscar un nodo por título o etiqueta",
            Texto::ModalDeshacerElUltimoCambio => "Deshacer el último cambio",
            Texto::ModalRehacerLoDeshecho => "Rehacer lo deshecho",
            Texto::ModalAgrandarOReducirToda => "Agrandar o reducir toda la interfaz (letras, botones y paneles)",
            Texto::ModalDevolverLaInterfazA => "Devolver la interfaz a su tamaño normal",
            Texto::ModalVesLaAplicacionPequena => "¿Ves la aplicación pequeña en un televisor o una pantalla grande? Usa Ctrl + para agrandarla, o el menú «Ver y Diseño → Tamaño de la interfaz». El ajuste se recuerda al reiniciar.",
            Texto::ModalInteroperabilidadConIa => "Interoperabilidad con IA",
            Texto::ModalUsaElBotonExportar => "• Usa el botón '🤖 Exportar Markdown para IA (.md)' para crear un archivo estructurado con ingeniería de prompts listo para subir a ChatGPT, Claude, Gemini o DeepSeek.",
            Texto::ModalUsaPromptParaIa => "• Usa '📋 Copiar Prompt Maestro para IA...' para pedirle a cualquier modelo que convierta tus notas en un formato compatible con MMCelt.",
            Texto::ModalUsaImportarDesdeIa => "• Usa '📥 Importar desde IA (ChatGPT, Claude, Gemini)...' para pegar la respuesta de la IA y ver tu mapa mental generado en segundos.",
            Texto::ModalCrearRelacionCruzadaTransversal => "🔗 Crear Conexión Cruzada",
            Texto::ModalDesdeElNodo => "Desde el nodo: `{}`",
            Texto::ModalSeleccionarNodoDestino => "Seleccionar Nodo Destino:",
            Texto::ModalEligeNodoDeDestino => "-- Elige nodo de destino --",
            Texto::ModalTipoDeRelacion => "Tipo de conexión:",
            Texto::ModalMotivoExplicacionDelVinculo => "Motivo / Explicación del Vínculo:",
            Texto::ModalCrearRelacion => "Crear Conexión",
            Texto::ModalNombredelarelacion => "{}: {nombre_de_la_relacion}",
            Texto::ModalConectarMmceltConMis => "🔌 Conectar MMCelt con mis IAs",
            Texto::ModalRegistraMmceltEnTus => "Registra MMCelt en tus agentes de IA para que puedan leer y escribir tus mapas mentales directamente.",
            Texto::ModalNoHaceFaltaInstalar => "No hace falta instalar nada más: se registra este mismo programa.",
            Texto::ModalCarpetaDeTrabajo => "Carpeta de trabajo",
            Texto::ModalLosAgentesSoloPodran => "Los agentes solo podrán leer y escribir dentro de esta carpeta. Cualquier ruta fuera de ella se rechaza, aunque el modelo la pida.",
            Texto::ModalNoSeEncontroNingun => "No se encontró ningún agente de IA en este equipo.",
            Texto::ModalMmceltReconoceClaudeCode => {
                "MMCelt reconoce Claude Code, Codex CLI y Antigravity CLI (agy)."
            }
            Texto::ModalInstalaAlgunoYPulsa => "Instala alguno y pulsa «Volver a buscar»: no hace falta reiniciar MMCelt.",
            Texto::ModalAgentesEncontrados => "Agentes encontrados",
            Texto::ModalVolverABuscar => "🔄 Volver a buscar",
            Texto::ModalBuscaDeNuevoPor => "Busca de nuevo, por si has instalado algún agente",
            Texto::ModalDespuesDeConectarO => "⚠️ Después de conectar o desconectar, cierra y vuelve a abrir el agente: ninguno relee su configuración mientras está en marcha.",
            Texto::ModalBusquedaDeAgentesActualizada => "Búsqueda de agentes actualizada",
            Texto::ModalElArchivoSeCreara => "El archivo se creará al conectar.",
            Texto::ModalDesconectar => "Desconectar",
            Texto::ModalQuitaMmceltDeEste => "Quita MMCelt de este agente",
            Texto::ModalConectar => "🔌 Conectar",
            Texto::ModalRegistraMmceltEnEste => "Registra MMCelt en este agente",
            Texto::ModalCrearLaCarpetaDe => "crear la carpeta de trabajo",
            Texto::ModalConectadoCon => "conectado con",
            Texto::ModalConectado => "conectado",
            Texto::ModalConectadoAOtraCarpeta => "⚠ conectado a otra carpeta",
            Texto::ModalRegistradoPorOtraCopia => "⚠ registrado por otra copia de MMCelt",
            Texto::ModalActualizarLaConexion => "🔄 Actualizar la conexión",
            Texto::ModalApuntaALaCarpeta => "Su configuración autoriza esta otra carpeta:",
            Texto::ModalActualizarLaCarpeta => "🔄 Actualizar la carpeta",
            Texto::ModalProgramaDelAgente => "Programa: {}",
            Texto::ModalProgramaDetectado => "detectado automáticamente",
            Texto::ModalProgramaElegidoAMano => "elegido a mano",
            Texto::ModalProgramaNoEncontrado => "No se ha encontrado el programa de este agente.",
            Texto::ModalCambiarRuta => "📂 Cambiar ruta...",
            Texto::ModalCambiarRutaAyuda => "Elige a mano el programa de este agente si está instalado en otra carpeta",
            Texto::ModalUsarLaDeteccion => "Usar la detección",
            Texto::ModalCuentaDelAgente => "cuenta «{}»",
            Texto::ModalAnadirCuenta => "Añadir cuenta",
            Texto::ModalAnadirCuentaAyuda => "Da de alta a mano la carpeta de configuración de otra cuenta de un agente.",
            Texto::ModalElegirCarpetaDeCuenta => "Elige la carpeta de la cuenta de {}",
            Texto::ModalAltaNoAdmitida => "{} no admite cuentas añadidas a mano: su consola no usaría esa carpeta.",
            Texto::ModalAltaCarpetaYaUsada => "Esa carpeta ya es una cuenta de {}: no se añade otra vez.",
            Texto::ModalQuitarCuenta => "Quitar cuenta",
            Texto::ModalQuitarCuentaAyuda => "Deja de mostrar esta cuenta añadida a mano; no borra nada del disco.",
            Texto::AgenteDescripcionClaudeCode => "Asistente de programación de Anthropic en la terminal",
            Texto::AgenteDescripcionCodexCli => "Agente de programación de OpenAI en la terminal",
            Texto::AgenteDescripcionAgy => "Agente de programación de Google en la terminal",
            Texto::ModalPreferenciasNoGuardadas => "No se pudieron guardar las preferencias",
            Texto::ContratoDevolverIntroduccion => "## 🔄 9. CÓMO DEVOLVER TU TRABAJO A ESTE MAPA\n\nMMCelt expone un servidor MCP. No edites el archivo `.mmcelt` directamente: usa sus herramientas para conservar la supervisión humana y las copias de seguridad.\n\n",
            Texto::ContratoDevolverFlujo => "1. `mmcelt_workspace_info`: descubre la carpeta autorizada y los mapas disponibles.\n2. `mmcelt_read_mindmap`: lee nodos, UUID, títulos y conexiones.\n3. `mmcelt_get_human_feedback`: lee correcciones y decisiones humanas.\n4. `mmcelt_sync_ai_progress`: devuelve avances al mapa existente sin sustituirlo.\n5. `mmcelt_create_mindmap`: crea un mapa nuevo; no sustituye un mapa humano.\n6. `mmcelt_export_ai_markdown`: regenera este documento cuando sea necesario.\n\nIdentidad: usa el UUID siempre que haya títulos repetidos; si envías UUID y título, ambos deben concordar. Nunca declares una aprobación humana ni cambies `review_status`: lo añadido por la IA nace como `GeneradoPorIA`. Cuando termines todo el trabajo, marca `work_finished: true` en tu última llamada a `mmcelt_sync_ai_progress` (o `mmcelt_create_mindmap`): hasta entonces MMCelt mantiene el mapa bloqueado para la persona.\n\nEdición: para renombrar un nodo envía su `id` con `new_title`; para quitar etiquetas usa `remove_tags`. Solo puedes borrar (`delete: true`) una hoja que creaste tú y que nadie ha tocado; en cualquier otro caso márcala con `status` `Descartado`.\n\n",
            Texto::ModalRutaElegidaNoValida => "La ruta elegida «{}» no existe o no es un programa; se usa la detección automática.",
            Texto::ModalElegirProgramaDe => "Elige el programa de {}",
            Texto::ModalDesconectadoDe => "desconectado de",
            Texto::ModalMmceltAccionReinicialoPara => "MMCelt {accion} {}. Reinícialo para que surta efecto.",
            Texto::ModalCopiaDeSeguridad => " Copia de seguridad: {}",
            Texto::ModalConectarConUnAgente => "conectar con un agente de IA",
            Texto::ModalDesconectarDeUnAgente => "desconectar de un agente de IA",
            Texto::ModalMapaMentalMmceltMmcelt => "Mapa Mental MMCelt (*.mmcelt, *.json)",
            Texto::ModalGuardarMapaMental => "Guardar Mapa Mental",
            Texto::ModalAbrirMapaMental => "Abrir Mapa Mental",
            Texto::ModalExportarMarkdownOptimizadoPara => "Exportar Markdown Optimizado para IA",
            Texto::ModalArchivoMarkdownMd => "Archivo Markdown (*.md)",

            Texto::InspectorSeleccionaUnNodo => "👈 Selecciona un nodo",
            Texto::InspectorSeleccionaUnNodoDetalle => "Haz clic en cualquier nodo del mapa mental para editar sus detalles, notas para la IA, etiquetas y estado.",
            Texto::InspectorTitulo => "📝 Inspector de Nodo",
            Texto::InspectorTituloDelConcepto => "Título del Concepto:",
            Texto::InspectorRol => "Rol:",
            Texto::InspectorRolAyuda => "Ver guía sobre roles arquitectónicos",
            Texto::InspectorArchivoRuta => "📁 Archivo/Ruta:",
            Texto::InspectorArchivoRutaPista => "ej. src/auth/jwt.rs",
            Texto::InspectorArchivoRutaAyuda => "Ver cómo vincular archivos de código",
            Texto::InspectorEstado => "Estado:",
            Texto::InspectorEstadoAyuda => "Ver guía sobre estados y progreso",
            Texto::InspectorControlHumano => "Control Humano:",
            Texto::InspectorControlHumanoAyuda => "Ver guía sobre control humano y correcciones a la IA",
            Texto::InspectorCorreccionExigida => "🛑 Corrección / Instrucción Exigida a la IA:",
            Texto::InspectorCorreccionExigidaPista => "Explica aquí qué debe cambiar o corregir la IA en su trabajo...",
            Texto::InspectorPrioridad => "Prioridad:",
            Texto::InspectorEtiquetas => "🏷️ Etiquetas / Tags:",
            Texto::InspectorEliminarTagAyuda => "Clic para eliminar tag",
            Texto::InspectorAnadirTagPista => "Añadir tag (ej. frontend)...",
            Texto::InspectorExplicacionParaLaIa => "📝 Explicación y Contexto para la IA:",
            Texto::InspectorNotasLeidasPorLaIa => "Estas notas serán leídas por el modelo de IA para expandir la idea.",
            Texto::InspectorNotasPista => "Escribe aquí el contexto a fondo, requisitos, dudas, o detalles técnicos que quieres que la IA analice y desarrolle...",
            Texto::InspectorBotonHijo => "➕ Hijo",
            Texto::InspectorBotonHijoAyuda => "Añadir hijo",
            Texto::InspectorBotonHermano => "➕ Hermano",
            Texto::InspectorBotonHermanoAyuda => "Añadir hermano",
            Texto::InspectorBotonConexion => "🔗 Conexión",
            Texto::InspectorBotonConexionAyuda => "Crear conexión cruzada",
            Texto::InspectorBotonEliminar => "🗑️ Eliminar",
            Texto::InspectorBotonEliminarAyuda => "Eliminar nodo",
            Texto::InspectorRelacionesCruzadas => "🔗 Conexiones Cruzadas:",
            Texto::InspectorRelacionesCruzadasAyuda => "Ver guía sobre dependencias cruzadas",
            Texto::InspectorMotivo => "Motivo:",
            Texto::InspectorConsejosYAcciones => "💡 Consejos y Acciones Rápidas:",
            Texto::InspectorCentrarVista => "🎯 Centrar Vista",
            Texto::InspectorReorganizar => "✨ Reorganizar",
            Texto::InspectorEditarVision => "🧭 Editar Visión",
            Texto::AyudaCambiarTema => "Cambiar tema de ayuda:",
            Texto::FichaProyectoTitulo => "🧭 Ficha del Proyecto",
            Texto::FichaProyectoAyuda => "Ver guía sobre la visión del creador",
            Texto::FichaProyectoTituloDelProyecto => "Título del Proyecto:",
            Texto::FichaProyectoVisionDelCreador => "Visión del Creador:",
            Texto::FichaProyectoSinVision => "⚠️ Sin visión explicada aún. Haz clic abajo para detallarla.",
            Texto::FichaProyectoEditarVisionYObjetivos => "✏️ Editar Visión y Objetivos",
            Texto::FichaProyectoEditarVisionAyuda => "Abrir panel completo de metas para la IA",

            Texto::MdInstruccionDeCorreccionY => "### 🛑 INSTRUCCIÓN DE CORRECCIÓN Y REAJUSTE DE PROYECTO PARA LA IA\n\n",
            Texto::MdHeRevisadoElMapa => "He revisado el mapa mental del proyecto **\"{}\"** en MMCelt y he introducido modificaciones y directivas de control:\n\n",
            Texto::MdTodoElMapaMental => "Todo el mapa mental ha sido validado satisfactoriamente. Procede con el siguiente hito de desarrollo.\n",
            Texto::MdPorFavorAcataEstrictamente => "Por favor, acata estrictamente los siguientes cambios en tu código/desarrollo:\n\n",
            Texto::MdSobreN => "- **Sobre `{}`**:\n",
            Texto::MdMiCorreccionN => "  👉 **Mi corrección:** {}\n",
            Texto::MdEstaOpcionEstaTotalmente => "  ⛔ **Esta opción está totalmente descartada.**\n",
            Texto::MdNadjuntoElMapaMental => "\nAdjunto el mapa mental completo actualizado para tu contexto a continuación:\n\n---\n",
            Texto::MdNodoCentralNN => "### 🎯 NODO CENTRAL: {}{}\n\n",
            Texto::MdPilarPrioridadNN => "#### 🏛️ Pilar: {} {} [{}] [Prioridad: {}]{}{}\n\n",
            Texto::MdElementoPrioridadN => "{}- **Elemento:** `{}` {} [{}] [Prioridad: {}]{}{}\n",
            Texto::MdNotasNN => "{}> 📝 **Notas:** {}\n\n",
            Texto::MdDocumentoDeMapaMental => "  DOCUMENTO DE MAPA MENTAL ESTRUCTURADO PARA PROCESAMIENTO CON INTELIGENCIA ARTIFICIAL\n",
            Texto::MdGeneradoPorMmceltMindmap => "  Generado por: MMCelt MindMap Engine\n",
            Texto::MdObjetivoServirComoEspecificacion => "  Objetivo: Servir como especificación semántica completa para que un LLM (Claude, GPT, Gemini, etc.)\n",
            Texto::MdComprendaAFondoLa => "            comprenda a fondo la idea del creador, analice su viabilidad y asista en su desarrollo.\n",
            Texto::MdMapaMentalDelProyecto => "# 🧠 MAPA MENTAL DEL PROYECTO: {}\n\n",
            Texto::MdVisionDelCreadorY => "## 🧭 1. VISIÓN DEL CREADOR Y CONTEXTO DEL PROYECTO\n\n",
            Texto::MdInstruccionParaLaIa => "> **INSTRUCCIÓN PARA LA IA:** Lee detenidamente esta sección. Representa la intención genuina del usuario, lo que ha intentado plasmar en el mapa mental y lo que busca conseguir en el mundo real.\n\n",
            Texto::MdLoQueElCreador => "### 🎯 Lo que el Creador ha Intentado Plasmar (Visión):\n",
            Texto::MdNoEspecificadoExplicitamenteEn => "*No especificado explícitamente en los metadatos globales. Consulta la jerarquía del mapa mental a continuación.*\n\n",
            Texto::MdObjetivosYResultadosDeseados => "### 🏁 Objetivos y Resultados Deseados:\n",
            Texto::MdContextoDeAplicacionPublico => "### 👥 Contexto de Aplicación / Público Objetivo:\n",
            Texto::MdResumenEjecutivoYMetricas => "## 📊 2. RESUMEN EJECUTIVO Y MÉTRICAS DEL MAPA\n\n",
            Texto::MdSinNodoRaiz => "(sin nodo raíz)",
            Texto::MdIdeaNodoRaizN => "- **Idea / Nodo Raíz:** `{}`\n",
            Texto::MdTotalDeNodosRamas => "- **Total de Nodos / Ramas:** {}\n",
            Texto::MdPilaresEstrategicosPrincipalesN => "- **Pilares Estratégicos Principales:** {}\n",
            Texto::MdRelacionesCruzadasTransversalesN => "- **Relaciones Cruzadas (Transversales):** {}\n",
            Texto::MdUltimaActualizacionN => "- **Última Actualización:** {}\n",
            Texto::MdEtiquetasGlobalesN => "- **Etiquetas Globales:** {}\n",
            Texto::MdNDesglosePorEstado => "\n**Desglose por Estado:**\n",
            Texto::MdIdeasPorMadurarN => "- 💡 Ideas por madurar: {}\n",
            Texto::MdEnInvestigacionN => "- 🔍 En investigación: {}\n",
            Texto::MdEnProgresoDesarrolloN => "- ⏳ En progreso / desarrollo: {}\n",
            Texto::MdDudasOBloqueosN => "- ❓ Dudas o bloqueos: {}\n",
            Texto::MdCompletadosValidadosNN => "- ✅ Completados / validados: {}\n\n",
            Texto::MdEstructuraJerarquicaDetalladaN => "## 🌳 3. ESTRUCTURA JERÁRQUICA DETALLADA\n\n",
            Texto::MdLaSiguienteJerarquiaRefleja => "> La siguiente jerarquía refleja la descomposición paso a paso de los conceptos, con sus notas de contexto asociadas.\n\n",
            Texto::MdNControlYDirectivas => "\n## 🛡️ 4. CONTROL Y DIRECTIVAS DE CORRECCIÓN DEL USUARIO (HUMAN-IN-THE-LOOP)\n\n",
            Texto::MdObligatorioParaLaIa => "> **OBLIGATORIO PARA LA IA:** El usuario ha revisado este mapa mental y ha establecido las siguientes correcciones de rumbo y validaciones:\n\n",
            Texto::MdCorreccionesYCambiosExigidos => "### ⚠️ CORRECCIONES Y CAMBIOS EXIGIDOS POR EL USUARIO:\n",
            Texto::MdNodoAfectadoN => "- **Nodo afectado:** `{}`\n",
            Texto::MdEstadoDeRevisionN => "  - **Estado de revisión:** {}\n",
            Texto::MdInstruccionDeCorreccionDel => "  - 🛑 **Instrucción de corrección del usuario:**\n    > {}\n",
            Texto::MdAtencionEsteEnfoqueHa => "  - ⛔ **Atención:** Este enfoque ha sido **DESCARTADO** por el usuario. No insistas en esta vía.\n",
            Texto::MdDescartadosPorLaIaPendientes => "### 🤖 DESCARTADOS POR LA IA, PENDIENTES DE REVISIÓN HUMANA:\n> Estas vías las descartó la IA, no el usuario, y el usuario todavía puede revisarlas. No las presentes como descartes del usuario y no las reabras por iniciativa propia.\n\n",
            Texto::MdDescartadoPorLaIaN => "- `{}`: descartado por la IA, pendiente de revisión humana.\n",
            Texto::MdCorreccionesAtendidasPendientes => "### ⏳ CORRECCIONES YA ATENDIDAS, PENDIENTES DE REVISIÓN:\n> La IA ya atendió estas correcciones del usuario y esperan a que él las revise. No son correcciones nuevas: no las rehagas salvo que el usuario vuelva a pedirlo.\n\n",
            Texto::MdCorreccionAtendidaN => "- `{}`: corrección atendida, pendiente de revisión.\n",
            Texto::MdRamasYDecisionesAprobadas => "### ✅ RAMAS Y DECISIONES APROBADAS POR EL USUARIO:\n",
            Texto::MdValidadoYAutorizadoPara => "- `{}`: Validado y autorizado para proceder.\n",
            Texto::MdNMatrizDeRelaciones => "\n## 🔗 5. MATRIZ DE RELACIONES CRUZADAS Y DEPENDENCIAS\n\n",
            Texto::MdNodoOrigenRelacionNodo => "| Nodo Origen | Relación | Nodo Destino | Motivo / Detalle |\n",
            Texto::MdDesconocido => "Desconocido",
            Texto::MdDependeDe => "➡️ **Depende de**",
            Texto::MdInspiradoPor => "💡 *Inspirado por*",
            Texto::MdBloqueaA => "⛔ **Bloquea a**",
            Texto::MdAlternativaA => "🔀 *Alternativa a*",
            Texto::MdSinergiaCon => "✨ *Sinergia con*",
            Texto::MdPuntosDeDecisionDudas => "## ❓ 6. PUNTOS DE DECISIÓN, DUDAS Y BLOQUEOS A RESOLVER\n\n",
            Texto::MdAreaDeAtencionPrioritaria => "> **ÁREA DE ATENCIÓN PRIORITARIA PARA LA IA:** El usuario ha señalado las siguientes incógnitas. Tu rol principal debe incluir proponer soluciones, opciones técnicas o análisis comparativos para estos puntos.\n\n",
            Texto::MdPrioridadN => "- **Prioridad:** {}\n",
            Texto::MdPertenecienteAlPilarN => "- **Perteneciente al pilar:** `{}`\n",
            Texto::MdDetallesPreguntaFormuladaN => "- **Detalles / Pregunta formulada:**\n  > {}\n",
            Texto::MdDetallesSinNotasAdicionales => "- **Detalles:** *Sin notas adicionales registradas.*\n",
            Texto::MdDiagramaVisualMermaidGrafo => "## 📐 7. DIAGRAMA VISUAL MERMAID (GRAFO)\n\n",
            Texto::MdPromptsDeAccionSugeridos => "## 💡 8. PROMPTS DE ACCIÓN SUGERIDOS PARA LA IA\n\n",
            Texto::MdCopiaYPegaCualquiera => "Copia y pega cualquiera de las siguientes instrucciones para comenzar a trabajar directamente con este mapa mental:\n\n",
            Texto::MdOpcionADesarrolloEstrategico => "### Opción A: Desarrollo Estratégico y Plan de Acción\n",
            Texto::MdActuaComoUnConsultor => "Actúa como un Consultor Estratégico y Arquitecto Principal. He compartido contigo el mapa mental de mi proyecto \"{}\". ",
            Texto::MdBasandoteEnMiVision => "Basándote en mi visión y en los pilares definidos, elabora un Plan de Ejecución detallado dividido en fases, asignando prioridades, dependencias críticas y entregables concretos.\n",
            Texto::MdOpcionBAplicacionDe => "### Opción B: Aplicación de Correcciones y Reajuste de Rumbo\n",
            Texto::MdHeRevisadoElMapa2 => "He revisado el mapa mental de \"{}\" en MMCelt y he marcado correcciones en la sección 4 'CONTROL Y DIRECTIVAS DE CORRECCIÓN DEL USUARIO'. Aplica esas correcciones y descarta lo señalado; no hagas nada que no esté en esa sección.\n",
            Texto::MdOpcionCResolucionDe => "### Opción C: Resolución de Dudas y Auditoría de Riesgos\n",
            Texto::MdRevisaEspecificamenteLaSeccion => "Revisa específicamente la sección '6. PUNTOS DE DECISIÓN, DUDAS Y BLOQUEOS A RESOLVER' de mi mapa mental. Para cada una de las dudas o hipótesis planteadas, ofrece 2 o 3 alternativas viables con sus pros, contras y una recomendación justificada.\n",
            // --- Barrido COD-011 (espanol) ---
            Texto::MapaInicialTitulo => "Mapa Mental Estratégico",
            Texto::MapaInicialNombreProyecto => "Mi Proyecto",
            Texto::MapaInicialIdeaCentral => "🎯 Idea Central",
            Texto::MapaInicialPilarArquitectura => "Arquitectura y Tecnología",
            Texto::MapaInicialNotaArquitectura => "Definición del stack y componentes clave.",
            Texto::MapaInicialPilarObjetivos => "Objetivos y Alcance",
            Texto::MapaInicialTagTech => "tech",
            Texto::MapaInicialTagObjetivo => "objetivo",
            Texto::MapaInicialPilarDudas => "Preguntas y Dudas",
            Texto::MapaInicialNotaDudas => "Dudas que la IA debe ayudar a resolver.",
            Texto::NodoNuevaIdea => "Nueva Idea",
            Texto::NodoNuevoHermano => "Nuevo Hermano",
            Texto::ArchivoNuevoProyectoDefecto => "Nuevo Proyecto",
            Texto::MensajeBienvenida => "Bienvenido a MMCelt. Haz clic en [+info] o en los menús para ayuda guiada.",
            Texto::MensajeTrabajoPrevioEncontrado => "Se encontró trabajo sin guardar de una sesión anterior.",
            Texto::AvisoSugerenciaEscalaInicial => "Interfaz ajustada al {:.0} % por el tamaño de la pantalla. Cámbialo en Ver → Tamaño de la interfaz, o con Ctrl + y Ctrl -",
            Texto::AvisoTamanoInterfazAjustado => "Tamaño de la interfaz: {:.0} %",
            Texto::AvisoAutoguardadoOk => "💾 Copia de seguridad automática guardada",
            Texto::AvisoAutoguardadoError => "⚠️ No se pudo escribir la copia automática; guarda con Ctrl+S",
            Texto::AvisoTrabajoRecuperado => "Trabajo recuperado {}",
            Texto::AvisoRecuperacionDescartada => "Copia de recuperación descartada",
            Texto::AvisoNodoHijoAnadido => "Nodo hijo añadido",
            Texto::AvisoNodoHermanoAnadido => "Nodo hermano añadido",
            Texto::AvisoNoEliminarRaiz => "No se puede eliminar el nodo raíz",
            Texto::AvisoNodoEliminado => "Nodo eliminado",
            Texto::BarraMetricasEstado => "Nodos: {} | Relaciones: {} | Zoom: {:.0}%",
            Texto::ModalCommit => "Commit",
            Texto::ContextoGuardarMapaMental => "guardar el mapa mental",
            Texto::ContextoAbrirMapaMental => "abrir el mapa mental",
            Texto::ContextoEscanearCarpeta => "escanear la carpeta de código",
            Texto::EscaneoRepositorioDefecto => "Repositorio de Código",
            Texto::EscaneoEstructuraDe => "Estructura de {}",
            Texto::EscaneoVision => "Mapeo arquitectónico automático del repositorio {}",
            Texto::EscaneoObjetivos => "Analizar, refactorizar y expandir la base de código existente con IA.",
            Texto::PlantillaLimpiaTituloDefecto => "Arquitectura Limpia",
            Texto::PlantillaLimpiaCapaDominio => "1. Dominio (Core)",
            Texto::PlantillaLimpiaNotaDominio => "Entidades, Value Objects, Reglas de negocio puras (sin dependencias externas).",
            Texto::PlantillaLimpiaEntidades => "Entidades y Modelos",
            Texto::PlantillaLimpiaReglasNegocio => "Reglas de Negocio / Validaciones",
            Texto::PlantillaLimpiaCapaAplicacion => "2. Casos de Uso (Application)",
            Texto::PlantillaLimpiaNotaAplicacion => "Orquestación de la lógica de negocio, Comandos, Queries, DTOs.",
            Texto::PlantillaLimpiaServiciosApp => "Servicios de Aplicación",
            Texto::PlantillaLimpiaPuertosApp => "Puertos / Interfaces (Traits)",
            Texto::PlantillaLimpiaCapaInfraestructura => "3. Infraestructura (Adapters)",
            Texto::PlantillaLimpiaNotaInfraestructura => "Base de datos (SQLx/Diesel), Repositorios, Servicios externos, Cache.",
            Texto::PlantillaLimpiaRepositoriosSql => "Repositorios & Migraciones SQL",
            Texto::PlantillaLimpiaClientesExternos => "Clientes HTTP / APIs Externas",
            Texto::PlantillaLimpiaCapaPresentacion => "4. Presentación / API",
            Texto::PlantillaLimpiaNotaPresentacion => "Controladores HTTP (Axum/Actix), puntos de acceso REST, intermediarios (middlewares), CLI.",
            Texto::PlantillaLimpiaRutasHttp => "Rutas y Handlers HTTP",
            Texto::PlantillaLimpiaMiddlewares => "Intermediarios de autenticación y CORS",
            Texto::PlantillaLimpiaRelacionRepo => "Implementa el puerto del repositorio",
            Texto::PlantillaLimpiaRelacionCasoUso => "Invoca el caso de uso",
            Texto::PlantillaFullstackTituloDefecto => "Aplicación Fullstack",
            Texto::PlantillaFullstackFrontend => "Frontend (SPA / UI)",
            Texto::PlantillaFullstackComponentesUi => "Componentes UI & Vistas",
            Texto::PlantillaFullstackEstadoCache => "Gestión de Estado & Cache",
            Texto::PlantillaFullstackClienteApi => "Cliente de API / HTTP",
            Texto::PlantillaFullstackBackend => "Servidor de la API",
            Texto::PlantillaFullstackEndpoints => "Endpoints REST / JSON",
            Texto::PlantillaFullstackAutenticacion => "Autenticación (JWT / OAuth)",
            Texto::PlantillaFullstackBaseDatos => "Base de Datos & Almacenamiento",
            Texto::PlantillaFullstackEsquemasTablas => "Esquemas de Tablas",
            Texto::PlantillaFullstackMigraciones => "Migraciones & Índices",
            Texto::PlantillaFullstackDevOps => "DevOps & Despliegue",
            Texto::PlantillaFullstackDockerfile => "Dockerfile & docker-compose",
            Texto::PlantillaFullstackCiCd => "CI/CD Pipeline (GitHub Actions)",
            Texto::PlantillaFullstackRelacionEndpoints => "Consume los endpoints",
            Texto::PlantillaFullstackRelacionDb => "Lee y escribe registros",
            Texto::EjemploAhorcadoAutor => "Ejemplo de MMCelt",
            Texto::EjemploAhorcadoVision => "Quiero programar el juego del ahorcado como primer proyecto completo: algo pequeño que pueda terminar de verdad, pero con todas las piezas de una aplicación real (lógica, interfaz, datos y pruebas). Me interesa más aprender a estructurar el código que añadir funcionalidades.",
            Texto::EjemploAhorcadoMetas => "Un juego jugable en la terminal, con al menos 100 palabras, que registre las partidas ganadas y perdidas. Terminado en dos fines de semana.",
            Texto::EjemploAhorcadoContexto => "Uso personal y como ejercicio de aprendizaje. Un solo jugador, sin red.",
            Texto::EjemploAhorcadoRaizTitulo => "Juego del Ahorcado",
            Texto::EjemploAhorcadoRaizNotas => "Adivinar una palabra oculta letra a letra, con un número limitado de fallos.",
            Texto::EjemploAhorcadoLogica => "Lógica del juego",
            Texto::EjemploAhorcadoLogicaNotas => "El núcleo, sin nada de interfaz. Debe poder probarse sin escribir ni leer por pantalla.",
            Texto::EjemploAhorcadoEstado => "Estado de la partida",
            Texto::EjemploAhorcadoEstadoNotas => "Palabra secreta, letras acertadas, letras falladas e intentos restantes. Todo lo que hace falta para saber si la partida sigue.",
            Texto::EjemploAhorcadoIntento => "Procesar un intento",
            Texto::EjemploAhorcadoIntentoNotas => "Recibe una letra y devuelve si acertó. Debe ignorar mayúsculas y tildes, y avisar si esa letra ya se había probado.",
            Texto::EjemploAhorcadoFin => "¿Cuándo termina la partida?",
            Texto::EjemploAhorcadoFinNotas => "Gana al descubrir todas las letras; pierde al agotar los intentos. ¿Seis fallos permitidos, como el dibujo clásico, o configurable?",
            Texto::EjemploAhorcadoInterfaz => "Interfaz",
            Texto::EjemploAhorcadoInterfazNotas => "Empezar por la terminal, que es lo más rápido de tener funcionando. Dejar la puerta abierta a una gráfica después.",
            Texto::EjemploAhorcadoDibujo => "Dibujo del ahorcado",
            Texto::EjemploAhorcadoDibujoNotas => "Siete estados en arte ASCII, uno por cada fallo. Guardarlos como constantes de texto, no generarlos.",
            Texto::EjemploAhorcadoEntrada => "Leer la letra del jugador",
            Texto::EjemploAhorcadoEntradaNotas => "Rechazar lo que no sea una única letra y volver a preguntar, sin gastar intento.",
            Texto::EjemploAhorcadoGrafica => "¿Versión gráfica más adelante?",
            Texto::EjemploAhorcadoGraficaNotas => "Tentador, pero alargaría mucho el proyecto. Decisión: primero que funcione en terminal.",
            Texto::EjemploAhorcadoPalabras => "Banco de palabras",
            Texto::EjemploAhorcadoPalabrasNotas => "Mínimo 100 palabras en español, sin nombres propios.",
            Texto::EjemploAhorcadoOrigen => "¿De dónde salen las palabras?",
            Texto::EjemploAhorcadoOrigenNotas => "Opciones: incrustadas en el código (simple pero rígido) o en un archivo de texto (editable sin recompilar). Me inclino por el archivo.",
            Texto::EjemploAhorcadoDificultad => "Niveles de dificultad",
            Texto::EjemploAhorcadoDificultadNotas => "Agrupar por longitud: fácil hasta 5 letras, medio hasta 8, difícil el resto.",
            Texto::EjemploAhorcadoEstadisticas => "Estadísticas",
            Texto::EjemploAhorcadoEstadisticasNotas => "Partidas ganadas y perdidas, y racha actual. Guardar en un archivo para que sobrevivan al cierre.",
            Texto::EjemploAhorcadoPruebas => "Pruebas",
            Texto::EjemploAhorcadoPruebasNotas => "Probar la lógica, no la interfaz: acierto, fallo, letra repetida, victoria y derrota.",
            Texto::EjemploAhorcadoRelacionLogica => "Solo se puede probar si la lógica no depende de la pantalla",
            Texto::EjemploAhorcadoRelacionDibujos => "El número de dibujos depende de cuántos fallos se permitan",
            Texto::EjemploAhorcadoRelacionDificultad => "Agrupar por dificultad es más fácil si las palabras están en un archivo",
            Texto::EjemploNegocioVision => "Cocino bien y quiero vender comida casera preparada, del tipo que la gente no tiene tiempo de hacer entre semana. No quiero abrir un local ni endeudarme: empezar pequeño desde mi cocina, ver si hay clientes de verdad, y crecer solo si funciona.",
            Texto::EjemploNegocioMetas => "Vender 30 comidas a la semana en tres meses, cubriendo costes y pagándome el tiempo. Inversión inicial por debajo de 1.500 €.",
            Texto::EjemploNegocioContexto => "Gente que trabaja fuera y come en casa: parejas jóvenes y familias del barrio. Reparto en un radio de 3 km.",
            Texto::EjemploNegocioRaizTitulo => "Comida casera a domicilio",
            Texto::EjemploNegocioRaizNotas => "Comida preparada, casera y de temporada, entregada lista para calentar.",
            Texto::EjemploNegocioProducto => "Producto",
            Texto::EjemploNegocioProductoNotas => "Pocos platos, bien hechos y que aguanten bien el transporte y el recalentado.",
            Texto::EjemploNegocioCarta => "Carta semanal de 5 platos",
            Texto::EjemploNegocioCartaNotas => "Guisos, legumbres y platos de cuchara: es lo que menos se cocina en casa entre semana y lo que mejor viaja.",
            Texto::EjemploNegocioRaciones => "¿Ración individual o familiar?",
            Texto::EjemploNegocioRacionesNotas => "La individual es más fácil de repartir; la familiar sube el ticket medio. Probar ambas el primer mes y ver qué piden.",
            Texto::EjemploNegocioEnvases => "Envases",
            Texto::EjemploNegocioEnvasesNotas => "Aptos para microondas y reciclables. Es lo primero que ve el cliente: importa más de lo que parece.",
            Texto::EjemploNegocioLegal => "Permisos y legalidad",
            Texto::EjemploNegocioLegalNotas => "Lo que puede parar el proyecto entero. Resolverlo antes de gastar un euro en material.",
            Texto::EjemploNegocioCocinaPropia => "¿Puedo vender desde mi cocina?",
            Texto::EjemploNegocioCocinaPropiaNotas => "Consultar normativa sanitaria local. Si no se puede, buscar alquiler por horas en un obrador compartido.",
            Texto::EjemploNegocioManipulador => "Carné de manipulador de alimentos",
            Texto::EjemploNegocioManipuladorNotas => "Curso corto y barato. Sin excusa para no tenerlo ya.",
            Texto::EjemploNegocioAutonomo => "Alta como autónomo",
            Texto::EjemploNegocioAutonomoNotas => "Tarifa plana el primer año. Dar de alta justo cuando empiece la venta, no antes.",
            Texto::EjemploNegocioFinanzas => "Números y costes",
            Texto::EjemploNegocioFinanzasNotas => "Si los números no salen aquí, no salen en ninguna parte.",
            Texto::EjemploNegocioCosteRacion => "Coste por ración",
            Texto::EjemploNegocioCosteRacionNotas => "Ingredientes (2,50 €) + envase (0,40 €) + energía (0,30 €) = ~3,20 € por ración.",
            Texto::EjemploNegocioPrecioVenta => "¿A qué precio vendo?",
            Texto::EjemploNegocioPrecioVentaNotas => "Objetivo: 7,50 € individual / 18 € familiar (3 raciones). Margen bruto sobre el 55 %.",
            Texto::EjemploNegocioInversionInicial => "Inversión inicial",
            Texto::EjemploNegocioInversionInicialNotas => "Ollas grandes (200 €), envasadora al vacío (150 €), envases primer mes (100 €), folletos (80 €), carné (50 €). Total: < 600 €.",
            Texto::EjemploNegocioClientes => "Cómo llegar a los clientes",
            Texto::EjemploNegocioClientesNotas => "Empezar por lo cercano y barato antes de gastar en publicidad.",
            Texto::EjemploNegocioCanalClientes => "Boca a boca y grupo de WhatsApp del barrio",
            Texto::EjemploNegocioCanalClientesNotas => "10 primeros clientes: vecinos y conocidos que prueben gratis la primera vez y recomienden.",
            Texto::EjemploNegocioPedidos => "¿Cómo se hacen los pedidos?",
            Texto::EjemploNegocioPedidosNotas => "Por WhatsApp antes del domingo a las 20:00. Cocinar el lunes y repartir martes y miércoles.",
            Texto::EjemploNegocioPlataformas => "¿Plataformas de reparto?",
            Texto::EjemploNegocioPlataformasNotas => "Descartado: cobran 30-35 % de comisión. El margen no da. Reparto propio a pie/bici en el barrio.",
            Texto::EjemploNegocioOperaciones => "Preparación y reparto",
            Texto::EjemploNegocioOperacionesNotas => "Lunes tarde: compras y cocinado. Martes mañana: entregas (12:00 a 14:00).",
            Texto::EjemploNegocioRelacionCocinaCoste => "Si hay que alquilar obrador, el coste por ración cambia por completo",
            Texto::EjemploNegocioRelacionRacionPrecio => "El tamaño de la ración determina el precio que se puede pedir",
            Texto::EjemploNegocioRelacionPrecioCoste => "El precio tiene que salir del coste, no de lo que cobra el vecino",
            Texto::EjemploNegocioRelacionPlataformaMargen => "La comisión se comería el margen calculado",
            Texto::EjemploNegocioRelacionPedidosCanal => "El canal de pedidos debe ser el que ya usan los vecinos",

            Texto::TemaOscuro => "🌙 Tema Oscuro",
            Texto::TemaClaro => "☀️ Tema Claro",
            Texto::TemaAltoContraste => "👁️ Alto Contraste",
            Texto::TituloDeLaVentana => "MMCelt v{} - Mapas Mentales para IA",
            Texto::VersionCompilado => "Compilado",
            Texto::VersionRama => "Rama",
            Texto::VersionArbolSucio => "AVISO: se compiló con cambios sin guardar en el repositorio, así que este ejecutable no corresponde exactamente al commit indicado.",
            Texto::VersionEjecutable => "Ejecutable",
            Texto::SufijoArchivoCorrecciones => "Correcciones_IA",
            Texto::TeclaTabulador => "Tabulador",
            Texto::TeclaIntro => "Intro",
            Texto::ProyectoSinNombreDeCarpeta => "Proyecto MMCelt",
            Texto::FormatoAlSerializarProyecto => "al serializar el proyecto",
            Texto::FormatoAlInterpretarMapa => "al interpretar el mapa mental",
            Texto::FormatoAlSerializarRecuperacion => "al serializar la copia de recuperación",
            Texto::FormatoAlLeerRecuperacion => "al leer la copia de recuperación",
            Texto::FormatoAlLeerConfiguracionAgentes => "al leer la configuración de agentes",
            Texto::FormatoAlGuardarConfiguracionAgentes => "al guardar la configuración de agentes",
            Texto::FormatoAlSerializarPreferencias => "al serializar las preferencias",
            Texto::FormatoAlLeerIdentidadProyecto => "al leer la identidad del proyecto",
            Texto::FormatoAlGuardarIdentidadProyecto => "al guardar la identidad del proyecto",
            Texto::FormatoAlInterpretarCambioExterno => "al cargar un cambio externo del mapa",
            Texto::FormatoAlLeerConfiguracionDelAgente => "al leer la configuración del agente «{}»",
            Texto::FormatoAlGenerarConfiguracionDelAgente => "al generar la configuración del agente",
            Texto::FormatoAlSerializarExpedienteSesion => "al serializar el expediente de sesión",
            Texto::FormatoAlSerializarEstadoSesion => "al serializar el estado de la sesión",
            Texto::FormatoAlValidarExpedienteSesion => "al validar el expediente de sesión",
            Texto::FormatoAlPrepararDatosDeNodo => "al preparar los datos de un nodo para exportarlo",
            Texto::FormatoAlPrepararDatosDeProyecto => "al preparar los datos del proyecto para exportarlo",
            Texto::FormatoAlLeerReciboDevolucion => "al leer el recibo de devolución «{}»",
            Texto::ContextoAbrirProyectoIa => "abrir el proyecto y las instrucciones para la IA",
            Texto::RecuperacionDelArchivo => "del {fecha} a las {hora}, de «{nombre}»",
            Texto::RecuperacionSinArchivo => "del {fecha} a las {hora}, de un mapa que nunca llegó a guardarse",
            Texto::AyudaAutoguardadoDesactivado => "El autoguardado está desactivado; actívalo para tener una copia por si el programa se cierra sin avisar.",
            Texto::EtiquetaEjemploNucleo => "nucleo",
            Texto::EtiquetaEjemploDatos => "datos",
            Texto::EtiquetaEjemploCalidad => "calidad",
            Texto::EtiquetaEjemploProducto => "producto",
            Texto::EtiquetaEjemploFinanzas => "finanzas",
            Texto::EtiquetaEjemploOperaciones => "operaciones",
            Texto::NodoDesconocido => "desconocido",
            Texto::NodoNinguno => "ninguno",
            Texto::RevisionSinMarcar => "⚪ Sin marcar",
            Texto::RevisionGeneradaPorIa => "🤖 Generado por IA",
            Texto::RevisionPendiente => "⏳ Pendiente de Revisión",
            Texto::RevisionAprobadaPorHumano => "🛡️ Aprobado por Usuario",
            Texto::RevisionRequiereCorreccion => "⚠️ Requiere Corrección",
            Texto::DisposicionArbolBalanceado => "Árbol Balanceado (Izq/Der)",
            Texto::DisposicionRadial => "Radial / Circular",
            Texto::DisposicionLibre => "Posición Libre Manual",
            Texto::EstadoNodoIdea => "💡 Idea",
            Texto::EstadoNodoInvestigando => "🔍 Investigando",
            Texto::EstadoNodoEnProgreso => "⏳ En Progreso",
            Texto::EstadoNodoDudaBloqueo => "❓ Duda / Bloqueo",
            Texto::EstadoNodoCompletado => "✅ Completado",
            Texto::EstadoNodoDescartado => "⛔ Descartado",
            Texto::PrioridadNodoBaja => "🔽 Baja",
            Texto::PrioridadNodoMedia => "🔷 Media",
            Texto::PrioridadNodoAlta => "⚡ Alta",
            Texto::PrioridadNodoCritica => "🔥 Crítica",
            Texto::RolNodoIdeaCentral => "🎯 Idea Central",
            Texto::RolNodoPilarEstrategico => "🏛️ Pilar Estratégico",
            Texto::RolNodoSubtema => "📌 Subtema / Módulo",
            Texto::RolNodoHipotesisDuda => "❓ Hipótesis / Duda",
            Texto::RolNodoAccionTarea => "⚡ Tarea / Acción",
            Texto::RolNodoRecursoHerramienta => "🔧 Recurso / Herramienta",
            Texto::RelacionDependencia => "Dependencia (Requiere)",
            Texto::RelacionInspiradoPor => "Inspirado por",
            Texto::RelacionBloquea => "Bloquea a",
            Texto::RelacionAlternativaA => "Alternativa a",
            Texto::RelacionSinergia => "Sinergia con",
            Texto::IaEnvioEsperaAlAgente => "🔒 Un agente está trabajando en este mapa: no se le puede enviar otro encargo hasta que termine",
            Texto::AvisoEncargoEnLaConsolaAbierta => "📤 El encargo ha llegado a la consola del agente, que seguía abierta esperándolo",
            Texto::AvisoEncargoEnLaColaDeCodex => "📤 El encargo está en la cola de la conversación abierta de Codex: lo recogerá al terminar su turno",
            Texto::AvisoConversacionReanudada => "📤 La consola del agente estaba cerrada: se ha abierto otra que continúa la misma conversación",
            Texto::ConsolaNoSeAbrioElAgente => "⚠ No se ha podido abrir el agente «{}»: {}. Pulsa Intro para cerrar esta ventana.",
            Texto::ContratoEsperarElSiguienteEncargo => "\n## Siguientes encargos\n\nAl terminar cada encargo, deja en segundo plano esta orden (en Claude Code, con la herramienta Bash y `run_in_background`; nunca en primer plano, porque bloquearía tu consola):\n\n`{}`\n\nCuando termine, imprime la ruta de un encargo nuevo de la persona: léelo y atiéndelo igual que este, y al acabar vuelve a dejar la orden en segundo plano. En PowerShell, antepón `& ` a la orden y añade `| ForEach-Object { $_ }` al final: sin esa tubería, PowerShell no espera a que la orden termine, y la espera se cierra sin recoger nada.\n",
            Texto::ContratoAnotarElHiloDeCodex => "\n## Siguientes encargos\n\nAntes de empezar, ejecuta una vez esta orden para que MMCelt te haga llegar los encargos siguientes a esta misma conversación (en PowerShell, antepón `& `):\n\n`{}`\n",
            Texto::ModalPermitirHerramientasSinPreguntar => "Permitir que el agente use las herramientas de MMCelt sin preguntar",
            Texto::ModalPermitirHerramientasSinPreguntarAyuda => "Al conectar, Codex aprobará las herramientas de MMCelt y confiará en la carpeta de trabajo, y Claude Code las permitirá en los ajustes locales de esa carpeta. Es un solo ajuste para todos los agentes: al cambiarlo, MMCelt lo aplica enseguida a los que ya están conectados a esta carpeta. Desmarcarla retira la aprobación que escribió MMCelt; la confianza de Codex en la carpeta se queda y se quita a mano en su config.toml.",
            Texto::SesionAgenteClaudeCodePreguntaPorLaCarpeta => "Claude Code preguntará una vez si confías en esta carpeta: responde que sí.",

        }
    }

    /// La versión en inglés.
    fn ingles(self) -> &'static str {
        match self {
            Texto::MenuArchivo => "📁 File",
            Texto::ArchivoNuevoMapa => "📄 New Mind Map",
            Texto::ArchivoEjemplos => "📚 Examples (complete maps)",
            Texto::ArchivoPlantillas => "✨ Architecture Templates",
            Texto::ArchivoEscanearCarpeta => "🔍 Scan Code Folder...",
            Texto::ArchivoEscanearCarpetaAyuda => {
                "Automatically maps an existing code folder on your disk"
            }
            Texto::ArchivoAbrirMapa => "📂 Open Map (.mmcelt / .json)...",
            Texto::ArchivoGuardar => "💾 Save",
            Texto::ArchivoGuardarComo => "💾 Save As...",

            Texto::MenuEdicion => "✏️ Edit",
            Texto::EdicionDeshacer => "↩️ Undo",
            Texto::EdicionRehacer => "↪️ Redo",
            Texto::PanelBuscarNodo => "🔍 Search by title or tag",
            Texto::PanelBusquedaSinResultados => "No node matches",
            Texto::PanelFiltroTodosLosEstados => "All statuses",
            Texto::PanelFiltroTodasLasPrioridades => "All priorities",
            Texto::VerAutoguardado => "💾 Autosave",
            Texto::AutoguardadoDesactivado => "Off",
            Texto::AutoguardadoCadaMinuto => "Every minute",
            Texto::AutoguardadoCadaNMinutos => "Every {} minutes",
            Texto::EdicionAnadirHijo => "➕ Add Child Node",
            Texto::EdicionAnadirHermano => "➕ Add Sibling Node",
            Texto::EdicionEliminarNodo => "🗑️ Delete Selected Node",
            Texto::EdicionCrearConexionCruzada => "🔗 Create Cross Link / Dependency...",

            Texto::AvisoProyectoNuevo => "New project created.",
            Texto::AvisoSeleccionaNodoDeOrigen => "Select a source node first",
            Texto::AvisoMapaImportado => "Map imported.",
            Texto::AvisoCopiaDelAnterior => "The previous map was saved as a recovery copy.",
            Texto::AvisoSinCopiaDelAnterior => "The previous map could not be backed up.",
            Texto::AvisoRelacionAnadida => "Cross link added",
            Texto::AvisoRelacionNoCreada => {
                "The link could not be created: check that the target node is still on the map"
            }

            Texto::EjemploAhorcado => "🎮 Video game: Hangman",
            Texto::EjemploAhorcadoAyuda => {
                "A small programming project: logic, interface, \
             data and tests, with its open questions"
            }
            Texto::EjemploNegocio => "🍲 Food delivery business",
            Texto::EjemploNegocioAyuda => {
                "A non-technical example: product, permits, costs and \
             customers, with decisions already ruled out"
            }
            Texto::AvisoEjemploTecnicoCargado => {
                "Example loaded. Look at the notes and at the nodes marked as open questions."
            }
            Texto::AvisoEjemploNegocioCargado => {
                "Example loaded. MMCelt works the same for businesses as for software."
            }
            Texto::PlantillaArquitecturaLimpia => "🏛️ Clean Architecture (Hexagonal)",
            Texto::PlantillaFullstack => "🌐 Fullstack Web App (Frontend + Backend + DB)",
            Texto::AvisoPlantillaArquitecturaCargada => "Clean Architecture template loaded.",
            Texto::AvisoPlantillaFullstackCargada => "Fullstack template loaded.",
            Texto::AvisoRepositorioMapeado => "Repository {} mapped successfully.",
            Texto::AvisoRepositorioMapeadoConOmisiones => "Repository {} mapped; {n} folders or files could not be read and are not in the map.",
            Texto::AvisoArchivoAbierto => "Opened {}.",

            Texto::AvisoNodosReorganizados => "Nodes rearranged",
            Texto::AvisoReorganizarNoAplica => "In Free Manual Position, positions are set by hand: switch the layout mode to let the program arrange them",
            Texto::AvisoEligeUnDestino => "Choose a target node first",
            Texto::AvisoSeleccionaUnNodo => "Select a node first",
            Texto::AvisoArrastreEnModoAutomatico => "Automatic layout active: switch to Free Drag to place nodes manually",

            Texto::BotonCancelar => "Cancel",
            Texto::BotonCerrar => "Close",
            Texto::BotonEntendido => "Got it",
            Texto::SesionAgenteTitulo => "Send to an agent",
            Texto::SesionAgenteContrato => "MMCelt contract (protected)",
            Texto::SesionAgenteReglas => "Common project rules",
            Texto::SesionAgenteContexto => "Mind map context (generated)",
            Texto::SesionAgenteEncargo => "Task for this session",
            Texto::SesionAgenteFuentes => "Detected native instructions (not added automatically)",
            Texto::SesionAgenteGuardarReglas => "Save as common rules",
            Texto::SesionAgenteIniciar => "Start in console",
            Texto::SesionAgenteEjecutable => "This executable will be opened",
            Texto::SesionAgenteSoloMcpAviso => "MCP only: MMCelt will prepare the files and watch the map, but it will not open a console.",
            Texto::SesionAgenteEncargoVacioAviso => {
                "The task is empty. To send to an agent, first define what task it should perform."
            }
            Texto::SesionAgenteBotonConfigurarEncargo => "Configure task...",
            Texto::SesionAgentePrepararMcp => "Prepare for MCP",
            Texto::SesionAgentePreparando => "Preparing the map and session files…",

            Texto::MenuInteligenciaArtificial => "🤖 Artificial Intelligence",
            Texto::MenuVerYDiseno => "🎨 View and Design",
            Texto::MenuAyuda => "❓ Help",
            Texto::BarraCerrarAyudaDetallada => "📖 Close Help",
            Texto::BarraAbrirAyudaDetallada => "📖 Detailed Help",
            Texto::BarraSinGuardar => "📄 [Unsaved]",
            Texto::BarraMapaSinNombre => "Map",

            Texto::GalletaGuiaRapida => "🍪 Quick Guide:",
            Texto::GalletaMasInfo => "+info",
            Texto::GalletaMasInfoAyuda => {
                "Open the right side panel with all the detailed information, options and \
                 steps to follow"
            }
            Texto::GalletaOcultarAyuda => {
                "Hide the help crumbs (you can turn them back on from the Help menu)"
            }

            Texto::ArchivoExportarMarkdown => "🤖 Export Markdown for AI (.md)",
            Texto::ArchivoExportarOpml => "🧭 Export to OPML (.opml)...",
            Texto::ArchivoImportarOpml => "🧭 Import from OPML (.opml)...",
            Texto::ModalOpmlEsquemaOpml => "OPML Outline (*.opml)",
            Texto::AvisoOpmlExportado => "Exported to {}.",
            Texto::AvisoOpmlImportado => "Imported {}.",
            Texto::AvisoOpmlImportadoSinMetadatos => {
                "Imported {}. The file did not carry MMCelt metadata: default values were assigned."
            }
            Texto::AvisoOpmlNoSePudoInterpretar => "Could not interpret the file as OPML.",
            Texto::ContextoExportarOpml => "export to OPML",
            Texto::ContextoImportarOpml => "import from OPML",
            Texto::ArchivoExportarFreemind => "🧭 Export to FreeMind (.mm)...",
            Texto::ArchivoImportarFreemind => "🧭 Import from FreeMind (.mm)...",
            Texto::ModalFreemindEsquemaMm => "FreeMind Map (*.mm)",
            Texto::AvisoFreemindExportado => "Exported to {}.",
            Texto::AvisoFreemindImportado => "Imported {}.",
            Texto::AvisoFreemindImportadoSinMetadatos => {
                "Imported {}. The file did not carry MMCelt metadata: default values were assigned."
            }
            Texto::AvisoFreemindNoSePudoInterpretar => "Could not interpret the file as FreeMind (.mm).",
            Texto::ContextoExportarFreemind => "export to FreeMind",
            Texto::ContextoImportarFreemind => "import from FreeMind",
            Texto::ArchivoDialogoSeleccionarCarpeta => "Select the Code Folder to Map",

            Texto::EjemplosEncabezado => "Example maps with real notes and open questions:",

            Texto::EdicionEditarTextoDelNodo => "✏️ Edit Node Text",

            Texto::TeclaSuprimir => "Del",
            Texto::TeclaEspacio => "Space",
            Texto::TeclaInicio => "Home",
            Texto::TeclaInsertar => "Insert",
            Texto::BarraVersionNuevaDisponible => "⬆ New version available:",
            Texto::VerComprobarVersionNueva => "Check for a new version at startup",
            Texto::SueltaHacerHijo => "➕ Make child",
            Texto::SueltaConectar => "🔗 Connect with a link",
            Texto::SueltaMoverSinTapar => "➡ Move here without covering",
            Texto::SueltaCancelar => "↩ Cancel",
            Texto::SueltaHacerHermano => "↔ Make sibling",
            Texto::SueltaNoSePuedeConectar => "Not needed: they are already linked by the hierarchy or by another connection.",
            Texto::SueltaNoSePuedeHacerHijo => "Not possible: it is the root, it already hangs from this node, or it would create a loop.",
            Texto::SueltaNoSePuedeHacerHermano => "Not possible: the node below is the root, they are already siblings, or it would create a loop.",
            Texto::SueltaNoSePuedeMover => "Could not move it: the two nodes are no longer siblings, or one of them is no longer in the map.",
            Texto::MenuContextualTitulo => "Node actions",
            Texto::IconoTieneNotas => "📝 Has notes: select it to read them in the inspector",

            Texto::IaConectarConMisIas => "🔌 Connect MMCelt with my AIs...",
            Texto::IaConectarConMisIasAyuda => {
                "Detects installed console agents (Claude Code, \
                 Codex CLI, Antigravity CLI (agy)) and connects them to MMCelt in one click"
            }
            Texto::IaMenuEnviarA => "📤 Send to...",
            Texto::IaMenuEnviarAAyuda => {
                "Saves the map, exports the AI document, and enables automatic tracking"
            }
            Texto::IaSinAgentesDetectados => "No installed agents were detected.",
            Texto::IaDetenerSeguimiento => "⏹ Stop tracking",
            Texto::IaVigilandoCambios => "🟢 Watching for AI changes",
            Texto::BloqueoAgenteTrabajando => "🔒 An agent is working on this map: it cannot be edited until it finishes",
            Texto::BloqueoRecuperarControl => "Take back control",
            Texto::AvisoBloqueoEdicionRechazada => "The map is locked while the agent works: the change was not applied",
            Texto::AvisoBloqueoCierreEnEspera => "MMCelt can be closed once the agent delivers its map or you take back control",
            Texto::AvisoIaNodosDemasiadoHondos => "{} nodes were below the maximum depth and have not been imported",
            Texto::AvisoIaConexionSinExtremo => "The connection with “{}” was not created: no node has that title",
            Texto::AvisoIaConexionAmbigua => "The connection with “{}” was not created: several nodes have that title",
            Texto::AvisoIaRelacionDesconocida => "The relation type “{}” is not recognised and “{}” has been used",
            Texto::AvisoMapaDelAgenteNoValido => "The agent left a map that cannot be opened; the previous one stays. The details are in the error log",
            Texto::AvisoImportacionVariasRaices => "The document had {} roots: they all hang from a new root with the document's title",
            Texto::ContextoImportarOpmlVariasRaicesAlTope => "import from OPML: joining the document's several roots under a new root takes a branch past the level limit",
            Texto::ContextoImportarFreemindVariasRaicesAlTope => "import from FreeMind: joining the document's several roots under a new root takes a branch past the level limit",
            Texto::AvisoIaYMas => "more warnings: {}",
            Texto::MdAlcanceSoloElMapa => "Work only on the map: do not write code or create or change project files, and return the result to the map with MMCelt's MCP tools.\n",
            Texto::MdSinCorrecciones => "No corrections or approved branches are recorded in the map.\n\n",
            Texto::MdSinDudas => "No doubts, hypotheses or blockers are recorded in the map.\n\n",
            Texto::ContratoAlcance => "Scope: do what the task asks and nothing outside it. If the task is only about the map, do not write code or change project files.\n\n",
            Texto::ContratoIdioma => "Language: answer the person in English and write in English whatever you add to the map (titles, notes and progress). Tool names, JSON keys and canonical values stay exactly as they are, untranslated.\n\n",
            Texto::ContratoValoresCanonicos => "Canonical values to send literally:\n",
            Texto::PromptCabeceraContrato => "# MMCELT CONTRACT\n\n",
            Texto::PromptPrecedencia => "Precedence: human corrections > MMCelt contract > task > project rules.\n\n",
            Texto::PromptCabeceraReglas => "\n# COMMON PROJECT RULES\n\n",
            Texto::PromptCabeceraContexto => "\n# MAP CONTEXT\n\n",
            Texto::PromptCabeceraEncargo => "\n# TASK FOR THIS SESSION\n\n",
            Texto::PromptCabeceraFuenteNativa => "\n\n## ACCEPTED NATIVE SOURCE: ",
            Texto::PlantillaEncargoOpcionD => "Option D: Build the Application from the Map",
            Texto::MdOpcionDProgramar => "### Option D: Build the Application from the Map\n",
            Texto::MdProgramarAPartirDelMapa => "I want to build the application that my MMCelt mind map “{}” describes. Write the code only inside the subfolder “{}”, next to the map file, and change nothing outside it except the map.\nBefore writing any code:\n1. Read the whole map with MMCelt's MCP tools and do not ask me what it already says.\n2. Ask me what I need, one question at a time, each with the option you recommend: where it will be used (computer, phone, browser or several: Windows, Linux, web, Android); how it will be obtained (installed, opened without installing, or a web page); whether it must work offline; what data it keeps (none, on the device, or shared through accounts); who will maintain it (whether I can program or not); and what limits apply (free only, licences, no paid services).\n3. Do not ask me about technology: propose the language and framework yourself, with their pros, cons and one alternative, and wait until I approve it or ask for another.\n4. Show me the plan step by step, record each decision in the map with the MCP tools, and ask my permission before installing anything.\n5. Do not consider anything finished without running its tests; when you finish, explain how to start the program.\n",
            Texto::VerVisionPasoAPaso => "Step-by-step view",
            Texto::BarraVisionPasoAPasoActiva => "Step-by-step view: click a card to walk through the map; Esc or a click on the background clears the focus.",
            Texto::AvisoAgenteTermino => "✅ The agent has finished: the map can be edited again",
            Texto::HistorialEncargosTitulo => "Request history\n\nMMCelt adds an entry here each time it sends a request to an agent, and a line when the agent marks it as finished. The text of each request goes below its entry, indented.\n",
            Texto::HistorialEncargoEnviado => "\nOn {} a request was sent to {} about the map “{}”. Send status: {}.\nText of the request:\n{}\n",
            Texto::HistorialEncargoTerminado => "\n{}: {} finished the request about the map “{}”.\n",
            Texto::HistorialEstadoPreparado => "prepared, no console opened",
            Texto::HistorialEstadoIniciado => "console opened",
            Texto::HistorialEstadoFallido => "the console could not be opened",
            Texto::HistorialEstadoTerminado => "finished",
            Texto::CarpetaTrabajoConAgentes => "Work with agents",
            Texto::NombreDelLeemeDeLaCarpeta => "README.txt",
            Texto::NombreDelHistorialDeEncargos => "Request history.txt",
            Texto::CarpetaDeLosEnvios => "Sent requests",
            Texto::CarpetaDeLasCopiasDeSeguridad => "Backups",
            Texto::NombreDelEncargoDelEnvio => "Request.txt",
            Texto::NombreDeLasInstruccionesDelEnvio => "Full instructions for the agent.md",
            Texto::NombreDeLosDatosDelEnvio => "Send details.json",
            Texto::LeemeDeLaCarpetaDeTrabajo => "What is in the MMCelt work folder\n\nMMCelt created this folder so that you can follow the work you do with artificial intelligence agents, find what you need and pick it up again later. This file explains each item of the work folder, which is the folder that contains this one.\n\nThe maps\n\nThe files with the .mmcelt extension in the work folder are your maps. They are your work: open them with MMCelt.\n\nThe document for the AI\n\nNext to each map there is a document with the same name ending in _AI.md; for example, plan_AI.md goes with plan.mmcelt. It is the map written for an agent to read. MMCelt generates it again every time you send the map to an agent and every time an agent saves the map, so do not edit it by hand: your changes would be lost.\n\nThe request history\n\nThe file “{historial}” in this folder lists, in order, every request MMCelt has sent to an agent: the date, the agent, the map, how the send ended and the text of the request. It also notes when the agent finished.\n\nThe dates in the history and in the names of the sends and of the backups are in this computer's local time. In the history, each date also shows in brackets its difference from UTC; for example, 2026-12-15 16.19 (UTC+01:00).\n\nThe sent requests\n\nThe folder “{envios}” keeps one folder for each send. Its name gives the date and time, the agent and the map; for example, 2026-12-15 16.11 Codex CLI - plan. Inside there are three files. “{encargo}” is the request exactly as you wrote it. “{instrucciones}” holds the full instructions the agent received, with the request, the project rules and the map. “{datos}” keeps the technical details of the send, which MMCelt uses to know when the agent finished.\n\nThe backups\n\nThe folder “{copias}” keeps copies of the maps and of their documents for the AI, made just before an agent overwrites them. There is one folder per map, and each copy has in its name the date and time it was made; for example, plan 2026-12-15 16.11.05.mmcelt. To restore a copy, open it with MMCelt, for example with a double click, and save it with the name of the map, or copy it into the work folder and give it the name of the map in place of the original.\n\nMMCelt keeps the {copias_por_archivo} most recent copies of each file and deletes the older ones. That number is changed in the MMCelt preferences file, which on this computer is {preferencias}, with the value copias_de_seguridad_por_archivo.\n\nThe .mmcelt folder\n\nThe .mmcelt folder of the work folder is internal to MMCelt: it holds the identity of the project, its settings and the conversations with the agents. Do not edit or delete it; if you do, MMCelt and the agents will lose track of the work.\n\nWhat you can delete\n\nYou can safely delete the backups you no longer need, the folders of sends whose agent has finished, the history, which MMCelt will start again, and this file, which MMCelt writes again when needed. Do not delete the maps: they are your work.\n",
            Texto::IaImportarDesdeIa => "📥 Import from AI (ChatGPT, Claude, Gemini)...",
            Texto::IaCopiarPromptMaestro => "📋 Copy Master Prompt for AI...",
            Texto::IaEnviarCorrecciones => "🛑 Send Corrections and Directives to the AI...",
            Texto::IaPrevisualizarMarkdown => "👁️ Preview AI Markdown (.md)...",
            Texto::IaExportarArchivoMd => "💾 Export .md File for AI...",
            Texto::AvisoMapaActualizadoPorIA => {
                "The map was automatically updated with AI changes."
            }
            Texto::AvisoCambioExternoConCambiosLocales => {
                "AI modified the file, but you have unsaved local changes. Your work was preserved."
            }
            Texto::AvisoSeguimientoIniciado => "Automatic tracking enabled for this map.",
            Texto::AvisoSeguimientoDetenido => "Automatic tracking stopped.",

            Texto::VerTamanoDeLaInterfaz => "Interface size:",
            Texto::VerEscalaCompacto => "Compact — more content on screen",
            Texto::VerEscalaNormal => "Normal — native system size",
            Texto::VerEscalaComodo => "Comfortable — large screens or eye strain",
            Texto::VerEscalaGrande => "Large — 4K or medium distance",
            Texto::VerEscalaTelevisor => "TV — screen viewed from a distance",
            Texto::VerReducirTamanoAyuda => "Reduce the interface size (Ctrl -)",
            Texto::VerAumentarTamanoAyuda => "Increase the interface size (Ctrl +)",
            Texto::VerTamanoSeRecuerda => {
                "Also with Ctrl + and Ctrl -. It is remembered on restart."
            }
            Texto::VerDisposicionEspacial => "Spatial Layout:",
            Texto::VerCentrarVista => "🎯 Center the View on the Central Node",
            Texto::VerReorganizarLosNodos => "🔄 Rearrange the nodes",
            // En los demás idiomas el rótulo lleva el nombre nativo y «Language» detrás, para
            // que alguien que no entienda la lengua en curso reconozca igualmente el selector.
            // En inglés esa segunda mitad **es** el nombre nativo, así que repetirlo sobraba y
            // la primera mitad se quedaba en español: «Idioma / Language».
            Texto::VerIdioma => "Language:",
            Texto::VerTemaVisual => "Visual Theme:",

            Texto::AyudaAcercaDe => "ℹ️ About MMCelt (version and build)",
            Texto::AyudaAcercaDeAyuda => {
                "Shows the version, the build date and which file the \
                 program is running from"
            }
            Texto::AyudaGalletasPrincipiantes => "🍪 Help Crumbs for Beginners",
            Texto::AyudaGuiasRapidas => "Quick Guides (+info):",
            Texto::AyudaPrimerosPasos => "🏁 First Steps and Navigation...",
            Texto::AyudaAtajosYCreacion => "⌨️ Quick Creation and Shortcuts...",
            Texto::AyudaVisionDelCreador => "🧭 The Creator's Vision (For the AI)...",
            Texto::AyudaMapeoDeArchivos => "📁 Mapping Code Files (file_path)...",
            Texto::AyudaControlHumano => "🛑 Human Control and Correction Directives...",
            Texto::AyudaExportarMarkdown => "🤖 Markdown Export with Meta-Prompting...",
            Texto::AyudaImportarDesdeIa => "📥 Two-Way Import from AI...",
            Texto::AyudaIntegracionesConIas => "AI Integrations:",
            Texto::AyudaServidorMcp => "🟣 MCP Server & AI Agents...",
            Texto::AyudaClaudeCode => "🟣 Claude Code (Terminal CLI)...",
            Texto::AyudaChatGpt => "🟢 Codex CLI & ChatGPT...",
            Texto::AyudaGemini => "🔵 Antigravity CLI (agy)...",
            Texto::AyudaVerTodosLosAtajos => "⌨️ View All the Keyboard Shortcuts...",

            Texto::ModalSeEncontroTrabajoSin => "🛟 Unsaved work found",
            Texto::ModalLaSesionAnteriorTermino => "The previous session ended without saving changes.",
            Texto::ModalHayUnaCopiaAutomatica => "An automatic backup is available {descripcion}.",
            Texto::ModalContieneTitulomapaConTotalnodos => "Contains \"{titulo_mapa}\", with {total_nodos} nodes.",
            Texto::ModalRecuperarEseTrabajo => "🛟 Recover this work",
            Texto::ModalCargaLaCopiaAutomatica => "Load automatic backup and discard example map",
            Texto::ModalDescartarlaYEmpezarDe => "Discard and start from scratch",
            Texto::ModalBorraLaCopiaAutomatica => "Deletes automatic backup. This action cannot be undone",
            Texto::ModalLaCopiaSeGuarda => "The backup is stored in the MMCelt data folder, not next to your files.",
            Texto::ModalAcercaDeMmcelt => "ℹ️ About MMCelt",
            Texto::ModalMmcelt => "🧠 MMCelt",
            Texto::ModalMapasMentalesParaDirigir => "Mind maps to direct AI models",
            Texto::ModalVersion => "Version",
            Texto::ModalCompilado => "Built",
            Texto::ModalRama => "Branch",
            Texto::ModalSeCompiloConCambios => "⚠️ Built with uncommitted changes: this binary does not match the indicated commit exactly.",
            Texto::ModalEjecutableEnUso => "Executable in use",
            Texto::ModalNoSePudoDeterminar => "(could not determine)",
            Texto::ModalCopiarEstosDatos => "📋 Copy this information",
            Texto::ModalUtilParaIncluirlosAl => "Useful to include when reporting an issue",
            Texto::ModalTambienPuedesComprobarloSin => "You can also check it without opening the app by running \"mmcelt --version\" in terminal.",
            Texto::ModalDatosDeLaCompilacion => "Build details copied to clipboard",
            Texto::ModalImportarMapaMentalDesde => "📥 Import Mind Map from AI (ChatGPT, Claude, Gemini)",
            Texto::ModalPegaAContinuacionEl => "Paste the text or JSON block generated by any AI model below:",
            Texto::ModalMmceltInterpretaraAutomaticamenteLa => "MMCelt will automatically parse hierarchical structure, notes, statuses, priorities, and connections.",
            Texto::ModalEstoSustituyeElMapa => "⚠️ This replaces the currently open map, it does not append. A recoverable backup is saved before replacement.",
            Texto::ModalPegaAquiElJson => "Paste the JSON or schema returned by the AI here...",
            Texto::ModalSustituirElMapaPor => "✨ Replace map with AI output",
            Texto::ModalImportacionDesdeIa => "import from AI",
            Texto::ModalPegaAquiConCtrl => "Paste model response here with Ctrl + V.",
            Texto::ModalInstruccionMaestraParaModelos => "📋 Master Prompt for AI Models",
            Texto::ModalUsaEstaInstruccionPara => "Use this prompt to have ChatGPT, Claude, or Gemini convert any discussion, project, or code into an MMCelt mind map:",
            Texto::ModalCopiarPromptAlPortapapeles => "📋 Copy Prompt to Clipboard",
            Texto::ModalPromptMaestroCopiadoAl => "Master prompt copied to clipboard",
            Texto::ModalVistaPreviaDelArchivo => "👁️ Preview .md File for AI",
            Texto::ModalEsteEsElDocumento => "This is the prompt-engineered structured document that the AI will receive:",
            Texto::ModalCopiarTodoElMarkdown => "📋 Copy Full Markdown",
            Texto::ModalMarkdownCopiadoAlPortapapeles => "Markdown copied to clipboard",
            Texto::ModalGuardarComoArchivoMd => "💾 Save as .md File",
            Texto::ModalGuardadoEn => "Saved to {}",
            Texto::EstadoGuardandoElMapa => "Saving the map…",
            Texto::EstadoAbriendoElMapa => "Opening the map…",
            Texto::EstadoBuscandoAgentes => "Searching for agents…",
            Texto::EstadoPreparandoLaSesion => "Preparing the session…",
            Texto::ModalExportarElMarkdownPara => "export Markdown for AI",
            Texto::ModalDirectivasDeCorreccionY => "🛑 Correction Directives & AI Feedback",
            Texto::ModalUsaEsteDocumentoPara => "Use this document to return project control to the AI with your required corrections:",
            Texto::ModalResaltaAutomaticamenteLosNodos => "Automatically highlights discarded nodes, correction notes, and approved decisions.",
            Texto::ModalCopiarDirectivasDeCorreccion => "📋 Copy Correction Directives",
            Texto::ModalDirectivasDeCorreccionCopiadas => "Correction directives copied to clipboard",
            Texto::ModalGuardarComoArchivo => "💾 Save as File",
            Texto::ModalGuardarLasDirectivasDe => "save correction directives",
            Texto::ModalVisionDelCreadorY => "🧭 Creator's Vision & Project Goals (For AI)",
            Texto::ModalProyectoEInstruccionesIa => "🧭 Project and instructions for AI",
            Texto::PestanaProyectoIaProyecto => "Project",
            Texto::PestanaProyectoIaInstrucciones => "Instructions",
            Texto::PestanaProyectoIaPlantillas => "Task templates",
            Texto::PestanaProyectoIaVistaCompleta => "Full preview",
            Texto::ProyectoIaAyudaInicial => "To get started, you only need to complete Project. Instructions, templates, and sources are optional and can be reviewed later.",
            Texto::ProyectoIaGuardarComoPlantilla => "Save current task as template",
            Texto::ProyectoIaAplicarPlantilla => "Apply",
            Texto::PlantillaEncargoOpcionA => "Option A: Strategic Development & Action Plan",
            Texto::PlantillaEncargoOpcionB => "Option B: Applying Corrections & Course Adjustment",
            Texto::PlantillaEncargoOpcionC => "Option C: Resolving Doubts & Risk Audit",
            Texto::ProyectoIaNombrePlantillaHint => "Template name...",
            Texto::ProyectoIaPlantillaGuardadaAviso => "Template saved successfully",
            Texto::ProyectoIaTextosPropiosSinTraducir => "The rules or the task you wrote stay in their language: they are not translated automatically.",
            Texto::ProyectoIaRestaurarPlantilla => "Restore recommended rules",
            Texto::ProyectoIaPlantillaRecomendadaContenido => "Objective: achieve the requested result while respecting the project's human decisions. Work in small, verifiable changes. Do not declare a task complete without checking its result and explaining the evidence obtained. Preserve the person's data and ask for confirmation before any irreversible action.",
            Texto::ProyectoIaIdiomaDocumento => "AI document language",
            Texto::ProyectoIaCarpetaTrabajo => "Project working folder",
            Texto::ProyectoIaExplicacionCarpetaTrabajo => "Project instructions and sources are read and saved in this folder. To use another, save the map in the desired folder.",
            Texto::ProyectoIaFuentesVacias => "No native instruction files were found. To include them, manually create one of the supported names in this folder:",
            Texto::ProyectoIaFuenteNueva => "New source (pending acceptance)",
            Texto::ProyectoIaFuenteAceptada => "Accepted source, unchanged",
            Texto::ProyectoIaFuenteModificada => "Modified source; another review is required",
            Texto::ProyectoIaAceptarFuente => "Accept this version",
            Texto::ProyectoIaVersionAnterior => "Previously accepted version",
            Texto::ProyectoIaVersionActual => "Current version",
            Texto::ProyectoIaConfirmacionCaducada => "The confirmation has expired. Review the content again before starting the agent.",
            Texto::ProyectoIaErrorAlAbrir => "Could not open \"Project and instructions\" because the project workspace folder is invalid or does not exist.",
            Texto::ProyectoIaErrorAccionRecomendada => "To fix this, save the map to an accessible folder using 'Save As' or open a map located in a valid folder.",
            Texto::ModalErrorAperturaProyectoTitulo => "⚠️ Project folder unavailable",
            Texto::BotonIrAConexiones => "Connect with my AIs...",
            Texto::ModalMapaEnRaizTitulo => "⚠️ Mind map located at drive root",
            Texto::ModalMapaEnRaizExplicacion => "This mind map is located at the root of a drive or volume. An AI project cannot use a volume root as a workspace for security reasons and to safely limit access to your files.\n\nTo work with AI agents safely, the map must reside inside a dedicated folder.",
            Texto::BotonMoverMapaACarpeta => "Move this map to a project folder...",
            Texto::BotonCrearNuevoEnCarpeta => "Create a new map inside a folder...",
            Texto::BotonMantenerEnRaizSinIa => "Keep at root (without AI features)",
            Texto::AvisoMapaMovidoConExito => "Mind map successfully moved to project folder",
            Texto::ErrorDestinoYaExiste => "A file with the same name already exists in the destination folder",
            Texto::ErrorNoSePudoMoverMapa => "Could not move the mind map file to the selected folder",
            Texto::MotivoNoSePudoCrearLaCarpetaPorDefecto => "the default maps folder that MMCelt uses could not be created",
            Texto::ModalGuardarComoOtraCarpetaTitulo => {
                "Do you want to move the project or save a copy?"
            }
            Texto::ModalGuardarComoOtraCarpetaExplicacion => {
                "You chose to save the mind map in a different folder from the current project.\n\nYou can save a copy without moving your active project, or save and move your work session to the new folder."
            }
            Texto::BotonGuardarCopiaAqui => "Save a copy here",
            Texto::BotonGuardarYTrabajarEnNueva => "Save and work in the new folder",
            Texto::CierreConCambiosTitulo => "Save changes before closing?",
            Texto::CierreConCambiosExplicacion => "The map has changes that have not been saved. If you close without saving, they will be lost.",
            Texto::CierreBotonGuardar => "Save",
            Texto::CierreBotonNoGuardar => "Don't save",
            Texto::CierreBotonCancelar => "Cancel",
            Texto::ModalSinCarpetaDeProyecto => "(No project folder)",
            Texto::ModalEstaInformacionSeColocara => "This information will be placed in the primary Markdown section so the AI understands your goals with precision:",
            Texto::ModalQueHasIntentadoPlasmar => "🎯 What did you aim to capture in this map? (Creator's Vision):",
            Texto::ModalExplicaConTusPropias => "Explain in your own words the project essence, the problem you solve, and why branches are structured this way...",
            Texto::ModalQueObjetivosYResultados => "🏁 What goals and outcomes do you want to achieve with this idea?:",
            Texto::ModalEntregablesEsperadosMetricasDe => "Expected deliverables, success metrics, milestones the AI should help you plan...",
            Texto::ModalPublicoObjetivoContextoDe => "👥 Target Audience / Application Context:",
            Texto::ModalEjDesarrolladoresRustEmprendedores => "e.g. Rust Developers, Entrepreneurs, B2B Clients, Personal use...",
            Texto::ModalAutorCreador => "👤 Author / Creator:",
            Texto::ModalGuardarMetadatosDelProyecto => "✅ Save Project Metadata",
            Texto::ModalMetadatosYVisionDel => "Project metadata and vision updated",
            Texto::ModalAtajosDeTecladoY => "❓ Keyboard Shortcuts & MMCelt Help",
            Texto::ModalAtajosDeCreacionY => "Creation & Navigation Shortcuts",
            Texto::ModalAnadirNodoHijoAl => "Add child node to selected node",
            Texto::ModalAnadirNodoHermanoMismo => "Add sibling node (same level)",
            Texto::ModalEliminarElNodoSeleccionado => "Delete selected node and its sub-branches",
            Texto::ModalEditarTextoDelNodo => "Edit selected node text",
            Texto::ModalArrastrarConClicCentral => "Drag with Middle / Right Click",
            Texto::ModalMoversePorElLienzo => "Pan across infinite canvas",
            Texto::ModalRuedaDelRaton => "Mouse Wheel",
            Texto::ModalZoomInZoomOut => "Zoom In / Zoom Out",
            Texto::ModalEmpezarUnMapaNuevo => "Start a new map (previous map is backed up)",
            Texto::ModalGuardarMapaMentalMmcelt => "Save mind map (.mmcelt)",
            Texto::ModalExportarArchivoMarkdownMd => "Export Markdown file (.md) for AI",
            Texto::ModalCentrarLaVistaEn => "Center view on root node",
            Texto::ModalBuscarUnNodo => "Search for a node by title or tag",
            Texto::ModalDeshacerElUltimoCambio => "Undo the last change",
            Texto::ModalRehacerLoDeshecho => "Redo what was undone",
            Texto::ModalAgrandarOReducirToda => "Scale entire interface (text, buttons, and panels)",
            Texto::ModalDevolverLaInterfazA => "Reset interface to default size",
            Texto::ModalVesLaAplicacionPequena => "App looks small on a large display? Use Ctrl + to enlarge it, or \"View & Design → Interface Size\". Setting is remembered across restarts.",
            Texto::ModalInteroperabilidadConIa => "AI Interoperability",
            Texto::ModalUsaElBotonExportar => "• Use the '🤖 Export Markdown for AI (.md)' button to generate a prompt-engineered structured file ready for ChatGPT, Claude, Gemini, or DeepSeek.",
            Texto::ModalUsaPromptParaIa => "• Use '📋 Copy Master Prompt for AI...' to ask any model to convert your notes into an MMCelt-compatible format.",
            Texto::ModalUsaImportarDesdeIa => "• Use '📥 Import from AI (ChatGPT, Claude, Gemini)...' to paste the AI response and render your mind map in seconds.",
            Texto::ModalCrearRelacionCruzadaTransversal => "🔗 Create Cross Link",
            Texto::ModalDesdeElNodo => "From node: `{}`",
            Texto::ModalSeleccionarNodoDestino => "Select Target Node:",
            Texto::ModalEligeNodoDeDestino => "-- Select target node --",
            Texto::ModalTipoDeRelacion => "Link type:",
            Texto::ModalMotivoExplicacionDelVinculo => "Reason / Link Description:",
            Texto::ModalCrearRelacion => "Create Cross Link",
            Texto::ModalNombredelarelacion => "{}: {nombre_de_la_relacion}",
            Texto::ModalConectarMmceltConMis => "🔌 Connect MMCelt with My AIs",
            Texto::ModalRegistraMmceltEnTus => "Register MMCelt in your AI agents so they can read and write mind maps directly.",
            Texto::ModalNoHaceFaltaInstalar => "No extra installation needed: this binary registers itself.",
            Texto::ModalCarpetaDeTrabajo => "Working directory",
            Texto::ModalLosAgentesSoloPodran => "Agents can only read and write within this directory. Paths outside are strictly rejected.",
            Texto::ModalNoSeEncontroNingun => "No AI agents found on this machine.",
            Texto::ModalMmceltReconoceClaudeCode => {
                "MMCelt detects Claude Code, Codex CLI, and Antigravity CLI (agy)."
            }
            Texto::ModalInstalaAlgunoYPulsa => "Install one and click \"Scan Again\": no need to restart MMCelt.",
            Texto::ModalAgentesEncontrados => "Detected agents",
            Texto::ModalVolverABuscar => "🔄 Scan Again",
            Texto::ModalBuscaDeNuevoPor => "Scan again in case you installed a new agent",
            Texto::ModalDespuesDeConectarO => "⚠️ After connecting or disconnecting, restart the agent: agents do not reload config while running.",
            Texto::ModalBusquedaDeAgentesActualizada => "Agent search refreshed",
            Texto::ModalElArchivoSeCreara => "File will be created upon connecting.",
            Texto::ModalDesconectar => "Disconnect",
            Texto::ModalQuitaMmceltDeEste => "Remove MMCelt from this agent",
            Texto::ModalConectar => "🔌 Connect",
            Texto::ModalRegistraMmceltEnEste => "Register MMCelt in this agent",
            Texto::ModalCrearLaCarpetaDe => "create working directory",
            Texto::ModalConectadoCon => "connected to",
            Texto::ModalConectado => "connected",
            Texto::ModalConectadoAOtraCarpeta => "⚠ connected to another folder",
            Texto::ModalRegistradoPorOtraCopia => "⚠ registered by another copy of MMCelt",
            Texto::ModalActualizarLaConexion => "🔄 Update the connection",
            Texto::ModalApuntaALaCarpeta => "Its configuration authorizes this other folder:",
            Texto::ModalActualizarLaCarpeta => "🔄 Update the folder",
            Texto::ModalProgramaDelAgente => "Program: {}",
            Texto::ModalProgramaDetectado => "detected automatically",
            Texto::ModalProgramaElegidoAMano => "chosen by hand",
            Texto::ModalProgramaNoEncontrado => "This agent's program was not found.",
            Texto::ModalCambiarRuta => "📂 Change path...",
            Texto::ModalCambiarRutaAyuda => "Choose this agent's program by hand if it is installed in another folder",
            Texto::ModalUsarLaDeteccion => "Use detection",
            Texto::ModalCuentaDelAgente => "account «{}»",
            Texto::ModalAnadirCuenta => "Add account",
            Texto::ModalAnadirCuentaAyuda => "Manually add the configuration folder of another account of an agent.",
            Texto::ModalElegirCarpetaDeCuenta => "Choose the account folder for {}",
            Texto::ModalAltaNoAdmitida => "{} does not support manually added accounts: its console would not use that folder.",
            Texto::ModalAltaCarpetaYaUsada => "That folder is already a {} account: it is not added again.",
            Texto::ModalQuitarCuenta => "Remove account",
            Texto::ModalQuitarCuentaAyuda => "Stops showing this manually added account; nothing is deleted from disk.",
            Texto::AgenteDescripcionClaudeCode => "Anthropic's coding assistant in the terminal",
            Texto::AgenteDescripcionCodexCli => "OpenAI's coding agent in the terminal",
            Texto::AgenteDescripcionAgy => "Google's coding agent in the terminal",
            Texto::ModalPreferenciasNoGuardadas => "The preferences could not be saved",
            Texto::ContratoDevolverIntroduccion => "## 🔄 9. HOW TO RETURN YOUR WORK TO THIS MAP\n\nMMCelt exposes an MCP server. Do not edit the `.mmcelt` file directly: use its tools to preserve human supervision and backups.\n\n",
            Texto::ContratoDevolverFlujo => "1. `mmcelt_workspace_info`: discover the authorized folder and available maps.\n2. `mmcelt_read_mindmap`: read nodes, UUIDs, titles and connections.\n3. `mmcelt_get_human_feedback`: read human corrections and decisions.\n4. `mmcelt_sync_ai_progress`: return progress to the existing map without replacing it.\n5. `mmcelt_create_mindmap`: create a new map; never replace a human map.\n6. `mmcelt_export_ai_markdown`: regenerate this document when needed.\n\nIdentity: use the UUID whenever titles repeat; if UUID and title are both sent, they must match. Never claim human approval or change `review_status`: AI additions are born as `GeneradoPorIA`. When all your work is done, set `work_finished: true` in your last call to `mmcelt_sync_ai_progress` (or `mmcelt_create_mindmap`): until then MMCelt keeps the map locked for the person.\n\nEditing: to rename a node send its `id` with `new_title`; to remove tags use `remove_tags`. You may only delete (`delete: true`) a leaf you created that nobody has touched; otherwise mark it with `status` `Descartado`.\n\n",
            Texto::ModalRutaElegidaNoValida => "The chosen path \"{}\" does not exist or is not a program; automatic detection is used.",
            Texto::ModalElegirProgramaDe => "Choose the program of {}",
            Texto::ModalDesconectadoDe => "disconnected from",
            Texto::ModalMmceltAccionReinicialoPara => "MMCelt {accion} {}. Restart it for changes to take effect.",
            Texto::ModalCopiaDeSeguridad => "Backup: {}",
            Texto::ModalConectarConUnAgente => "connect to an AI agent",
            Texto::ModalDesconectarDeUnAgente => "disconnect from an AI agent",
            Texto::ModalMapaMentalMmceltMmcelt => "MMCelt Mind Map (*.mmcelt, *.json)",
            Texto::ModalGuardarMapaMental => "Save Mind Map",
            Texto::ModalAbrirMapaMental => "Open Mind Map",
            Texto::ModalExportarMarkdownOptimizadoPara => "Export AI-Optimized Markdown",
            Texto::ModalArchivoMarkdownMd => "Markdown File (*.md)",

            Texto::InspectorSeleccionaUnNodo => "👈 Select a node",
            Texto::InspectorSeleccionaUnNodoDetalle => "Click any node in the mind map to edit its details, AI notes, tags, and status.",
            Texto::InspectorTitulo => "📝 Node Inspector",
            Texto::InspectorTituloDelConcepto => "Concept Title:",
            Texto::InspectorRol => "Role:",
            Texto::InspectorRolAyuda => "View guide on architectural roles",
            Texto::InspectorArchivoRuta => "📁 File/Path:",
            Texto::InspectorArchivoRutaPista => "e.g., src/auth/jwt.rs",
            Texto::InspectorArchivoRutaAyuda => "See how to link code files",
            Texto::InspectorEstado => "Status:",
            Texto::InspectorEstadoAyuda => "View guide on statuses and progress",
            Texto::InspectorControlHumano => "Human Control:",
            Texto::InspectorControlHumanoAyuda => "View guide on human control and AI corrections",
            Texto::InspectorCorreccionExigida => "🛑 Required AI Correction / Directive:",
            Texto::InspectorCorreccionExigidaPista => "Explain here what the AI must change or correct in its work...",
            Texto::InspectorPrioridad => "Priority:",
            Texto::InspectorEtiquetas => "🏷️ Tags:",
            Texto::InspectorEliminarTagAyuda => "Click to remove tag",
            Texto::InspectorAnadirTagPista => "Add tag (e.g., frontend)...",
            Texto::InspectorExplicacionParaLaIa => "📝 AI Explanation and Context:",
            Texto::InspectorNotasLeidasPorLaIa => "These notes will be read by the AI model to expand the concept.",
            Texto::InspectorNotasPista => "Write in-depth context, requirements, questions, or technical details for the AI to analyze and develop...",
            Texto::InspectorBotonHijo => "➕ Child",
            Texto::InspectorBotonHijoAyuda => "Add child",
            Texto::InspectorBotonHermano => "➕ Sibling",
            Texto::InspectorBotonHermanoAyuda => "Add sibling",
            Texto::InspectorBotonConexion => "🔗 Cross Link",
            Texto::InspectorBotonConexionAyuda => "Create cross link",
            Texto::InspectorBotonEliminar => "🗑️ Delete",
            Texto::InspectorBotonEliminarAyuda => "Delete node",
            Texto::InspectorRelacionesCruzadas => "🔗 Cross Links:",
            Texto::InspectorRelacionesCruzadasAyuda => "View guide on cross dependencies",
            Texto::InspectorMotivo => "Reason:",
            Texto::InspectorConsejosYAcciones => "💡 Tips and Quick Actions:",
            Texto::InspectorCentrarVista => "🎯 Center View",
            Texto::InspectorReorganizar => "✨ Rearrange",
            Texto::InspectorEditarVision => "🧭 Edit Vision",
            Texto::AyudaCambiarTema => "Change help topic:",
            Texto::FichaProyectoTitulo => "🧭 Project Overview",
            Texto::FichaProyectoAyuda => "View guide on creator's vision",
            Texto::FichaProyectoTituloDelProyecto => "Project Title:",
            Texto::FichaProyectoVisionDelCreador => "Creator's Vision:",
            Texto::FichaProyectoSinVision => "⚠️ No vision specified yet. Click below to add details.",
            Texto::FichaProyectoEditarVisionYObjetivos => "✏️ Edit Vision & Goals",
            Texto::FichaProyectoEditarVisionAyuda => "Open full project goals panel for the AI",

            Texto::MdInstruccionDeCorreccionY => "### 🛑 PROJECT CORRECTION AND REALIGNMENT DIRECTIVE FOR AI\n\n",
            Texto::MdHeRevisadoElMapa => "I have reviewed the mind map for project **\"{}\"** in MMCelt and introduced modifications and control directives:\n\n",
            Texto::MdTodoElMapaMental => "The entire mind map has been successfully validated. Proceed with the next development milestone.\n",
            Texto::MdPorFavorAcataEstrictamente => "Please strictly adhere to the following changes in your code/development:\n\n",
            Texto::MdSobreN => "- **Regarding `{}`**:\n",
            Texto::MdMiCorreccionN => "  👉 **My correction:** {}\n",
            Texto::MdEstaOpcionEstaTotalmente => "  ⛔ **This option is completely discarded.**\n",
            Texto::MdNadjuntoElMapaMental => "\nAttached below is the full updated mind map for your context:\n\n---\n",
            Texto::MdNodoCentralNN => "### 🎯 CENTRAL NODE: {}{}\n\n",
            Texto::MdPilarPrioridadNN => "#### 🏛️ Pillar: {} {} [{}] [Priority: {}]{}{}\n\n",
            Texto::MdElementoPrioridadN => "{}- **Item:** `{}` {} [{}] [Priority: {}]{}{}\n",
            Texto::MdNotasNN => "{}> 📝 **Notes:** {}\n\n",
            Texto::MdDocumentoDeMapaMental => "  STRUCTURED MIND MAP DOCUMENT FOR ARTIFICIAL INTELLIGENCE PROCESSING\n",
            Texto::MdGeneradoPorMmceltMindmap => "  Generated by: MMCelt MindMap Engine\n",
            Texto::MdObjetivoServirComoEspecificacion => "  Objective: Serve as a complete semantic specification so an LLM (Claude, GPT, Gemini, etc.)\n",
            Texto::MdComprendaAFondoLa => "             thoroughly understands creator intent, analyzes feasibility, and assists in development.\n",
            Texto::MdMapaMentalDelProyecto => "# 🧠 PROJECT MIND MAP: {}\n\n",
            Texto::MdVisionDelCreadorY => "## 🧭 1. CREATOR'S VISION & PROJECT CONTEXT\n\n",
            Texto::MdInstruccionParaLaIa => "> **INSTRUCTION FOR AI:** Read this section carefully. It represents genuine user intent, what they aimed to capture in this mind map, and what they seek to achieve in the real world.\n\n",
            Texto::MdLoQueElCreador => "### 🎯 What the Creator Aims to Express (Vision):\n",
            Texto::MdNoEspecificadoExplicitamenteEn => "*Not explicitly specified in global metadata. Refer to mind map hierarchy below.*\n\n",
            Texto::MdObjetivosYResultadosDeseados => "### 🏁 Desired Goals & Outcomes:\n",
            Texto::MdContextoDeAplicacionPublico => "### 👥 Application Context / Target Audience:\n",
            Texto::MdResumenEjecutivoYMetricas => "## 📊 2. EXECUTIVE SUMMARY & MAP METRICS\n\n",
            Texto::MdSinNodoRaiz => "(no root node)",
            Texto::MdIdeaNodoRaizN => "- **Idea / Root Node:** `{}`\n",
            Texto::MdTotalDeNodosRamas => "- **Total Nodes / Branches:** {}\n",
            Texto::MdPilaresEstrategicosPrincipalesN => "- **Main Strategic Pillars:** {}\n",
            Texto::MdRelacionesCruzadasTransversalesN => "- **Cross-Relations (Transversal):** {}\n",
            Texto::MdUltimaActualizacionN => "- **Last Updated:** {}\n",
            Texto::MdEtiquetasGlobalesN => "- **Global Tags:** {}\n",
            Texto::MdNDesglosePorEstado => "\n**Breakdown by Status:**\n",
            Texto::MdIdeasPorMadurarN => "- 💡 Ideas to mature: {}\n",
            Texto::MdEnInvestigacionN => "- 🔍 Under investigation: {}\n",
            Texto::MdEnProgresoDesarrolloN => "- ⏳ In progress / development: {}\n",
            Texto::MdDudasOBloqueosN => "- ❓ Questions or blockers: {}\n",
            Texto::MdCompletadosValidadosNN => "- ✅ Completed / validated: {}\n\n",
            Texto::MdEstructuraJerarquicaDetalladaN => "## 🌳 3. DETAILED HIERARCHICAL STRUCTURE\n\n",
            Texto::MdLaSiguienteJerarquiaRefleja => "> The following hierarchy reflects the step-by-step breakdown of concepts, with their associated context notes.\n\n",
            Texto::MdNControlYDirectivas => "\n## 🛡️ 4. USER CONTROL & CORRECTION DIRECTIVES (HUMAN-IN-THE-LOOP)\n\n",
            Texto::MdObligatorioParaLaIa => "> **MANDATORY FOR AI:** The user has reviewed this mind map and established the following course corrections and validations:\n\n",
            Texto::MdCorreccionesYCambiosExigidos => "### ⚠️ CORRECTIONS AND CHANGES REQUIRED BY USER:\n",
            Texto::MdNodoAfectadoN => "- **Affected node:** `{}`\n",
            Texto::MdEstadoDeRevisionN => "  - **Review status:** {}\n",
            Texto::MdInstruccionDeCorreccionDel => "  - 🛑 **User correction directive:**\n    > {}\n",
            Texto::MdAtencionEsteEnfoqueHa => "  - ⛔ **Warning:** This approach has been **DISCARDED** by the user. Do not pursue this path.\n",
            Texto::MdDescartadosPorLaIaPendientes => "### 🤖 DISCARDED BY THE AI, PENDING HUMAN REVIEW:\n> These paths were discarded by the AI, not by the user, and the user may still review them. Do not present them as the user's discards and do not reopen them on your own initiative.\n\n",
            Texto::MdDescartadoPorLaIaN => "- `{}`: discarded by the AI, pending human review.\n",
            Texto::MdCorreccionesAtendidasPendientes => "### ⏳ CORRECTIONS ALREADY ADDRESSED, PENDING REVIEW:\n> The AI has already addressed these user corrections and they are waiting for the user's review. They are not new corrections: do not redo them unless the user asks again.\n\n",
            Texto::MdCorreccionAtendidaN => "- `{}`: correction addressed, pending review.\n",
            Texto::MdRamasYDecisionesAprobadas => "### ✅ BRANCHES AND DECISIONS APPROVED BY USER:\n",
            Texto::MdValidadoYAutorizadoPara => "- `{}`: Validated and approved to proceed.\n",
            Texto::MdNMatrizDeRelaciones => "\n## 🔗 5. CROSS-RELATION & DEPENDENCY MATRIX\n\n",
            Texto::MdNodoOrigenRelacionNodo => "| Source Node | Relation | Target Node | Reason / Detail |\n",
            Texto::MdDesconocido => "Unknown",
            Texto::MdDependeDe => "➡️ **Depends on**",
            Texto::MdInspiradoPor => "💡 *Inspired by*",
            Texto::MdBloqueaA => "⛔ **Blocks**",
            Texto::MdAlternativaA => "🔀 *Alternative to*",
            Texto::MdSinergiaCon => "✨ *Synergy with*",
            Texto::MdPuntosDeDecisionDudas => "## ❓ 6. DECISION POINTS, QUESTIONS & BLOCKERS TO RESOLVE\n\n",
            Texto::MdAreaDeAtencionPrioritaria => "> **PRIORITY FOCUS AREA FOR AI:** The user identified the following unknowns. Your primary role must include proposing solutions, technical options, or trade-off analyses for these points.\n\n",
            Texto::MdPrioridadN => "- **Priority:** {}\n",
            Texto::MdPertenecienteAlPilarN => "- **Belongs to pillar:** `{}`\n",
            Texto::MdDetallesPreguntaFormuladaN => "- **Details / Formulated question:**\n  > {}\n",
            Texto::MdDetallesSinNotasAdicionales => "- **Details:** *No additional notes recorded.*\n",
            Texto::MdDiagramaVisualMermaidGrafo => "## 📐 7. VISUAL MERMAID DIAGRAM (GRAPH)\n\n",
            Texto::MdPromptsDeAccionSugeridos => "## 💡 8. SUGGESTED ACTION PROMPTS FOR AI\n\n",
            Texto::MdCopiaYPegaCualquiera => "Copy and paste any of the following prompts to start working directly with this mind map:\n\n",
            Texto::MdOpcionADesarrolloEstrategico => "### Option A: Strategic Development & Action Plan\n",
            Texto::MdActuaComoUnConsultor => "Act as a Strategic Consultant and Principal Architect. I have shared with you the mind map of my project \"{}\". ",
            Texto::MdBasandoteEnMiVision => "Based on my vision and defined pillars, develop a detailed phased Execution Plan, assigning priorities, critical dependencies, and concrete deliverables.\n",
            Texto::MdOpcionBAplicacionDe => "### Option B: Applying Corrections & Course Realignment\n",
            Texto::MdHeRevisadoElMapa2 => "I have reviewed the mind map for \"{}\" in MMCelt and marked corrections in section 4 'USER CONTROL & CORRECTION DIRECTIVES'. Apply those corrections and discard flagged items; do nothing that is not in that section.\n",
            Texto::MdOpcionCResolucionDe => "### Option C: Resolving Questions & Risk Audit\n",
            Texto::MdRevisaEspecificamenteLaSeccion => "Specifically review section '6. DECISION POINTS, QUESTIONS & BLOCKERS TO RESOLVE' of my mind map. For each question or hypothesis, provide 2 or 3 viable alternatives with pros, cons, and a justified recommendation.\n",
            // --- Barrido COD-011 (ingles) ---
            Texto::MapaInicialTitulo => "Strategic Mind Map",
            Texto::MapaInicialNombreProyecto => "My Project",
            Texto::MapaInicialIdeaCentral => "🎯 Central Idea",
            Texto::MapaInicialPilarArquitectura => "Architecture & Technology",
            Texto::MapaInicialNotaArquitectura => "Definition of the stack and key components.",
            Texto::MapaInicialPilarObjetivos => "Goals and Scope",
            Texto::MapaInicialTagTech => "tech",
            Texto::MapaInicialTagObjetivo => "goal",
            Texto::MapaInicialPilarDudas => "Questions and Uncertainties",
            Texto::MapaInicialNotaDudas => "Uncertainties that the AI should help resolve.",
            Texto::NodoNuevaIdea => "New Idea",
            Texto::NodoNuevoHermano => "New Sibling",
            Texto::ArchivoNuevoProyectoDefecto => "New Project",
            Texto::MensajeBienvenida => "Welcome to MMCelt. Click [+info] or use the menus for guided help.",
            Texto::MensajeTrabajoPrevioEncontrado => "Unsaved work from a previous session was found.",
            Texto::AvisoSugerenciaEscalaInicial => "UI adjusted to {:.0} % based on screen size. Change it in View → Interface Size, or with Ctrl + / Ctrl -",
            Texto::AvisoTamanoInterfazAjustado => "Interface size: {:.0} %",
            Texto::AvisoAutoguardadoOk => "💾 Automatic backup saved",
            Texto::AvisoAutoguardadoError => "⚠️ Could not write automatic backup; save with Ctrl+S",
            Texto::AvisoTrabajoRecuperado => "Work recovered {}",
            Texto::AvisoRecuperacionDescartada => "Recovery backup discarded",
            Texto::AvisoNodoHijoAnadido => "Child node added",
            Texto::AvisoNodoHermanoAnadido => "Sibling node added",
            Texto::AvisoNoEliminarRaiz => "Cannot delete root node",
            Texto::AvisoNodoEliminado => "Node deleted",
            Texto::BarraMetricasEstado => "Nodes: {} | Relationships: {} | Zoom: {:.0}%",
            Texto::ModalCommit => "Commit",
            Texto::ContextoGuardarMapaMental => "save the mind map",
            Texto::ContextoAbrirMapaMental => "open the mind map",
            Texto::ContextoEscanearCarpeta => "scan code folder",
            Texto::EscaneoRepositorioDefecto => "Code Repository",
            Texto::EscaneoEstructuraDe => "Structure of {}",
            Texto::EscaneoVision => "Automatic architectural mapping of repository {}",
            Texto::EscaneoObjetivos => "Analyze, refactor, and expand the existing codebase with AI.",
            Texto::PlantillaLimpiaTituloDefecto => "Clean Architecture",
            Texto::PlantillaLimpiaCapaDominio => "1. Domain (Core)",
            Texto::PlantillaLimpiaNotaDominio => "Entities, Value Objects, Pure business rules (no external dependencies).",
            Texto::PlantillaLimpiaEntidades => "Entities and Models",
            Texto::PlantillaLimpiaReglasNegocio => "Business Rules / Validations",
            Texto::PlantillaLimpiaCapaAplicacion => "2. Use Cases (Application)",
            Texto::PlantillaLimpiaNotaAplicacion => "Orchestration of business logic, Commands, Queries, DTOs.",
            Texto::PlantillaLimpiaServiciosApp => "Application Services",
            Texto::PlantillaLimpiaPuertosApp => "Ports / Interfaces (Traits)",
            Texto::PlantillaLimpiaCapaInfraestructura => "3. Infrastructure (Adapters)",
            Texto::PlantillaLimpiaNotaInfraestructura => "Database (SQLx/Diesel), Repositories, External services, Cache.",
            Texto::PlantillaLimpiaRepositoriosSql => "Repositories & SQL Migrations",
            Texto::PlantillaLimpiaClientesExternos => "HTTP Clients / External APIs",
            Texto::PlantillaLimpiaCapaPresentacion => "4. Presentation / API",
            Texto::PlantillaLimpiaNotaPresentacion => "HTTP controllers (Axum/Actix), REST endpoints, Middlewares, CLI.",
            Texto::PlantillaLimpiaRutasHttp => "HTTP Routes & Handlers",
            Texto::PlantillaLimpiaMiddlewares => "Auth & CORS Middlewares",
            Texto::PlantillaLimpiaRelacionRepo => "Implements repository port",
            Texto::PlantillaLimpiaRelacionCasoUso => "Invokes use case",
            Texto::PlantillaFullstackTituloDefecto => "Fullstack App",
            Texto::PlantillaFullstackFrontend => "Frontend (SPA / UI)",
            Texto::PlantillaFullstackComponentesUi => "UI Components & Views",
            Texto::PlantillaFullstackEstadoCache => "State Management & Cache",
            Texto::PlantillaFullstackClienteApi => "API / HTTP Client",
            Texto::PlantillaFullstackBackend => "Backend (API Server)",
            Texto::PlantillaFullstackEndpoints => "REST / JSON Endpoints",
            Texto::PlantillaFullstackAutenticacion => "Authentication (JWT / OAuth)",
            Texto::PlantillaFullstackBaseDatos => "Database & Storage",
            Texto::PlantillaFullstackEsquemasTablas => "Table Schemas",
            Texto::PlantillaFullstackMigraciones => "Migrations & Indexes",
            Texto::PlantillaFullstackDevOps => "DevOps & Deployment",
            Texto::PlantillaFullstackDockerfile => "Dockerfile & docker-compose",
            Texto::PlantillaFullstackCiCd => "CI/CD Pipeline (GitHub Actions)",
            Texto::PlantillaFullstackRelacionEndpoints => "Consumes endpoints",
            Texto::PlantillaFullstackRelacionDb => "Reads and writes records",
            Texto::EjemploAhorcadoAutor => "MMCelt Example",
            Texto::EjemploAhorcadoVision => "I want to program the hangman game as a first complete project: something small that I can truly finish, but with all parts of a real app (logic, UI, data, and tests). I care more about learning how to structure code than adding features.",
            Texto::EjemploAhorcadoMetas => "A playable terminal game with at least 100 words, tracking wins and losses. Finished in two weekends.",
            Texto::EjemploAhorcadoContexto => "Personal use and learning exercise. Single player, offline.",
            Texto::EjemploAhorcadoRaizTitulo => "Hangman Game",
            Texto::EjemploAhorcadoRaizNotas => "Guess a hidden word letter by letter, with a limited number of misses.",
            Texto::EjemploAhorcadoLogica => "Game Logic",
            Texto::EjemploAhorcadoLogicaNotas => "The core, without any UI. Must be testable without reading or writing to the screen.",
            Texto::EjemploAhorcadoEstado => "Match State",
            Texto::EjemploAhorcadoEstadoNotas => "Secret word, guessed letters, failed letters, and remaining attempts. Everything needed to know if the game continues.",
            Texto::EjemploAhorcadoIntento => "Process a Guess",
            Texto::EjemploAhorcadoIntentoNotas => "Receives a letter and returns whether it hit. Must ignore case and accents, and warn if already tried.",
            Texto::EjemploAhorcadoFin => "When does the game end?",
            Texto::EjemploAhorcadoFinNotas => "Win by revealing all letters; lose when attempts run out. Six allowed misses (classic) or configurable?",
            Texto::EjemploAhorcadoInterfaz => "User Interface",
            Texto::EjemploAhorcadoInterfazNotas => "Start with terminal, fastest to get working. Leave door open for GUI later.",
            Texto::EjemploAhorcadoDibujo => "Hangman Drawing",
            Texto::EjemploAhorcadoDibujoNotas => "Seven ASCII art states, one per miss. Store as text constants, do not generate dynamically.",
            Texto::EjemploAhorcadoEntrada => "Read Player Letter",
            Texto::EjemploAhorcadoEntradaNotas => "Reject anything not a single letter and re-prompt, without spending an attempt.",
            Texto::EjemploAhorcadoGrafica => "GUI version later?",
            Texto::EjemploAhorcadoGraficaNotas => "Tempting, but would delay the project. Decision: terminal first.",
            Texto::EjemploAhorcadoPalabras => "Word Bank",
            Texto::EjemploAhorcadoPalabrasNotas => "Minimum 100 words, no proper nouns.",
            Texto::EjemploAhorcadoOrigen => "Where do words come from?",
            Texto::EjemploAhorcadoOrigenNotas => "Options: embedded in code (simple but rigid) or in a text file (editable without recompiling). Leaning towards file.",
            Texto::EjemploAhorcadoDificultad => "Difficulty Levels",
            Texto::EjemploAhorcadoDificultadNotas => "Group by length: easy up to 5 letters, medium up to 8, hard for the rest.",
            Texto::EjemploAhorcadoEstadisticas => "Statistics",
            Texto::EjemploAhorcadoEstadisticasNotas => "Games won and lost, and current streak. Save to file to persist across sessions.",
            Texto::EjemploAhorcadoPruebas => "Tests",
            Texto::EjemploAhorcadoPruebasNotas => "Test logic, not UI: hits, misses, repeated letters, win and loss conditions.",
            Texto::EjemploAhorcadoRelacionLogica => "Can only be tested if logic does not depend on the screen",
            Texto::EjemploAhorcadoRelacionDibujos => "Number of drawings depends on allowed misses",
            Texto::EjemploAhorcadoRelacionDificultad => "Grouping by difficulty is easier if words are in a file",
            Texto::EjemploNegocioVision => "I cook well and want to sell homemade prepared food that people do not have time to make on weekdays. No physical store or debt: start small from my kitchen, validate real demand, and scale only if it works.",
            Texto::EjemploNegocioMetas => "Sell 30 meals per week in 3 months, covering costs and paying for my time. Initial investment under €1,500.",
            Texto::EjemploNegocioContexto => "People working outside eating at home: young couples and neighborhood families. Delivery within 3 km.",
            Texto::EjemploNegocioRaizTitulo => "Homemade Food Delivery",
            Texto::EjemploNegocioRaizNotas => "Fresh seasonal homemade prepared food, delivered ready to heat.",
            Texto::EjemploNegocioProducto => "Product",
            Texto::EjemploNegocioProductoNotas => "Few dishes, well made, holding up well during delivery and reheating.",
            Texto::EjemploNegocioCarta => "Weekly Menu of 5 Dishes",
            Texto::EjemploNegocioCartaNotas => "Stews, legumes, and hearty dishes: rarely cooked on weekdays, travels best.",
            Texto::EjemploNegocioRaciones => "Individual or family size?",
            Texto::EjemploNegocioRacionesNotas => "Individual is easier to distribute; family increases average order value. Test both in month one.",
            Texto::EjemploNegocioEnvases => "Packaging",
            Texto::EjemploNegocioEnvasesNotas => "Microwave-safe and recyclable. First impression for the customer: matters more than it seems.",
            Texto::EjemploNegocioLegal => "Permits & Compliance",
            Texto::EjemploNegocioLegalNotas => "What could stop the entire project. Resolve before spending a single euro on supplies.",
            Texto::EjemploNegocioCocinaPropia => "Can I sell from my home kitchen?",
            Texto::EjemploNegocioCocinaPropiaNotas => "Check local health regulations. If not allowed, look for hourly rental in a shared commercial kitchen.",
            Texto::EjemploNegocioManipulador => "Food Handler Certificate",
            Texto::EjemploNegocioManipuladorNotas => "Short and inexpensive course. No excuse not to have it right away.",
            Texto::EjemploNegocioAutonomo => "Self-Employed Registration",
            Texto::EjemploNegocioAutonomoNotas => "Flat rate in the first year. Register right when sales start, not before.",
            Texto::EjemploNegocioFinanzas => "Numbers and Costs",
            Texto::EjemploNegocioFinanzasNotas => "If the numbers don't work here, they won't work anywhere.",
            Texto::EjemploNegocioCosteRacion => "Cost per Portion",
            Texto::EjemploNegocioCosteRacionNotas => "Ingredients (€2.50) + container (€0.40) + energy (€0.30) = ~€3.20 per portion.",
            Texto::EjemploNegocioPrecioVenta => "What price to sell at?",
            Texto::EjemploNegocioPrecioVentaNotas => "Target: €7.50 individual / €18 family (3 servings). Gross margin around 55%.",
            Texto::EjemploNegocioInversionInicial => "Initial Investment",
            Texto::EjemploNegocioInversionInicialNotas => "Large pots (€200), vacuum sealer (€150), first month packaging (€100), flyers (€80), certificate (€50). Total: < €600.",
            Texto::EjemploNegocioClientes => "Reaching Customers",
            Texto::EjemploNegocioClientesNotas => "Start local and inexpensive before spending on paid ads.",
            Texto::EjemploNegocioCanalClientes => "Word of mouth & neighborhood WhatsApp group",
            Texto::EjemploNegocioCanalClientesNotas => "First 10 customers: neighbors trying free first meal and sharing reviews.",
            Texto::EjemploNegocioPedidos => "How are orders placed?",
            Texto::EjemploNegocioPedidosNotas => "Via WhatsApp before Sunday 8:00 PM. Cook on Monday, deliver Tuesday and Wednesday.",
            Texto::EjemploNegocioPlataformas => "Delivery platforms (Glovo/Uber)?",
            Texto::EjemploNegocioPlataformasNotas => "Dismissed: 30-35% commission destroys margin. Self-delivery on foot/bike locally.",
            Texto::EjemploNegocioOperaciones => "Preparation & Delivery",
            Texto::EjemploNegocioOperacionesNotas => "Monday afternoon: shopping & cooking. Tuesday morning: deliveries (12:00 to 14:00).",
            Texto::EjemploNegocioRelacionCocinaCoste => "If commercial kitchen is rented, cost per portion changes completely",
            Texto::EjemploNegocioRelacionRacionPrecio => "Portion size directly determines viable selling price",
            Texto::EjemploNegocioRelacionPrecioCoste => "Price must be based on actual costs, not neighbor's prices",
            Texto::EjemploNegocioRelacionPlataformaMargen => "Platform commission would wipe out calculated profit margin",
            Texto::EjemploNegocioRelacionPedidosCanal => "Ordering channel must be the one neighbors already use",

            Texto::TemaOscuro => "🌙 Dark Theme",
            Texto::TemaClaro => "☀️ Light Theme",
            Texto::TemaAltoContraste => "👁️ High Contrast",
            Texto::TituloDeLaVentana => "MMCelt v{} - Mind Maps for AI",
            Texto::VersionCompilado => "Built",
            Texto::VersionRama => "Branch",
            Texto::VersionArbolSucio => "WARNING: built with uncommitted changes in the repository, so this executable does not exactly match the commit shown.",
            Texto::VersionEjecutable => "Executable",
            Texto::SufijoArchivoCorrecciones => "AI_Corrections",
            Texto::TeclaTabulador => "Tab",
            Texto::TeclaIntro => "Enter",
            Texto::ProyectoSinNombreDeCarpeta => "MMCelt project",
            Texto::FormatoAlSerializarProyecto => "while serializing the project",
            Texto::FormatoAlInterpretarMapa => "while reading the mind map",
            Texto::FormatoAlSerializarRecuperacion => "while serializing the recovery copy",
            Texto::FormatoAlLeerRecuperacion => "while reading the recovery copy",
            Texto::FormatoAlLeerConfiguracionAgentes => "while reading the agent settings",
            Texto::FormatoAlGuardarConfiguracionAgentes => "while saving the agent settings",
            Texto::FormatoAlSerializarPreferencias => "while serializing the preferences",
            Texto::FormatoAlLeerIdentidadProyecto => "while reading the project identity",
            Texto::FormatoAlGuardarIdentidadProyecto => "while saving the project identity",
            Texto::FormatoAlInterpretarCambioExterno => "while loading an external change to the map",
            Texto::FormatoAlLeerConfiguracionDelAgente => "while reading the agent settings «{}»",
            Texto::FormatoAlGenerarConfiguracionDelAgente => "while generating the agent settings",
            Texto::FormatoAlSerializarExpedienteSesion => "while serializing the session record",
            Texto::FormatoAlSerializarEstadoSesion => "while serializing the session status",
            Texto::FormatoAlValidarExpedienteSesion => "while validating the session record",
            Texto::FormatoAlPrepararDatosDeNodo => "while preparing a node's data for export",
            Texto::FormatoAlPrepararDatosDeProyecto => "while preparing the project data for export",
            Texto::FormatoAlLeerReciboDevolucion => "while reading the hand-back receipt «{}»",
            Texto::ContextoAbrirProyectoIa => "open the project and the AI instructions",
            Texto::RecuperacionDelArchivo => "from {fecha} at {hora}, of «{nombre}»",
            Texto::RecuperacionSinArchivo => "from {fecha} at {hora}, of a map that was never saved",
            Texto::AyudaAutoguardadoDesactivado => "Autosave is turned off; turn it on to keep a backup in case the program closes unexpectedly.",
            Texto::EtiquetaEjemploNucleo => "core",
            Texto::EtiquetaEjemploDatos => "data",
            Texto::EtiquetaEjemploCalidad => "quality",
            Texto::EtiquetaEjemploProducto => "product",
            Texto::EtiquetaEjemploFinanzas => "finance",
            Texto::EtiquetaEjemploOperaciones => "operations",
            Texto::NodoDesconocido => "unknown",
            Texto::NodoNinguno => "none",
            Texto::RevisionSinMarcar => "⚪ Unmarked",
            Texto::RevisionGeneradaPorIa => "🤖 AI Generated",
            Texto::RevisionPendiente => "⏳ Pending Human Review",
            Texto::RevisionAprobadaPorHumano => "🛡️ Human Approved",
            Texto::RevisionRequiereCorreccion => "⚠️ Requires Correction",
            Texto::DisposicionArbolBalanceado => "Balanced Tree (L/R)",
            Texto::DisposicionRadial => "Radial / Circular",
            Texto::DisposicionLibre => "Free Drag",
            Texto::EstadoNodoIdea => "💡 Idea",
            Texto::EstadoNodoInvestigando => "🔍 Researching",
            Texto::EstadoNodoEnProgreso => "⏳ In Progress",
            Texto::EstadoNodoDudaBloqueo => "❓ Blocker / Question",
            Texto::EstadoNodoCompletado => "✅ Completed",
            Texto::EstadoNodoDescartado => "⛔ Dismissed",
            Texto::PrioridadNodoBaja => "🔽 Low",
            Texto::PrioridadNodoMedia => "🔷 Medium",
            Texto::PrioridadNodoAlta => "⚡ High",
            Texto::PrioridadNodoCritica => "🔥 Critical",
            Texto::RolNodoIdeaCentral => "🎯 Central Idea",
            Texto::RolNodoPilarEstrategico => "🏛️ Strategic Pillar",
            Texto::RolNodoSubtema => "📌 Subtopic / Module",
            Texto::RolNodoHipotesisDuda => "❓ Hypothesis / Question",
            Texto::RolNodoAccionTarea => "⚡ Task / Action",
            Texto::RolNodoRecursoHerramienta => "🔧 Resource / Tool",
            Texto::RelacionDependencia => "Dependency (requires)",
            Texto::RelacionInspiradoPor => "Inspired by",
            Texto::RelacionBloquea => "Blocks",
            Texto::RelacionAlternativaA => "Alternative to",
            Texto::RelacionSinergia => "Synergy with",
            Texto::IaEnvioEsperaAlAgente => "🔒 An agent is working on this map: no other task can be sent until it finishes",
            Texto::AvisoEncargoEnLaConsolaAbierta => "📤 The task reached the agent's console, which was still open and waiting for it",
            Texto::AvisoEncargoEnLaColaDeCodex => "📤 The task is in the queue of Codex's open conversation: it will pick it up when its turn ends",
            Texto::AvisoConversacionReanudada => "📤 The agent's console was closed: another one has been opened that continues the same conversation",
            Texto::ConsolaNoSeAbrioElAgente => "⚠ The agent «{}» could not be opened: {}. Press Enter to close this window.",
            Texto::ContratoEsperarElSiguienteEncargo => "\n## Next tasks\n\nWhen you finish each task, leave this command running in the background (in Claude Code, with the Bash tool and `run_in_background`; never in the foreground, because it would block your console):\n\n`{}`\n\nWhen it ends, it prints the path of a new task from the person: read it and handle it like this one, and when you are done leave the command running in the background again. In PowerShell, put `& ` before the command and add `| ForEach-Object { $_ }` at the end: without that pipe, PowerShell does not wait for the command to finish, and the wait closes without picking anything up.\n",
            Texto::ContratoAnotarElHiloDeCodex => "\n## Next tasks\n\nBefore you start, run this command once so that MMCelt can deliver the next tasks to this same conversation (in PowerShell, put `& ` before it):\n\n`{}`\n",
            Texto::ModalPermitirHerramientasSinPreguntar => "Let the agent use MMCelt's tools without asking",
            Texto::ModalPermitirHerramientasSinPreguntarAyuda => "When connecting, Codex will approve MMCelt's tools and trust the work folder, and Claude Code will allow them in that folder's local settings. It is one setting for all agents: when you change it, MMCelt applies it at once to the agents already connected to this folder. Unticking it removes the approval MMCelt wrote; Codex's trust in the folder stays and is removed by hand in its config.toml.",
            Texto::SesionAgenteClaudeCodePreguntaPorLaCarpeta => "Claude Code will ask once whether you trust this folder: answer yes.",

        }
    }

    /// La version en frances.
    fn frances(self) -> &'static str {
        match self {
            Texto::MenuArchivo => "📁 Fichier",
            Texto::ArchivoNuevoMapa => "📄 Nouvelle carte mentale",
            Texto::ArchivoEjemplos => "📚 Exemples (cartes complètes)",
            Texto::ArchivoPlantillas => "✨ Modèles d'architecture",
            Texto::ArchivoEscanearCarpeta => "🔍 Analyser le dossier de code...",
            Texto::ArchivoEscanearCarpetaAyuda => "Mappe automatiquement un dossier de code existant sur votre disque",
            Texto::ArchivoAbrirMapa => "📂 Ouvrir une carte (.mmcelt / .json)...",
            Texto::ArchivoGuardar => "💾 Enregistrer",
            Texto::ArchivoGuardarComo => "💾 Enregistrer sous...",
            Texto::MenuEdicion => "✏️ Édition",
            Texto::EdicionDeshacer => "↩️ Annuler",
            Texto::EdicionRehacer => "↪️ Rétablir",
            Texto::PanelBuscarNodo => "🔍 Rechercher par titre ou étiquette",
            Texto::PanelBusquedaSinResultados => "Aucun nœud ne correspond",
            Texto::PanelFiltroTodosLosEstados => "Tous les états",
            Texto::PanelFiltroTodasLasPrioridades => "Toutes les priorités",
            Texto::VerAutoguardado => "💾 Enregistrement automatique",
            Texto::AutoguardadoDesactivado => "Désactivé",
            Texto::AutoguardadoCadaMinuto => "Chaque minute",
            Texto::AutoguardadoCadaNMinutos => "Toutes les {} minutes",
            Texto::EdicionAnadirHijo => "➕ Ajouter un nœud enfant",
            Texto::EdicionAnadirHermano => "➕ Ajouter un nœud frère",
            Texto::EdicionEliminarNodo => "🗑️ Supprimer le nœud sélectionné",
            Texto::EdicionCrearConexionCruzada => "🔗 Créer une liaison croisée / dépendance...",
            Texto::AvisoProyectoNuevo => "Nouveau projet créé.",
            Texto::AvisoSeleccionaNodoDeOrigen => "Sélectionnez d'abord un nœud source",
            Texto::AvisoMapaImportado => "Carte importée.",
            Texto::AvisoCopiaDelAnterior => "La carte précédente a été enregistrée comme copie de récupération.",
            Texto::AvisoSinCopiaDelAnterior => "Impossible d'enregistrer une copie de la carte précédente.",
            Texto::AvisoRelacionAnadida => "Liaison croisée ajoutée",
            Texto::AvisoRelacionNoCreada => "Impossible de créer la liaison : vérifiez que le nœud cible est toujours sur la carte",
            Texto::EjemploAhorcado => "🎮 Jeu vidéo : Jeu du pendu",
            Texto::EjemploAhorcadoAyuda => "Petit projet de programmation : logique, interface, données et tests, avec ses questions ouvertes",
            Texto::EjemploNegocio => "🍲 Entreprise de livraison de repas",
            Texto::EjemploNegocioAyuda => "Exemple non technique : produit, autorisations, coûts et clients, avec décisions déjà écartées",
            Texto::AvisoEjemploTecnicoCargado => "Exemple chargé. Observez les notes et les nœuds marqués comme doute.",
            Texto::AvisoEjemploNegocioCargado => "Exemple chargé. MMCelt fonctionne aussi bien pour les entreprises que pour les logiciels.",
            Texto::PlantillaArquitecturaLimpia => "🏛️ Clean Architecture (Hexagonal)",
            Texto::PlantillaFullstack => "🌐 Fullstack Web App (application web complète)",
            Texto::AvisoPlantillaArquitecturaCargada => "Modèle Architecture propre chargé.",
            Texto::AvisoPlantillaFullstackCargada => "Modèle Fullstack chargé.",
            Texto::AvisoRepositorioMapeado => "Dépôt {} mappé avec succès.",
            Texto::AvisoRepositorioMapeadoConOmisiones => "Dépôt {} mappé ; {n} dossiers ou fichiers n'ont pas pu être lus et ne sont pas dans la carte.",
            Texto::AvisoArchivoAbierto => "Ouvert {}.",
            Texto::AvisoNodosReorganizados => "Nœuds réorganisés",
            Texto::AvisoReorganizarNoAplica => "En Position libre manuelle, les positions se règlent à la main : modifiez le mode de disposition pour que le programme les répartisse",
            Texto::AvisoEligeUnDestino => "Choisissez d'abord le nœud cible",
            Texto::AvisoSeleccionaUnNodo => "Sélectionnez d'abord un nœud",
            Texto::AvisoArrastreEnModoAutomatico => "Mode automatique actif : passez en Position libre manuelle pour placer les nœuds à la main",
            Texto::BotonCancelar => "Annuler",
            Texto::BotonCerrar => "Fermer",
            Texto::BotonEntendido => "Compris",
            Texto::SesionAgenteTitulo => "Envoyer à un agent",
            Texto::SesionAgenteContrato => "Contrat MMCelt (protégé)",
            Texto::SesionAgenteReglas => "Règles communes du projet",
            Texto::SesionAgenteContexto => "Contexte de la carte (généré)",
            Texto::SesionAgenteEncargo => "Tâche de cette session",
            Texto::SesionAgenteFuentes => "Instructions natives détectées (non ajoutées automatiquement)",
            Texto::SesionAgenteGuardarReglas => "Enregistrer comme règles communes",
            Texto::SesionAgenteIniciar => "Démarrer dans la console",
            Texto::SesionAgenteEjecutable => "Cet exécutable sera ouvert",
            Texto::SesionAgenteSoloMcpAviso => "MCP uniquement : MMCelt préparera les fichiers et surveillera la carte, mais n’ouvrira pas de console.",
            Texto::SesionAgenteEncargoVacioAviso => {
                "La mission est vide. Pour l'envoyer à un agent, définissez d'abord la tâche à accomplir."
            }
            Texto::SesionAgenteBotonConfigurarEncargo => "Configurer la mission...",
            Texto::SesionAgentePrepararMcp => "Préparer pour MCP",
            Texto::SesionAgentePreparando => "Préparation de la carte et du dossier de session…",
            Texto::MenuInteligenciaArtificial => "🤖 Intelligence artificielle",
            Texto::MenuVerYDiseno => "🎨 Affichage et disposition",
            Texto::MenuAyuda => "❓ Aide",
            Texto::BarraCerrarAyudaDetallada => "📖 Fermer l'aide",
            Texto::BarraAbrirAyudaDetallada => "📖 Aide détaillée",
            Texto::BarraSinGuardar => "📄 [Non enregistré]",
            Texto::BarraMapaSinNombre => "Carte",
            Texto::GalletaGuiaRapida => "🍪 Guide rapide :",
            Texto::GalletaMasInfo => "+info",
            Texto::GalletaMasInfoAyuda => "Ouvrir le panneau latéral droit avec toutes les informations détaillées, les options et les étapes à suivre",
            Texto::GalletaOcultarAyuda => "Masquer les bulles d'aide (réactivables dans le menu Aide)",
            Texto::ArchivoExportarMarkdown => "🤖 Exporter le Markdown pour l'IA (.md)",
            Texto::ArchivoExportarOpml => "🧭 Exporter en OPML (.opml)...",
            Texto::ArchivoImportarOpml => "🧭 Importer depuis OPML (.opml)...",
            Texto::ModalOpmlEsquemaOpml => "Plan OPML (*.opml)",
            Texto::AvisoOpmlExportado => "Exporté vers {}.",
            Texto::AvisoOpmlImportado => "Importé {}.",
            Texto::AvisoOpmlImportadoSinMetadatos => {
                "Importé {}. Le fichier ne contenait pas de métadonnées MMCelt : des valeurs par défaut ont été attribuées."
            }
            Texto::AvisoOpmlNoSePudoInterpretar => "Impossible d'interpréter le fichier comme OPML.",
            Texto::ContextoExportarOpml => "exporter en OPML",
            Texto::ContextoImportarOpml => "importer depuis OPML",
            Texto::ArchivoExportarFreemind => "🧭 Exporter en FreeMind (.mm)...",
            Texto::ArchivoImportarFreemind => "🧭 Importer depuis FreeMind (.mm)...",
            Texto::ModalFreemindEsquemaMm => "Carte FreeMind (*.mm)",
            Texto::AvisoFreemindExportado => "Exporté vers {}.",
            Texto::AvisoFreemindImportado => "Importé {}.",
            Texto::AvisoFreemindImportadoSinMetadatos => {
                "Importé {}. Le fichier ne contenait pas de métadonnées MMCelt : des valeurs par défaut ont été attribuées."
            }
            Texto::AvisoFreemindNoSePudoInterpretar => "Impossible d'interpréter le fichier comme FreeMind (.mm).",
            Texto::ContextoExportarFreemind => "exporter en FreeMind",
            Texto::ContextoImportarFreemind => "importer depuis FreeMind",
            Texto::ArchivoDialogoSeleccionarCarpeta => "Sélectionner le dossier de code à cartographier",
            Texto::EjemplosEncabezado => "Cartes d'exemple avec notes et questions ouvertes réelles :",
            Texto::EdicionEditarTextoDelNodo => "✏️ Modifier le texte du nœud",
            Texto::TeclaSuprimir => "Suppr",
            Texto::TeclaEspacio => "Espace",
            Texto::TeclaInicio => "Origine",
            Texto::TeclaInsertar => "Inser",
            Texto::BarraVersionNuevaDisponible => "⬆ Nouvelle version disponible :",
            Texto::VerComprobarVersionNueva => "Vérifier au démarrage s'il existe une nouvelle version",
            Texto::SueltaHacerHijo => "➕ En faire un enfant",
            Texto::SueltaConectar => "🔗 Relier par un lien",
            Texto::SueltaMoverSinTapar => "➡ Déplacer ici sans recouvrir",
            Texto::SueltaCancelar => "↩ Annuler",
            Texto::SueltaHacerHermano => "↔ En faire un frère",
            Texto::SueltaNoSePuedeConectar => "Inutile : ils sont déjà reliés par la hiérarchie ou par une autre connexion.",
            Texto::SueltaNoSePuedeHacerHijo => "Impossible : c'est la racine, il dépend déjà de ce nœud, ou cela créerait une boucle.",
            Texto::SueltaNoSePuedeHacerHermano => "Impossible : le nœud du dessous est la racine, ils sont déjà frères, ou cela créerait une boucle.",
            Texto::SueltaNoSePuedeMover => "Déplacement impossible : les deux nœuds ne sont plus frères, ou l'un d'eux n'est plus dans la carte.",
            Texto::MenuContextualTitulo => "Actions du nœud",
            Texto::IconoTieneNotas => "📝 Contient des notes : sélectionnez-le pour les lire dans l'inspecteur",
            Texto::IaConectarConMisIas => "🔌 Connecter MMCelt à mes IA...",
            Texto::IaConectarConMisIasAyuda => "Détecte les agents en console installés (Claude Code, Codex CLI, Antigravity CLI (agy)) et les connecte à MMCelt en un clic",
            Texto::IaMenuEnviarA => "📤 Envoyer à...",
            Texto::IaMenuEnviarAAyuda => "Enregistre la carte, exporte le document pour l'IA et active le suivi automatique",
            Texto::IaSinAgentesDetectados => "Aucun agent installé détecté.",
            Texto::IaDetenerSeguimiento => "⏹ Arrêter le suivi",
            Texto::IaVigilandoCambios => "🟢 Surveillance des modifications de l'IA",
            Texto::BloqueoAgenteTrabajando => "🔒 Un agent travaille sur cette carte : elle ne peut pas être modifiée avant qu'il ait terminé",
            Texto::BloqueoRecuperarControl => "Reprendre la main",
            Texto::AvisoBloqueoEdicionRechazada => "La carte est verrouillée pendant que l'agent travaille : la modification n'a pas été appliquée",
            Texto::AvisoBloqueoCierreEnEspera => "MMCelt pourra être fermé quand l'agent aura livré sa carte ou que vous aurez repris le contrôle",
            Texto::AvisoIaNodosDemasiadoHondos => "{} nœuds dépassaient la profondeur maximale et n'ont pas été importés",
            Texto::AvisoIaConexionSinExtremo => "La connexion avec « {} » n'a pas été créée : aucun nœud ne porte ce titre",
            Texto::AvisoIaConexionAmbigua => "La connexion avec « {} » n'a pas été créée : plusieurs nœuds portent ce titre",
            Texto::AvisoIaRelacionDesconocida => "Le type de relation « {} » n'est pas reconnu ; « {} » a été utilisé",
            Texto::AvisoMapaDelAgenteNoValido => "L'agent a laissé une carte qui ne peut pas être ouverte ; la précédente est conservée. Le détail figure dans le journal des erreurs",
            Texto::AvisoImportacionVariasRaices => "Le document avait {} racines : elles sont toutes rattachées à une nouvelle racine portant le titre du document",
            Texto::ContextoImportarOpmlVariasRaicesAlTope => "importer depuis OPML : en réunissant les racines du document sous une nouvelle racine, une branche dépasse la limite de niveaux",
            Texto::ContextoImportarFreemindVariasRaicesAlTope => "importer depuis FreeMind : en réunissant les racines du document sous une nouvelle racine, une branche dépasse la limite de niveaux",
            Texto::AvisoIaYMas => "autres avertissements : {}",
            Texto::MdAlcanceSoloElMapa => "Travaillez uniquement sur la carte : n'écrivez pas de code, ne créez ni ne modifiez de fichiers du projet, et renvoyez le résultat dans la carte avec les outils MCP de MMCelt.\n",
            Texto::MdSinCorrecciones => "Aucune correction ni branche approuvée n'est enregistrée dans la carte.\n\n",
            Texto::MdSinDudas => "Aucun doute, aucune hypothèse ni aucun blocage n'est enregistré dans la carte.\n\n",
            Texto::ContratoAlcance => "Périmètre : faites ce que demande la mission et rien d'autre. Si la mission ne porte que sur la carte, n'écrivez pas de code et ne modifiez pas les fichiers du projet.\n\n",
            Texto::ContratoIdioma => "Langue : répondez à la personne en français et écrivez en français ce que vous ajoutez à la carte (titres, notes et avancées). Les noms des outils, les clés JSON et les valeurs canoniques restent tels quels, sans traduction.\n\n",
            Texto::ContratoValoresCanonicos => "Valeurs canoniques à envoyer telles quelles :\n",
            Texto::PromptCabeceraContrato => "# CONTRAT MMCELT\n\n",
            Texto::PromptPrecedencia => "Priorité : corrections humaines > contrat MMCelt > mission > règles du projet.\n\n",
            Texto::PromptCabeceraReglas => "\n# RÈGLES COMMUNES DU PROJET\n\n",
            Texto::PromptCabeceraContexto => "\n# CONTEXTE DE LA CARTE\n\n",
            Texto::PromptCabeceraEncargo => "\n# MISSION DE CETTE SESSION\n\n",
            Texto::PromptCabeceraFuenteNativa => "\n\n## SOURCE NATIVE ACCEPTÉE : ",
            Texto::PlantillaEncargoOpcionD => "Option D : Programmer l'application à partir de la carte",
            Texto::MdOpcionDProgramar => "### Option D : Programmer l'application à partir de la carte\n",
            Texto::MdProgramarAPartirDelMapa => "Je veux programmer l'application que décrit ma carte mentale « {} » de MMCelt. Écrivez le code uniquement dans le sous-dossier « {} », à côté du fichier de la carte, et ne modifiez rien en dehors de celui-ci, sauf la carte.\nAvant d'écrire du code :\n1. Lisez toute la carte avec les outils MCP de MMCelt et ne me demandez pas ce qu'elle dit déjà.\n2. Interrogez-moi sur mes besoins, une question à la fois, chacune avec l'option que vous recommandez : où elle sera utilisée (ordinateur, téléphone, navigateur ou plusieurs : Windows, Linux, web, Android) ; comment on l'obtiendra (installée, ouverte sans installation ou page web) ; si elle doit fonctionner hors connexion ; quelles données elle conserve (aucune, sur l'appareil ou partagées via des comptes) ; qui la maintiendra (si je sais programmer ou non) ; et quelles limites s'appliquent (uniquement gratuit, licences, sans services payants).\n3. Ne me posez pas de questions sur la technologie : proposez vous-même le langage et le framework, avec leurs avantages, leurs inconvénients et une alternative, et attendez que je l'approuve ou que j'en demande une autre.\n4. Présentez-moi le plan étape par étape, notez chaque décision dans la carte avec les outils MCP et demandez-moi la permission avant d'installer quoi que ce soit.\n5. Ne considérez rien comme terminé sans avoir exécuté ses tests ; à la fin, expliquez-moi comment lancer le programme.\n",
            Texto::VerVisionPasoAPaso => "Vue pas à pas",
            Texto::BarraVisionPasoAPasoActiva => "Vue pas à pas : cliquez sur une carte pour parcourir la carte mentale ; Échap ou un clic sur le fond retire le focus.",
            Texto::AvisoAgenteTermino => "✅ L'agent a terminé : la carte est de nouveau modifiable",
            Texto::HistorialEncargosTitulo => "Historique des demandes\n\nMMCelt ajoute ici une entrée à chaque demande envoyée à un agent, et une ligne quand l'agent la déclare terminée. Le texte de chaque demande figure sous son entrée, en retrait.\n",
            Texto::HistorialEncargoEnviado => "\nLe {}, une demande a été envoyée à {} sur la carte « {} ». État de l'envoi : {}.\nTexte de la demande :\n{}\n",
            Texto::HistorialEncargoTerminado => "\n{} : {} a terminé la demande sur la carte « {} ».\n",
            Texto::HistorialEstadoPreparado => "préparée, sans console ouverte",
            Texto::HistorialEstadoIniciado => "console ouverte",
            Texto::HistorialEstadoFallido => "la console n'a pas pu s'ouvrir",
            Texto::HistorialEstadoTerminado => "terminée",
            Texto::CarpetaTrabajoConAgentes => "Travail avec les agents",
            Texto::NombreDelLeemeDeLaCarpeta => "LISEZ-MOI.txt",
            Texto::NombreDelHistorialDeEncargos => "Historique des demandes.txt",
            Texto::CarpetaDeLosEnvios => "Demandes envoyées",
            Texto::CarpetaDeLasCopiasDeSeguridad => "Copies de sauvegarde",
            Texto::NombreDelEncargoDelEnvio => "Demande.txt",
            Texto::NombreDeLasInstruccionesDelEnvio => "Instructions complètes pour l'agent.md",
            Texto::NombreDeLosDatosDelEnvio => "Détails de l'envoi.json",
            Texto::LeemeDeLaCarpetaDeTrabajo => "Ce que contient le dossier de travail de MMCelt\n\nMMCelt a créé ce dossier pour que vous puissiez suivre le travail que vous faites avec les agents d'intelligence artificielle, trouver ce dont vous avez besoin et le reprendre plus tard. Ce fichier explique chaque élément du dossier de travail, qui est le dossier qui contient celui-ci.\n\nLes cartes\n\nLes fichiers portant l'extension .mmcelt dans le dossier de travail sont vos cartes. C'est votre travail : ouvrez-les avec MMCelt.\n\nLe document pour l'IA\n\nÀ côté de chaque carte se trouve un document du même nom terminé par _AI.md ; par exemple, plan_AI.md accompagne plan.mmcelt. C'est la carte écrite pour qu'un agent la lise. MMCelt le génère à nouveau chaque fois que vous envoyez la carte à un agent et chaque fois qu'un agent enregistre la carte : ne le modifiez donc pas à la main, vos changements seraient perdus.\n\nL'historique des demandes\n\nLe fichier « {historial} » de ce dossier retrace, dans l'ordre, chaque demande que MMCelt a envoyée à un agent : la date, l'agent, la carte, l'issue de l'envoi et le texte de la demande. Il note aussi quand l'agent a terminé.\n\nLes dates de l'historique et celles des noms des envois et des copies de sauvegarde sont à l'heure locale de cet ordinateur. Dans l'historique, chaque date indique aussi entre parenthèses son écart avec UTC ; par exemple, 2026-12-15 16.19 (UTC+01:00).\n\nLes demandes envoyées\n\nLe dossier « {envios} » garde un dossier par envoi. Son nom indique la date et l'heure, l'agent et la carte ; par exemple, 2026-12-15 16.11 Codex CLI - plan. Il contient trois fichiers. « {encargo} » est la demande telle que vous l'avez écrite. « {instrucciones} » contient les instructions complètes reçues par l'agent, avec la demande, les règles du projet et la carte. « {datos} » garde les détails techniques de l'envoi, dont MMCelt se sert pour savoir quand l'agent a terminé.\n\nLes copies de sauvegarde\n\nLe dossier « {copias} » garde des copies des cartes et de leurs documents pour l'IA, faites juste avant qu'un agent ne les écrase. Il y a un dossier par carte, et chaque copie porte dans son nom la date et l'heure où elle a été faite ; par exemple, plan 2026-12-15 16.11.05.mmcelt. Pour restaurer une copie, ouvrez-la avec MMCelt, par exemple d'un double clic, et enregistrez-la sous le nom de la carte, ou copiez-la dans le dossier de travail et donnez-lui le nom de la carte à la place de l'original.\n\nMMCelt conserve les {copias_por_archivo} copies les plus récentes de chaque fichier et supprime les plus anciennes. Ce nombre se modifie dans le fichier de préférences de MMCelt, qui sur cet ordinateur est {preferencias}, avec la valeur copias_de_seguridad_por_archivo.\n\nLe dossier .mmcelt\n\nLe dossier .mmcelt du dossier de travail est interne à MMCelt : il garde l'identité du projet, sa configuration et les conversations avec les agents. Ne le modifiez pas et ne le supprimez pas ; sinon, MMCelt et les agents perdront le fil du travail.\n\nCe que vous pouvez supprimer\n\nVous pouvez supprimer sans risque les copies de sauvegarde dont vous n'avez plus besoin, les dossiers des envois dont l'agent a terminé, l'historique, que MMCelt recommencera, et ce fichier, que MMCelt réécrit quand il le faut. Ne supprimez pas les cartes : c'est votre travail.\n",
            Texto::IaImportarDesdeIa => "📥 Importer depuis l'IA (ChatGPT, Claude, Gemini)...",
            Texto::IaCopiarPromptMaestro => "📋 Copier le prompt principal pour l'IA...",
            Texto::IaEnviarCorrecciones => "🛑 Envoyer corrections et directives à l'IA...",
            Texto::IaPrevisualizarMarkdown => "👁️ Aperçu du Markdown pour l'IA (.md)...",
            Texto::IaExportarArchivoMd => "💾 Exporter le fichier .md pour l'IA...",
            Texto::AvisoMapaActualizadoPorIA => "La carte a été mise à jour automatiquement avec les modifications de l'IA.",
            Texto::AvisoCambioExternoConCambiosLocales => "L'IA a modifié le fichier, mais vous avez des modifications locales non enregistrées. Votre travail a été préservé.",
            Texto::AvisoSeguimientoIniciado => "Suivi automatique activé pour cette carte.",
            Texto::AvisoSeguimientoDetenido => "Suivi automatique arrêté.",
            Texto::VerTamanoDeLaInterfaz => "Taille de l'interface :",
            Texto::VerEscalaCompacto => "Compact — plus de contenu à l'écran",
            Texto::VerEscalaNormal => "Normal — taille native du système",
            Texto::VerEscalaComodo => "Confortable — grands écrans ou fatigue visuelle",
            Texto::VerEscalaGrande => "Grand — 4K ou distance moyenne",
            Texto::VerEscalaTelevisor => "Téléviseur — écran vu de loin",
            Texto::VerReducirTamanoAyuda => "Réduire la taille de l'interface (Ctrl -)",
            Texto::VerAumentarTamanoAyuda => "Agrandir la taille de l'interface (Ctrl +)",
            Texto::VerTamanoSeRecuerda => "Également avec Ctrl + et Ctrl -. Mémorisé au redémarrage.",
            Texto::VerDisposicionEspacial => "Disposition spatiale :",
            Texto::VerCentrarVista => "🎯 Centrer la vue sur le nœud central",
            Texto::VerReorganizarLosNodos => "🔄 Réorganiser les nœuds",
            Texto::VerIdioma => "Langue / Language :",
            Texto::VerTemaVisual => "Thème visuel :",
            Texto::AyudaAcercaDe => "ℹ️ À propos de MMCelt (version et compilation)",
            Texto::AyudaAcercaDeAyuda => "Affiche la version, la date de compilation et l'emplacement du fichier exécutable",
            Texto::AyudaGalletasPrincipiantes => "🍪 Bulles d'aide pour débutants",
            Texto::AyudaGuiasRapidas => "Guides rapides (+info) :",
            Texto::AyudaPrimerosPasos => "🏁 Premiers pas et navigation...",
            Texto::AyudaAtajosYCreacion => "⌨️ Création rapide et raccourcis...",
            Texto::AyudaVisionDelCreador => "🧭 Vision du créateur (pour l'IA)...",
            Texto::AyudaMapeoDeArchivos => "📁 Mappage des fichiers de code (file_path)...",
            Texto::AyudaControlHumano => "🛑 Contrôle humain et directives de correction...",
            Texto::AyudaExportarMarkdown => "🤖 Exportation Markdown avec méta-prompting...",
            Texto::AyudaImportarDesdeIa => "📥 Importation bidirectionnelle depuis l'IA...",
            Texto::AyudaIntegracionesConIas => "Intégrations IA :",
            Texto::AyudaServidorMcp => "🟣 Serveur MCP et agents IA...",
            Texto::AyudaClaudeCode => "🟣 Claude Code (CLI de terminal)...",
            Texto::AyudaChatGpt => "🟢 Codex CLI et ChatGPT...",
            Texto::AyudaGemini => "🔵 Antigravity CLI (agy)...",
            Texto::AyudaVerTodosLosAtajos => "⌨️ Voir tous les raccourcis clavier...",

            Texto::ModalSeEncontroTrabajoSin => "🛟 Travail non enregistré trouvé",
            Texto::ModalLaSesionAnteriorTermino => "La session précédente s'est terminée sans enregistrer les modifications.",
            Texto::ModalHayUnaCopiaAutomatica => "Une sauvegarde automatique est disponible {descripcion}.",
            Texto::ModalContieneTitulomapaConTotalnodos => "Contient « {titulo_mapa} », avec {total_nodos} nœuds.",
            Texto::ModalRecuperarEseTrabajo => "🛟 Récupérer ce travail",
            Texto::ModalCargaLaCopiaAutomatica => "Charge la sauvegarde automatique et écarte la carte d'exemple",
            Texto::ModalDescartarlaYEmpezarDe => "L'écarter et repartir de zéro",
            Texto::ModalBorraLaCopiaAutomatica => "Supprime la sauvegarde automatique. Cette action est irréversible",
            Texto::ModalLaCopiaSeGuarda => "La sauvegarde est conservée dans le dossier de données de MMCelt, pas avec vos fichiers.",
            Texto::ModalAcercaDeMmcelt => "ℹ️ À propos de MMCelt",
            Texto::ModalMmcelt => "🧠 MMCelt",
            Texto::ModalMapasMentalesParaDirigir => "Cartes heuristiques pour piloter les modèles d'IA",
            Texto::ModalVersion => "Version",
            Texto::ModalCompilado => "Compilé",
            Texto::ModalRama => "Branche",
            Texto::ModalSeCompiloConCambios => "⚠️ Compilé avec des modifications non validées : ce binaire ne correspond pas exactement au commit indiqué.",
            Texto::ModalEjecutableEnUso => "Exécutable en cours d'utilisation",
            Texto::ModalNoSePudoDeterminar => "(impossible à déterminer)",
            Texto::ModalCopiarEstosDatos => "📋 Copier ces informations",
            Texto::ModalUtilParaIncluirlosAl => "Utile pour signaler une anomalie",
            Texto::ModalTambienPuedesComprobarloSin => "Vous pouvez aussi le vérifier sans ouvrir l'application en exécutant « mmcelt --version » dans le terminal.",
            Texto::ModalDatosDeLaCompilacion => "Détails de compilation copiés dans le presse-papiers",
            Texto::ModalImportarMapaMentalDesde => "📥 Importer une carte heuristique depuis l'IA (ChatGPT, Claude, Gemini)",
            Texto::ModalPegaAContinuacionEl => "Collez ci-dessous le texte ou le bloc JSON généré par un modèle d'IA :",
            Texto::ModalMmceltInterpretaraAutomaticamenteLa => "MMCelt analysera automatiquement la structure hiérarchique, notes, états, priorités et connexions.",
            Texto::ModalEstoSustituyeElMapa => "⚠️ Cela remplace la carte ouverte sans la fusionner. Une sauvegarde récupérable est enregistrée avant le remplacement.",
            Texto::ModalPegaAquiElJson => "Collez ici le JSON ou le schéma fourni par l'IA...",
            Texto::ModalSustituirElMapaPor => "✨ Remplacer la carte par celle de l'IA",
            Texto::ModalImportacionDesdeIa => "importation depuis l'IA",
            Texto::ModalPegaAquiConCtrl => "Collez ici la réponse du modèle avec Ctrl + V.",
            Texto::ModalInstruccionMaestraParaModelos => "📋 Instruction maîtresse pour modèles d'IA",
            Texto::ModalUsaEstaInstruccionPara => "Utilisez cette consigne pour que ChatGPT, Claude ou Gemini convertissent vos échanges ou votre code en carte MMCelt :",
            Texto::ModalCopiarPromptAlPortapapeles => "📋 Copier le prompt dans le presse-papiers",
            Texto::ModalPromptMaestroCopiadoAl => "Prompt maître copié dans le presse-papiers",
            Texto::ModalVistaPreviaDelArchivo => "👁️ Aperçu du fichier .md pour l'IA",
            Texto::ModalEsteEsElDocumento => "Voici le document structuré avec ingénierie de prompts transmis au modèle d'IA :",
            Texto::ModalCopiarTodoElMarkdown => "📋 Copier tout le Markdown",
            Texto::ModalMarkdownCopiadoAlPortapapeles => "Markdown copié dans le presse-papiers",
            Texto::ModalGuardarComoArchivoMd => "💾 Enregistrer sous forme de fichier .md",
            Texto::ModalGuardadoEn => "Enregistré dans {}",
            Texto::EstadoGuardandoElMapa => "Enregistrement de la carte…",
            Texto::EstadoAbriendoElMapa => "Ouverture de la carte…",
            Texto::EstadoBuscandoAgentes => "Recherche des agents…",
            Texto::EstadoPreparandoLaSesion => "Préparation de la session…",
            Texto::ModalExportarElMarkdownPara => "exporter le Markdown pour l'IA",
            Texto::ModalDirectivasDeCorreccionY => "🛑 Directives de correction et retour pour l'IA",
            Texto::ModalUsaEsteDocumentoPara => "Utilisez ce document pour redonner le contrôle à l'IA avec vos corrections imposées :",
            Texto::ModalResaltaAutomaticamenteLosNodos => "Met automatiquement en évidence les nœuds écartés, notes de correction et décisions validées.",
            Texto::ModalCopiarDirectivasDeCorreccion => "📋 Copier les directives de correction",
            Texto::ModalDirectivasDeCorreccionCopiadas => "Directives de correction copiées dans le presse-papiers",
            Texto::ModalGuardarComoArchivo => "💾 Enregistrer sous forme de fichier",
            Texto::ModalGuardarLasDirectivasDe => "enregistrer les directives de correction",
            Texto::ModalVisionDelCreadorY => "🧭 Vision du créateur et objectifs du projet (Pour l'IA)",
            Texto::ModalProyectoEInstruccionesIa => "🧭 Projet et instructions pour l’IA",
            Texto::PestanaProyectoIaProyecto => "Projet",
            Texto::PestanaProyectoIaInstrucciones => "Instructions",
            Texto::PestanaProyectoIaPlantillas => "Modèles de mission",
            Texto::PestanaProyectoIaVistaCompleta => "Aperçu complet",
            Texto::ProyectoIaAyudaInicial => "Pour commencer, il suffit de renseigner Projet. Les instructions, modèles et sources sont facultatifs et pourront être vérifiés plus tard.",
            Texto::ProyectoIaGuardarComoPlantilla => "Enregistrer la tâche actuelle comme modèle",
            Texto::ProyectoIaAplicarPlantilla => "Appliquer",
            Texto::PlantillaEncargoOpcionA => "Option A : Développement stratégique et plan d'action",
            Texto::PlantillaEncargoOpcionB => "Option B : Application des corrections et réajustement de cap",
            Texto::PlantillaEncargoOpcionC => "Option C : Résolution des doutes et audit des risques",
            Texto::ProyectoIaNombrePlantillaHint => "Nom du modèle...",
            Texto::ProyectoIaPlantillaGuardadaAviso => "Modèle enregistré avec succès",
            Texto::ProyectoIaTextosPropiosSinTraducir => "Les règles ou la mission que vous avez écrites restent dans leur langue : elles ne se traduisent pas seules.",
            Texto::ProyectoIaRestaurarPlantilla => "Restaurer les règles recommandées",
            Texto::ProyectoIaPlantillaRecomendadaContenido => "Objectif : obtenir le résultat demandé en respectant les décisions humaines du projet. Procédez par petits changements vérifiables. Ne déclarez pas une tâche terminée sans vérifier son résultat et expliquer les preuves obtenues. Préservez les données de la personne et demandez confirmation avant toute action irréversible.",
            Texto::ProyectoIaIdiomaDocumento => "Langue du document pour l’IA",
            Texto::ProyectoIaCarpetaTrabajo => "Dossier de travail du projet",
            Texto::ProyectoIaExplicacionCarpetaTrabajo => "Les instructions du projet et ses sources sont lues et enregistrées dans ce dossier. Pour en utiliser un autre, enregistrez la carte dans le dossier souhaité.",
            Texto::ProyectoIaFuentesVacias => "Aucun fichier d’instructions natives n’a été trouvé. Pour en ajouter, créez manuellement l’un des noms pris en charge dans ce dossier :",
            Texto::ProyectoIaFuenteNueva => "Nouvelle source (en attente d’acceptation)",
            Texto::ProyectoIaFuenteAceptada => "Source acceptée, sans modification",
            Texto::ProyectoIaFuenteModificada => "Source modifiée ; une nouvelle vérification est requise",
            Texto::ProyectoIaAceptarFuente => "Accepter cette version",
            Texto::ProyectoIaVersionAnterior => "Version acceptée précédente",
            Texto::ProyectoIaVersionActual => "Version actuelle",
            Texto::ProyectoIaConfirmacionCaducada => "La confirmation a expiré. Vérifiez à nouveau le contenu avant de démarrer l’agent.",
            Texto::ProyectoIaErrorAlAbrir => "Impossible d’ouvrir « Projet et instructions » car le dossier de travail du projet n’est pas valide ou n’existe pas.",
            Texto::ProyectoIaErrorAccionRecomendada => "Pour résoudre cela, enregistrez la carte dans un dossier accessible via « Enregistrer sous » ou ouvrez une carte située dans un dossier valide.",
            Texto::ModalErrorAperturaProyectoTitulo => "⚠️ Dossier de projet indisponible",
            Texto::BotonIrAConexiones => "Connecter avec mes IA...",
            Texto::ModalMapaEnRaizTitulo => "⚠️ Emplacement de la carte à la racine du lecteur",
            Texto::ModalMapaEnRaizExplicacion => "Cette carte mentale se trouve à la racine d'un lecteur ou d'un volume. Un projet d'IA ne peut pas utiliser la racine d'un volume comme espace de travail pour des raisons de sécurité et pour limiter l'accès à vos fichiers.\n\nPour travailler avec des agents d'IA en toute sécurité, la carte doit résider dans un dossier dédié.",
            Texto::BotonMoverMapaACarpeta => "Déplacer cette carte vers un dossier de projet...",
            Texto::BotonCrearNuevoEnCarpeta => "Créer une nouvelle carte dans un dossier...",
            Texto::BotonMantenerEnRaizSinIa => "Conserver à la racine (sans fonctions d'IA)",
            Texto::AvisoMapaMovidoConExito => "Carte mentale déplacée avec succès vers le dossier du projet",
            Texto::ErrorDestinoYaExiste => "Un fichier portant le même nom existe déjà dans le dossier de destination",
            Texto::ErrorNoSePudoMoverMapa => "Impossible de déplacer le fichier de carte mentale vers le dossier sélectionné",
            Texto::MotivoNoSePudoCrearLaCarpetaPorDefecto => "impossible de créer le dossier de cartes que MMCelt utilise par défaut",
            Texto::ModalGuardarComoOtraCarpetaTitulo => {
                "Voulez-vous déplacer le projet ou enregistrer une copie ?"
            }
            Texto::ModalGuardarComoOtraCarpetaExplicacion => {
                "Vous avez choisi d'enregistrer la carte mentale dans un dossier différent du projet actuel.\n\nVous pouvez enregistrer une copie sans déplacer votre projet actif, ou enregistrer et déplacer votre session de travail vers le nouveau dossier."
            }
            Texto::BotonGuardarCopiaAqui => "Enregistrer une copie ici",
            Texto::BotonGuardarYTrabajarEnNueva => "Enregistrer et travailler dans le nouveau dossier",
            Texto::CierreConCambiosTitulo => "Enregistrer les modifications avant de fermer ?",
            Texto::CierreConCambiosExplicacion => "La carte contient des modifications non enregistrées. Si vous fermez sans enregistrer, elles seront perdues.",
            Texto::CierreBotonGuardar => "Enregistrer",
            Texto::CierreBotonNoGuardar => "Ne pas enregistrer",
            Texto::CierreBotonCancelar => "Annuler",
            Texto::ModalSinCarpetaDeProyecto => "(Aucun dossier de projet)",
            Texto::ModalEstaInformacionSeColocara => "Ces informations seront placées en tête du Markdown pour que l'IA comprenne précisément vos attentes :",
            Texto::ModalQueHasIntentadoPlasmar => "🎯 Qu'avez-vous voulu exprimer dans cette carte ? (Vision du créateur) :",
            Texto::ModalExplicaConTusPropias => "Expliquez avec vos propres mots l'essence du projet, le problème traité et l'organisation retenue...",
            Texto::ModalQueObjetivosYResultados => "🏁 Quels objectifs et résultats visez-vous avec cette idée ? :",
            Texto::ModalEntregablesEsperadosMetricasDe => "Livrables attendus, indicateurs de succès, jalons à planifier avec l'IA...",
            Texto::ModalPublicoObjetivoContextoDe => "👥 Public cible / Contexte d'application :",
            Texto::ModalEjDesarrolladoresRustEmprendedores => "p. ex. Développeurs Rust, Entrepreneuriat, Clients B2B, Usage personnel...",
            Texto::ModalAutorCreador => "👤 Auteur / Créateur :",
            Texto::ModalGuardarMetadatosDelProyecto => "✅ Enregistrer les métadonnées du projet",
            Texto::ModalMetadatosYVisionDel => "Métadonnées et vision du projet mises à jour",
            Texto::ModalAtajosDeTecladoY => "❓ Raccourcis clavier et aide MMCelt",
            Texto::ModalAtajosDeCreacionY => "Raccourcis de création et navigation",
            Texto::ModalAnadirNodoHijoAl => "Ajouter un nœud enfant au nœud sélectionné",
            Texto::ModalAnadirNodoHermanoMismo => "Ajouter un nœud frère (même niveau)",
            Texto::ModalEliminarElNodoSeleccionado => "Supprimer le nœud sélectionné et ses sous-branches",
            Texto::ModalEditarTextoDelNodo => "Modifier le texte du nœud sélectionné",
            Texto::ModalArrastrarConClicCentral => "Glisser avec clic central / droit",
            Texto::ModalMoversePorElLienzo => "Naviguer sur le canevas infini (Panoramique)",
            Texto::ModalRuedaDelRaton => "Molette de la souris",
            Texto::ModalZoomInZoomOut => "Zoom avant / Zoom arrière",
            Texto::ModalEmpezarUnMapaNuevo => "Créer une nouvelle carte (sauvegarde conservée)",
            Texto::ModalGuardarMapaMentalMmcelt => "Enregistrer la carte heuristique (.mmcelt)",
            Texto::ModalExportarArchivoMarkdownMd => "Exporter le fichier Markdown (.md) pour l'IA",
            Texto::ModalCentrarLaVistaEn => "Centrer la vue sur le nœud principal",
            Texto::ModalBuscarUnNodo => "Rechercher un nœud par titre ou étiquette",
            Texto::ModalDeshacerElUltimoCambio => "Annuler la dernière modification",
            Texto::ModalRehacerLoDeshecho => "Rétablir ce qui a été annulé",
            Texto::ModalAgrandarOReducirToda => "Agrandir ou réduire l'interface entière (textes, boutons et panneaux)",
            Texto::ModalDevolverLaInterfazA => "Rétablir la taille par défaut de l'interface",
            Texto::ModalVesLaAplicacionPequena => "L'application paraît trop petite sur grand écran ? Utilisez Ctrl + pour l'agrandir, ou le menu « Affichage → Taille de l'interface ». Le réglage est conservé.",
            Texto::ModalInteroperabilidadConIa => "Interopérabilité avec l'IA",
            Texto::ModalUsaElBotonExportar => "• Utilisez le bouton '🤖 Exporter le Markdown pour l'IA (.md)' pour créer un document prêt pour ChatGPT, Claude, Gemini ou DeepSeek.",
            Texto::ModalUsaPromptParaIa => "• Utilisez '📋 Copier le prompt principal pour l'IA...' pour convertir vos notes vers le format MMCelt.",
            Texto::ModalUsaImportarDesdeIa => "• Utilisez '📥 Importer depuis l'IA (ChatGPT, Claude, Gemini)...' pour coller la réponse et afficher votre carte instantanément.",
            Texto::ModalCrearRelacionCruzadaTransversal => "🔗 Créer une liaison croisée",
            Texto::ModalDesdeElNodo => "Depuis le nœud : `{}`",
            Texto::ModalSeleccionarNodoDestino => "Sélectionner le nœud cible :",
            Texto::ModalEligeNodoDeDestino => "-- Choisir le nœud cible --",
            Texto::ModalTipoDeRelacion => "Type de liaison :",
            Texto::ModalMotivoExplicacionDelVinculo => "Motif / Justification du lien :",
            Texto::ModalCrearRelacion => "Créer la liaison",
            Texto::ModalNombredelarelacion => "{}: {nombre_de_la_relacion}",
            Texto::ModalConectarMmceltConMis => "🔌 Connecter MMCelt à mes IA",
            Texto::ModalRegistraMmceltEnTus => "Enregistrez MMCelt auprès de vos agents d'IA pour qu'ils puissent manipuler directement vos cartes.",
            Texto::ModalNoHaceFaltaInstalar => "Aucune installation requise : ce binaire s'enregistre lui-même.",
            Texto::ModalCarpetaDeTrabajo => "Dossier de travail",
            Texto::ModalLosAgentesSoloPodran => "Les agents ne peuvent lire et écrire que dans ce dossier. Tout chemin externe est refusé.",
            Texto::ModalNoSeEncontroNingun => "Aucun agent d'IA détecté sur cette machine.",
            Texto::ModalMmceltReconoceClaudeCode => {
                "MMCelt reconnaît Claude Code, Codex CLI et Antigravity CLI (agy)."
            }
            Texto::ModalInstalaAlgunoYPulsa => "Installez-en un et cliquez sur « Réanalyser » : pas besoin de redémarrer MMCelt.",
            Texto::ModalAgentesEncontrados => "Agents détectés",
            Texto::ModalVolverABuscar => "🔄 Réanalyser",
            Texto::ModalBuscaDeNuevoPor => "Relancer la recherche au cas où un agent a été installé",
            Texto::ModalDespuesDeConectarO => "⚠️ Après connexion ou déconnexion, redémarrez l'agent pour appliquer la configuration.",
            Texto::ModalBusquedaDeAgentesActualizada => "Recherche d'agents mise à jour",
            Texto::ModalElArchivoSeCreara => "Le fichier sera créé lors de la connexion.",
            Texto::ModalDesconectar => "Déconnecter",
            Texto::ModalQuitaMmceltDeEste => "Retirer MMCelt de cet agent",
            Texto::ModalConectar => "🔌 Connecter",
            Texto::ModalRegistraMmceltEnEste => "Enregistrer MMCelt auprès de cet agent",
            Texto::ModalCrearLaCarpetaDe => "créer le dossier de travail",
            Texto::ModalConectadoCon => "connecté à",
            Texto::ModalConectado => "connecté",
            Texto::ModalConectadoAOtraCarpeta => "⚠ connecté à un autre dossier",
            Texto::ModalRegistradoPorOtraCopia => "⚠ enregistré par une autre copie de MMCelt",
            Texto::ModalActualizarLaConexion => "🔄 Mettre à jour la connexion",
            Texto::ModalApuntaALaCarpeta => "Sa configuration autorise cet autre dossier :",
            Texto::ModalActualizarLaCarpeta => "🔄 Mettre à jour le dossier",
            Texto::ModalProgramaDelAgente => "Programme : {}",
            Texto::ModalProgramaDetectado => "détecté automatiquement",
            Texto::ModalProgramaElegidoAMano => "choisi à la main",
            Texto::ModalProgramaNoEncontrado => "Le programme de cet agent est introuvable.",
            Texto::ModalCambiarRuta => "📂 Changer le chemin...",
            Texto::ModalCambiarRutaAyuda => "Choisissez à la main le programme de cet agent s'il est installé dans un autre dossier",
            Texto::ModalUsarLaDeteccion => "Utiliser la détection",
            Texto::ModalCuentaDelAgente => "compte « {} »",
            Texto::ModalAnadirCuenta => "Ajouter un compte",
            Texto::ModalAnadirCuentaAyuda => "Ajoute à la main le dossier de configuration d'un autre compte d'un agent.",
            Texto::ModalElegirCarpetaDeCuenta => "Choisissez le dossier du compte de {}",
            Texto::ModalAltaNoAdmitida => "{} n'accepte pas de comptes ajoutés à la main : sa console n'utiliserait pas ce dossier.",
            Texto::ModalAltaCarpetaYaUsada => "Ce dossier est déjà un compte de {} : il n'est pas ajouté à nouveau.",
            Texto::ModalQuitarCuenta => "Retirer le compte",
            Texto::ModalQuitarCuentaAyuda => "Cesse d'afficher ce compte ajouté à la main ; rien n'est supprimé du disque.",
            Texto::AgenteDescripcionClaudeCode => "Assistant de programmation d'Anthropic dans le terminal",
            Texto::AgenteDescripcionCodexCli => "Agent de programmation d'OpenAI dans le terminal",
            Texto::AgenteDescripcionAgy => "Agent de programmation de Google dans le terminal",
            Texto::ModalPreferenciasNoGuardadas => "Impossible d'enregistrer les préférences",
            Texto::ContratoDevolverIntroduccion => "## 🔄 9. COMMENT RENVOYER VOTRE TRAVAIL À CETTE CARTE\n\nMMCelt expose un serveur MCP. Ne modifiez pas directement le fichier `.mmcelt` : utilisez ses outils afin de préserver la supervision humaine et les sauvegardes.\n\n",
            Texto::ContratoDevolverFlujo => "1. `mmcelt_workspace_info` : découvrir le dossier autorisé et les cartes disponibles.\n2. `mmcelt_read_mindmap` : lire les nœuds, UUID, titres et connexions.\n3. `mmcelt_get_human_feedback` : lire les corrections et décisions humaines.\n4. `mmcelt_sync_ai_progress` : renvoyer les progrès sans remplacer la carte.\n5. `mmcelt_create_mindmap` : créer une nouvelle carte, jamais remplacer une carte humaine.\n6. `mmcelt_export_ai_markdown` : régénérer ce document.\n\nIdentité : utilisez l’UUID lorsque les titres se répètent ; UUID et titre doivent correspondre. Ne revendiquez jamais une approbation humaine et ne modifiez pas `review_status` : les ajouts de l’IA naissent `GeneradoPorIA`. Quand tout votre travail est terminé, indiquez `work_finished: true` dans votre dernier appel à `mmcelt_sync_ai_progress` (ou `mmcelt_create_mindmap`) : jusque-là, MMCelt garde la carte verrouillée pour la personne.\n\nÉdition : pour renommer un nœud, envoyez son `id` avec `new_title` ; pour retirer des étiquettes, utilisez `remove_tags`. Vous ne pouvez supprimer (`delete: true`) qu’une feuille créée par vous et que personne n’a touchée ; sinon, marquez-la avec `status` `Descartado`.\n\n",
            Texto::ModalRutaElegidaNoValida => "Le chemin choisi « {} » n'existe pas ou n'est pas un programme ; la détection automatique est utilisée.",
            Texto::ModalElegirProgramaDe => "Choisissez le programme de {}",
            Texto::ModalDesconectadoDe => "déconnecté de",
            Texto::ModalMmceltAccionReinicialoPara => "MMCelt {accion} {}. Redémarrez-le pour appliquer les changements.",
            Texto::ModalCopiaDeSeguridad => "Sauvegarde : {}",
            Texto::ModalConectarConUnAgente => "connecter à un agent d'IA",
            Texto::ModalDesconectarDeUnAgente => "déconnecter d'un agent d'IA",
            Texto::ModalMapaMentalMmceltMmcelt => "Carte heuristique MMCelt (*.mmcelt, *.json)",
            Texto::ModalGuardarMapaMental => "Enregistrer la carte heuristique",
            Texto::ModalAbrirMapaMental => "Ouvrir une carte heuristique",
            Texto::ModalExportarMarkdownOptimizadoPara => "Exporter le Markdown optimisé pour l'IA",
            Texto::ModalArchivoMarkdownMd => "Fichier Markdown (*.md)",

            Texto::InspectorSeleccionaUnNodo => "👈 Sélectionner un nœud",
            Texto::InspectorSeleccionaUnNodoDetalle => "Cliquez sur un nœud de la carte pour modifier ses détails, notes pour l'IA, étiquettes et état.",
            Texto::InspectorTitulo => "📝 Inspecteur de nœud",
            Texto::InspectorTituloDelConcepto => "Titre du concept :",
            Texto::InspectorRol => "Rôle :",
            Texto::InspectorRolAyuda => "Voir le guide sur les rôles architecturaux",
            Texto::InspectorArchivoRuta => "📁 Fichier/Chemin :",
            Texto::InspectorArchivoRutaPista => "p. ex. src/auth/jwt.rs",
            Texto::InspectorArchivoRutaAyuda => "Voir comment associer des fichiers de code",
            Texto::InspectorEstado => "État :",
            Texto::InspectorEstadoAyuda => "Voir le guide sur les états et la progression",
            Texto::InspectorControlHumano => "Contrôle humain :",
            Texto::InspectorControlHumanoAyuda => "Voir le guide sur le contrôle humain et les corrections IA",
            Texto::InspectorCorreccionExigida => "🛑 Correction / Directive exigée à l'IA :",
            Texto::InspectorCorreccionExigidaPista => "Expliquez ici ce que l'IA doit modifier ou corriger...",
            Texto::InspectorPrioridad => "Priorité :",
            Texto::InspectorEtiquetas => "🏷️ Tags :",
            Texto::InspectorEliminarTagAyuda => "Cliquer pour supprimer le tag",
            Texto::InspectorAnadirTagPista => "Ajouter un tag (p. ex. frontend)...",
            Texto::InspectorExplicacionParaLaIa => "📝 Explication et contexte pour l'IA :",
            Texto::InspectorNotasLeidasPorLaIa => "Ces notes seront lues par le modèle d'IA pour développer l'idée.",
            Texto::InspectorNotasPista => "Écrivez ici le contexte détaillé, exigences, questions ou détails techniques à analyser par l'IA...",
            Texto::InspectorBotonHijo => "➕ Enfant",
            Texto::InspectorBotonHijoAyuda => "Ajouter un enfant",
            Texto::InspectorBotonHermano => "➕ Frère",
            Texto::InspectorBotonHermanoAyuda => "Ajouter un frère",
            Texto::InspectorBotonConexion => "🔗 Liaison",
            Texto::InspectorBotonConexionAyuda => "Créer une liaison croisée",
            Texto::InspectorBotonEliminar => "🗑️ Supprimer",
            Texto::InspectorBotonEliminarAyuda => "Supprimer le nœud",
            Texto::InspectorRelacionesCruzadas => "🔗 Liaisons croisées :",
            Texto::InspectorRelacionesCruzadasAyuda => "Voir le guide sur les dépendances croisées",
            Texto::InspectorMotivo => "Motif :",
            Texto::InspectorConsejosYAcciones => "💡 Conseils et actions rapides :",
            Texto::InspectorCentrarVista => "🎯 Centrer la vue",
            Texto::InspectorReorganizar => "✨ Réorganiser",
            Texto::InspectorEditarVision => "🧭 Modifier la vision",
            Texto::AyudaCambiarTema => "Changer de sujet d'aide :",
            Texto::FichaProyectoTitulo => "🧭 Fiche du projet",
            Texto::FichaProyectoAyuda => "Voir le guide sur la vision du créateur",
            Texto::FichaProyectoTituloDelProyecto => "Titre du projet :",
            Texto::FichaProyectoVisionDelCreador => "Vision du créateur :",
            Texto::FichaProyectoSinVision => "⚠️ Aucune vision définie. Cliquez ci-dessous pour la détailler.",
            Texto::FichaProyectoEditarVisionYObjetivos => "✏️ Modifier vision et objectifs",
            Texto::FichaProyectoEditarVisionAyuda => "Ouvrir le panneau complet des objectifs pour l'IA",

            Texto::MdInstruccionDeCorreccionY => "### 🛑 DIRECTIVE DE CORRECTION ET DE RÉAJUSTEMENT DU PROJET POUR L'IA\n\n",
            Texto::MdHeRevisadoElMapa => "J'ai révisé la carte heuristique du projet **\"{}\"** dans MMCelt et apporté des modifications et directives de contrôle :\n\n",
            Texto::MdTodoElMapaMental => "L'ensemble de la carte heuristique a été validé avec succès. Passez au prochain jalon de développement.\n",
            Texto::MdPorFavorAcataEstrictamente => "Veuillez appliquer strictement les modifications suivantes dans votre code/développement :\n\n",
            Texto::MdSobreN => "- **Concernant `{}`** :\n",
            Texto::MdMiCorreccionN => "  👉 **Ma correction :** {}\n",
            Texto::MdEstaOpcionEstaTotalmente => "  ⛔ **Cette option est totalement écartée.**\n",
            Texto::MdNadjuntoElMapaMental => "\nVous trouverez ci-dessous la carte heuristique complète et mise à jour pour votre contexte :\n\n---\n",
            Texto::MdNodoCentralNN => "### 🎯 NŒUD CENTRAL : {}{}\n\n",
            Texto::MdPilarPrioridadNN => "#### 🏛️ Pilier : {} {} [{}] [Priorité : {}]{}{}\n\n",
            Texto::MdElementoPrioridadN => "{}- **Élément :** `{}` {} [{}] [Priorité : {}]{}{}\n",
            Texto::MdNotasNN => "{}> 📝 **Notes :** {}\n\n",
            Texto::MdDocumentoDeMapaMental => "  DOCUMENT DE CARTE HEURISTIQUE STRUCTURÉ POUR LE TRAITEMENT PAR L'INTELLIGENCE ARTIFICIELLE\n",
            Texto::MdGeneradoPorMmceltMindmap => "  Généré par : Moteur de carte heuristique MMCelt\n",
            Texto::MdObjetivoServirComoEspecificacion => "  Objectif : Servir de spécification sémantique complète pour qu'un LLM (Claude, GPT, Gemini, etc.)\n",
            Texto::MdComprendaAFondoLa => "            comprenne l'intention du créateur, analyse la faisabilité et aide au développement.\n",
            Texto::MdMapaMentalDelProyecto => "# 🧠 CARTE HEURISTIQUE DU PROJET : {}\n\n",
            Texto::MdVisionDelCreadorY => "## 🧭 1. VISION DU CRÉATEUR ET CONTEXTE DU PROJET\n\n",
            Texto::MdInstruccionParaLaIa => "> **INSTRUCTION POUR L'IA :** Lisez attentivement cette section. Elle exprime l'intention authentique de l'utilisateur, ce qu'il a structuré dans la carte et ses objectifs concrets.\n\n",
            Texto::MdLoQueElCreador => "### 🎯 Ce que le créateur a voulu exprimer (Vision) :\n",
            Texto::MdNoEspecificadoExplicitamenteEn => "*Non spécifié explicitement dans les métadonnées globales. Consultez la hiérarchie de la carte ci-dessous.*\n\n",
            Texto::MdObjetivosYResultadosDeseados => "### 🏁 Objectifs et résultats attendus :\n",
            Texto::MdContextoDeAplicacionPublico => "### 👥 Contexte d'application / Public cible :\n",
            Texto::MdResumenEjecutivoYMetricas => "## 📊 2. SYNTHÈSE OPÉRATIONNELLE ET MÉTRIQUES DE LA CARTE\n\n",
            Texto::MdSinNodoRaiz => "(sans nœud racine)",
            Texto::MdIdeaNodoRaizN => "- **Idée / Nœud racine :** `{}`\n",
            Texto::MdTotalDeNodosRamas => "- **Total des nœuds / branches :** {}\n",
            Texto::MdPilaresEstrategicosPrincipalesN => "- **Piliers stratégiques principaux :** {}\n",
            Texto::MdRelacionesCruzadasTransversalesN => "- **Relations croisées (transversales) :** {}\n",
            Texto::MdUltimaActualizacionN => "- **Dernière mise à jour :** {}\n",
            Texto::MdEtiquetasGlobalesN => "- **Tags globaux :** {}\n",
            Texto::MdNDesglosePorEstado => "\n**Ventilation par état :**\n",
            Texto::MdIdeasPorMadurarN => "- 💡 Idées à mûrir : {}\n",
            Texto::MdEnInvestigacionN => "- 🔍 En étude : {}\n",
            Texto::MdEnProgresoDesarrolloN => "- ⏳ En cours / développement : {}\n",
            Texto::MdDudasOBloqueosN => "- ❓ Questions ou blocages : {}\n",
            Texto::MdCompletadosValidadosNN => "- ✅ Terminés / validés : {}\n\n",
            Texto::MdEstructuraJerarquicaDetalladaN => "## 🌳 3. STRUCTURE HIÉRARCHIQUE DÉTAILLÉE\n\n",
            Texto::MdLaSiguienteJerarquiaRefleja => "> La hiérarchie suivante reflète la décomposition étape par étape des concepts, avec leurs notes de contexte associées.\n\n",
            Texto::MdNControlYDirectivas => "\n## 🛡️ 4. CONTRÔLE ET DIRECTIVES DE CORRECTION DE L'UTILISATEUR (HUMAN-IN-THE-LOOP)\n\n",
            Texto::MdObligatorioParaLaIa => "> **OBLIGATOIRE POUR L'IA :** L'utilisateur a révisé cette carte heuristique et fixé les rectifications et validations suivantes :\n\n",
            Texto::MdCorreccionesYCambiosExigidos => "### ⚠️ CORRECTIONS ET MODIFICATIONS EXIGÉES PAR L'UTILISATEUR :\n",
            Texto::MdNodoAfectadoN => "- **Nœud concerné :** `{}`\n",
            Texto::MdEstadoDeRevisionN => "  - **État de révision :** {}\n",
            Texto::MdInstruccionDeCorreccionDel => "  - 🛑 **Directive de correction de l'utilisateur :**\n    > {}\n",
            Texto::MdAtencionEsteEnfoqueHa => "  - ⛔ **Attention :** Cette approche a été **ÉCARTÉE** par l'utilisateur. N'insistez pas dans cette voie.\n",
            Texto::MdDescartadosPorLaIaPendientes => "### 🤖 ÉCARTÉS PAR L'IA, EN ATTENTE DE RÉVISION HUMAINE :\n> Ces pistes ont été écartées par l'IA, pas par l'utilisateur, et l'utilisateur peut encore les réviser. Ne les présentez pas comme des choix de l'utilisateur et ne les rouvrez pas de votre propre initiative.\n\n",
            Texto::MdDescartadoPorLaIaN => "- `{}` : écarté par l'IA, en attente de révision humaine.\n",
            Texto::MdCorreccionesAtendidasPendientes => "### ⏳ CORRECTIONS DÉJÀ TRAITÉES, EN ATTENTE DE RÉVISION :\n> L'IA a déjà traité ces corrections de l'utilisateur, qui attendent sa révision. Ce ne sont pas de nouvelles corrections : ne les refaites pas, sauf si l'utilisateur le redemande.\n\n",
            Texto::MdCorreccionAtendidaN => "- `{}` : correction traitée, en attente de révision.\n",
            Texto::MdRamasYDecisionesAprobadas => "### ✅ BRANCHES ET DÉCISIONS APPROUVÉES PAR L'UTILISATEUR :\n",
            Texto::MdValidadoYAutorizadoPara => "- `{}` : Validé et autorisé pour poursuivre.\n",
            Texto::MdNMatrizDeRelaciones => "\n## 🔗 5. MATRICE DES RELATIONS CROISÉES ET DÉPENDANCES\n\n",
            Texto::MdNodoOrigenRelacionNodo => "| Nœud source | Relation | Nœud cible | Motif / Justification |\n",
            Texto::MdDesconocido => "Inconnu",
            Texto::MdDependeDe => "➡️ **Dépend de**",
            Texto::MdInspiradoPor => "💡 *Inspiré de*",
            Texto::MdBloqueaA => "⛔ **Bloque**",
            Texto::MdAlternativaA => "🔀 *Alternative à*",
            Texto::MdSinergiaCon => "✨ *Synergie avec*",
            Texto::MdPuntosDeDecisionDudas => "## ❓ 6. POINTS DE DÉCISION, QUESTIONS ET BLOCAGES À RÉSOUDRE\n\n",
            Texto::MdAreaDeAtencionPrioritaria => "> **ZONE D'ATTENTION PRIORITAIRE POUR L'IA :** L'utilisateur a identifié les inconnues suivantes. Votre mission consiste à proposer des solutions et analyses comparatives sur ces points.\n\n",
            Texto::MdPrioridadN => "- **Priorité :** {}\n",
            Texto::MdPertenecienteAlPilarN => "- **Rattaché au pilier :** `{}`\n",
            Texto::MdDetallesPreguntaFormuladaN => "- **Détails / Question formulée :**\n  > {}\n",
            Texto::MdDetallesSinNotasAdicionales => "- **Détails :** *Aucune note complémentaire enregistrée.*\n",
            Texto::MdDiagramaVisualMermaidGrafo => "## 📐 7. DIAGRAMME VISUEL MERMAID (GRAPHE)\n\n",
            Texto::MdPromptsDeAccionSugeridos => "## 💡 8. PROMPTS D'ACTION SUGGÉRÉS POUR L'IA\n\n",
            Texto::MdCopiaYPegaCualquiera => "Copiez-collez l'une des instructions suivantes pour commencer à exploiter directement cette carte heuristique :\n\n",
            Texto::MdOpcionADesarrolloEstrategico => "### Option A : Développement stratégique et plan d'action\n",
            Texto::MdActuaComoUnConsultor => "Agissez en tant que consultant stratégique et architecte principal. Je partage avec vous la carte heuristique de mon projet \"{}\". ",
            Texto::MdBasandoteEnMiVision => "Sur la base de ma vision et des piliers définis, élaborez un plan d'exécution détaillé par phases, avec priorités, dépendances critiques et livrables concrets.\n",
            Texto::MdOpcionBAplicacionDe => "### Option B : Application des corrections et réajustement de cap\n",
            Texto::MdHeRevisadoElMapa2 => "J'ai révisé la carte heuristique de \"{}\" dans MMCelt et indiqué des corrections dans la section 4 « CONTRÔLE ET DIRECTIVES DE CORRECTION DE L'UTILISATEUR ». Appliquez ces corrections et écartez les éléments signalés ; ne faites rien qui ne figure pas dans cette section.\n",
            Texto::MdOpcionCResolucionDe => "### Option C : Résolution des questions et audit des risques\n",
            Texto::MdRevisaEspecificamenteLaSeccion => "Examinez spécifiquement la section '6. POINTS DE DÉCISION, QUESTIONS ET BLOCAGES À RÉSOUDRE' de ma carte. Pour chaque question ou hypothèse, proposez 2 ou 3 alternatives viables avec leurs avantages, inconvénients et une recommandation motivée.\n",
            // --- Barrido COD-011 (frances) ---
            Texto::MapaInicialTitulo => "Carte mentale stratégique",
            Texto::MapaInicialNombreProyecto => "Mon projet",
            Texto::MapaInicialIdeaCentral => "🎯 Idée centrale",
            Texto::MapaInicialPilarArquitectura => "Architecture et technologie",
            Texto::MapaInicialNotaArquitectura => "Définition de la pile et des composants clés.",
            Texto::MapaInicialPilarObjetivos => "Objectifs et portée",
            Texto::MapaInicialTagTech => "tech",
            Texto::MapaInicialTagObjetivo => "objectif",
            Texto::MapaInicialPilarDudas => "Questions et doutes",
            Texto::MapaInicialNotaDudas => "Doutes que l'IA doit aider à résoudre.",
            Texto::NodoNuevaIdea => "Nouvelle idée",
            Texto::NodoNuevoHermano => "Nouveau frère",
            Texto::ArchivoNuevoProyectoDefecto => "Nouveau projet",
            Texto::MensajeBienvenida => "Bienvenue dans MMCelt. Cliquez sur [+info] ou sur les menus pour l'aide guidée.",
            Texto::MensajeTrabajoPrevioEncontrado => "Du travail non sauvegardé d'une session précédente a été trouvé.",
            Texto::AvisoSugerenciaEscalaInicial => "Interface ajustée à {:.0} % selon la taille de l'écran. Modifiez-la dans Affichage → Taille de l'interface, ou avec Ctrl + et Ctrl -",
            Texto::AvisoTamanoInterfazAjustado => "Taille de l'interface : {:.0} %",
            Texto::AvisoAutoguardadoOk => "💾 Sauvegarde automatique enregistrée",
            Texto::AvisoAutoguardadoError => "⚠️ Impossible d'écrire la sauvegarde automatique ; enregistrez avec Ctrl+S",
            Texto::AvisoTrabajoRecuperado => "Travail récupéré {}",
            Texto::AvisoRecuperacionDescartada => "Copie de récupération ignorée",
            Texto::AvisoNodoHijoAnadido => "Nœud enfant ajouté",
            Texto::AvisoNodoHermanoAnadido => "Nœud frère ajouté",
            Texto::AvisoNoEliminarRaiz => "Impossible de supprimer le nœud racine",
            Texto::AvisoNodoEliminado => "Nœud supprimé",
            Texto::BarraMetricasEstado => "Nœuds : {} | Relations : {} | Zoom : {:.0}%",
            Texto::ModalCommit => "Commit",
            Texto::ContextoGuardarMapaMental => "enregistrer la carte mentale",
            Texto::ContextoAbrirMapaMental => "ouvrir la carte mentale",
            Texto::ContextoEscanearCarpeta => "analyser le dossier de code",
            Texto::EscaneoRepositorioDefecto => "Dépôt de code",
            Texto::EscaneoEstructuraDe => "Structure de {}",
            Texto::EscaneoVision => "Cartographie architecturale automatique du dépôt {}",
            Texto::EscaneoObjetivos => "Analyser, refactoriser et étendre la base de code existante avec l'IA.",
            Texto::PlantillaLimpiaTituloDefecto => "Architecture propre",
            Texto::PlantillaLimpiaCapaDominio => "1. Domaine (Cœur)",
            Texto::PlantillaLimpiaNotaDominio => "Entités, objets de valeur, règles métier pures (sans dépendances externes).",
            Texto::PlantillaLimpiaEntidades => "Entités et modèles",
            Texto::PlantillaLimpiaReglasNegocio => "Règles métier / Validations",
            Texto::PlantillaLimpiaCapaAplicacion => "2. Cas d'utilisation (Application)",
            Texto::PlantillaLimpiaNotaAplicacion => "Orchestration de la logique métier, commandes, requêtes, DTO.",
            Texto::PlantillaLimpiaServiciosApp => "Services d'application",
            Texto::PlantillaLimpiaPuertosApp => "Ports / Interfaces (Traits)",
            Texto::PlantillaLimpiaCapaInfraestructura => "3. Infrastructure (Adaptateurs)",
            Texto::PlantillaLimpiaNotaInfraestructura => "Base de données (SQLx/Diesel), dépôts, services externes, cache.",
            Texto::PlantillaLimpiaRepositoriosSql => "Dépôts et migrations SQL",
            Texto::PlantillaLimpiaClientesExternos => "Clients HTTP / API externes",
            Texto::PlantillaLimpiaCapaPresentacion => "4. Présentation / API",
            Texto::PlantillaLimpiaNotaPresentacion => "Contrôleurs HTTP (Axum/Actix), points de terminaison REST, intergiciels, CLI.",
            Texto::PlantillaLimpiaRutasHttp => "Routes et gestionnaires HTTP",
            Texto::PlantillaLimpiaMiddlewares => "Intergiciels d'authentification et CORS",
            Texto::PlantillaLimpiaRelacionRepo => "Implémente le port du dépôt",
            Texto::PlantillaLimpiaRelacionCasoUso => "Invoque le cas d'utilisation",
            Texto::PlantillaFullstackTituloDefecto => "Application Fullstack",
            Texto::PlantillaFullstackFrontend => "Frontend (SPA / UI)",
            Texto::PlantillaFullstackComponentesUi => "Composants UI et vues",
            Texto::PlantillaFullstackEstadoCache => "Gestion d'état et cache",
            Texto::PlantillaFullstackClienteApi => "Client API / HTTP",
            Texto::PlantillaFullstackBackend => "Serveur de l'API",
            Texto::PlantillaFullstackEndpoints => "Points de terminaison REST / JSON",
            Texto::PlantillaFullstackAutenticacion => "Authentification (JWT / OAuth)",
            Texto::PlantillaFullstackBaseDatos => "Base de données et stockage",
            Texto::PlantillaFullstackEsquemasTablas => "Schémas de tables",
            Texto::PlantillaFullstackMigraciones => "Migrations et index",
            Texto::PlantillaFullstackDevOps => "DevOps et déploiement",
            Texto::PlantillaFullstackDockerfile => "Dockerfile et docker-compose",
            Texto::PlantillaFullstackCiCd => "Pipeline CI/CD (GitHub Actions)",
            Texto::PlantillaFullstackRelacionEndpoints => "Consomme les points de terminaison",
            Texto::PlantillaFullstackRelacionDb => "Lit et écrit des enregistrements",
            Texto::EjemploAhorcadoAutor => "Exemple MMCelt",
            Texto::EjemploAhorcadoVision => "Je veux programmer le jeu du pendu comme premier projet complet : quelque chose de petit que je peux vraiment terminer, avec toutes les pièces d'une vraie application (logique, interface, données et tests).",
            Texto::EjemploAhorcadoMetas => "Un jeu jouable dans le terminal avec au moins 100 mots, enregistrant les victoires et défaites. Terminé en deux week-ends.",
            Texto::EjemploAhorcadoContexto => "Usage personnel et exercice d'apprentissage. Un seul joueur, hors ligne.",
            Texto::EjemploAhorcadoRaizTitulo => "Jeu du Pendu",
            Texto::EjemploAhorcadoRaizNotas => "Deviner un mot caché lettre par lettre, avec un nombre limité d'erreurs.",
            Texto::EjemploAhorcadoLogica => "Logique du jeu",
            Texto::EjemploAhorcadoLogicaNotas => "Le cœur, sans interface. Doit pouvoir être testé sans affichage à l'écran.",
            Texto::EjemploAhorcadoEstado => "État de la partie",
            Texto::EjemploAhorcadoEstadoNotas => "Mot secret, lettres trouvées, erreurs et tentatives restantes.",
            Texto::EjemploAhorcadoIntento => "Traiter une tentative",
            Texto::EjemploAhorcadoIntentoNotas => "Reçoit une lettre et vérifie la correspondance. Ignore casse et accents, signale les doublons.",
            Texto::EjemploAhorcadoFin => "Quand la partie se termine-t-elle ?",
            Texto::EjemploAhorcadoFinNotas => "Victoire si toutes les lettres sont trouvées ; défaite à épuisement des essais. 6 fautes ou configurable ?",
            Texto::EjemploAhorcadoInterfaz => "Interface utilisateur",
            Texto::EjemploAhorcadoInterfazNotas => "Commencer par le terminal pour aller vite. Laisser la porte ouverte à une interface graphique plus tard.",
            Texto::EjemploAhorcadoDibujo => "Dessin du pendu",
            Texto::EjemploAhorcadoDibujoNotas => "Sept états en art ASCII, un par erreur. Stocker sous forme de constantes texte.",
            Texto::EjemploAhorcadoEntrada => "Lire la lettre du joueur",
            Texto::EjemploAhorcadoEntradaNotas => "Rejeter toute entrée qui n'est pas une seule lettre et redemander sans pénalité.",
            Texto::EjemploAhorcadoGrafica => "Version graphique plus tard ?",
            Texto::EjemploAhorcadoGraficaNotas => "Tentant mais rallongerait trop le projet. Décision : terminal d'abord.",
            Texto::EjemploAhorcadoPalabras => "Banque de mots",
            Texto::EjemploAhorcadoPalabrasNotas => "Au moins 100 mots, sans noms propres.",
            Texto::EjemploAhorcadoOrigen => "D'où viennent les mots ?",
            Texto::EjemploAhorcadoOrigenNotas => "Options : intégrés au code ou dans un fichier texte modifiable. Préférence pour le fichier.",
            Texto::EjemploAhorcadoDificultad => "Niveaux de difficulté",
            Texto::EjemploAhorcadoDificultadNotas => "Grouper par longueur : facile jusqu'à 5 lettres, moyen jusqu'à 8, difficile au-delà.",
            Texto::EjemploAhorcadoEstadisticas => "Statistiques",
            Texto::EjemploAhorcadoEstadisticasNotas => "Parties gagnées et perdues, série actuelle. Sauvegarder dans un fichier.",
            Texto::EjemploAhorcadoPruebas => "Tests",
            Texto::EjemploAhorcadoPruebasNotas => "Tester la logique : succès, échec, doublon, victoire et défaite.",
            Texto::EjemploAhorcadoRelacionLogica => "Testable uniquement si la logique est indépendante de l'affichage",
            Texto::EjemploAhorcadoRelacionDibujos => "Le nombre de dessins dépend du nombre d'erreurs autorisées",
            Texto::EjemploAhorcadoRelacionDificultad => "Le tri par difficulté est plus simple avec un fichier",
            Texto::EjemploNegocioVision => "Je cuisine bien et veux vendre des plats faits maison livrés. Pas de local ni de dette : commencer petit depuis ma cuisine et valider la demande.",
            Texto::EjemploNegocioMetas => "Vendre 30 repas par semaine en 3 mois, rentabiliser mon temps. Investissement initial sous 1 500 €.",
            Texto::EjemploNegocioContexto => "Personnes actives mangeant chez elles : jeunes couples et familles du quartier. Livraison dans un rayon de 3 km.",
            Texto::EjemploNegocioRaizTitulo => "Plats maison livrés à domicile",
            Texto::EjemploNegocioRaizNotas => "Plats préparés maison et de saison, livrés prêts à réchauffer.",
            Texto::EjemploNegocioProducto => "Produit",
            Texto::EjemploNegocioProductoNotas => "Peu de plats, bien préparés et supportant bien le transport et le réchauffage.",
            Texto::EjemploNegocioCarta => "Menu hebdomadaire de 5 plats",
            Texto::EjemploNegocioCartaNotas => "Ragoûts et plats mijotés : ce qu'on cuisine le moins en semaine et qui voyage le mieux.",
            Texto::EjemploNegocioRaciones => "Portion individuelle ou familiale ?",
            Texto::EjemploNegocioRacionesNotas => "L'individuelle est plus facile à répartir ; la familiale augmente le panier moyen. Tester les deux.",
            Texto::EjemploNegocioEnvases => "Emballages",
            Texto::EjemploNegocioEnvasesNotas => "Micro-ondables et recyclables. C'est la première impression du client.",
            Texto::EjemploNegocioLegal => "Permis et conformité",
            Texto::EjemploNegocioLegalNotas => "Ce qui peut bloquer tout le projet. À régler avant toute dépense matérielle.",
            Texto::EjemploNegocioCocinaPropia => "Puis-je vendre depuis ma cuisine ?",
            Texto::EjemploNegocioCocinaPropiaNotas => "Consulter les normes sanitaires. Si impossible, louer un laboratoire partagé à l'heure.",
            Texto::EjemploNegocioManipulador => "Formation hygiène alimentaire",
            Texto::EjemploNegocioManipuladorNotas => "Formation courte et peu coûteuse. Indispensable immédiatement.",
            Texto::EjemploNegocioAutonomo => "Statut auto-entrepreneur",
            Texto::EjemploNegocioAutonomoNotas => "Cotisations réduites la première année. S'enregistrer dès le début des ventes.",
            Texto::EjemploNegocioFinanzas => "Finances et coûts",
            Texto::EjemploNegocioFinanzasNotas => "Si la rentabilité n'est pas là sur le papier, elle ne sera pas dans la réalité.",
            Texto::EjemploNegocioCosteRacion => "Coût par portion",
            Texto::EjemploNegocioCosteRacionNotas => "Ingrédients (2,50 €) + emballage (0,40 €) + énergie (0,30 €) = ~3,20 €.",
            Texto::EjemploNegocioPrecioVenta => "À quel prix vendre ?",
            Texto::EjemploNegocioPrecioVentaNotas => "Objectif : 7,50 € individuel / 18 € familial. Marge brute d'environ 55 %.",
            Texto::EjemploNegocioInversionInicial => "Investissement initial",
            Texto::EjemploNegocioInversionInicialNotas => "Marmites (200 €), machine sous vide (150 €), emballages (100 €), flyers (80 €), certificat (50 €). Total < 600 €.",
            Texto::EjemploNegocioClientes => "Acquisition clients",
            Texto::EjemploNegocioClientesNotas => "Commencer localement et à moindre coût avant la publicité payante.",
            Texto::EjemploNegocioCanalClientes => "Bouche-à-oreille et groupe WhatsApp du quartier",
            Texto::EjemploNegocioCanalClientesNotas => "10 premiers clients : voisins testant gratuitement pour recommander.",
            Texto::EjemploNegocioPedidos => "Comment passer commande ?",
            Texto::EjemploNegocioPedidosNotas => "Par WhatsApp avant dimanche 20h. Cuisiner lundi, livrer mardi et mercredi.",
            Texto::EjemploNegocioPlataformas => "Plateformes de livraison (Glovo/Uber) ?",
            Texto::EjemploNegocioPlataformasNotas => "Écarté : commission de 30-35 % trop élevée. Livraison propre à pied/vélo.",
            Texto::EjemploNegocioOperaciones => "Préparation et livraison",
            Texto::EjemploNegocioOperacionesNotas => "Lundi après-midi : courses et cuisine. Mardi midi : livraisons.",
            Texto::EjemploNegocioRelacionCocinaCoste => "La location d'un atelier modifie entièrement le coût par portion",
            Texto::EjemploNegocioRelacionRacionPrecio => "La taille de la portion détermine le prix de vente acceptable",
            Texto::EjemploNegocioRelacionPrecioCoste => "Le prix doit découler des coûts réels et non de la concurrence",
            Texto::EjemploNegocioRelacionPlataformaMargen => "La commission absorberait la totalité de la marge calculée",
            Texto::EjemploNegocioRelacionPedidosCanal => "Le canal de commande doit être celui que les voisins utilisent déjà",

            Texto::TemaOscuro => "🌙 Thème Sombre",
            Texto::TemaClaro => "☀️ Thème Clair",
            Texto::TemaAltoContraste => "👁️ Contraste élevé",
            Texto::TituloDeLaVentana => "MMCelt v{} - Cartes mentales pour l'IA",
            Texto::VersionCompilado => "Compilé",
            Texto::VersionRama => "Branche",
            Texto::VersionArbolSucio => "AVERTISSEMENT : compilé avec des modifications non validées dans le dépôt ; cet exécutable ne correspond donc pas exactement au commit indiqué.",
            Texto::VersionEjecutable => "Exécutable",
            Texto::SufijoArchivoCorrecciones => "Corrections_IA",
            Texto::TeclaTabulador => "Tab",
            Texto::TeclaIntro => "Entrée",
            Texto::ProyectoSinNombreDeCarpeta => "Projet MMCelt",
            Texto::FormatoAlSerializarProyecto => "lors de la sérialisation du projet",
            Texto::FormatoAlInterpretarMapa => "lors de la lecture de la carte mentale",
            Texto::FormatoAlSerializarRecuperacion => "lors de la sérialisation de la copie de récupération",
            Texto::FormatoAlLeerRecuperacion => "lors de la lecture de la copie de récupération",
            Texto::FormatoAlLeerConfiguracionAgentes => "lors de la lecture de la configuration des agents",
            Texto::FormatoAlGuardarConfiguracionAgentes => "lors de l'enregistrement de la configuration des agents",
            Texto::FormatoAlSerializarPreferencias => "lors de la sérialisation des préférences",
            Texto::FormatoAlLeerIdentidadProyecto => "lors de la lecture de l'identité du projet",
            Texto::FormatoAlGuardarIdentidadProyecto => "lors de l'enregistrement de l'identité du projet",
            Texto::FormatoAlInterpretarCambioExterno => "lors du chargement d'une modification externe de la carte",
            Texto::FormatoAlLeerConfiguracionDelAgente => "lors de la lecture de la configuration de l'agent «{}»",
            Texto::FormatoAlGenerarConfiguracionDelAgente => "lors de la génération de la configuration de l'agent",
            Texto::FormatoAlSerializarExpedienteSesion => "lors de la sérialisation du dossier de session",
            Texto::FormatoAlSerializarEstadoSesion => "lors de la sérialisation de l'état de la session",
            Texto::FormatoAlValidarExpedienteSesion => "lors de la validation du dossier de session",
            Texto::FormatoAlPrepararDatosDeNodo => "lors de la préparation des données d'un nœud pour l'exporter",
            Texto::FormatoAlPrepararDatosDeProyecto => "lors de la préparation des données du projet pour l'exporter",
            Texto::FormatoAlLeerReciboDevolucion => "lors de la lecture du reçu de retour «{}»",
            Texto::ContextoAbrirProyectoIa => "ouvrir le projet et les instructions pour l'IA",
            Texto::RecuperacionDelArchivo => "du {fecha} à {hora}, de «{nombre}»",
            Texto::RecuperacionSinArchivo => "du {fecha} à {hora}, d'une carte jamais enregistrée",
            Texto::AyudaAutoguardadoDesactivado => "La sauvegarde automatique est désactivée ; activez-la pour garder une copie en cas de fermeture imprévue.",
            Texto::EtiquetaEjemploNucleo => "noyau",
            Texto::EtiquetaEjemploDatos => "données",
            Texto::EtiquetaEjemploCalidad => "qualité",
            Texto::EtiquetaEjemploProducto => "produit",
            Texto::EtiquetaEjemploFinanzas => "finances",
            Texto::EtiquetaEjemploOperaciones => "opérations",
            Texto::NodoDesconocido => "inconnu",
            Texto::NodoNinguno => "aucun",
            Texto::RevisionSinMarcar => "⚪ Non marqué",
            Texto::RevisionGeneradaPorIa => "🤖 Généré par l'IA",
            Texto::RevisionPendiente => "⏳ En attente de révision",
            Texto::RevisionAprobadaPorHumano => "🛡️ Approuvé par l'humain",
            Texto::RevisionRequiereCorreccion => "⚠️ Correction requise",
            Texto::DisposicionArbolBalanceado => "Arbre équilibré (G/D)",
            Texto::DisposicionRadial => "Radial / Circulaire",
            Texto::DisposicionLibre => "Position libre manuelle",
            Texto::EstadoNodoIdea => "💡 Idée",
            Texto::EstadoNodoInvestigando => "🔍 En étude",
            Texto::EstadoNodoEnProgreso => "⏳ En cours",
            Texto::EstadoNodoDudaBloqueo => "❓ Blocage / Question",
            Texto::EstadoNodoCompletado => "✅ Terminé",
            Texto::EstadoNodoDescartado => "⛔ Écarté",
            Texto::PrioridadNodoBaja => "🔽 Basse",
            Texto::PrioridadNodoMedia => "🔷 Moyenne",
            Texto::PrioridadNodoAlta => "⚡ Haute",
            Texto::PrioridadNodoCritica => "🔥 Critique",
            Texto::RolNodoIdeaCentral => "🎯 Idée centrale",
            Texto::RolNodoPilarEstrategico => "🏛️ Pilier stratégique",
            Texto::RolNodoSubtema => "📌 Sous-thème / Module",
            Texto::RolNodoHipotesisDuda => "❓ Hypothèse / Question",
            Texto::RolNodoAccionTarea => "⚡ Tâche / Action",
            Texto::RolNodoRecursoHerramienta => "🔧 Ressource / Outil",
            Texto::RelacionDependencia => "Dépendance (requiert)",
            Texto::RelacionInspiradoPor => "Inspiré par",
            Texto::RelacionBloquea => "Bloque",
            Texto::RelacionAlternativaA => "Alternative à",
            Texto::RelacionSinergia => "Synergie avec",
            Texto::IaEnvioEsperaAlAgente => "🔒 Un agent travaille sur cette carte : aucune autre tâche ne peut lui être envoyée avant qu'il ait terminé",
            Texto::AvisoEncargoEnLaConsolaAbierta => "📤 La tâche est arrivée à la console de l'agent, qui était encore ouverte et l'attendait",
            Texto::AvisoEncargoEnLaColaDeCodex => "📤 La tâche est dans la file de la conversation ouverte de Codex : il la prendra à la fin de son tour",
            Texto::AvisoConversacionReanudada => "📤 La console de l'agent était fermée : une autre a été ouverte, qui poursuit la même conversation",
            Texto::ConsolaNoSeAbrioElAgente => "⚠ Impossible d'ouvrir l'agent « {} » : {}. Appuyez sur Entrée pour fermer cette fenêtre.",
            Texto::ContratoEsperarElSiguienteEncargo => "\n## Tâches suivantes\n\nÀ la fin de chaque tâche, laisse cette commande en arrière-plan (dans Claude Code, avec l'outil Bash et `run_in_background` ; jamais au premier plan, car elle bloquerait ta console) :\n\n`{}`\n\nQuand elle se termine, elle affiche le chemin d'une nouvelle tâche de la personne : lis-la et traite-la comme celle-ci, puis, une fois fini, relance la commande en arrière-plan. Dans PowerShell, ajoute `& ` devant la commande et `| ForEach-Object { $_ }` à la fin : sans ce tube, PowerShell n’attend pas la fin de la commande, et l’attente se ferme sans rien recevoir.\n",
            Texto::ContratoAnotarElHiloDeCodex => "\n## Tâches suivantes\n\nAvant de commencer, exécute une fois cette commande pour que MMCelt puisse t'envoyer les tâches suivantes dans cette même conversation (dans PowerShell, ajoute `& ` devant) :\n\n`{}`\n",
            Texto::ModalPermitirHerramientasSinPreguntar => "Permettre à l'agent d'utiliser les outils de MMCelt sans demander",
            Texto::ModalPermitirHerramientasSinPreguntarAyuda => "À la connexion, Codex approuvera les outils de MMCelt et fera confiance au dossier de travail, et Claude Code les autorisera dans les paramètres locaux de ce dossier. C'est un seul réglage pour tous les agents : quand vous le changez, MMCelt l'applique aussitôt aux agents déjà connectés à ce dossier. La décocher retire l'approbation écrite par MMCelt ; la confiance de Codex dans le dossier reste et se retire à la main dans son config.toml.",
            Texto::SesionAgenteClaudeCodePreguntaPorLaCarpeta => "Claude Code demandera une fois si vous faites confiance à ce dossier : répondez oui.",

        }
    }

    /// La version en aleman.
    fn aleman(self) -> &'static str {
        match self {
            Texto::MenuArchivo => "📁 Datei",
            Texto::ArchivoNuevoMapa => "📄 Neue Mindmap",
            Texto::ArchivoEjemplos => "📚 Beispiele (vollständige Maps)",
            Texto::ArchivoPlantillas => "✨ Architekturvorlagen",
            Texto::ArchivoEscanearCarpeta => "🔍 Code-Ordner scannen...",
            Texto::ArchivoEscanearCarpetaAyuda => "Erstellt automatisch eine Map aus einem vorhandenen Code-Ordner auf Ihrem Datenträger",
            Texto::ArchivoAbrirMapa => "📂 Map öffnen (.mmcelt / .json)...",
            Texto::ArchivoGuardar => "💾 Speichern",
            Texto::ArchivoGuardarComo => "💾 Speichern unter...",
            Texto::MenuEdicion => "✏️ Bearbeiten",
            Texto::EdicionDeshacer => "↩️ Rückgängig",
            Texto::EdicionRehacer => "↪️ Wiederholen",
            Texto::PanelBuscarNodo => "🔍 Nach Titel oder Schlagwort suchen",
            Texto::PanelBusquedaSinResultados => "Kein Knoten stimmt überein",
            Texto::PanelFiltroTodosLosEstados => "Alle Status",
            Texto::PanelFiltroTodasLasPrioridades => "Alle Prioritäten",
            Texto::VerAutoguardado => "💾 Automatisches Speichern",
            Texto::AutoguardadoDesactivado => "Aus",
            Texto::AutoguardadoCadaMinuto => "Jede Minute",
            Texto::AutoguardadoCadaNMinutos => "Alle {} Minuten",
            Texto::EdicionAnadirHijo => "➕ Kindknoten hinzufügen",
            Texto::EdicionAnadirHermano => "➕ Geschwisterknoten hinzufügen",
            Texto::EdicionEliminarNodo => "🗑️ Ausgewählten Knoten löschen",
            Texto::EdicionCrearConexionCruzada => "🔗 Querverbindung / Abhängigkeit erstellen...",
            Texto::AvisoProyectoNuevo => "Neues Projekt erstellt.",
            Texto::AvisoSeleccionaNodoDeOrigen => "Wählen Sie zuerst einen Ausgangsknoten aus",
            Texto::AvisoMapaImportado => "Map importiert.",
            Texto::AvisoCopiaDelAnterior => "Die vorherige Map wurde als Wiederherstellungskopie gespeichert.",
            Texto::AvisoSinCopiaDelAnterior => "Kopie der vorherigen Map konnte nicht gespeichert werden.",
            Texto::AvisoRelacionAnadida => "Querverbindung hinzugefügt",
            Texto::AvisoRelacionNoCreada => "Verbindung konnte nicht erstellt werden: Überprüfen Sie, ob der Zielknoten noch auf der Map vorhanden ist",
            Texto::EjemploAhorcado => "🎮 Videospiel: Galgenmännchen",
            Texto::EjemploAhorcadoAyuda => "Kleines Programmierprojekt: Logik, Oberfläche, Daten und Tests mit offenen Fragen",
            Texto::EjemploNegocio => "🍲 Essenslieferdienst",
            Texto::EjemploNegocioAyuda => "Nicht-technisches Beispiel: Produkt, Genehmigungen, Kosten und Kunden, mit verworfenen Entscheidungen",
            Texto::AvisoEjemploTecnicoCargado => "Beispiel geladen. Beachten Sie die Notizen und als Frage markierten Knoten.",
            Texto::AvisoEjemploNegocioCargado => "Beispiel geladen. MMCelt eignet sich für Unternehmen genauso wie für Software.",
            Texto::PlantillaArquitecturaLimpia => "🏛️ Clean Architecture (Hexagonal)",
            Texto::PlantillaFullstack => "🌐 Fullstack Web App (vollständige Webanwendung)",
            Texto::AvisoPlantillaArquitecturaCargada => "Vorlage Saubere Architektur geladen.",
            Texto::AvisoPlantillaFullstackCargada => "Fullstack-Vorlage geladen.",
            Texto::AvisoRepositorioMapeado => "Repository {} erfolgreich gemappt.",
            Texto::AvisoRepositorioMapeadoConOmisiones => "Repository {} gemappt; {n} Ordner oder Dateien konnten nicht gelesen werden und fehlen in der Map.",
            Texto::AvisoArchivoAbierto => "{} geöffnet.",
            Texto::AvisoNodosReorganizados => "Knoten neu angeordnet",
            Texto::AvisoReorganizarNoAplica => "In der manuellen Freipositionierung werden die Positionen von Hand festgelegt: Ändern Sie den Layoutmodus, damit das Programm sie anordnet",
            Texto::AvisoEligeUnDestino => "Wählen Sie zuerst den Zielknoten aus",
            Texto::AvisoSeleccionaUnNodo => "Wählen Sie zuerst einen Knoten aus",
            Texto::AvisoArrastreEnModoAutomatico => "Automatisches Layout aktiv: Wechseln Sie zu Freie manuelle Position, um Knoten von Hand zu platzieren",
            Texto::BotonCancelar => "Abbrechen",
            Texto::BotonCerrar => "Schließen",
            Texto::BotonEntendido => "Verstanden",
            Texto::SesionAgenteTitulo => "An einen Agenten senden",
            Texto::SesionAgenteContrato => "MMCelt-Vertrag (geschützt)",
            Texto::SesionAgenteReglas => "Gemeinsame Projektregeln",
            Texto::SesionAgenteContexto => "Mindmap-Kontext (erzeugt)",
            Texto::SesionAgenteEncargo => "Auftrag dieser Sitzung",
            Texto::SesionAgenteFuentes => "Erkannte native Anweisungen (nicht automatisch eingefügt)",
            Texto::SesionAgenteGuardarReglas => "Als gemeinsame Regeln speichern",
            Texto::SesionAgenteIniciar => "In Konsole starten",
            Texto::SesionAgenteEjecutable => "Diese ausführbare Datei wird geöffnet",
            Texto::SesionAgenteSoloMcpAviso => "Nur MCP: MMCelt bereitet die Dateien vor und überwacht die Mindmap, öffnet aber keine Konsole.",
            Texto::SesionAgenteEncargoVacioAviso => {
                "Der Auftrag ist leer. Um an einen Agenten zu senden, legen Sie zuerst die auszuführende Aufgabe fest."
            }
            Texto::SesionAgenteBotonConfigurarEncargo => "Auftrag konfigurieren...",
            Texto::SesionAgentePrepararMcp => "Für MCP vorbereiten",
            Texto::SesionAgentePreparando => "Mindmap und Sitzungsdateien werden vorbereitet…",
            Texto::MenuInteligenciaArtificial => "🤖 Künstliche Intelligenz",
            Texto::MenuVerYDiseno => "🎨 Ansicht und Layout",
            Texto::MenuAyuda => "❓ Hilfe",
            Texto::BarraCerrarAyudaDetallada => "📖 Hilfe schließen",
            Texto::BarraAbrirAyudaDetallada => "📖 Ausführliche Hilfe",
            Texto::BarraSinGuardar => "📄 [Nicht gespeichert]",
            Texto::BarraMapaSinNombre => "Karte",
            Texto::GalletaGuiaRapida => "🍪 Kurzanleitung:",
            Texto::GalletaMasInfo => "+info",
            Texto::GalletaMasInfoAyuda => "Rechtes Seitenpanel mit allen detaillierten Informationen, Optionen und Schritten öffnen",
            Texto::GalletaOcultarAyuda => "Hilfe-Hinweise ausblenden (im Hilfe-Menü wieder aktivierbar)",
            Texto::ArchivoExportarMarkdown => "🤖 Markdown für die KI exportieren (.md)",
            Texto::ArchivoExportarOpml => "🧭 Nach OPML exportieren (.opml)...",
            Texto::ArchivoImportarOpml => "🧭 Aus OPML importieren (.opml)...",
            Texto::ModalOpmlEsquemaOpml => "OPML-Gliederung (*.opml)",
            Texto::AvisoOpmlExportado => "Exportiert nach {}.",
            Texto::AvisoOpmlImportado => "{} importiert.",
            Texto::AvisoOpmlImportadoSinMetadatos => {
                "{} importiert. Die Datei enthielt keine MMCelt-Metadaten: Es wurden Standardwerte zugewiesen."
            }
            Texto::AvisoOpmlNoSePudoInterpretar => "Die Datei konnte nicht als OPML interpretiert werden.",
            Texto::ContextoExportarOpml => "nach OPML exportieren",
            Texto::ContextoImportarOpml => "aus OPML importieren",
            Texto::ArchivoExportarFreemind => "🧭 Nach FreeMind exportieren (.mm)...",
            Texto::ArchivoImportarFreemind => "🧭 Aus FreeMind importieren (.mm)...",
            Texto::ModalFreemindEsquemaMm => "FreeMind-Map (*.mm)",
            Texto::AvisoFreemindExportado => "Exportiert nach {}.",
            Texto::AvisoFreemindImportado => "{} importiert.",
            Texto::AvisoFreemindImportadoSinMetadatos => {
                "{} importiert. Die Datei enthielt keine MMCelt-Metadaten: Es wurden Standardwerte zugewiesen."
            }
            Texto::AvisoFreemindNoSePudoInterpretar => "Die Datei konnte nicht als FreeMind (.mm) interpretiert werden.",
            Texto::ContextoExportarFreemind => "nach FreeMind exportieren",
            Texto::ContextoImportarFreemind => "aus FreeMind importieren",
            Texto::ArchivoDialogoSeleccionarCarpeta => "Code-Ordner zum Abbilden auswählen",
            Texto::EjemplosEncabezado => "Beispiel-Maps mit echten Notizen und offenen Fragen:",
            Texto::EdicionEditarTextoDelNodo => "✏️ Knotentext bearbeiten",
            Texto::TeclaSuprimir => "Entf",
            Texto::TeclaEspacio => "Leertaste",
            Texto::TeclaInicio => "Pos1",
            Texto::TeclaInsertar => "Einfg",
            Texto::BarraVersionNuevaDisponible => "⬆ Neue Version verfügbar:",
            Texto::VerComprobarVersionNueva => "Beim Start nach einer neuen Version suchen",
            Texto::SueltaHacerHijo => "➕ Zum Kind machen",
            Texto::SueltaConectar => "🔗 Mit Verknüpfung verbinden",
            Texto::SueltaMoverSinTapar => "➡ Hierher verschieben, ohne zu verdecken",
            Texto::SueltaCancelar => "↩ Abbrechen",
            Texto::SueltaHacerHermano => "↔ Zum Geschwister machen",
            Texto::SueltaNoSePuedeConectar => "Nicht nötig: Sie sind bereits durch die Hierarchie oder eine andere Verbindung verknüpft.",
            Texto::SueltaNoSePuedeHacerHijo => "Nicht möglich: Es ist die Wurzel, hängt bereits an diesem Knoten oder es entstünde eine Schleife.",
            Texto::SueltaNoSePuedeHacerHermano => "Nicht möglich: Der Knoten darunter ist die Wurzel, sie sind bereits Geschwister oder es entstünde eine Schleife.",
            Texto::SueltaNoSePuedeMover => "Verschieben nicht möglich: Die beiden Knoten sind keine Geschwister mehr, oder einer von ihnen ist nicht mehr in der Mindmap.",
            Texto::MenuContextualTitulo => "Knotenaktionen",
            Texto::IconoTieneNotas => "📝 Enthält Notizen: auswählen, um sie im Inspektor zu lesen",
            Texto::IaConectarConMisIas => "🔌 MMCelt mit meinen KIs verbinden...",
            Texto::IaConectarConMisIasAyuda => "Erkennt installierte Konsolen-Agenten (Claude Code, Codex CLI, Antigravity CLI (agy)) und verbindet sie mit einem Klick mit MMCelt",
            Texto::IaMenuEnviarA => "📤 Senden an...",
            Texto::IaMenuEnviarAAyuda => "Speichert die Mindmap, exportiert das KI-Dokument und aktiviert die automatische Verfolgung",
            Texto::IaSinAgentesDetectados => "Keine installierten Agenten erkannt.",
            Texto::IaDetenerSeguimiento => "⏹ Verfolgung beenden",
            Texto::IaVigilandoCambios => "🟢 KI-Änderungen werden überwacht",
            Texto::BloqueoAgenteTrabajando => "🔒 Ein Agent arbeitet an dieser Karte: Sie kann erst bearbeitet werden, wenn er fertig ist",
            Texto::BloqueoRecuperarControl => "Kontrolle zurückholen",
            Texto::AvisoBloqueoEdicionRechazada => "Die Karte ist gesperrt, solange der Agent arbeitet: Die Änderung wurde nicht übernommen",
            Texto::AvisoBloqueoCierreEnEspera => "MMCelt lässt sich schließen, sobald der Agent seine Karte abliefert oder Sie die Kontrolle zurückholen",
            Texto::AvisoIaNodosDemasiadoHondos => "{} Knoten lagen unterhalb der maximalen Tiefe und wurden nicht importiert",
            Texto::AvisoIaConexionSinExtremo => "Die Verbindung mit „{}“ wurde nicht angelegt: Kein Knoten trägt diesen Titel",
            Texto::AvisoIaConexionAmbigua => "Die Verbindung mit „{}“ wurde nicht angelegt: Mehrere Knoten tragen diesen Titel",
            Texto::AvisoIaRelacionDesconocida => "Der Beziehungstyp „{}“ ist unbekannt; es wurde „{}“ verwendet",
            Texto::AvisoMapaDelAgenteNoValido => "Der Agent hat eine Karte hinterlassen, die sich nicht öffnen lässt; die vorherige bleibt. Details stehen im Fehlerprotokoll",
            Texto::AvisoImportacionVariasRaices => "Das Dokument hatte {} Wurzeln: Alle hängen jetzt an einer neuen Wurzel mit dem Titel des Dokuments",
            Texto::ContextoImportarOpmlVariasRaicesAlTope => "aus OPML importieren: Beim Zusammenführen der Wurzeln des Dokuments unter einer neuen Wurzel überschreitet ein Zweig die Ebenengrenze",
            Texto::ContextoImportarFreemindVariasRaicesAlTope => "aus FreeMind importieren: Beim Zusammenführen der Wurzeln des Dokuments unter einer neuen Wurzel überschreitet ein Zweig die Ebenengrenze",
            Texto::AvisoIaYMas => "weitere Hinweise: {}",
            Texto::MdAlcanceSoloElMapa => "Arbeiten Sie nur an der Mindmap: Schreiben Sie keinen Code, erstellen oder ändern Sie keine Projektdateien und geben Sie das Ergebnis mit den MCP-Werkzeugen von MMCelt in die Mindmap zurück.\n",
            Texto::MdSinCorrecciones => "In der Mindmap sind keine Korrekturen und keine freigegebenen Zweige vermerkt.\n\n",
            Texto::MdSinDudas => "In der Mindmap sind keine Zweifel, Hypothesen oder Blockaden vermerkt.\n\n",
            Texto::ContratoAlcance => "Umfang: Tun Sie, was der Auftrag verlangt, und nichts darüber hinaus. Betrifft der Auftrag nur die Mindmap, schreiben Sie keinen Code und ändern Sie keine Projektdateien.\n\n",
            Texto::ContratoIdioma => "Sprache: Antworten Sie der Person auf Deutsch und schreiben Sie auf Deutsch, was Sie der Mindmap hinzufügen (Titel, Notizen und Fortschritte). Werkzeugnamen, JSON-Schlüssel und kanonische Werte bleiben unverändert und unübersetzt.\n\n",
            Texto::ContratoValoresCanonicos => "Kanonische Werte, die wörtlich zu senden sind:\n",
            Texto::PromptCabeceraContrato => "# MMCELT-VERTRAG\n\n",
            Texto::PromptPrecedencia => "Vorrang: menschliche Korrekturen > MMCelt-Vertrag > Auftrag > Projektregeln.\n\n",
            Texto::PromptCabeceraReglas => "\n# GEMEINSAME PROJEKTREGELN\n\n",
            Texto::PromptCabeceraContexto => "\n# KONTEXT DER MINDMAP\n\n",
            Texto::PromptCabeceraEncargo => "\n# AUFTRAG DIESER SITZUNG\n\n",
            Texto::PromptCabeceraFuenteNativa => "\n\n## AKZEPTIERTE NATIVE QUELLE: ",
            Texto::PlantillaEncargoOpcionD => "Option D: Die Anwendung aus der Mindmap programmieren",
            Texto::MdOpcionDProgramar => "### Option D: Die Anwendung aus der Mindmap programmieren\n",
            Texto::MdProgramarAPartirDelMapa => "Ich möchte die Anwendung programmieren, die meine MMCelt-Mindmap „{}“ beschreibt. Schreiben Sie den Code nur in den Unterordner „{}“ neben der Mindmap-Datei und ändern Sie außerhalb davon nichts außer der Mindmap.\nBevor Sie Code schreiben:\n1. Lesen Sie die ganze Mindmap mit den MCP-Werkzeugen von MMCelt und fragen Sie mich nicht, was sie bereits sagt.\n2. Fragen Sie mich, was ich brauche, eine Frage nach der anderen und jede mit der Option, die Sie empfehlen: wo sie genutzt wird (Computer, Handy, Browser oder mehrere: Windows, Linux, Web, Android); wie man sie bekommt (wird installiert, startet ohne Installation oder ist eine Webseite); ob sie ohne Verbindung funktionieren muss; welche Daten sie speichert (keine, auf dem Gerät oder über Konten geteilt); wer sie pflegen wird (ob ich programmieren kann oder nicht); und welche Grenzen gelten (nur kostenlos, Lizenzen, keine kostenpflichtigen Dienste).\n3. Fragen Sie mich nicht nach der Technik: Schlagen Sie selbst Sprache und Framework vor, mit Vor- und Nachteilen und einer Alternative, und warten Sie, bis ich zustimme oder eine andere wünsche.\n4. Legen Sie mir den Plan Schritt für Schritt vor, halten Sie jede Entscheidung mit den MCP-Werkzeugen in der Mindmap fest und fragen Sie mich, bevor Sie etwas installieren.\n5. Betrachten Sie nichts als fertig, ohne seine Tests auszuführen; erklären Sie mir am Ende, wie man das Programm startet.\n",
            Texto::VerVisionPasoAPaso => "Schritt-für-Schritt-Ansicht",
            Texto::BarraVisionPasoAPasoActiva => "Schritt-für-Schritt-Ansicht: Klicken Sie auf eine Karte, um die Mindmap zu durchlaufen; Esc oder ein Klick auf den Hintergrund hebt den Fokus auf.",
            Texto::AvisoAgenteTermino => "✅ Der Agent ist fertig: Die Karte kann wieder bearbeitet werden",
            Texto::HistorialEncargosTitulo => "Auftragsverlauf\n\nMMCelt fügt hier bei jedem an einen Agenten gesendeten Auftrag einen Eintrag hinzu und eine Zeile, wenn der Agent ihn als erledigt meldet. Der Text jedes Auftrags steht eingerückt unter seinem Eintrag.\n",
            Texto::HistorialEncargoEnviado => "\nAm {} wurde ein Auftrag an {} zur Mindmap „{}“ gesendet. Status des Versands: {}.\nText des Auftrags:\n{}\n",
            Texto::HistorialEncargoTerminado => "\n{}: {} hat den Auftrag zur Mindmap „{}“ abgeschlossen.\n",
            Texto::HistorialEstadoPreparado => "vorbereitet, ohne geöffnete Konsole",
            Texto::HistorialEstadoIniciado => "Konsole geöffnet",
            Texto::HistorialEstadoFallido => "Konsole konnte nicht geöffnet werden",
            Texto::HistorialEstadoTerminado => "abgeschlossen",
            Texto::CarpetaTrabajoConAgentes => "Arbeit mit Agenten",
            Texto::NombreDelLeemeDeLaCarpeta => "LIESMICH.txt",
            Texto::NombreDelHistorialDeEncargos => "Auftragsverlauf.txt",
            Texto::CarpetaDeLosEnvios => "Gesendete Aufträge",
            Texto::CarpetaDeLasCopiasDeSeguridad => "Sicherungskopien",
            Texto::NombreDelEncargoDelEnvio => "Auftrag.txt",
            Texto::NombreDeLasInstruccionesDelEnvio => {
                "Vollständige Anweisungen für den Agenten.md"
            }
            Texto::NombreDeLosDatosDelEnvio => "Versanddaten.json",
            Texto::LeemeDeLaCarpetaDeTrabajo => "Was im Arbeitsordner von MMCelt liegt\n\nMMCelt hat diesen Ordner angelegt, damit Sie die Arbeit mit KI-Agenten verfolgen, das Gesuchte finden und später weitermachen können. Diese Datei erklärt jeden Bestandteil des Arbeitsordners, also des Ordners, in dem dieser liegt.\n\nDie Mindmaps\n\nDie Dateien mit der Endung .mmcelt im Arbeitsordner sind Ihre Mindmaps. Sie sind Ihre Arbeit, und Sie öffnen sie mit MMCelt.\n\nDas Dokument für die KI\n\nNeben jeder Mindmap liegt ein Dokument mit demselben Namen und der Endung _AI.md; zum Beispiel gehört plan_AI.md zu plan.mmcelt. Es ist die Mindmap, aufgeschrieben für einen Agenten. MMCelt erzeugt es jedes Mal neu, wenn Sie die Mindmap an einen Agenten senden und wenn ein Agent die Mindmap speichert. Bearbeiten Sie es deshalb nicht von Hand: Ihre Änderungen gingen verloren.\n\nDer Auftragsverlauf\n\nDie Datei „{historial}“ in diesem Ordner listet der Reihe nach jeden Auftrag auf, den MMCelt an einen Agenten gesendet hat: Datum, Agent, Mindmap, Ausgang des Versands und Text des Auftrags. Sie vermerkt auch, wann der Agent fertig war.\n\nDie Daten im Verlauf und in den Namen der Versände und der Sicherungskopien stehen in der Ortszeit dieses Computers. Im Verlauf steht hinter jedem Datum außerdem in Klammern sein Abstand zu UTC; zum Beispiel 2026-12-15 16.19 (UTC+01:00).\n\nDie gesendeten Aufträge\n\nDer Ordner „{envios}“ enthält einen Ordner pro Versand. Sein Name nennt Datum und Uhrzeit, den Agenten und die Mindmap; zum Beispiel 2026-12-15 16.11 Codex CLI - plan. Darin liegen drei Dateien. „{encargo}“ ist der Auftrag so, wie Sie ihn geschrieben haben. „{instrucciones}“ enthält die vollständigen Anweisungen, die der Agent erhalten hat, mit dem Auftrag, den Projektregeln und der Mindmap. „{datos}“ enthält die technischen Daten des Versands, an denen MMCelt erkennt, wann der Agent fertig ist.\n\nDie Sicherungskopien\n\nDer Ordner „{copias}“ enthält Kopien der Mindmaps und ihrer Dokumente für die KI, angelegt kurz bevor ein Agent sie überschreibt. Es gibt einen Ordner pro Mindmap, und jede Kopie trägt Datum und Uhrzeit ihrer Erstellung im Namen; zum Beispiel plan 2026-12-15 16.11.05.mmcelt. Um eine Kopie wiederherzustellen, öffnen Sie sie mit MMCelt, etwa per Doppelklick, und speichern Sie sie unter dem Namen der Mindmap, oder kopieren Sie sie in den Arbeitsordner und geben Sie ihr anstelle des Originals den Namen der Mindmap.\n\nMMCelt behält die {copias_por_archivo} neuesten Kopien jeder Datei und löscht die älteren. Diese Zahl ändern Sie in der Einstellungsdatei von MMCelt, auf diesem Computer {preferencias}, mit dem Wert copias_de_seguridad_por_archivo.\n\nDer Ordner .mmcelt\n\nDer Ordner .mmcelt im Arbeitsordner gehört MMCelt intern: Er enthält die Identität des Projekts, seine Einstellungen und die Unterhaltungen mit den Agenten. Bearbeiten oder löschen Sie ihn nicht; sonst verlieren MMCelt und die Agenten den Faden der Arbeit.\n\nWas Sie löschen können\n\nBedenkenlos löschen können Sie Sicherungskopien, die Sie nicht mehr brauchen, die Ordner von Versänden, deren Agent fertig ist, den Verlauf, den MMCelt neu beginnt, und diese Datei, die MMCelt bei Bedarf neu schreibt. Löschen Sie nicht die Mindmaps: Sie sind Ihre Arbeit.\n",
            Texto::IaImportarDesdeIa => "📥 Aus KI importieren (ChatGPT, Claude, Gemini)...",
            Texto::IaCopiarPromptMaestro => "📋 Master-Prompt für KI kopieren...",
            Texto::IaEnviarCorrecciones => "🛑 Korrekturen und Anweisungen an die KI senden...",
            Texto::IaPrevisualizarMarkdown => "👁️ KI-Markdown-Vorschau (.md)...",
            Texto::IaExportarArchivoMd => "💾 .md-Datei für KI exportieren...",
            Texto::AvisoMapaActualizadoPorIA => "Die Mindmap wurde automatisch mit den KI-Änderungen aktualisiert.",
            Texto::AvisoCambioExternoConCambiosLocales => "Die KI hat die Datei geändert, aber Sie haben ungespeicherte lokale Änderungen. Ihre Arbeit wurde beibehalten.",
            Texto::AvisoSeguimientoIniciado => "Automatische Verfolgung für diese Mindmap aktiviert.",
            Texto::AvisoSeguimientoDetenido => "Automatische Verfolgung beendet.",
            Texto::VerTamanoDeLaInterfaz => "Oberflächengröße:",
            Texto::VerEscalaCompacto => "Kompakt — mehr Inhalt auf dem Bildschirm",
            Texto::VerEscalaNormal => "Normal — native Systemgröße",
            Texto::VerEscalaComodo => "Komfortabel — große Bildschirme oder müde Augen",
            Texto::VerEscalaGrande => "Groß — 4K oder mittlere Entfernung",
            Texto::VerEscalaTelevisor => "Fernseher — Bildschirm aus der Ferne",
            Texto::VerReducirTamanoAyuda => "Oberflächengröße verringern (Strg -)",
            Texto::VerAumentarTamanoAyuda => "Oberflächengröße vergrößern (Strg +)",
            Texto::VerTamanoSeRecuerda => "Auch mit Strg + und Strg -. Wird beim Neustart beibehalten.",
            Texto::VerDisposicionEspacial => "Räumliche Anordnung:",
            Texto::VerCentrarVista => "🎯 Ansicht auf den zentralen Knoten zentrieren",
            Texto::VerReorganizarLosNodos => "🔄 Knoten neu anordnen",
            Texto::VerIdioma => "Sprache / Language:",
            Texto::VerTemaVisual => "Farbschema:",
            Texto::AyudaAcercaDe => "ℹ️ Über MMCelt (Version und Build)",
            Texto::AyudaAcercaDeAyuda => "Zeigt Version, Build-Datum und den Speicherort der laufenden ausführbaren Datei an",
            Texto::AyudaGalletasPrincipiantes => "🍪 Einsteiger-Hinweise",
            Texto::AyudaGuiasRapidas => "Kurzanleitungen (+info):",
            Texto::AyudaPrimerosPasos => "🏁 Erste Schritte und Navigation...",
            Texto::AyudaAtajosYCreacion => "⌨️ Schnellerstellung und Tastenkürzel...",
            Texto::AyudaVisionDelCreador => "🧭 Vision des Erstellers (für die KI)...",
            Texto::AyudaMapeoDeArchivos => "📁 Zuordnung von Codedateien (file_path)...",
            Texto::AyudaControlHumano => "🛑 Menschliche Kontrolle und Korrekturanweisungen...",
            Texto::AyudaExportarMarkdown => "🤖 Markdown-Export mit Meta-Prompting...",
            Texto::AyudaImportarDesdeIa => "📥 Bidirektionaler Import aus KI...",
            Texto::AyudaIntegracionesConIas => "KI-Integrationen:",
            Texto::AyudaServidorMcp => "🟣 MCP-Server und KI-Agenten...",
            Texto::AyudaClaudeCode => "🟣 Claude Code (Terminal-CLI)...",
            Texto::AyudaChatGpt => "🟢 Codex CLI und ChatGPT...",
            Texto::AyudaGemini => "🔵 Antigravity CLI (agy)...",
            Texto::AyudaVerTodosLosAtajos => "⌨️ Alle Tastenkürzel anzeigen...",

            Texto::ModalSeEncontroTrabajoSin => "🛟 Ungespeicherte Arbeit gefunden",
            Texto::ModalLaSesionAnteriorTermino => "Die vorherige Sitzung wurde beendet, ohne Änderungen zu speichern.",
            Texto::ModalHayUnaCopiaAutomatica => "Ein automatisches Backup ist verfügbar {descripcion}.",
            Texto::ModalContieneTitulomapaConTotalnodos => "Enthält „{titulo_mapa}“ mit {total_nodos} Knoten.",
            Texto::ModalRecuperarEseTrabajo => "🛟 Diese Arbeit wiederherstellen",
            Texto::ModalCargaLaCopiaAutomatica => "Lädt automatisches Backup und verwirft die Beispiel-Mindmap",
            Texto::ModalDescartarlaYEmpezarDe => "Verwerfen und von vorne beginnen",
            Texto::ModalBorraLaCopiaAutomatica => "Löscht automatisches Backup. Dieser Vorgang kann nicht rückgängig gemacht werden",
            Texto::ModalLaCopiaSeGuarda => "Das Backup wird im MMCelt-Datenordner gespeichert, nicht bei Ihren Dateien.",
            Texto::ModalAcercaDeMmcelt => "ℹ️ Über MMCelt",
            Texto::ModalMmcelt => "🧠 MMCelt",
            Texto::ModalMapasMentalesParaDirigir => "Mindmaps zur Steuerung von KI-Modellen",
            Texto::ModalVersion => "Version",
            Texto::ModalCompilado => "Erstellt",
            Texto::ModalRama => "Branch",
            Texto::ModalSeCompiloConCambios => "⚠️ Mit nicht committeten Änderungen erstellt: Diese Binärdatei entspricht nicht exakt dem Commit.",
            Texto::ModalEjecutableEnUso => "Aktive Programmdatei",
            Texto::ModalNoSePudoDeterminar => "(konnte nicht ermittelt werden)",
            Texto::ModalCopiarEstosDatos => "📋 Diese Angaben kopieren",
            Texto::ModalUtilParaIncluirlosAl => "Hilfreich beim Melden eines Fehlers",
            Texto::ModalTambienPuedesComprobarloSin => "Sie können dies auch im Terminal mit „mmcelt --version“ prüfen, ohne das Programm zu öffnen.",
            Texto::ModalDatosDeLaCompilacion => "Build-Informationen in die Zwischenablage kopiert",
            Texto::ModalImportarMapaMentalDesde => "📥 Mindmap aus KI importieren (ChatGPT, Claude, Gemini)",
            Texto::ModalPegaAContinuacionEl => "Fügen Sie nachfolgend den von einem KI-Modell erzeugten Text oder JSON-Block ein:",
            Texto::ModalMmceltInterpretaraAutomaticamenteLa => "MMCelt erkennt hierarchische Struktur, Notizen, Statuswerte, Prioritäten und Verbindungen automatisch.",
            Texto::ModalEstoSustituyeElMapa => "⚠️ Dies ersetzt die geöffnete Mindmap vollständig. Zuvor wird ein wiederherstellbares Backup gespeichert.",
            Texto::ModalPegaAquiElJson => "Fügen Sie hier das von der KI gelieferte JSON oder Schema ein...",
            Texto::ModalSustituirElMapaPor => "✨ Mindmap durch KI-Ausgabe ersetzen",
            Texto::ModalImportacionDesdeIa => "Import aus KI",
            Texto::ModalPegaAquiConCtrl => "Fügen Sie die Modellantwort hier mit Strg + V ein.",
            Texto::ModalInstruccionMaestraParaModelos => "📋 Master-Prompt für KI-Modelle",
            Texto::ModalUsaEstaInstruccionPara => "Nutzen Sie diesen Prompt, damit ChatGPT, Claude oder Gemini Gespräche oder Code in eine MMCelt-Mindmap umwandeln:",
            Texto::ModalCopiarPromptAlPortapapeles => "📋 Prompt in Zwischenablage kopieren",
            Texto::ModalPromptMaestroCopiadoAl => "Master-Prompt in die Zwischenablage kopiert",
            Texto::ModalVistaPreviaDelArchivo => "👁️ Vorschau der .md-Datei für KI",
            Texto::ModalEsteEsElDocumento => "Dies ist das prompt-optimierte strukturierte Dokument, das die KI erhält:",
            Texto::ModalCopiarTodoElMarkdown => "📋 Gesamtes Markdown kopieren",
            Texto::ModalMarkdownCopiadoAlPortapapeles => "Markdown in die Zwischenablage kopiert",
            Texto::ModalGuardarComoArchivoMd => "💾 Als .md-Datei speichern",
            Texto::ModalGuardadoEn => "Gespeichert unter {}",
            Texto::EstadoGuardandoElMapa => "Mindmap wird gespeichert…",
            Texto::EstadoAbriendoElMapa => "Mindmap wird geöffnet…",
            Texto::EstadoBuscandoAgentes => "Agenten werden gesucht…",
            Texto::EstadoPreparandoLaSesion => "Sitzung wird vorbereitet…",
            Texto::ModalExportarElMarkdownPara => "Markdown für KI exportieren",
            Texto::ModalDirectivasDeCorreccionY => "🛑 Korrekturanweisungen & Feedback für KI",
            Texto::ModalUsaEsteDocumentoPara => "Nutzen Sie dieses Dokument, um der KI das Projekt mit Ihren Korrekturen zu übergeben:",
            Texto::ModalResaltaAutomaticamenteLosNodos => "Hebt verworfene Knoten, Korrekturnotizen und freigegebene Entscheidungen automatisch hervor.",
            Texto::ModalCopiarDirectivasDeCorreccion => "📋 Korrekturanweisungen kopieren",
            Texto::ModalDirectivasDeCorreccionCopiadas => "Korrekturanweisungen in die Zwischenablage kopiert",
            Texto::ModalGuardarComoArchivo => "💾 Als Datei speichern",
            Texto::ModalGuardarLasDirectivasDe => "Korrekturanweisungen speichern",
            Texto::ModalVisionDelCreadorY => "🧭 Vision des Erstellers & Projektziele (Für KI)",
            Texto::ModalProyectoEInstruccionesIa => "🧭 Projekt und Anweisungen für die KI",
            Texto::PestanaProyectoIaProyecto => "Projekt",
            Texto::PestanaProyectoIaInstrucciones => "Anweisungen",
            Texto::PestanaProyectoIaPlantillas => "Auftragsvorlagen",
            Texto::PestanaProyectoIaVistaCompleta => "Vollständige Vorschau",
            Texto::ProyectoIaAyudaInicial => "Für den Einstieg musst du nur Projekt ausfüllen. Anweisungen, Vorlagen und Quellen sind optional und können später geprüft werden.",
            Texto::ProyectoIaGuardarComoPlantilla => "Aktuelle Aufgabe als Vorlage speichern",
            Texto::ProyectoIaAplicarPlantilla => "Anwenden",
            Texto::PlantillaEncargoOpcionA => "Option A: Strategische Entwicklung und Aktionsplan",
            Texto::PlantillaEncargoOpcionB => "Option B: Korrekturanwendung und Kursanpassung",
            Texto::PlantillaEncargoOpcionC => "Option C: Klärung von Zweifeln und Risikoaudit",
            Texto::ProyectoIaNombrePlantillaHint => "Vorlagenname...",
            Texto::ProyectoIaPlantillaGuardadaAviso => "Vorlage erfolgreich gespeichert",
            Texto::ProyectoIaTextosPropiosSinTraducir => "Die Regeln oder der Auftrag, die Sie geschrieben haben, bleiben in ihrer Sprache: Sie werden nicht automatisch übersetzt.",
            Texto::ProyectoIaRestaurarPlantilla => "Empfohlene Regeln wiederherstellen",
            Texto::ProyectoIaPlantillaRecomendadaContenido => "Ziel: Erreiche das gewünschte Ergebnis und beachte dabei die menschlichen Entscheidungen des Projekts. Arbeite in kleinen, überprüfbaren Änderungen. Erkläre eine Aufgabe erst für abgeschlossen, wenn ihr Ergebnis geprüft und belegt ist. Bewahre die Daten der Person und frage vor unumkehrbaren Aktionen nach einer Bestätigung.",
            Texto::ProyectoIaIdiomaDocumento => "Sprache des Dokuments für die KI",
            Texto::ProyectoIaCarpetaTrabajo => "Projekt-Arbeitsordner",
            Texto::ProyectoIaExplicacionCarpetaTrabajo => "Projektanweisungen und Quellen werden in diesem Ordner gelesen und gespeichert. Um einen anderen zu verwenden, speichern Sie die Map im gewünschten Ordner.",
            Texto::ProyectoIaFuentesVacias => "Es wurden keine nativen Anweisungsdateien gefunden. Erstellen Sie dafür einen der unterstützten Namen manuell in diesem Ordner:",
            Texto::ProyectoIaFuenteNueva => "Neue Quelle (ausstehende Annahme)",
            Texto::ProyectoIaFuenteAceptada => "Akzeptierte Quelle, unverändert",
            Texto::ProyectoIaFuenteModificada => "Geänderte Quelle; erneute Prüfung erforderlich",
            Texto::ProyectoIaAceptarFuente => "Diese Version akzeptieren",
            Texto::ProyectoIaVersionAnterior => "Zuvor akzeptierte Version",
            Texto::ProyectoIaVersionActual => "Aktuelle Version",
            Texto::ProyectoIaConfirmacionCaducada => "Die Bestätigung ist abgelaufen. Prüfe den Inhalt erneut, bevor du den Agenten startest.",
            Texto::ProyectoIaErrorAlAbrir => "„Projekt und Anweisungen“ konnte nicht geöffnet werden, da der Projektarbeitsordner ungültig ist oder nicht existiert.",
            Texto::ProyectoIaErrorAccionRecomendada => "Um dies zu beheben, speichern Sie die Map über „Speichern unter“ in einem zugänglichen Ordner oder öffnen Sie eine Map in einem gültigen Ordner.",
            Texto::ModalErrorAperturaProyectoTitulo => "⚠️ Projektordner nicht verfügbar",
            Texto::BotonIrAConexiones => "Mit meinen KIs verbinden...",
            Texto::ModalMapaEnRaizTitulo => "⚠️ Speicherort der Mindmap im Stammverzeichnis",
            Texto::ModalMapaEnRaizExplicacion => "Diese Mindmap befindet sich im Stammverzeichnis eines Laufwerks. Ein KI-Projekt darf ein Stammverzeichnis aus Sicherheitsgründen nicht als Arbeitsbereich nutzen, um den Dateizugriff einzugrenzen.\n\nUm sicher mit KI-Agenten zu arbeiten, muss die Map in einem eigenen Ordner liegen.",
            Texto::BotonMoverMapaACarpeta => "Diese Map in einen Projektordner verschieben...",
            Texto::BotonCrearNuevoEnCarpeta => "Eine neue Map in einem Ordner erstellen...",
            Texto::BotonMantenerEnRaizSinIa => "Im Stammverzeichnis behalten (ohne KI-Funktionen)",
            Texto::AvisoMapaMovidoConExito => "Mindmap erfolgreich in den Projektordner verschoben",
            Texto::ErrorDestinoYaExiste => "Im Zielordner existiert bereits eine Datei mit demselben Namen",
            Texto::ErrorNoSePudoMoverMapa => "Die Mindmap-Datei konnte nicht in den gewählten Ordner verschoben werden",
            Texto::MotivoNoSePudoCrearLaCarpetaPorDefecto => "der Standardordner für Maps, den MMCelt verwendet, konnte nicht erstellt werden",
            Texto::ModalGuardarComoOtraCarpetaTitulo => {
                "Möchten Sie das Projekt verschieben oder eine Kopie speichern?"
            }
            Texto::ModalGuardarComoOtraCarpetaExplicacion => {
                "Sie haben gewählt, die Mindmap in einem anderen Ordner als dem des aktuellen Projekts zu speichern.\n\nSie können eine Kopie speichern, ohne Ihr aktives Projekt zu verschieben, oder speichern und Ihre Arbeitssitzung in den neuen Ordner verlegen."
            }
            Texto::BotonGuardarCopiaAqui => "Kopie hier speichern",
            Texto::BotonGuardarYTrabajarEnNueva => "Speichern und im neuen Ordner arbeiten",
            Texto::CierreConCambiosTitulo => "Änderungen vor dem Schließen speichern?",
            Texto::CierreConCambiosExplicacion => "Die Karte enthält ungespeicherte Änderungen. Wenn Sie ohne Speichern schließen, gehen sie verloren.",
            Texto::CierreBotonGuardar => "Speichern",
            Texto::CierreBotonNoGuardar => "Nicht speichern",
            Texto::CierreBotonCancelar => "Abbrechen",
            Texto::ModalSinCarpetaDeProyecto => "(Kein Projektordner)",
            Texto::ModalEstaInformacionSeColocara => "Diese Angaben werden im Hauptabschnitt des Markdowns platziert, damit die KI Ihre Ziele genau versteht:",
            Texto::ModalQueHasIntentadoPlasmar => "🎯 Was möchten Sie mit dieser Mindmap ausdrücken? (Vision des Erstellers):",
            Texto::ModalExplicaConTusPropias => "Erläutern Sie das Projekt, das gelöste Problem und die Strukturierung der Zweige in eigenen Worten...",
            Texto::ModalQueObjetivosYResultados => "🏁 Welche Ziele und Ergebnisse möchten Sie erreichen?:",
            Texto::ModalEntregablesEsperadosMetricasDe => "Erwartete Liefergegenstände, Erfolgsmetriken, Meilensteine zur Planung mit der KI...",
            Texto::ModalPublicoObjetivoContextoDe => "👥 Zielgruppe / Anwendungskontext:",
            Texto::ModalEjDesarrolladoresRustEmprendedores => "z. B. Rust-Entwickler, Gründer, B2B-Kunden, Persönliche Nutzung...",
            Texto::ModalAutorCreador => "👤 Autor / Ersteller:",
            Texto::ModalGuardarMetadatosDelProyecto => "✅ Projekt-Metadaten speichern",
            Texto::ModalMetadatosYVisionDel => "Projekt-Metadaten und Vision aktualisiert",
            Texto::ModalAtajosDeTecladoY => "❓ Tastenkombinationen & MMCelt-Hilfe",
            Texto::ModalAtajosDeCreacionY => "Tastenkombinationen für Erstellung & Navigation",
            Texto::ModalAnadirNodoHijoAl => "Kindknoten zu ausgewähltem Knoten hinzufügen",
            Texto::ModalAnadirNodoHermanoMismo => "Geschwisterknoten hinzufügen (gleiche Ebene)",
            Texto::ModalEliminarElNodoSeleccionado => "Ausgewählten Knoten und Teilzweige löschen",
            Texto::ModalEditarTextoDelNodo => "Text des ausgewählten Knotens bearbeiten",
            Texto::ModalArrastrarConClicCentral => "Ziehen mit mittlerer / rechter Maustaste",
            Texto::ModalMoversePorElLienzo => "Auf unendlicher Zeichenfläche verschieben (Schwenken)",
            Texto::ModalRuedaDelRaton => "Mausrad",
            Texto::ModalZoomInZoomOut => "Vergrößern / Verkleinern",
            Texto::ModalEmpezarUnMapaNuevo => "Neue Mindmap beginnen (vorherige gesichert)",
            Texto::ModalGuardarMapaMentalMmcelt => "Mindmap speichern (.mmcelt)",
            Texto::ModalExportarArchivoMarkdownMd => "Markdown-Datei (.md) für KI exportieren",
            Texto::ModalCentrarLaVistaEn => "Ansicht auf Hauptknoten zentrieren",
            Texto::ModalBuscarUnNodo => "Knoten nach Titel oder Schlagwort suchen",
            Texto::ModalDeshacerElUltimoCambio => "Letzte Änderung rückgängig machen",
            Texto::ModalRehacerLoDeshecho => "Rückgängig gemachte Änderung wiederholen",
            Texto::ModalAgrandarOReducirToda => "Gesamte Benutzeroberfläche skalieren (Schrift, Schaltflächen, Leisten)",
            Texto::ModalDevolverLaInterfazA => "Benutzeroberfläche auf Standardgröße zurücksetzen",
            Texto::ModalVesLaAplicacionPequena => "Erscheint das Programm auf großen Bildschirmen zu klein? Nutzen Sie Strg +, oder das Menü „Ansicht & Layout → Oberflächengröße“. Die Einstellung bleibt erhalten.",
            Texto::ModalInteroperabilidadConIa => "KI-Interoperabilität",
            Texto::ModalUsaElBotonExportar => "• Nutzen Sie '🤖 Markdown für die KI exportieren (.md)', um ein prompt-optimiertes Dokument für ChatGPT, Claude, Gemini oder DeepSeek zu erstellen.",
            Texto::ModalUsaPromptParaIa => "• Nutzen Sie '📋 Master-Prompt für KI kopieren...', um Notizen in das MMCelt-Format zu konvertieren.",
            Texto::ModalUsaImportarDesdeIa => "• Nutzen Sie '📥 Aus KI importieren (ChatGPT, Claude, Gemini)...', um die KI-Antwort einzufügen und die Mindmap sofort anzuzeigen.",
            Texto::ModalCrearRelacionCruzadaTransversal => "🔗 Querverbindung erstellen",
            Texto::ModalDesdeElNodo => "Von Knoten: `{}`",
            Texto::ModalSeleccionarNodoDestino => "Zielknoten auswählen:",
            Texto::ModalEligeNodoDeDestino => "-- Zielknoten wählen --",
            Texto::ModalTipoDeRelacion => "Verbindungstyp:",
            Texto::ModalMotivoExplicacionDelVinculo => "Grund / Beschreibung der Verknüpfung:",
            Texto::ModalCrearRelacion => "Verbindung erstellen",
            Texto::ModalNombredelarelacion => "{}: {nombre_de_la_relacion}",
            Texto::ModalConectarMmceltConMis => "🔌 MMCelt mit meinen KIs verbinden",
            Texto::ModalRegistraMmceltEnTus => "Registrieren Sie MMCelt bei Ihren KI-Agenten, damit diese Mindmaps direkt lesen und schreiben können.",
            Texto::ModalNoHaceFaltaInstalar => "Keine zusätzliche Installation nötig: Dieses Programm registriert sich selbst.",
            Texto::ModalCarpetaDeTrabajo => "Arbeitsverzeichnis",
            Texto::ModalLosAgentesSoloPodran => "Agenten können nur in diesem Verzeichnis lesen und schreiben. Externe Pfade werden abgewiesen.",
            Texto::ModalNoSeEncontroNingun => "Keine KI-Agenten auf diesem Rechner gefunden.",
            Texto::ModalMmceltReconoceClaudeCode => {
                "MMCelt erkennt Claude Code, Codex CLI und Antigravity CLI (agy)."
            }
            Texto::ModalInstalaAlgunoYPulsa => "Installieren Sie einen Agenten und klicken Sie auf „Erneut suchen“: Neustart nicht nötig.",
            Texto::ModalAgentesEncontrados => "Gefundene Agenten",
            Texto::ModalVolverABuscar => "🔄 Erneut suchen",
            Texto::ModalBuscaDeNuevoPor => "Sucht erneut, falls ein Agent installiert wurde",
            Texto::ModalDespuesDeConectarO => "⚠️ Nach dem Verbinden oder Trennen den Agenten neu starten, um die Konfiguration zu laden.",
            Texto::ModalBusquedaDeAgentesActualizada => "Agentensuche aktualisiert",
            Texto::ModalElArchivoSeCreara => "Datei wird beim Verbinden erstellt.",
            Texto::ModalDesconectar => "Trennen",
            Texto::ModalQuitaMmceltDeEste => "MMCelt von diesem Agenten entfernen",
            Texto::ModalConectar => "🔌 Verbinden",
            Texto::ModalRegistraMmceltEnEste => "MMCelt bei diesem Agenten registrieren",
            Texto::ModalCrearLaCarpetaDe => "Arbeitsverzeichnis erstellen",
            Texto::ModalConectadoCon => "verbunden mit",
            Texto::ModalConectado => "verbunden",
            Texto::ModalConectadoAOtraCarpeta => "⚠ mit einem anderen Ordner verbunden",
            Texto::ModalRegistradoPorOtraCopia => "⚠ von einer anderen Kopie von MMCelt registriert",
            Texto::ModalActualizarLaConexion => "🔄 Verbindung aktualisieren",
            Texto::ModalApuntaALaCarpeta => "Seine Konfiguration erlaubt diesen anderen Ordner:",
            Texto::ModalActualizarLaCarpeta => "🔄 Ordner aktualisieren",
            Texto::ModalProgramaDelAgente => "Programm: {}",
            Texto::ModalProgramaDetectado => "automatisch erkannt",
            Texto::ModalProgramaElegidoAMano => "von Hand gewählt",
            Texto::ModalProgramaNoEncontrado => "Das Programm dieses Agenten wurde nicht gefunden.",
            Texto::ModalCambiarRuta => "📂 Pfad ändern...",
            Texto::ModalCambiarRutaAyuda => "Wählen Sie das Programm dieses Agenten von Hand, wenn es in einem anderen Ordner installiert ist",
            Texto::ModalUsarLaDeteccion => "Erkennung verwenden",
            Texto::ModalCuentaDelAgente => "Konto „{}“",
            Texto::ModalAnadirCuenta => "Konto hinzufügen",
            Texto::ModalAnadirCuentaAyuda => "Fügt den Konfigurationsordner eines weiteren Kontos eines Agenten von Hand hinzu.",
            Texto::ModalElegirCarpetaDeCuenta => "Wähle den Kontoordner für {}",
            Texto::ModalAltaNoAdmitida => "{} unterstützt keine von Hand hinzugefügten Konten: seine Konsole würde diesen Ordner nicht verwenden.",
            Texto::ModalAltaCarpetaYaUsada => "Dieser Ordner ist bereits ein Konto von {}: Er wird nicht erneut hinzugefügt.",
            Texto::ModalQuitarCuenta => "Konto entfernen",
            Texto::ModalQuitarCuentaAyuda => "Zeigt dieses von Hand hinzugefügte Konto nicht mehr an; auf der Festplatte wird nichts gelöscht.",
            Texto::AgenteDescripcionClaudeCode => "Programmierassistent von Anthropic im Terminal",
            Texto::AgenteDescripcionCodexCli => "Programmieragent von OpenAI im Terminal",
            Texto::AgenteDescripcionAgy => "Programmieragent von Google im Terminal",
            Texto::ModalPreferenciasNoGuardadas => "Die Einstellungen konnten nicht gespeichert werden",
            Texto::ContratoDevolverIntroduccion => "## 🔄 9. SO GIBST DU DEINE ARBEIT AN DIESE KARTE ZURÜCK\n\nMMCelt stellt einen MCP-Server bereit. Bearbeite die `.mmcelt`-Datei nicht direkt: Verwende seine Werkzeuge, damit menschliche Kontrolle und Sicherungen erhalten bleiben.\n\n",
            Texto::ContratoDevolverFlujo => "1. `mmcelt_workspace_info`: autorisierten Ordner und Karten ermitteln.\n2. `mmcelt_read_mindmap`: Knoten, UUIDs, Titel und Verbindungen lesen.\n3. `mmcelt_get_human_feedback`: menschliche Korrekturen und Entscheidungen lesen.\n4. `mmcelt_sync_ai_progress`: Fortschritt zurückgeben, ohne die Karte zu ersetzen.\n5. `mmcelt_create_mindmap`: eine neue Karte erstellen, keine menschliche Karte ersetzen.\n6. `mmcelt_export_ai_markdown`: dieses Dokument neu erzeugen.\n\nIdentität: Bei doppelten Titeln die UUID verwenden; UUID und Titel müssen übereinstimmen. Niemals menschliche Freigabe beanspruchen oder `review_status` ändern: KI-Ergänzungen entstehen als `GeneradoPorIA`. Wenn deine gesamte Arbeit fertig ist, setze `work_finished: true` in deinem letzten Aufruf von `mmcelt_sync_ai_progress` (oder `mmcelt_create_mindmap`): Bis dahin hält MMCelt die Karte für die Person gesperrt.\n\nBearbeiten: Zum Umbenennen eines Knotens seine `id` mit `new_title` senden; Schlagwörter mit `remove_tags` entfernen. Löschen (`delete: true`) ist nur bei einem selbst erstellten Blatt erlaubt, das niemand angefasst hat; sonst mit `status` `Descartado` markieren.\n\n",
            Texto::ModalRutaElegidaNoValida => "Der gewählte Pfad „{}“ existiert nicht oder ist kein Programm; die automatische Erkennung wird verwendet.",
            Texto::ModalElegirProgramaDe => "Programm von {} wählen",
            Texto::ModalDesconectadoDe => "getrennt von",
            Texto::ModalMmceltAccionReinicialoPara => "MMCelt {accion} {}. Starten Sie es neu, um Änderungen anzuwenden.",
            Texto::ModalCopiaDeSeguridad => "Backup: {}",
            Texto::ModalConectarConUnAgente => "mit einem KI-Agenten verbinden",
            Texto::ModalDesconectarDeUnAgente => "von einem KI-Agenten trennen",
            Texto::ModalMapaMentalMmceltMmcelt => "MMCelt-Mindmap (*.mmcelt, *.json)",
            Texto::ModalGuardarMapaMental => "Mindmap speichern",
            Texto::ModalAbrirMapaMental => "Mindmap öffnen",
            Texto::ModalExportarMarkdownOptimizadoPara => "KI-optimiertes Markdown exportieren",
            Texto::ModalArchivoMarkdownMd => "Markdown-Datei (*.md)",

            Texto::InspectorSeleccionaUnNodo => "👈 Knoten auswählen",
            Texto::InspectorSeleccionaUnNodoDetalle => "Klicken Sie auf einen Knoten in der Mindmap, um Details, KI-Notizen, Tags und Status zu bearbeiten.",
            Texto::InspectorTitulo => "📝 Knoten-Inspektor",
            Texto::InspectorTituloDelConcepto => "Konzepttitel:",
            Texto::InspectorRol => "Rolle:",
            Texto::InspectorRolAyuda => "Leitfaden zu Architekturrollen anzeigen",
            Texto::InspectorArchivoRuta => "📁 Datei/Pfad:",
            Texto::InspectorArchivoRutaPista => "z. B. src/auth/jwt.rs",
            Texto::InspectorArchivoRutaAyuda => "Verknüpfung von Codedateien ansehen",
            Texto::InspectorEstado => "Status:",
            Texto::InspectorEstadoAyuda => "Leitfaden zu Status und Fortschritt anzeigen",
            Texto::InspectorControlHumano => "Menschliche Kontrolle:",
            Texto::InspectorControlHumanoAyuda => "Leitfaden zu menschlicher Kontrolle und KI-Korrekturen anzeigen",
            Texto::InspectorCorreccionExigida => "🛑 Erforderliche KI-Korrektur / Anweisung:",
            Texto::InspectorCorreccionExigidaPista => "Erklären Sie hier, was die KI an ihrer Arbeit ändern oder korrigieren muss...",
            Texto::InspectorPrioridad => "Priorität:",
            Texto::InspectorEtiquetas => "🏷️ Tags:",
            Texto::InspectorEliminarTagAyuda => "Klicken, um Tag zu entfernen",
            Texto::InspectorAnadirTagPista => "Tag hinzufügen (z. B. frontend)...",
            Texto::InspectorExplicacionParaLaIa => "📝 Erklärung und Kontext für die KI:",
            Texto::InspectorNotasLeidasPorLaIa => "Diese Notizen werden vom KI-Modell gelesen, um das Konzept auszuarbeiten.",
            Texto::InspectorNotasPista => "Geben Sie hier ausführlichen Kontext, Anforderungen, offene Fragen oder technische Details ein...",
            Texto::InspectorBotonHijo => "➕ Kind",
            Texto::InspectorBotonHijoAyuda => "Kindknoten hinzufügen",
            Texto::InspectorBotonHermano => "➕ Geschwister",
            Texto::InspectorBotonHermanoAyuda => "Geschwisterknoten hinzufügen",
            Texto::InspectorBotonConexion => "🔗 Querverbindung",
            Texto::InspectorBotonConexionAyuda => "Querverbindung erstellen",
            Texto::InspectorBotonEliminar => "🗑️ Löschen",
            Texto::InspectorBotonEliminarAyuda => "Knoten löschen",
            Texto::InspectorRelacionesCruzadas => "🔗 Querverbindungen:",
            Texto::InspectorRelacionesCruzadasAyuda => "Leitfaden zu Querverbindungen anzeigen",
            Texto::InspectorMotivo => "Grund:",
            Texto::InspectorConsejosYAcciones => "💡 Tipps und Schnellaktionen:",
            Texto::InspectorCentrarVista => "🎯 Ansicht zentrieren",
            Texto::InspectorReorganizar => "✨ Neu anordnen",
            Texto::InspectorEditarVision => "🧭 Vision bearbeiten",
            Texto::AyudaCambiarTema => "Hilfethema wechseln:",
            Texto::FichaProyectoTitulo => "🧭 Projektübersicht",
            Texto::FichaProyectoAyuda => "Leitfaden zur Vision des Erstellers anzeigen",
            Texto::FichaProyectoTituloDelProyecto => "Projekttitel:",
            Texto::FichaProyectoVisionDelCreador => "Vision des Erstellers:",
            Texto::FichaProyectoSinVision => "⚠️ Noch keine Vision definiert. Unten klicken, um sie anzugeben.",
            Texto::FichaProyectoEditarVisionYObjetivos => "✏️ Vision und Ziele bearbeiten",
            Texto::FichaProyectoEditarVisionAyuda => "Vollständiges Ziele-Panel für die KI öffnen",

            Texto::MdInstruccionDeCorreccionY => "### 🛑 KORREKTUR- UND NEUAUSRICHTUNGSANWEISUNG FÜR DIE KI\n\n",
            Texto::MdHeRevisadoElMapa => "Ich habe die Mindmap für das Projekt **\"{}\"** in MMCelt geprüft und Änderungen sowie Kontrollanweisungen hinterlegt:\n\n",
            Texto::MdTodoElMapaMental => "Die gesamte Mindmap wurde erfolgreich freigegeben. Fahren Sie mit dem nächsten Entwicklungsmeilenstein fort.\n",
            Texto::MdPorFavorAcataEstrictamente => "Bitte halten Sie sich bei der Entwicklung/Codeerstellung strikt an folgende Änderungen:\n\n",
            Texto::MdSobreN => "- **Zu `{}`**:\n",
            Texto::MdMiCorreccionN => "  👉 **Meine Korrektur:** {}\n",
            Texto::MdEstaOpcionEstaTotalmente => "  ⛔ **Diese Option ist vollständig verworfen.**\n",
            Texto::MdNadjuntoElMapaMental => "\nNachfolgend finden Sie die vollständige aktualisierte Mindmap als Kontext:\n\n---\n",
            Texto::MdNodoCentralNN => "### 🎯 HAUPTKNOTEN: {}{}\n\n",
            Texto::MdPilarPrioridadNN => "#### 🏛️ Säule: {} {} [{}] [Priorität: {}]{}{}\n\n",
            Texto::MdElementoPrioridadN => "{}- **Element:** `{}` {} [{}] [Priorität: {}]{}{}\n",
            Texto::MdNotasNN => "{}> 📝 **Notizen:** {}\n\n",
            Texto::MdDocumentoDeMapaMental => "  STRUKTURIERTES MINDMAP-DOKUMENT ZUR VERARBEITUNG DURCH KÜNSTLICHE INTELLIGENZ\n",
            Texto::MdGeneradoPorMmceltMindmap => "  Erstellt von: MMCelt MindMap Engine\n",
            Texto::MdObjetivoServirComoEspecificacion => "  Ziel: Vollständige semantische Spezifikation für LLMs (Claude, GPT, Gemini usw.),\n",
            Texto::MdComprendaAFondoLa => "        um die Vision des Erstellers zu verstehen, Machbarkeit zu prüfen und Entwicklung zu leiten.\n",
            Texto::MdMapaMentalDelProyecto => "# 🧠 PROJEKT-MINDMAP: {}\n\n",
            Texto::MdVisionDelCreadorY => "## 🧭 1. VISION DES ERSTELLERS & PROJEKTKONTEXT\n\n",
            Texto::MdInstruccionParaLaIa => "> **ANWEISUNG FÜR DIE KI:** Lesen Sie diesen Abschnitt sorgfältig. Er beschreibt die Absicht des Nutzers, die Struktur der Mindmap und die realen Ziele.\n\n",
            Texto::MdLoQueElCreador => "### 🎯 Was der Ersteller ausdrücken möchte (Vision):\n",
            Texto::MdNoEspecificadoExplicitamenteEn => "*Nicht explizit in den globalen Metadaten angegeben. Siehe Mindmap-Hierarchie unten.*\n\n",
            Texto::MdObjetivosYResultadosDeseados => "### 🏁 Angestrebte Ziele & Ergebnisse:\n",
            Texto::MdContextoDeAplicacionPublico => "### 👥 Anwendungskontext / Zielgruppe:\n",
            Texto::MdResumenEjecutivoYMetricas => "## 📊 2. MANAGEMENT-ZUSAMMENFASSUNG & MINDMAP-METRIKEN\n\n",
            Texto::MdSinNodoRaiz => "(kein Wurzelknoten)",
            Texto::MdIdeaNodoRaizN => "- **Idee / Wurzelknoten:** `{}`\n",
            Texto::MdTotalDeNodosRamas => "- **Knoten / Zweige insgesamt:** {}\n",
            Texto::MdPilaresEstrategicosPrincipalesN => "- **Strategische Hauptsäulen:** {}\n",
            Texto::MdRelacionesCruzadasTransversalesN => "- **Querverbindungen (transversal):** {}\n",
            Texto::MdUltimaActualizacionN => "- **Zuletzt aktualisiert:** {}\n",
            Texto::MdEtiquetasGlobalesN => "- **Globale Tags:** {}\n",
            Texto::MdNDesglosePorEstado => "\n**Aufschlüsselung nach Status:**\n",
            Texto::MdIdeasPorMadurarN => "- 💡 Reifende Ideen: {}\n",
            Texto::MdEnInvestigacionN => "- 🔍 In Recherche: {}\n",
            Texto::MdEnProgresoDesarrolloN => "- ⏳ In Bearbeitung / Entwicklung: {}\n",
            Texto::MdDudasOBloqueosN => "- ❓ Fragen oder Blockaden: {}\n",
            Texto::MdCompletadosValidadosNN => "- ✅ Abgeschlossen / freigegeben: {}\n\n",
            Texto::MdEstructuraJerarquicaDetalladaN => "## 🌳 3. DETAILLIERTE HIERARCHISCHE STRUKTUR\n\n",
            Texto::MdLaSiguienteJerarquiaRefleja => "> Die folgende Hierarchie zeigt die schrittweise Zerlegung der Konzepte samt zugehörigen Kontextnotizen.\n\n",
            Texto::MdNControlYDirectivas => "\n## 🛡️ 4. BENUTZERKONTROLLE & KORREKTURANWEISUNGEN (HUMAN-IN-THE-LOOP)\n\n",
            Texto::MdObligatorioParaLaIa => "> **VERPFLICHTEND FÜR DIE KI:** Der Benutzer hat diese Mindmap geprüft und folgende Korrekturen und Freigaben festgelegt:\n\n",
            Texto::MdCorreccionesYCambiosExigidos => "### ⚠️ VOM BENUTZER GEFORDERTE KORREKTUREN UND ÄNDERUNGEN:\n",
            Texto::MdNodoAfectadoN => "- **Betroffener Knoten:** `{}`\n",
            Texto::MdEstadoDeRevisionN => "  - **Prüfstatus:** {}\n",
            Texto::MdInstruccionDeCorreccionDel => "  - 🛑 **Korrekturanweisung des Benutzers:**\n    > {}\n",
            Texto::MdAtencionEsteEnfoqueHa => "  - ⛔ **Achtung:** Dieser Ansatz wurde vom Benutzer **VERWORFEN**. Verfolgen Sie diesen Weg nicht weiter.\n",
            Texto::MdDescartadosPorLaIaPendientes => "### 🤖 VON DER KI VERWORFEN, MENSCHLICHE PRÜFUNG AUSSTEHEND:\n> Diese Wege hat die KI verworfen, nicht der Benutzer, und der Benutzer kann sie noch prüfen. Stellen Sie sie nicht als Entscheidungen des Benutzers dar und nehmen Sie sie nicht eigenmächtig wieder auf.\n\n",
            Texto::MdDescartadoPorLaIaN => "- `{}`: von der KI verworfen, menschliche Prüfung ausstehend.\n",
            Texto::MdCorreccionesAtendidasPendientes => "### ⏳ BEREITS UMGESETZTE KORREKTUREN, PRÜFUNG AUSSTEHEND:\n> Die KI hat diese Korrekturen des Benutzers bereits umgesetzt; sie warten auf seine Prüfung. Es sind keine neuen Korrekturen: Setzen Sie sie nicht erneut um, es sei denn, der Benutzer verlangt es noch einmal.\n\n",
            Texto::MdCorreccionAtendidaN => "- `{}`: Korrektur umgesetzt, Prüfung ausstehend.\n",
            Texto::MdRamasYDecisionesAprobadas => "### ✅ VOM BENUTZER FREIGEGEBENE ZWEIGE UND ENTSCHEIDUNGEN:\n",
            Texto::MdValidadoYAutorizadoPara => "- `{}`: Geprüft und zur Umsetzung freigegeben.\n",
            Texto::MdNMatrizDeRelaciones => "\n## 🔗 5. QUERVERBINDUNGS- UND ABHÄNGIGKEITSMATRIX\n\n",
            Texto::MdNodoOrigenRelacionNodo => "| Quellknoten | Beziehung | Zielknoten | Grund / Detail |\n",
            Texto::MdDesconocido => "Unbekannt",
            Texto::MdDependeDe => "➡️ **Hängt ab von**",
            Texto::MdInspiradoPor => "💡 *Inspiriert durch*",
            Texto::MdBloqueaA => "⛔ **Blockiert**",
            Texto::MdAlternativaA => "🔀 *Alternative zu*",
            Texto::MdSinergiaCon => "✨ *Synergie mit*",
            Texto::MdPuntosDeDecisionDudas => "## ❓ 6. ZU KLÄRENDE ENTSCHEIDUNGSPUNKTE, FRAGEN UND BLOCKADEN\n\n",
            Texto::MdAreaDeAtencionPrioritaria => "> **SCHWERPUNKTBEREICH FÜR DIE KI:** Der Benutzer hat folgende Unklarheiten markiert. Schlagen Sie Lösungen, technische Optionen und Analysen vor.\n\n",
            Texto::MdPrioridadN => "- **Priorität:** {}\n",
            Texto::MdPertenecienteAlPilarN => "- **Zugehörig zu Säule:** `{}`\n",
            Texto::MdDetallesPreguntaFormuladaN => "- **Details / Formulierte Frage:**\n  > {}\n",
            Texto::MdDetallesSinNotasAdicionales => "- **Details:** *Keine zusätzlichen Notizen vorhanden.*\n",
            Texto::MdDiagramaVisualMermaidGrafo => "## 📐 7. VISUELLES MERMAID-DIAGRAMM (GRAPH)\n\n",
            Texto::MdPromptsDeAccionSugeridos => "## 💡 8. VORGESCHLAGENE AKTIONS-PROMPTS FÜR DIE KI\n\n",
            Texto::MdCopiaYPegaCualquiera => "Kopieren Sie eine der folgenden Anweisungen, um direkt mit dieser Mindmap zu arbeiten:\n\n",
            Texto::MdOpcionADesarrolloEstrategico => "### Option A: Strategische Entwicklung und Aktionsplan\n",
            Texto::MdActuaComoUnConsultor => "Agieren Sie als Strategieberater und Chefarchitekt. Ich habe die Mindmap meines Projekts \"{}\" bereitgestellt. ",
            Texto::MdBasandoteEnMiVision => "Erstellen Sie basierend auf meiner Vision und den Säulen einen detaillierten, phasenbasierten Umsetzungsplan mit Prioritäten, Abhängigkeiten und Ergebnissen.\n",
            Texto::MdOpcionBAplicacionDe => "### Option B: Umsetzung von Korrekturen und Neuausrichtung\n",
            Texto::MdHeRevisadoElMapa2 => "Ich habe die Mindmap für \"{}\" in MMCelt geprüft und in Abschnitt 4 „BENUTZERKONTROLLE & KORREKTURANWEISUNGEN“ Korrekturen markiert. Wenden Sie diese Korrekturen an und verwerfen Sie markierte Punkte; tun Sie nichts, was nicht in diesem Abschnitt steht.\n",
            Texto::MdOpcionCResolucionDe => "### Option C: Klärung offener Fragen und Risikoanalyse\n",
            Texto::MdRevisaEspecificamenteLaSeccion => "Prüfen Sie Abschnitt '6. ZU KLÄRENDE ENTSCHEIDUNGSPUNKTE, FRAGEN UND BLOCKADEN'. Unterbreiten Sie für jede Frage oder Hypothese 2 bis 3 tragfähige Optionen mit Vor- und Nachteilen sowie einer begründeten Empfehlung.\n",
            // --- Barrido COD-011 (aleman) ---
            Texto::MapaInicialTitulo => "Strategische Mindmap",
            Texto::MapaInicialNombreProyecto => "Mein Projekt",
            Texto::MapaInicialIdeaCentral => "🎯 Zentrale Idee",
            Texto::MapaInicialPilarArquitectura => "Architektur und Technologie",
            Texto::MapaInicialNotaArquitectura => "Definition des Stacks und der Schlüsselkomponenten.",
            Texto::MapaInicialPilarObjetivos => "Ziele und Umfang",
            Texto::MapaInicialTagTech => "tech",
            Texto::MapaInicialTagObjetivo => "ziel",
            Texto::MapaInicialPilarDudas => "Fragen und Unklarheiten",
            Texto::MapaInicialNotaDudas => "Fragen, die die KI lösen helfen soll.",
            Texto::NodoNuevaIdea => "Neue Idee",
            Texto::NodoNuevoHermano => "Neuer Geschwisterknoten",
            Texto::ArchivoNuevoProyectoDefecto => "Neues Projekt",
            Texto::MensajeBienvenida => "Willkommen bei MMCelt. Klicken Sie auf [+info] oder die Menüs für geführte Hilfe.",
            Texto::MensajeTrabajoPrevioEncontrado => "Ungespeicherte Arbeit aus einer vorherigen Sitzung wurde gefunden.",
            Texto::AvisoSugerenciaEscalaInicial => "Benutzeroberfläche auf {:.0} % an Bildschirmgröße angepasst. Ändern unter Ansicht → Größe der Oberfläche oder mit Strg + / Strg -",
            Texto::AvisoTamanoInterfazAjustado => "Größe der Benutzeroberfläche: {:.0} %",
            Texto::AvisoAutoguardadoOk => "💾 Automatisches Backup gespeichert",
            Texto::AvisoAutoguardadoError => "⚠️ Automatisches Backup konnte nicht geschrieben werden; mit Strg+S speichern",
            Texto::AvisoTrabajoRecuperado => "Arbeit wiederhergestellt {}",
            Texto::AvisoRecuperacionDescartada => "Wiederherstellungskopie verworfen",
            Texto::AvisoNodoHijoAnadido => "Unterknoten hinzugefügt",
            Texto::AvisoNodoHermanoAnadido => "Geschwisterknoten hinzugefügt",
            Texto::AvisoNoEliminarRaiz => "Wurzelknoten kann nicht gelöscht werden",
            Texto::AvisoNodoEliminado => "Knoten gelöscht",
            Texto::BarraMetricasEstado => "Knoten: {} | Beziehungen: {} | Zoom: {:.0}%",
            Texto::ModalCommit => "Commit",
            Texto::ContextoGuardarMapaMental => "Mindmap speichern",
            Texto::ContextoAbrirMapaMental => "Mindmap öffnen",
            Texto::ContextoEscanearCarpeta => "Codeordner scannen",
            Texto::EscaneoRepositorioDefecto => "Code-Repository",
            Texto::EscaneoEstructuraDe => "Struktur von {}",
            Texto::EscaneoVision => "Automatische Architektur-Zuordnung des Repositorys {}",
            Texto::EscaneoObjetivos => "Vorhandene Codebasis mit KI analysieren, refaktorisieren und erweitern.",
            Texto::PlantillaLimpiaTituloDefecto => "Saubere Architektur",
            Texto::PlantillaLimpiaCapaDominio => "1. Domäne (Kern)",
            Texto::PlantillaLimpiaNotaDominio => "Entitäten, Value Objects, reine Geschäftsregeln (ohne externe Abhängigkeiten).",
            Texto::PlantillaLimpiaEntidades => "Entitäten und Modelle",
            Texto::PlantillaLimpiaReglasNegocio => "Geschäftsregeln / Validierungen",
            Texto::PlantillaLimpiaCapaAplicacion => "2. Anwendungsfälle (Application)",
            Texto::PlantillaLimpiaNotaAplicacion => "Orchestrierung der Geschäftslogik, Commands, Queries, DTOs.",
            Texto::PlantillaLimpiaServiciosApp => "Anwendungsdienste",
            Texto::PlantillaLimpiaPuertosApp => "Ports / Schnittstellen (Traits)",
            Texto::PlantillaLimpiaCapaInfraestructura => "3. Infrastruktur (Adapter)",
            Texto::PlantillaLimpiaNotaInfraestructura => "Datenbank (SQLx/Diesel), Repositories, externe Dienste, Cache.",
            Texto::PlantillaLimpiaRepositoriosSql => "Repositories & SQL-Migrationen",
            Texto::PlantillaLimpiaClientesExternos => "HTTP-Clients / Externe APIs",
            Texto::PlantillaLimpiaCapaPresentacion => "4. Präsentation / API",
            Texto::PlantillaLimpiaNotaPresentacion => "HTTP-Controller (Axum/Actix), REST-Endpunkte, Zwischenschichten, CLI.",
            Texto::PlantillaLimpiaRutasHttp => "HTTP-Routen & Handler",
            Texto::PlantillaLimpiaMiddlewares => "Authentifizierungs- und CORS-Zwischenschichten",
            Texto::PlantillaLimpiaRelacionRepo => "Implementiert den Repository-Port",
            Texto::PlantillaLimpiaRelacionCasoUso => "Ruft den Anwendungsfall auf",
            Texto::PlantillaFullstackTituloDefecto => "Fullstack-App",
            Texto::PlantillaFullstackFrontend => "Frontend (SPA / UI)",
            Texto::PlantillaFullstackComponentesUi => "UI-Komponenten & Ansichten",
            Texto::PlantillaFullstackEstadoCache => "Zustandsverwaltung & Cache",
            Texto::PlantillaFullstackClienteApi => "API- / HTTP-Client",
            Texto::PlantillaFullstackBackend => "API-Server",
            Texto::PlantillaFullstackEndpoints => "REST- / JSON-Endpunkte",
            Texto::PlantillaFullstackAutenticacion => "Authentifizierung (JWT / OAuth)",
            Texto::PlantillaFullstackBaseDatos => "Datenbank & Speicher",
            Texto::PlantillaFullstackEsquemasTablas => "Tabellenschemata",
            Texto::PlantillaFullstackMigraciones => "Migrationen & Indizes",
            Texto::PlantillaFullstackDevOps => "DevOps & Deployment",
            Texto::PlantillaFullstackDockerfile => "Dockerfile & docker-compose",
            Texto::PlantillaFullstackCiCd => "CI/CD-Pipeline (GitHub Actions)",
            Texto::PlantillaFullstackRelacionEndpoints => "Nutzt die Endpunkte",
            Texto::PlantillaFullstackRelacionDb => "Liest und schreibt Datensätze",
            Texto::EjemploAhorcadoAutor => "MMCelt-Beispiel",
            Texto::EjemploAhorcadoVision => "Ich möchte das Galgenmännchen-Spiel als erstes vollständiges Projekt programmieren: etwas Kleines, das ich wirklich abschließen kann, aber mit allen Teilen einer echten Anwendung (Logik, UI, Daten und Tests).",
            Texto::EjemploAhorcadoMetas => "Ein im Terminal spielbares Spiel mit mindestens 100 Wörtern, das Siege und Niederlagen erfasst. Fertiggestellt in zwei Wochenenden.",
            Texto::EjemploAhorcadoContexto => "Persönliche Nutzung und Lernübung. Einzelspieler, offline.",
            Texto::EjemploAhorcadoRaizTitulo => "Galgenmännchen-Spiel",
            Texto::EjemploAhorcadoRaizNotas => "Ein verstecktes Wort Buchstabe für Buchstabe erraten, mit begrenzten Fehlversuchen.",
            Texto::EjemploAhorcadoLogica => "Spiellogik",
            Texto::EjemploAhorcadoLogicaNotas => "Der Kern, ohne UI. Muss ohne Bildschirmausgabe testbar sein.",
            Texto::EjemploAhorcadoEstado => "Spielstatus",
            Texto::EjemploAhorcadoEstadoNotas => "Geheimes Wort, erratene Buchstaben, Fehlversuche und verbleibende Versuche.",
            Texto::EjemploAhorcadoIntento => "Einen Versuch verarbeiten",
            Texto::EjemploAhorcadoIntentoNotas => "Erhält einen Buchstaben und prüft Treffer. Groß-/Kleinschreibung ignorieren und bei Duplikaten warnen.",
            Texto::EjemploAhorcadoFin => "Wann endet das Spiel?",
            Texto::EjemploAhorcadoFinNotas => "Sieg beim Aufdecken aller Buchstaben; Niederlage bei 0 Versuchen. 6 Fehler erlaubt oder konfigurierbar?",
            Texto::EjemploAhorcadoInterfaz => "Benutzeroberfläche",
            Texto::EjemploAhorcadoInterfazNotas => "Mit dem Terminal starten, um schnell Ergebnisse zu sehen. Später GUI ermöglichen.",
            Texto::EjemploAhorcadoDibujo => "Galgen-Zeichnung",
            Texto::EjemploAhorcadoDibujoNotas => "Sieben ASCII-Art-Zustände, einer pro Fehler. Als Textkonstanten speichern.",
            Texto::EjemploAhorcadoEntrada => "Spielereingabe lesen",
            Texto::EjemploAhorcadoEntradaNotas => "Ungültige Eingaben abweisen und erneut fragen, ohne Fehlversuch zu zählen.",
            Texto::EjemploAhorcadoGrafica => "Grafische Version später?",
            Texto::EjemploAhorcadoGraficaNotas => "Verlockend, würde das Projekt aber verzögern. Entscheidung: Zuerst Terminal.",
            Texto::EjemploAhorcadoPalabras => "Wortdatenbank",
            Texto::EjemploAhorcadoPalabrasNotas => "Mindestens 100 Wörter, keine Eigennamen.",
            Texto::EjemploAhorcadoOrigen => "Woher kommen die Wörter?",
            Texto::EjemploAhorcadoOrigenNotas => "Optionen: Im Code eingebettet oder in Textdatei. Tendenz zur Datei.",
            Texto::EjemploAhorcadoDificultad => "Schwierigkeitsstufen",
            Texto::EjemploAhorcadoDificultadNotas => "Nach Länge gruppieren: einfach bis 5 Buchstaben, mittel bis 8, schwer darüber.",
            Texto::EjemploAhorcadoEstadisticas => "Statistiken",
            Texto::EjemploAhorcadoEstadisticasNotas => "Gewonnene/verlorene Spiele und Serie. In Datei speichern.",
            Texto::EjemploAhorcadoPruebas => "Tests",
            Texto::EjemploAhorcadoPruebasNotas => "Logik testen: Treffer, Fehler, Wiederholung, Sieg und Niederlage.",
            Texto::EjemploAhorcadoRelacionLogica => "Nur testbar, wenn Logik nicht vom Bildschirm abhängt",
            Texto::EjemploAhorcadoRelacionDibujos => "Die Anzahl der Zeichnungen hängt von den erlaubten Fehlern ab",
            Texto::EjemploAhorcadoRelacionDificultad => "Schwierigkeitsstufen sind mit Datei einfacher umzusetzen",
            Texto::EjemploNegocioVision => "Ich koche gut und möchte hausgemachtes Essen verkaufen, für das die Leute unter der Woche keine Zeit haben. Kein Lokal, keine Schulden: klein in meiner Küche starten und wachsen, wenn es funktioniert.",
            Texto::EjemploNegocioMetas => "30 Mahlzeiten pro Woche in 3 Monaten verkaufen, Kosten decken und Zeit entlohnen. Anfangsinvestition unter 1.500 €.",
            Texto::EjemploNegocioContexto => "Berufstätige, die zu Hause essen: junge Paare und Familien im Viertel. Lieferung im 3-km-Radius.",
            Texto::EjemploNegocioRaizTitulo => "Hausgemachtes Essen auf Bestellung",
            Texto::EjemploNegocioRaizNotas => "Frisch zubereitetes, saisonales Essen, verzehrfertig geliefert.",
            Texto::EjemploNegocioProducto => "Produkt",
            Texto::EjemploNegocioProductoNotas => "Wenige Gerichte, hervorragend zubereitet, transport- und aufwärmstabil.",
            Texto::EjemploNegocioCarta => "Wöchentliche Karte mit 5 Gerichten",
            Texto::EjemploNegocioCartaNotas => "Eintöpfe und Schmorgerichte: Werden unter der Woche selten gekocht und lassen sich gut transportieren.",
            Texto::EjemploNegocioRaciones => "Einzel- oder Familienportion?",
            Texto::EjemploNegocioRacionesNotas => "Einzelportion ist einfacher zu liefern; Familienportion steigert den Warenkorbwert. Beides testen.",
            Texto::EjemploNegocioEnvases => "Verpackung",
            Texto::EjemploNegocioEnvasesNotas => "Mikrowellengeeignet und recycelbar. Der erste Eindruck beim Kunden zählt.",
            Texto::EjemploNegocioLegal => "Genehmigungen & Rechtliches",
            Texto::EjemploNegocioLegalNotas => "Was das gesamte Projekt stoppen könnte. Vor jeglichen Ausgaben klären.",
            Texto::EjemploNegocioCocinaPropia => "Darf ich aus meiner Küche verkaufen?",
            Texto::EjemploNegocioCocinaPropiaNotas => "Lokale Hygienevorschriften prüfen. Andernfalls geteilte Gewerbeküche stundenweise mieten.",
            Texto::EjemploNegocioManipulador => "Lebensmittel-Hygieneschulung",
            Texto::EjemploNegocioManipuladorNotas => "Kurzer und günstiger Kurs. Pflicht ab Tag eins.",
            Texto::EjemploNegocioAutonomo => "Gewerbeanmeldung",
            Texto::EjemploNegocioAutonomoNotas => "Vergünstigter Startbeitrag. Erst mit Verkaufsstart anmelden.",
            Texto::EjemploNegocioFinanzas => "Finanzen & Kosten",
            Texto::EjemploNegocioFinanzasNotas => "Wenn die Zahlen hier nicht stimmen, stimmen sie nirgendwo.",
            Texto::EjemploNegocioCosteRacion => "Kosten pro Portion",
            Texto::EjemploNegocioCosteRacionNotas => "Zutaten (2,50 €) + Verpackung (0,40 €) + Energie (0,30 €) = ~3,20 € pro Portion.",
            Texto::EjemploNegocioPrecioVenta => "Zu welchem Preis verkaufen?",
            Texto::EjemploNegocioPrecioVentaNotas => "Ziel: 7,50 € einzeln / 18 € Familie. Bruttomarge ca. 55 %.",
            Texto::EjemploNegocioInversionInicial => "Anfangsinvestition",
            Texto::EjemploNegocioInversionInicialNotas => "Große Töpfe (200 €), Vakuumierer (150 €), Verpackung (100 €), Flyer (80 €), Schulung (50 €). Gesamt: < 600 €.",
            Texto::EjemploNegocioClientes => "Kundengewinnung",
            Texto::EjemploNegocioClientesNotas => "Lokal und kostengünstig starten, bevor Geld für Werbung ausgegeben wird.",
            Texto::EjemploNegocioCanalClientes => "Mundpropaganda & lokale WhatsApp-Gruppe",
            Texto::EjemploNegocioCanalClientesNotas => "Erste 10 Kunden: Nachbarn mit kostenloser Probierportion als Empfehlungsgeber.",
            Texto::EjemploNegocioPedidos => "Wie werden Bestellungen aufgegeben?",
            Texto::EjemploNegocioPedidosNotas => "Über WhatsApp bis Sonntag 20:00 Uhr. Kochen am Montag, Lieferung Dienstag/Mittwoch.",
            Texto::EjemploNegocioPlataformas => "Lieferplattformen (Lieferando/Uber)?",
            Texto::EjemploNegocioPlataformasNotas => "Verworfen: 30-35 % Provision zerstören die Marge. Eigene Lieferung zu Fuß/per Rad.",
            Texto::EjemploNegocioOperaciones => "Zubereitung & Lieferung",
            Texto::EjemploNegocioOperacionesNotas => "Montagnachmittag: Einkauf & Kochen. Dienstagmittag: Lieferungen (12:00-14:00).",
            Texto::EjemploNegocioRelacionCocinaCoste => "Die Miete einer Gewerbeküche verändert die Kosten pro Portion komplett",
            Texto::EjemploNegocioRelacionRacionPrecio => "Die Portionsgröße bestimmt den verlangbaren Verkaufspreis",
            Texto::EjemploNegocioRelacionPrecioCoste => "Der Preis muss auf den tatsächlichen Kosten basieren",
            Texto::EjemploNegocioRelacionPlataformaMargen => "Die Plattform-Provision würde die berechnete Gewinnmarge auffressen",
            Texto::EjemploNegocioRelacionPedidosCanal => "Der Bestellkanal muss der sein, den Nachbarn bereits täglich nutzen",

            Texto::TemaOscuro => "🌙 Dunkles Thema",
            Texto::TemaClaro => "☀️ Helles Thema",
            Texto::TemaAltoContraste => "👁️ Hoher Kontrast",
            Texto::TituloDeLaVentana => "MMCelt v{} - Mindmaps für KI",
            Texto::VersionCompilado => "Kompiliert",
            Texto::VersionRama => "Zweig",
            Texto::VersionArbolSucio => "WARNUNG: mit nicht übernommenen Änderungen im Repository kompiliert; diese ausführbare Datei entspricht daher nicht genau dem angegebenen Commit.",
            Texto::VersionEjecutable => "Ausführbare Datei",
            Texto::SufijoArchivoCorrecciones => "KI_Korrekturen",
            Texto::TeclaTabulador => "Tab",
            Texto::TeclaIntro => "Eingabe",
            Texto::ProyectoSinNombreDeCarpeta => "MMCelt-Projekt",
            Texto::FormatoAlSerializarProyecto => "beim Serialisieren des Projekts",
            Texto::FormatoAlInterpretarMapa => "beim Lesen der Mindmap",
            Texto::FormatoAlSerializarRecuperacion => "beim Serialisieren der Wiederherstellungskopie",
            Texto::FormatoAlLeerRecuperacion => "beim Lesen der Wiederherstellungskopie",
            Texto::FormatoAlLeerConfiguracionAgentes => "beim Lesen der Agentenkonfiguration",
            Texto::FormatoAlGuardarConfiguracionAgentes => "beim Speichern der Agentenkonfiguration",
            Texto::FormatoAlSerializarPreferencias => "beim Serialisieren der Einstellungen",
            Texto::FormatoAlLeerIdentidadProyecto => "beim Lesen der Projektidentität",
            Texto::FormatoAlGuardarIdentidadProyecto => "beim Speichern der Projektidentität",
            Texto::FormatoAlInterpretarCambioExterno => "beim Laden einer externen Änderung der Mindmap",
            Texto::FormatoAlLeerConfiguracionDelAgente => "beim Lesen der Agentenkonfiguration «{}»",
            Texto::FormatoAlGenerarConfiguracionDelAgente => "beim Erzeugen der Agentenkonfiguration",
            Texto::FormatoAlSerializarExpedienteSesion => "beim Serialisieren der Sitzungsakte",
            Texto::FormatoAlSerializarEstadoSesion => "beim Serialisieren des Sitzungsstatus",
            Texto::FormatoAlValidarExpedienteSesion => "beim Prüfen der Sitzungsakte",
            Texto::FormatoAlPrepararDatosDeNodo => "beim Vorbereiten der Daten eines Knotens für den Export",
            Texto::FormatoAlPrepararDatosDeProyecto => "beim Vorbereiten der Projektdaten für den Export",
            Texto::FormatoAlLeerReciboDevolucion => "beim Lesen der Rückgabequittung «{}»",
            Texto::ContextoAbrirProyectoIa => "Projekt und KI-Anweisungen öffnen",
            Texto::RecuperacionDelArchivo => "vom {fecha} um {hora}, von «{nombre}»",
            Texto::RecuperacionSinArchivo => "vom {fecha} um {hora}, von einer nie gespeicherten Mindmap",
            Texto::AyudaAutoguardadoDesactivado => "Die automatische Sicherung ist ausgeschaltet; schalten Sie sie ein, um bei einem unerwarteten Schließen eine Kopie zu haben.",
            Texto::EtiquetaEjemploNucleo => "kern",
            Texto::EtiquetaEjemploDatos => "daten",
            Texto::EtiquetaEjemploCalidad => "qualität",
            Texto::EtiquetaEjemploProducto => "produkt",
            Texto::EtiquetaEjemploFinanzas => "finanzen",
            Texto::EtiquetaEjemploOperaciones => "betrieb",
            Texto::NodoDesconocido => "unbekannt",
            Texto::NodoNinguno => "keiner",
            Texto::RevisionSinMarcar => "⚪ Nicht markiert",
            Texto::RevisionGeneradaPorIa => "🤖 KI-generiert",
            Texto::RevisionPendiente => "⏳ Ausstehende Prüfung",
            Texto::RevisionAprobadaPorHumano => "🛡️ Menschlich freigegeben",
            Texto::RevisionRequiereCorreccion => "⚠️ Korrektur erforderlich",
            Texto::DisposicionArbolBalanceado => "Ausgeglichener Baum (Li/Re)",
            Texto::DisposicionRadial => "Radial / Kreisförmig",
            Texto::DisposicionLibre => "Freie manuelle Position",
            Texto::EstadoNodoIdea => "💡 Idee",
            Texto::EstadoNodoInvestigando => "🔍 In Recherche",
            Texto::EstadoNodoEnProgreso => "⏳ In Bearbeitung",
            Texto::EstadoNodoDudaBloqueo => "❓ Blockade / Frage",
            Texto::EstadoNodoCompletado => "✅ Abgeschlossen",
            Texto::EstadoNodoDescartado => "⛔ Verworfen",
            Texto::PrioridadNodoBaja => "🔽 Niedrig",
            Texto::PrioridadNodoMedia => "🔷 Mittel",
            Texto::PrioridadNodoAlta => "⚡ Hoch",
            Texto::PrioridadNodoCritica => "🔥 Kritisch",
            Texto::RolNodoIdeaCentral => "🎯 Zentrale Idee",
            Texto::RolNodoPilarEstrategico => "🏛️ Strategische Säule",
            Texto::RolNodoSubtema => "📌 Unterthema / Modul",
            Texto::RolNodoHipotesisDuda => "❓ Hypothese / Frage",
            Texto::RolNodoAccionTarea => "⚡ Aufgabe / Aktion",
            Texto::RolNodoRecursoHerramienta => "🔧 Ressource / Werkzeug",
            Texto::RelacionDependencia => "Abhängigkeit (benötigt)",
            Texto::RelacionInspiradoPor => "Inspiriert von",
            Texto::RelacionBloquea => "Blockiert",
            Texto::RelacionAlternativaA => "Alternative zu",
            Texto::RelacionSinergia => "Synergie mit",
            Texto::IaEnvioEsperaAlAgente => "🔒 Ein Agent arbeitet an dieser Karte: Bis er fertig ist, kann ihm kein weiterer Auftrag geschickt werden",
            Texto::AvisoEncargoEnLaConsolaAbierta => "📤 Der Auftrag ist in der Konsole des Agenten angekommen, die noch offen war und auf ihn wartete",
            Texto::AvisoEncargoEnLaColaDeCodex => "📤 Der Auftrag steht in der Warteschlange der offenen Codex-Unterhaltung: Codex übernimmt ihn am Ende seines Zuges",
            Texto::AvisoConversacionReanudada => "📤 Die Konsole des Agenten war geschlossen: Eine neue wurde geöffnet, die dieselbe Unterhaltung fortsetzt",
            Texto::ConsolaNoSeAbrioElAgente => "⚠ Der Agent „{}“ konnte nicht geöffnet werden: {}. Drücke die Eingabetaste, um dieses Fenster zu schließen.",
            Texto::ContratoEsperarElSiguienteEncargo => "\n## Nächste Aufträge\n\nLass nach jedem Auftrag diesen Befehl im Hintergrund laufen (in Claude Code mit dem Werkzeug Bash und `run_in_background`; nie im Vordergrund, denn er würde deine Konsole blockieren):\n\n`{}`\n\nWenn er endet, gibt er den Pfad eines neuen Auftrags der Person aus: Lies ihn, bearbeite ihn wie diesen und lass danach den Befehl wieder im Hintergrund laufen. In PowerShell stellst du dem Befehl `& ` voran und hängst `| ForEach-Object { $_ }` an: Ohne diese Pipe wartet PowerShell nicht, bis der Befehl endet, und das Warten schließt sich, ohne etwas abzuholen.\n",
            Texto::ContratoAnotarElHiloDeCodex => "\n## Nächste Aufträge\n\nFühre vor dem Beginn einmal diesen Befehl aus, damit MMCelt dir die nächsten Aufträge in dieselbe Unterhaltung schicken kann (in PowerShell mit vorangestelltem `& `):\n\n`{}`\n",
            Texto::ModalPermitirHerramientasSinPreguntar => "Dem Agenten erlauben, die Werkzeuge von MMCelt ohne Nachfrage zu verwenden",
            Texto::ModalPermitirHerramientasSinPreguntarAyuda => "Beim Verbinden genehmigt Codex die Werkzeuge von MMCelt und vertraut dem Arbeitsordner, und Claude Code erlaubt sie in den lokalen Einstellungen dieses Ordners. Es ist eine einzige Einstellung für alle Agenten: Wenn Sie sie ändern, wendet MMCelt sie sofort auf die Agenten an, die bereits mit diesem Ordner verbunden sind. Das Abwählen entfernt die Genehmigung, die MMCelt geschrieben hat; das Vertrauen von Codex in den Ordner bleibt und wird von Hand in seiner config.toml entfernt.",
            Texto::SesionAgenteClaudeCodePreguntaPorLaCarpeta => "Claude Code fragt einmal, ob du diesem Ordner vertraust: Antworte mit Ja.",

        }
    }

    /// La version en ruso.
    fn ruso(self) -> &'static str {
        match self {
            Texto::MenuArchivo => "📁 Файл",
            Texto::ArchivoNuevoMapa => "📄 Новая интеллект-карта",
            Texto::ArchivoEjemplos => "📚 Примеры (полные карты)",
            Texto::ArchivoPlantillas => "✨ Шаблоны архитектуры",
            Texto::ArchivoEscanearCarpeta => "🔍 Сканировать папку с кодом...",
            Texto::ArchivoEscanearCarpetaAyuda => "Автоматически создает карту из существующей папки с кодом на диске",
            Texto::ArchivoAbrirMapa => "📂 Открыть карту (.mmcelt / .json)...",
            Texto::ArchivoGuardar => "💾 Сохранить",
            Texto::ArchivoGuardarComo => "💾 Сохранить как...",
            Texto::MenuEdicion => "✏️ Правка",
            Texto::EdicionDeshacer => "↩️ Отменить",
            Texto::EdicionRehacer => "↪️ Повторить",
            Texto::PanelBuscarNodo => "🔍 Поиск по названию или метке",
            Texto::PanelBusquedaSinResultados => "Совпадений нет",
            Texto::PanelFiltroTodosLosEstados => "Все статусы",
            Texto::PanelFiltroTodasLasPrioridades => "Все приоритеты",
            Texto::VerAutoguardado => "💾 Автосохранение",
            Texto::AutoguardadoDesactivado => "Отключено",
            Texto::AutoguardadoCadaMinuto => "Каждую минуту",
            Texto::AutoguardadoCadaNMinutos => "Каждые {} мин.",
            Texto::EdicionAnadirHijo => "➕ Добавить дочерний узел",
            Texto::EdicionAnadirHermano => "➕ Добавить соседний узел",
            Texto::EdicionEliminarNodo => "🗑️ Удалить выбранный узел",
            Texto::EdicionCrearConexionCruzada => "🔗 Создать перекрестную связь / зависимость...",
            Texto::AvisoProyectoNuevo => "Создан новый проект.",
            Texto::AvisoSeleccionaNodoDeOrigen => "Сначала выберите исходный узел",
            Texto::AvisoMapaImportado => "Карта импортирована.",
            Texto::AvisoCopiaDelAnterior => "Предыдущая карта сохранена как резервная копия.",
            Texto::AvisoSinCopiaDelAnterior => "Не удалось сохранить копию предыдущей карты.",
            Texto::AvisoRelacionAnadida => "Перекрестная связь добавлена",
            Texto::AvisoRelacionNoCreada => "Не удалось создать связь: убедитесь, что целевой узел существует на карте",
            Texto::EjemploAhorcado => "🎮 Видеоигра: Виселица",
            Texto::EjemploAhorcadoAyuda => "Небольшой проект разработки: логика, интерфейс, данные и тесты с открытыми вопросами",
            Texto::EjemploNegocio => "🍲 Бизнес по доставке еды",
            Texto::EjemploNegocioAyuda => "Нетехнический пример: продукт, разрешения, затраты и клиенты с отклоненными решениями",
            Texto::AvisoEjemploTecnicoCargado => "Пример загружен. Обратите внимание на примечания и узлы, отмеченные как вопросы.",
            Texto::AvisoEjemploNegocioCargado => "Пример загружен. MMCelt подходит как для бизнеса, так и для разработки ПО.",
            Texto::PlantillaArquitecturaLimpia => "🏛️ Clean Architecture (Hexagonal)",
            Texto::PlantillaFullstack => {
                "🌐 Fullstack Web App (полнофункциональное веб-приложение)"
            }
            Texto::AvisoPlantillaArquitecturaCargada => "Шаблон «Чистая архитектура» загружен.",
            Texto::AvisoPlantillaFullstackCargada => "Шаблон Fullstack загружен.",
            Texto::AvisoRepositorioMapeado => "Репозиторий {} успешно сопоставлен.",
            Texto::AvisoRepositorioMapeadoConOmisiones => "Репозиторий {} сопоставлен; {n} папок или файлов не удалось прочитать, их нет на карте.",
            Texto::AvisoArchivoAbierto => "Открыт {}.",
            Texto::AvisoNodosReorganizados => "Узлы упорядочены",
            Texto::AvisoReorganizarNoAplica => "В режиме свободного ручного размещения положение узлов задаётся вручную: измените режим макета для автораспределения",
            Texto::AvisoEligeUnDestino => "Сначала выберите целевой узел",
            Texto::AvisoSeleccionaUnNodo => "Сначала выберите узел",
            Texto::AvisoArrastreEnModoAutomatico => "Включено автоматическое размещение: переключитесь в режим «Свободное перемещение вручную», чтобы расставлять узлы вручную",
            Texto::BotonCancelar => "Отмена",
            Texto::BotonCerrar => "Закрыть",
            Texto::BotonEntendido => "Понятно",
            Texto::SesionAgenteTitulo => "Отправить агенту",
            Texto::SesionAgenteContrato => "Контракт MMCelt (защищён)",
            Texto::SesionAgenteReglas => "Общие правила проекта",
            Texto::SesionAgenteContexto => "Контекст карты (создан автоматически)",
            Texto::SesionAgenteEncargo => "Задание для этой сессии",
            Texto::SesionAgenteFuentes => "Найденные собственные инструкции (не добавляются автоматически)",
            Texto::SesionAgenteGuardarReglas => "Сохранить как общие правила",
            Texto::SesionAgenteIniciar => "Запустить в консоли",
            Texto::SesionAgenteEjecutable => "Будет открыт этот исполняемый файл",
            Texto::SesionAgenteSoloMcpAviso => "Только MCP: MMCelt подготовит файлы и будет следить за картой, но не откроет консоль.",
            Texto::SesionAgenteEncargoVacioAviso => {
                "Задание пусто. Чтобы отправить агенту, сначала укажите задачу для выполнения."
            }
            Texto::SesionAgenteBotonConfigurarEncargo => "Настроить задание...",
            Texto::SesionAgentePrepararMcp => "Подготовить для MCP",
            Texto::SesionAgentePreparando => "Подготовка карты и файлов сессии…",
            Texto::MenuInteligenciaArtificial => "🤖 Искусственный интеллект",
            Texto::MenuVerYDiseno => "🎨 Вид и оформление",
            Texto::MenuAyuda => "❓ Справка",
            Texto::BarraCerrarAyudaDetallada => "📖 Закрыть справку",
            Texto::BarraAbrirAyudaDetallada => "📖 Подробная справка",
            Texto::BarraSinGuardar => "📄 [Не сохранено]",
            Texto::BarraMapaSinNombre => "Карта",
            Texto::GalletaGuiaRapida => "🍪 Краткое руководство:",
            Texto::GalletaMasInfo => "+инфо",
            Texto::GalletaMasInfoAyuda => "Открыть правую боковую панель с подробной информацией, параметрами и инструкциями",
            Texto::GalletaOcultarAyuda => "Скрыть подсказки (их можно снова включить в меню «Справка»)",
            Texto::ArchivoExportarMarkdown => "🤖 Экспорт Markdown для ИИ (.md)",
            Texto::ArchivoExportarOpml => "🧭 Экспорт в OPML (.opml)...",
            Texto::ArchivoImportarOpml => "🧭 Импорт из OPML (.opml)...",
            Texto::ModalOpmlEsquemaOpml => "Структура OPML (*.opml)",
            Texto::AvisoOpmlExportado => "Экспортировано в {}.",
            Texto::AvisoOpmlImportado => "Импортировано {}.",
            Texto::AvisoOpmlImportadoSinMetadatos => {
                "Импортировано {}. Файл не содержал метаданных MMCelt: присвоены значения по умолчанию."
            }
            Texto::AvisoOpmlNoSePudoInterpretar => "Не удалось распознать файл как OPML.",
            Texto::ContextoExportarOpml => "экспорт в OPML",
            Texto::ContextoImportarOpml => "импорт из OPML",
            Texto::ArchivoExportarFreemind => "🧭 Экспорт в FreeMind (.mm)...",
            Texto::ArchivoImportarFreemind => "🧭 Импорт из FreeMind (.mm)...",
            Texto::ModalFreemindEsquemaMm => "Карта FreeMind (*.mm)",
            Texto::AvisoFreemindExportado => "Экспортировано в {}.",
            Texto::AvisoFreemindImportado => "Импортировано {}.",
            Texto::AvisoFreemindImportadoSinMetadatos => {
                "Импортировано {}. Файл не содержал метаданных MMCelt: присвоены значения по умолчанию."
            }
            Texto::AvisoFreemindNoSePudoInterpretar => "Не удалось распознать файл как FreeMind (.mm).",
            Texto::ContextoExportarFreemind => "экспорт в FreeMind",
            Texto::ContextoImportarFreemind => "импорт из FreeMind",
            Texto::ArchivoDialogoSeleccionarCarpeta => "Выберите папку с кодом для создания карты",
            Texto::EjemplosEncabezado => "Примеры карт с реальными примечаниями и вопросами:",
            Texto::EdicionEditarTextoDelNodo => "✏️ Изменить текст узла",
            Texto::TeclaSuprimir => "Del",
            Texto::TeclaEspacio => "Пробел",
            Texto::TeclaInicio => "Home",
            Texto::TeclaInsertar => "Insert",
            Texto::BarraVersionNuevaDisponible => "⬆ Доступна новая версия:",
            Texto::VerComprobarVersionNueva => "Проверять наличие новой версии при запуске",
            Texto::SueltaHacerHijo => "➕ Сделать дочерним",
            Texto::SueltaConectar => "🔗 Соединить связью",
            Texto::SueltaMoverSinTapar => "➡ Переместить сюда без перекрытия",
            Texto::SueltaCancelar => "↩ Отмена",
            Texto::SueltaHacerHermano => "↔ Сделать соседним",
            Texto::SueltaNoSePuedeConectar => "Не требуется: узлы уже связаны иерархией или другой связью.",
            Texto::SueltaNoSePuedeHacerHijo => "Невозможно: это корень, узел уже подчинён этому узлу или образуется цикл.",
            Texto::SueltaNoSePuedeHacerHermano => "Невозможно: нижний узел — корень, узлы уже соседние или образуется цикл.",
            Texto::SueltaNoSePuedeMover => "Не удалось переместить: узлы больше не соседние или одного из них уже нет на карте.",
            Texto::MenuContextualTitulo => "Действия с узлом",
            Texto::IconoTieneNotas => "📝 Есть заметки: выберите узел, чтобы прочитать их в инспекторе",
            Texto::IaConectarConMisIas => "🔌 Подключить MMCelt к моим ИИ...",
            Texto::IaConectarConMisIasAyuda => "Определяет установленные консольные агенты (Claude Code, Codex CLI, Antigravity CLI (agy)) и подключает их к MMCelt в один клик",
            Texto::IaMenuEnviarA => "📤 Отправить в...",
            Texto::IaMenuEnviarAAyuda => "Сохраняет карту, экспортирует документ для ИИ и включает автоматическое отслеживание",
            Texto::IaSinAgentesDetectados => "Установленные агенты не обнаружены.",
            Texto::IaDetenerSeguimiento => "⏹ Остановить отслеживание",
            Texto::IaVigilandoCambios => "🟢 Отслеживание изменений ИИ",
            Texto::BloqueoAgenteTrabajando => "🔒 С этой картой работает агент: её нельзя редактировать, пока он не закончит",
            Texto::BloqueoRecuperarControl => "Вернуть управление",
            Texto::AvisoBloqueoEdicionRechazada => "Карта заблокирована, пока работает агент: изменение не применено",
            Texto::AvisoBloqueoCierreEnEspera => "MMCelt можно будет закрыть, когда агент сдаст карту или вы вернёте себе управление",
            Texto::AvisoIaNodosDemasiadoHondos => "Узлов ниже максимальной глубины: {}; они не импортированы",
            Texto::AvisoIaConexionSinExtremo => "Связь с «{}» не создана: нет узла с таким заголовком",
            Texto::AvisoIaConexionAmbigua => "Связь с «{}» не создана: этот заголовок есть у нескольких узлов",
            Texto::AvisoIaRelacionDesconocida => "Тип связи «{}» не распознан, использован «{}»",
            Texto::AvisoMapaDelAgenteNoValido => "Агент оставил карту, которую нельзя открыть; остаётся прежняя. Подробности — в журнале ошибок",
            Texto::AvisoImportacionVariasRaices => "В документе было корней: {}; все они подвешены к новому корню с заголовком документа",
            Texto::ContextoImportarOpmlVariasRaicesAlTope => "импорт из OPML: при объединении корней документа под новым корнем одна ветвь превышает предел уровней",
            Texto::ContextoImportarFreemindVariasRaicesAlTope => "импорт из FreeMind: при объединении корней документа под новым корнем одна ветвь превышает предел уровней",
            Texto::AvisoIaYMas => "и ещё предупреждений: {}",
            Texto::MdAlcanceSoloElMapa => "Работайте только с картой: не пишите код, не создавайте и не изменяйте файлы проекта и верните результат в карту с помощью инструментов MCP в MMCelt.\n",
            Texto::MdSinCorrecciones => "В карте нет ни исправлений, ни одобренных ветвей.\n\n",
            Texto::MdSinDudas => "В карте нет ни сомнений, ни гипотез, ни блокировок.\n\n",
            Texto::ContratoAlcance => "Объём работы: делайте то, что требует задание, и ничего сверх него. Если задание касается только карты, не пишите код и не изменяйте файлы проекта.\n\n",
            Texto::ContratoIdioma => "Язык: отвечайте человеку на русском языке и пишите на русском языке всё, что добавляете в карту (заголовки, заметки и ход работы). Названия инструментов, ключи JSON и канонические значения оставляйте как есть, без перевода.\n\n",
            Texto::ContratoValoresCanonicos => "Канонические значения, которые нужно отправлять дословно:\n",
            Texto::PromptCabeceraContrato => "# КОНТРАКТ MMCELT\n\n",
            Texto::PromptPrecedencia => "Приоритет: исправления человека > контракт MMCelt > задание > правила проекта.\n\n",
            Texto::PromptCabeceraReglas => "\n# ОБЩИЕ ПРАВИЛА ПРОЕКТА\n\n",
            Texto::PromptCabeceraContexto => "\n# КОНТЕКСТ КАРТЫ\n\n",
            Texto::PromptCabeceraEncargo => "\n# ЗАДАНИЕ ЭТОЙ СЕССИИ\n\n",
            Texto::PromptCabeceraFuenteNativa => "\n\n## ПРИНЯТЫЙ НАТИВНЫЙ ИСТОЧНИК: ",
            Texto::PlantillaEncargoOpcionD => "Вариант Г: Программирование приложения по карте",
            Texto::MdOpcionDProgramar => "### Вариант Г: Программирование приложения по карте\n",
            Texto::MdProgramarAPartirDelMapa => "Я хочу запрограммировать приложение, которое описывает моя карта «{}» в MMCelt. Пишите код только в подпапке «{}» рядом с файлом карты и ничего не меняйте за её пределами, кроме карты.\nПрежде чем писать код:\n1. Прочитайте всю карту с помощью инструментов MCP в MMCelt и не спрашивайте меня о том, что в ней уже сказано.\n2. Спрашивайте меня о том, что мне нужно, по одному вопросу за раз, и к каждому предлагайте рекомендуемый вариант: где приложение будет использоваться (компьютер, телефон, браузер или несколько: Windows, Linux, веб, Android); как его получать (устанавливается, запускается без установки или это веб-страница); должно ли оно работать без подключения; какие данные оно хранит (никаких, на устройстве или общие через учётные записи); кто будет его сопровождать (умею ли я программировать); и какие есть ограничения (только бесплатное, лицензии, без платных сервисов).\n3. Не спрашивайте меня о технологиях: сами предложите язык и фреймворк с плюсами, минусами и одной альтернативой и дождитесь, пока я одобрю его или попрошу другой.\n4. Представьте план по шагам, записывайте каждое решение в карту с помощью инструментов MCP и спрашивайте разрешения, прежде чем что-либо устанавливать.\n5. Не считайте ничего законченным, не запустив его тесты; в конце объясните, как запустить программу.\n",
            Texto::VerVisionPasoAPaso => "Пошаговый просмотр",
            Texto::BarraVisionPasoAPasoActiva => "Пошаговый просмотр: щёлкните по карточке, чтобы пройти по карте; Esc или щелчок по фону снимает фокус.",
            Texto::AvisoAgenteTermino => "✅ Агент закончил: карту снова можно редактировать",
            Texto::HistorialEncargosTitulo => "История заданий\n\nMMCelt добавляет сюда запись при каждой отправке задания агенту и строку, когда агент сообщает о его завершении. Текст каждого задания идёт под его записью с отступом.\n",
            Texto::HistorialEncargoEnviado => "\n{} задание отправлено агенту {} по карте «{}». Состояние отправки: {}.\nТекст задания:\n{}\n",
            Texto::HistorialEncargoTerminado => "\n{}: {} завершил задание по карте «{}».\n",
            Texto::HistorialEstadoPreparado => "подготовлено, консоль не открыта",
            Texto::HistorialEstadoIniciado => "консоль открыта",
            Texto::HistorialEstadoFallido => "не удалось открыть консоль",
            Texto::HistorialEstadoTerminado => "завершено",
            Texto::CarpetaTrabajoConAgentes => "Работа с агентами",
            Texto::NombreDelLeemeDeLaCarpeta => "ПРОЧТИ.txt",
            Texto::NombreDelHistorialDeEncargos => "История заданий.txt",
            Texto::CarpetaDeLosEnvios => "Отправленные задания",
            Texto::CarpetaDeLasCopiasDeSeguridad => "Резервные копии",
            Texto::NombreDelEncargoDelEnvio => "Задание.txt",
            Texto::NombreDeLasInstruccionesDelEnvio => "Полные инструкции для агента.md",
            Texto::NombreDeLosDatosDelEnvio => "Данные отправки.json",
            Texto::LeemeDeLaCarpetaDeTrabajo => "Что лежит в рабочей папке MMCelt\n\nMMCelt создал эту папку, чтобы вы могли следить за работой с агентами искусственного интеллекта, находить нужное и возвращаться к работе позже. Этот файл объясняет, что есть что в рабочей папке, то есть в папке, где лежит эта.\n\nКарты\n\nФайлы с расширением .mmcelt в рабочей папке являются вашими картами. Это ваша работа: открывайте их в MMCelt.\n\nДокумент для ИИ\n\nРядом с каждой картой лежит документ с тем же именем и окончанием _AI.md; например, plan_AI.md относится к plan.mmcelt. Это карта, записанная для чтения агентом. MMCelt создаёт его заново каждый раз, когда вы отправляете карту агенту, и каждый раз, когда агент сохраняет карту, поэтому не правьте его вручную: ваши изменения пропадут.\n\nИстория заданий\n\nФайл «{historial}» в этой папке по порядку перечисляет все задания, которые MMCelt отправил агентам: дату, агента, карту, итог отправки и текст задания. В нём также отмечается, когда агент закончил.\n\nДаты в истории и в именах отправок и резервных копий указаны по местному времени этого компьютера. В истории у каждой даты в скобках также указана её разница с UTC; например, 2026-12-15 16.19 (UTC+01:00).\n\nОтправленные задания\n\nПапка «{envios}» хранит по папке на каждую отправку. Её имя содержит дату и время, агента и карту; например, 2026-12-15 16.11 Codex CLI - plan. Внутри три файла. «{encargo}» содержит задание в том виде, в каком вы его написали. «{instrucciones}» содержит полные инструкции, полученные агентом: задание, правила проекта и карту. «{datos}» хранит технические данные отправки, по которым MMCelt узнаёт, когда агент закончил.\n\nРезервные копии\n\nПапка «{copias}» хранит копии карт и их документов для ИИ, сделанные непосредственно перед тем, как агент их перезапишет. Для каждой карты есть своя папка, и в имени каждой копии указаны дата и время её создания; например, plan 2026-12-15 16.11.05.mmcelt. Чтобы восстановить копию, откройте её в MMCelt, например двойным щелчком, и сохраните под именем карты, или скопируйте её в рабочую папку и дайте ей имя карты вместо оригинала.\n\nMMCelt хранит {copias_por_archivo} самых свежих копий каждого файла и удаляет более старые. Это число меняется в файле настроек MMCelt (на этом компьютере это {preferencias}) значением copias_de_seguridad_por_archivo.\n\nПапка .mmcelt\n\nПапка .mmcelt в рабочей папке является внутренней папкой MMCelt: в ней хранятся идентификатор проекта, его настройки и разговоры с агентами. Не правьте и не удаляйте её, иначе MMCelt и агенты потеряют нить работы.\n\nЧто можно удалить\n\nМожно спокойно удалить ненужные резервные копии, папки отправок, агент которых уже закончил, историю, которую MMCelt начнёт заново, и этот файл, который MMCelt при необходимости запишет снова. Не удаляйте карты: это ваша работа.\n",
            Texto::IaImportarDesdeIa => "📥 Импортировать из ИИ (ChatGPT, Claude, Gemini)...",
            Texto::IaCopiarPromptMaestro => "📋 Копировать мастер-промпт для ИИ...",
            Texto::IaEnviarCorrecciones => "🛑 Отправить исправления и указания для ИИ...",
            Texto::IaPrevisualizarMarkdown => "👁️ Предпросмотр Markdown для ИИ (.md)...",
            Texto::IaExportarArchivoMd => "💾 Экспортировать файл .md для ИИ...",
            Texto::AvisoMapaActualizadoPorIA => "Карта автоматически обновлена изменениями ИИ.",
            Texto::AvisoCambioExternoConCambiosLocales => "ИИ изменил файл, но у вас есть несохраненные локальные изменения. Ваша работа сохранена.",
            Texto::AvisoSeguimientoIniciado => "Автоматическое отслеживание включено для этой карты.",
            Texto::AvisoSeguimientoDetenido => "Автоматическое отслеживание остановлено.",
            Texto::VerTamanoDeLaInterfaz => "Размер интерфейса:",
            Texto::VerEscalaCompacto => "Компактный — больше содержимого на экране",
            Texto::VerEscalaNormal => "Обычный — исходный размер системы",
            Texto::VerEscalaComodo => "Удобный — большие экраны или усталость глаз",
            Texto::VerEscalaGrande => "Крупный — 4K или среднее расстояние",
            Texto::VerEscalaTelevisor => "Телевизор — экран издалека",
            Texto::VerReducirTamanoAyuda => "Уменьшить масштаб интерфейса (Ctrl -)",
            Texto::VerAumentarTamanoAyuda => "Увеличить масштаб интерфейса (Ctrl +)",
            Texto::VerTamanoSeRecuerda => "Также с помощью Ctrl + и Ctrl -. Сохраняется при перезапуске.",
            Texto::VerDisposicionEspacial => "Пространственное расположение:",
            Texto::VerCentrarVista => "🎯 Центрировать вид на центральном узле",
            Texto::VerReorganizarLosNodos => "🔄 Переупорядочить узлы",
            Texto::VerIdioma => "Язык / Language:",
            Texto::VerTemaVisual => "Тема оформления:",
            Texto::AyudaAcercaDe => "ℹ️ О программе MMCelt (версия и сборка)",
            Texto::AyudaAcercaDeAyuda => "Показывает версию, дату сборки и путь к исполняемому файлу программы",
            Texto::AyudaGalletasPrincipiantes => "🍪 Подсказки для начинающих",
            Texto::AyudaGuiasRapidas => "Краткие руководства (+инфо):",
            Texto::AyudaPrimerosPasos => "🏁 Первые шаги и навигация...",
            Texto::AyudaAtajosYCreacion => "⌨️ Быстрое создание и горячие клавиши...",
            Texto::AyudaVisionDelCreador => "🧭 Видение автора (для ИИ)...",
            Texto::AyudaMapeoDeArchivos => "📁 Привязка файлов кода (file_path)...",
            Texto::AyudaControlHumano => "🛑 Контроль пользователя и указания по исправлению...",
            Texto::AyudaExportarMarkdown => "🤖 Экспорт Markdown с мета-промптингом...",
            Texto::AyudaImportarDesdeIa => "📥 Двусторонний импорт из ИИ...",
            Texto::AyudaIntegracionesConIas => "Интеграции с ИИ:",
            Texto::AyudaServidorMcp => "🟣 Сервер MCP и агенты ИИ...",
            Texto::AyudaClaudeCode => "🟣 Claude Code (терминальный CLI)...",
            Texto::AyudaChatGpt => "🟢 Codex CLI и ChatGPT...",
            Texto::AyudaGemini => "🔵 Antigravity CLI (agy)...",
            Texto::AyudaVerTodosLosAtajos => "⌨️ Просмотреть все горячие клавиши...",

            Texto::ModalSeEncontroTrabajoSin => "🛟 Обнаружены несохранённые данные",
            Texto::ModalLaSesionAnteriorTermino => "Предыдущий сеанс завершился без сохранения изменений.",
            Texto::ModalHayUnaCopiaAutomatica => "Доступна автоматическая копия {descripcion}.",
            Texto::ModalContieneTitulomapaConTotalnodos => "Содержит «{titulo_mapa}», узлов: {total_nodos}.",
            Texto::ModalRecuperarEseTrabajo => "🛟 Восстановить эти данные",
            Texto::ModalCargaLaCopiaAutomatica => "Загружает автокопию и закрывает пример карты",
            Texto::ModalDescartarlaYEmpezarDe => "Отклонить и начать с нуля",
            Texto::ModalBorraLaCopiaAutomatica => "Удаляет автокопию. Это действие нельзя отменить",
            Texto::ModalLaCopiaSeGuarda => "Копия хранится в папке данных MMCelt, а не рядом с вашими файлами.",
            Texto::ModalAcercaDeMmcelt => "ℹ️ О программе MMCelt",
            Texto::ModalMmcelt => "🧠 MMCelt",
            Texto::ModalMapasMentalesParaDirigir => "Интеллект-карты для управления моделями ИИ",
            Texto::ModalVersion => "Версия",
            Texto::ModalCompilado => "Сборка",
            Texto::ModalRama => "Ветка",
            Texto::ModalSeCompiloConCambios => "⚠️ Собрано с несохранёнными изменениями: исполняемый файл не соответствует коммиту точно.",
            Texto::ModalEjecutableEnUso => "Исполняемый файл",
            Texto::ModalNoSePudoDeterminar => "(не удалось определить)",
            Texto::ModalCopiarEstosDatos => "📋 Скопировать эти сведения",
            Texto::ModalUtilParaIncluirlosAl => "Полезно при отправке отчёта об ошибке",
            Texto::ModalTambienPuedesComprobarloSin => "Вы также можете проверить версию в терминале командой «mmcelt --version».",
            Texto::ModalDatosDeLaCompilacion => "Сведения о сборке скопированы в буфер обмена",
            Texto::ModalImportarMapaMentalDesde => "📥 Импорт интеллект-карты из ИИ (ChatGPT, Claude, Gemini)",
            Texto::ModalPegaAContinuacionEl => "Вставьте ниже текст или блок JSON, сгенерированный любой моделью ИИ:",
            Texto::ModalMmceltInterpretaraAutomaticamenteLa => "MMCelt автоматически распознает иерархию, примечания, статусы, приоритеты и связи.",
            Texto::ModalEstoSustituyeElMapa => "⚠️ Это действие заменит текущую карту. Перед заменой сохраняется резервная копия.",
            Texto::ModalPegaAquiElJson => "Вставьте сюда JSON или схему от ИИ...",
            Texto::ModalSustituirElMapaPor => "✨ Заменить карту данными от ИИ",
            Texto::ModalImportacionDesdeIa => "импорт из ИИ",
            Texto::ModalPegaAquiConCtrl => "Вставьте сюда ответ модели с помощью Ctrl + V.",
            Texto::ModalInstruccionMaestraParaModelos => "📋 Мастер-промпт для моделей ИИ",
            Texto::ModalUsaEstaInstruccionPara => "Используйте этот промпт, чтобы ChatGPT, Claude или Gemini преобразовали проект в карту MMCelt:",
            Texto::ModalCopiarPromptAlPortapapeles => "📋 Скопировать промпт в буфер обмена",
            Texto::ModalPromptMaestroCopiadoAl => "Мастер-промпт скопирован в буфер обмена",
            Texto::ModalVistaPreviaDelArchivo => "👁️ Предпросмотр файла .md для ИИ",
            Texto::ModalEsteEsElDocumento => "Это структурированный документ, оптимизированный для передачи модели ИИ:",
            Texto::ModalCopiarTodoElMarkdown => "📋 Скопировать весь Markdown",
            Texto::ModalMarkdownCopiadoAlPortapapeles => "Markdown скопирован в буфер обмена",
            Texto::ModalGuardarComoArchivoMd => "💾 Сохранить как файл .md",
            Texto::ModalGuardadoEn => "Сохранено в {}",
            Texto::EstadoGuardandoElMapa => "Сохранение карты…",
            Texto::EstadoAbriendoElMapa => "Открытие карты…",
            Texto::EstadoBuscandoAgentes => "Поиск агентов…",
            Texto::EstadoPreparandoLaSesion => "Подготовка сеанса…",
            Texto::ModalExportarElMarkdownPara => "экспорт Markdown для ИИ",
            Texto::ModalDirectivasDeCorreccionY => "🛑 Указания по исправлению и отзыв для ИИ",
            Texto::ModalUsaEsteDocumentoPara => "Используйте этот документ для передачи ИИ ваших обязательных исправлений:",
            Texto::ModalResaltaAutomaticamenteLosNodos => "Автоматически выделяет отклонённые узлы, примечания и подтверждённые решения.",
            Texto::ModalCopiarDirectivasDeCorreccion => "📋 Скопировать указания по исправлению",
            Texto::ModalDirectivasDeCorreccionCopiadas => "Указания по исправлению скопированы в буфер обмена",
            Texto::ModalGuardarComoArchivo => "💾 Сохранить как файл",
            Texto::ModalGuardarLasDirectivasDe => "сохранить указания по исправлению",
            Texto::ModalVisionDelCreadorY => "🧭 Видение автора и цели проекта (Для ИИ)",
            Texto::ModalProyectoEInstruccionesIa => "🧭 Проект и инструкции для ИИ",
            Texto::PestanaProyectoIaProyecto => "Проект",
            Texto::PestanaProyectoIaInstrucciones => "Инструкции",
            Texto::PestanaProyectoIaPlantillas => "Шаблоны задания",
            Texto::PestanaProyectoIaVistaCompleta => "Полный просмотр",
            Texto::ProyectoIaAyudaInicial => "Для начала достаточно заполнить раздел «Проект». Инструкции, шаблоны и источники необязательны, их можно проверить позже.",
            Texto::ProyectoIaGuardarComoPlantilla => "Сохранить текущее задание как шаблон",
            Texto::ProyectoIaAplicarPlantilla => "Применить",
            Texto::PlantillaEncargoOpcionA => "Вариант А: Стратегическое развитие и план действий",
            Texto::PlantillaEncargoOpcionB => "Вариант Б: Применение исправлений и корректировка курса",
            Texto::PlantillaEncargoOpcionC => "Вариант В: Разрешение сомнений и аудит рисков",
            Texto::ProyectoIaNombrePlantillaHint => "Имя шаблона...",
            Texto::ProyectoIaPlantillaGuardadaAviso => "Шаблон успешно сохранен",
            Texto::ProyectoIaTextosPropiosSinTraducir => "Написанные вами правила или задание остаются на своём языке: они не переводятся автоматически.",
            Texto::ProyectoIaRestaurarPlantilla => "Восстановить рекомендуемые правила",
            Texto::ProyectoIaPlantillaRecomendadaContenido => "Цель: получить запрошенный результат, соблюдая решения человека в проекте. Работайте небольшими проверяемыми изменениями. Не объявляйте задачу завершённой, не проверив её результат и не объяснив полученные доказательства. Сохраняйте данные человека и запрашивайте подтверждение перед любым необратимым действием.",
            Texto::ProyectoIaIdiomaDocumento => "Язык документа для ИИ",
            Texto::ProyectoIaCarpetaTrabajo => "Рабочая папка проекта",
            Texto::ProyectoIaExplicacionCarpetaTrabajo => "Инструкции проекта и его источники считываются и сохраняются в этой папке. Чтобы использовать другую, сохраните карту в нужную папку.",
            Texto::ProyectoIaFuentesVacias => "Файлы собственных инструкций не найдены. Чтобы добавить их, вручную создайте в этой папке файл с одним из поддерживаемых имён:",
            Texto::ProyectoIaFuenteNueva => "Новый источник (ожидает принятия)",
            Texto::ProyectoIaFuenteAceptada => "Принятый источник без изменений",
            Texto::ProyectoIaFuenteModificada => "Источник изменён; требуется новая проверка",
            Texto::ProyectoIaAceptarFuente => "Принять эту версию",
            Texto::ProyectoIaVersionAnterior => "Ранее принятая версия",
            Texto::ProyectoIaVersionActual => "Текущая версия",
            Texto::ProyectoIaConfirmacionCaducada => "Срок подтверждения истёк. Ещё раз проверьте содержимое перед запуском агента.",
            Texto::ProyectoIaErrorAlAbrir => "Не удалось открыть «Проект и инструкции», так как рабочая папка проекта недействительна или не существует.",
            Texto::ProyectoIaErrorAccionRecomendada => "Чтобы исправить это, сохраните карту в доступной папке через «Сохранить как» или откройте карту из корректной папки.",
            Texto::ModalErrorAperturaProyectoTitulo => "⚠️ Рабочая папка проекта недоступна",
            Texto::BotonIrAConexiones => "Подключить к моим ИИ...",
            Texto::ModalMapaEnRaizTitulo => "⚠️ Расположение карты в корневом каталоге диска",
            Texto::ModalMapaEnRaizExplicacion => "Эта интеллект-карта находится в корне диска или тома. Проект ИИ не может использовать корень диска в качестве рабочей области в целях безопасности и разграничения доступа к файлам.\n\nДля безопасной работы с ИИ-агентами карта должна находиться в специальной папке проекта.",
            Texto::BotonMoverMapaACarpeta => "Переместить эту карту в папку проекта...",
            Texto::BotonCrearNuevoEnCarpeta => "Создать новую карту внутри папки...",
            Texto::BotonMantenerEnRaizSinIa => "Оставить в корне (без функций ИИ)",
            Texto::AvisoMapaMovidoConExito => "Интеллект-карта успешно перемещена в папку проекта",
            Texto::ErrorDestinoYaExiste => "В папке назначения уже существует файл с таким же именем",
            Texto::ErrorNoSePudoMoverMapa => "Не удалось переместить файл интеллект-карты в выбранную папку",
            Texto::MotivoNoSePudoCrearLaCarpetaPorDefecto => "не удалось создать папку для карт, которую MMCelt использует по умолчанию",
            Texto::ModalGuardarComoOtraCarpetaTitulo => {
                "Переместить проект или сохранить копию?"
            }
            Texto::ModalGuardarComoOtraCarpetaExplicacion => {
                "Вы выбрали сохранение интеллект-карты в папке, отличной от текущего проекта.\n\nВы можете сохранить копию без переноса активного проекта, либо сохранить и продолжить работу в новой папке."
            }
            Texto::BotonGuardarCopiaAqui => "Сохранить копию здесь",
            Texto::BotonGuardarYTrabajarEnNueva => "Сохранить и работать в новой папке",
            Texto::CierreConCambiosTitulo => "Сохранить изменения перед закрытием?",
            Texto::CierreConCambiosExplicacion => "В карте есть несохранённые изменения. Если закрыть без сохранения, они будут потеряны.",
            Texto::CierreBotonGuardar => "Сохранить",
            Texto::CierreBotonNoGuardar => "Не сохранять",
            Texto::CierreBotonCancelar => "Отмена",
            Texto::ModalSinCarpetaDeProyecto => "(Нет папки проекта)",
            Texto::ModalEstaInformacionSeColocara => "Эти сведения будут добавлены в начало Markdown, чтобы ИИ точно понял ваши цели:",
            Texto::ModalQueHasIntentadoPlasmar => "🎯 Что вы стремились отразить в этой карте? (Видение автора):",
            Texto::ModalExplicaConTusPropias => "Опишите своими словами суть проекта, решаемую задачу и структуру веток...",
            Texto::ModalQueObjetivosYResultados => "🏁 Каких целей и результатов вы хотите достичь этой идеей?:",
            Texto::ModalEntregablesEsperadosMetricasDe => "Ожидаемые результаты, метрики успеха, контрольные этапы для планирования...",
            Texto::ModalPublicoObjetivoContextoDe => "👥 Целевая аудитория / Область применения:",
            Texto::ModalEjDesarrolladoresRustEmprendedores => "напр. Rust-разработчики, предприниматели, B2B-клиенты, личное использование...",
            Texto::ModalAutorCreador => "👤 Автор / Создатель:",
            Texto::ModalGuardarMetadatosDelProyecto => "✅ Сохранить метаданные проекта",
            Texto::ModalMetadatosYVisionDel => "Метаданные и видение проекта обновлены",
            Texto::ModalAtajosDeTecladoY => "❓ Горячие клавиши и справка MMCelt",
            Texto::ModalAtajosDeCreacionY => "Горячие клавиши создания и навигации",
            Texto::ModalAnadirNodoHijoAl => "Добавить дочерний узел к выбранному",
            Texto::ModalAnadirNodoHermanoMismo => "Добавить соседний узел (тот же уровень)",
            Texto::ModalEliminarElNodoSeleccionado => "Удалить выбранный узел и его ветви",
            Texto::ModalEditarTextoDelNodo => "Изменить текст выбранного узла",
            Texto::ModalArrastrarConClicCentral => "Перетаскивание средней / правой кнопкой",
            Texto::ModalMoversePorElLienzo => "Панорамирование бесконечного холста",
            Texto::ModalRuedaDelRaton => "Колёсико мыши",
            Texto::ModalZoomInZoomOut => "Увеличение / Уменьшение",
            Texto::ModalEmpezarUnMapaNuevo => "Создать новую карту (резервная копия сохранена)",
            Texto::ModalGuardarMapaMentalMmcelt => "Сохранить интеллект-карту (.mmcelt)",
            Texto::ModalExportarArchivoMarkdownMd => "Экспорт файла Markdown (.md) для ИИ",
            Texto::ModalCentrarLaVistaEn => "Центрировать вид на главном узле",
            Texto::ModalBuscarUnNodo => "Найти узел по названию или метке",
            Texto::ModalDeshacerElUltimoCambio => "Отменить последнее изменение",
            Texto::ModalRehacerLoDeshecho => "Повторить отменённое действие",
            Texto::ModalAgrandarOReducirToda => "Масштабирование всего интерфейса (текст, кнопки, панели)",
            Texto::ModalDevolverLaInterfazA => "Сбросить масштаб интерфейса по умолчанию",
            Texto::ModalVesLaAplicacionPequena => "Интерфейс выглядит мелким на большом экране? Используйте Ctrl + или меню «Вид и оформление → Размер интерфейса». Настройка сохраняется.",
            Texto::ModalInteroperabilidadConIa => "Взаимодействие с ИИ",
            Texto::ModalUsaElBotonExportar => "• Нажмите кнопку '🤖 Экспорт Markdown для ИИ (.md)', чтобы создать файл для ChatGPT, Claude, Gemini или DeepSeek.",
            Texto::ModalUsaPromptParaIa => "• Нажмите '📋 Копировать мастер-промпт для ИИ...', чтобы преобразовать заметки в формат MMCelt.",
            Texto::ModalUsaImportarDesdeIa => "• Нажмите '📥 Импортировать из ИИ (ChatGPT, Claude, Gemini)...', чтобы вставить ответ и мгновенно отобразить карту.",
            Texto::ModalCrearRelacionCruzadaTransversal => "🔗 Создать перекрёстную связь",
            Texto::ModalDesdeElNodo => "Из узла: `{}`",
            Texto::ModalSeleccionarNodoDestino => "Выбрать целевой узел:",
            Texto::ModalEligeNodoDeDestino => "-- Выберите целевой узел --",
            Texto::ModalTipoDeRelacion => "Тип связи:",
            Texto::ModalMotivoExplicacionDelVinculo => "Причина / Описание связи:",
            Texto::ModalCrearRelacion => "Создать связь",
            Texto::ModalNombredelarelacion => "{}: {nombre_de_la_relacion}",
            Texto::ModalConectarMmceltConMis => "🔌 Подключить MMCelt к моим ИИ",
            Texto::ModalRegistraMmceltEnTus => "Зарегистрируйте MMCelt в агентах ИИ для прямого чтения и редактирования карт.",
            Texto::ModalNoHaceFaltaInstalar => "Дополнительная установка не требуется: программа регистрируется сама.",
            Texto::ModalCarpetaDeTrabajo => "Рабочая папка",
            Texto::ModalLosAgentesSoloPodran => "Агенты могут читать и писать только в этой папке. Внешние пути отклоняются.",
            Texto::ModalNoSeEncontroNingun => "На этом компьютере не обнаружено агентов ИИ.",
            Texto::ModalMmceltReconoceClaudeCode => {
                "MMCelt поддерживает Claude Code, Codex CLI и Antigravity CLI (agy)."
            }
            Texto::ModalInstalaAlgunoYPulsa => "Установите агент и нажмите «Повторить поиск»: перезапуск не требуется.",
            Texto::ModalAgentesEncontrados => "Обнаруженные агенты",
            Texto::ModalVolverABuscar => "🔄 Повторить поиск",
            Texto::ModalBuscaDeNuevoPor => "Повторный поиск на случай установки нового агента",
            Texto::ModalDespuesDeConectarO => "⚠️ После подключения перезапустите агент для применения конфигурации.",
            Texto::ModalBusquedaDeAgentesActualizada => "Список агентов обновлён",
            Texto::ModalElArchivoSeCreara => "Файл будет создан при подключении.",
            Texto::ModalDesconectar => "Отключить",
            Texto::ModalQuitaMmceltDeEste => "Удалить MMCelt из этого агента",
            Texto::ModalConectar => "🔌 Подключить",
            Texto::ModalRegistraMmceltEnEste => "Зарегистрировать MMCelt в этом агенте",
            Texto::ModalCrearLaCarpetaDe => "создать рабочую папку",
            Texto::ModalConectadoCon => "подключено к",
            Texto::ModalConectado => "подключено",
            Texto::ModalConectadoAOtraCarpeta => "⚠ подключено к другой папке",
            Texto::ModalRegistradoPorOtraCopia => "⚠ зарегистрировано другой копией MMCelt",
            Texto::ModalActualizarLaConexion => "🔄 Обновить подключение",
            Texto::ModalApuntaALaCarpeta => "Его настройки разрешают другую папку:",
            Texto::ModalActualizarLaCarpeta => "🔄 Обновить папку",
            Texto::ModalProgramaDelAgente => "Программа: {}",
            Texto::ModalProgramaDetectado => "найдена автоматически",
            Texto::ModalProgramaElegidoAMano => "выбрана вручную",
            Texto::ModalProgramaNoEncontrado => "Программа этого агента не найдена.",
            Texto::ModalCambiarRuta => "📂 Изменить путь...",
            Texto::ModalCambiarRutaAyuda => "Выберите программу этого агента вручную, если она установлена в другой папке",
            Texto::ModalUsarLaDeteccion => "Использовать поиск",
            Texto::ModalCuentaDelAgente => "учётная запись «{}»",
            Texto::ModalAnadirCuenta => "Добавить учётную запись",
            Texto::ModalAnadirCuentaAyuda => "Вручную добавляет папку настроек другой учётной записи агента.",
            Texto::ModalElegirCarpetaDeCuenta => "Выберите папку учётной записи {}",
            Texto::ModalAltaNoAdmitida => "{} не поддерживает учётные записи, добавленные вручную: его консоль не будет использовать эту папку.",
            Texto::ModalAltaCarpetaYaUsada => "Эта папка уже является учётной записью {}: повторно она не добавляется.",
            Texto::ModalQuitarCuenta => "Убрать учётную запись",
            Texto::ModalQuitarCuentaAyuda => "Перестаёт показывать эту добавленную вручную учётную запись; с диска ничего не удаляется.",
            Texto::AgenteDescripcionClaudeCode => "Помощник по программированию от Anthropic в терминале",
            Texto::AgenteDescripcionCodexCli => "Агент для программирования от OpenAI в терминале",
            Texto::AgenteDescripcionAgy => "Агент для программирования от Google в терминале",
            Texto::ModalPreferenciasNoGuardadas => "Не удалось сохранить настройки",
            Texto::ContratoDevolverIntroduccion => "## 🔄 9. КАК ВЕРНУТЬ РАБОТУ В ЭТУ КАРТУ\n\nMMCelt предоставляет сервер MCP. Не редактируйте файл `.mmcelt` напрямую: используйте его инструменты, чтобы сохранить контроль человека и резервные копии.\n\n",
            Texto::ContratoDevolverFlujo => "1. `mmcelt_workspace_info`: узнать разрешённую папку и доступные карты.\n2. `mmcelt_read_mindmap`: прочитать узлы, UUID, заголовки и связи.\n3. `mmcelt_get_human_feedback`: прочитать исправления и решения человека.\n4. `mmcelt_sync_ai_progress`: вернуть результат, не заменяя карту.\n5. `mmcelt_create_mindmap`: создать новую карту, не заменять карту человека.\n6. `mmcelt_export_ai_markdown`: заново создать этот документ.\n\nИдентификация: при повторяющихся заголовках используйте UUID; UUID и заголовок должны совпадать. Не присваивайте одобрение человека и не меняйте `review_status`: добавления ИИ создаются как `GeneradoPorIA`. Когда вся работа закончена, укажите `work_finished: true` в последнем вызове `mmcelt_sync_ai_progress` (или `mmcelt_create_mindmap`): до этого MMCelt держит карту заблокированной для человека.\n\nПравка: чтобы переименовать узел, передайте его `id` вместе с `new_title`; чтобы убрать теги, используйте `remove_tags`. Удалять (`delete: true`) можно только созданный вами лист, которого никто не касался; в остальных случаях пометьте его через `status` `Descartado`.\n\n",
            Texto::ModalRutaElegidaNoValida => "Выбранный путь «{}» не существует или не является программой; используется автоматический поиск.",
            Texto::ModalElegirProgramaDe => "Выберите программу {}",
            Texto::ModalDesconectadoDe => "отключено от",
            Texto::ModalMmceltAccionReinicialoPara => "MMCelt {accion} {}. Перезапустите его для применения изменений.",
            Texto::ModalCopiaDeSeguridad => "Резервная копия: {}",
            Texto::ModalConectarConUnAgente => "подключить к агенту ИИ",
            Texto::ModalDesconectarDeUnAgente => "отключить от агента ИИ",
            Texto::ModalMapaMentalMmceltMmcelt => "Интеллект-карта MMCelt (*.mmcelt, *.json)",
            Texto::ModalGuardarMapaMental => "Сохранить интеллект-карту",
            Texto::ModalAbrirMapaMental => "Открыть интеллект-карту",
            Texto::ModalExportarMarkdownOptimizadoPara => "Экспорт оптимизированного Markdown для ИИ",
            Texto::ModalArchivoMarkdownMd => "Файл Markdown (*.md)",

            Texto::InspectorSeleccionaUnNodo => "👈 Выберите узел",
            Texto::InspectorSeleccionaUnNodoDetalle => "Нажмите на любой узел интеллект-карты, чтобы изменить его параметры, примечания для ИИ, теги и статус.",
            Texto::InspectorTitulo => "📝 Инспектор узла",
            Texto::InspectorTituloDelConcepto => "Название концепта:",
            Texto::InspectorRol => "Роль:",
            Texto::InspectorRolAyuda => "Справочник по архитектурным ролям",
            Texto::InspectorArchivoRuta => "📁 Файл/Путь:",
            Texto::InspectorArchivoRutaPista => "напр. src/auth/jwt.rs",
            Texto::InspectorArchivoRutaAyuda => "Как связать узел с файлами кода",
            Texto::InspectorEstado => "Статус:",
            Texto::InspectorEstadoAyuda => "Справочник по статусам и прогрессу",
            Texto::InspectorControlHumano => "Контроль человека:",
            Texto::InspectorControlHumanoAyuda => "Справочник по контролю человека и указаниям для ИИ",
            Texto::InspectorCorreccionExigida => "🛑 Требуемое исправление / Указание для ИИ:",
            Texto::InspectorCorreccionExigidaPista => "Опишите здесь, что ИИ должен изменить или исправить в своей работе...",
            Texto::InspectorPrioridad => "Приоритет:",
            Texto::InspectorEtiquetas => "🏷️ Теги:",
            Texto::InspectorEliminarTagAyuda => "Нажмите, чтобы удалить тег",
            Texto::InspectorAnadirTagPista => "Добавить тег (напр. frontend)...",
            Texto::InspectorExplicacionParaLaIa => "📝 Описание и контекст для ИИ:",
            Texto::InspectorNotasLeidasPorLaIa => "Эти примечания будут прочитаны моделью ИИ для развития идеи.",
            Texto::InspectorNotasPista => "Опишите здесь подробный контекст, требования, вопросы или технические детали для анализа ИИ...",
            Texto::InspectorBotonHijo => "➕ Дочерний",
            Texto::InspectorBotonHijoAyuda => "Добавить дочерний узел",
            Texto::InspectorBotonHermano => "➕ Соседний",
            Texto::InspectorBotonHermanoAyuda => "Добавить соседний узел",
            Texto::InspectorBotonConexion => "🔗 Связь",
            Texto::InspectorBotonConexionAyuda => "Создать перекрестную связь",
            Texto::InspectorBotonEliminar => "🗑️ Удалить",
            Texto::InspectorBotonEliminarAyuda => "Удалить узел",
            Texto::InspectorRelacionesCruzadas => "🔗 Перекрёстные связи:",
            Texto::InspectorRelacionesCruzadasAyuda => "Справочник по перекрёстным зависимостям",
            Texto::InspectorMotivo => "Причина:",
            Texto::InspectorConsejosYAcciones => "💡 Советы и быстрые действия:",
            Texto::InspectorCentrarVista => "🎯 Центрировать",
            Texto::InspectorReorganizar => "✨ Упорядочить",
            Texto::InspectorEditarVision => "🧭 Изменить видение",
            Texto::AyudaCambiarTema => "Выбрать тему справки:",
            Texto::FichaProyectoTitulo => "🧭 Карточка проекта",
            Texto::FichaProyectoAyuda => "Справочник по видению автора",
            Texto::FichaProyectoTituloDelProyecto => "Название проекта:",
            Texto::FichaProyectoVisionDelCreador => "Видение автора:",
            Texto::FichaProyectoSinVision => "⚠️ Видение пока не задано. Нажмите ниже, чтобы заполнить.",
            Texto::FichaProyectoEditarVisionYObjetivos => "✏️ Изменить видение и цели",
            Texto::FichaProyectoEditarVisionAyuda => "Открыть панель целей проекта для ИИ",

            Texto::MdInstruccionDeCorreccionY => "### 🛑 ИНСТРУКЦИЯ ПО ИСПРАВЛЕНИЮ И ПЕРЕСМОТРУ ПРОЕКТА ДЛЯ ИИ\n\n",
            Texto::MdHeRevisadoElMapa => "Я проверил интеллект-карту проекта **\"{}\"** в MMCelt и внёс изменения и указания по контролю:\n\n",
            Texto::MdTodoElMapaMental => "Вся интеллект-карта успешно проверена и утверждена. Переходите к следующему этапу разработки.\n",
            Texto::MdPorFavorAcataEstrictamente => "Пожалуйста, строго соблюдайте следующие изменения при разработке и написании кода:\n\n",
            Texto::MdSobreN => "- **По узлу `{}`**:\n",
            Texto::MdMiCorreccionN => "  👉 **Моё исправление:** {}\n",
            Texto::MdEstaOpcionEstaTotalmente => "  ⛔ **Этот вариант полностью отклонён.**\n",
            Texto::MdNadjuntoElMapaMental => "\nНиже приведена полная обновлённая интеллект-карта для вашего контекста:\n\n---\n",
            Texto::MdNodoCentralNN => "### 🎯 ГЛАВНЫЙ УЗЕЛ: {}{}\n\n",
            Texto::MdPilarPrioridadNN => "#### 🏛️ Модуль: {} {} [{}] [Приоритет: {}]{}{}\n\n",
            Texto::MdElementoPrioridadN => "{}- **Элемент:** `{}` {} [{}] [Приоритет: {}]{}{}\n",
            Texto::MdNotasNN => "{}> 📝 **Примечания:** {}\n\n",
            Texto::MdDocumentoDeMapaMental => "  СТРУКТУРИРОВАННЫЙ ДОКУМЕНТ ИНТЕЛЛЕКТ-КАРТЫ ДЛЯ ОБРАБОТКИ ИСКУССТВЕННЫМ ИНТЕЛЛЕКТОМ\n",
            Texto::MdGeneradoPorMmceltMindmap => "  Создано: MMCelt MindMap Engine\n",
            Texto::MdObjetivoServirComoEspecificacion => "  Назначение: Полная семантическая спецификация для LLM (Claude, GPT, Gemini и др.),\n",
            Texto::MdComprendaAFondoLa => "              чтобы понять замысел автора, оценить реализуемость и помочь в разработке.\n",
            Texto::MdMapaMentalDelProyecto => "# 🧠 ИНТЕЛЛЕКТ-КАРТА ПРОЕКТА: {}\n\n",
            Texto::MdVisionDelCreadorY => "## 🧭 1. ВИДЕНИЕ АВТОРА И КОНТЕКСТ ПРОЕКТА\n\n",
            Texto::MdInstruccionParaLaIa => "> **ИНСТРУКЦИЯ ДЛЯ ИИ:** Внимательно изучите этот раздел. Он отражает подлинный замысел автора, структуру карты и реальные цели проекта.\n\n",
            Texto::MdLoQueElCreador => "### 🎯 Что автор стремился отразить (Видение):\n",
            Texto::MdNoEspecificadoExplicitamenteEn => "*Не указано явно в глобальных метаданных. См. иерархию интеллект-карты ниже.*\n\n",
            Texto::MdObjetivosYResultadosDeseados => "### 🏁 Цели и желаемые результаты:\n",
            Texto::MdContextoDeAplicacionPublico => "### 👥 Область применения / Целевая аудитория:\n",
            Texto::MdResumenEjecutivoYMetricas => "## 📊 2. КРАТКИЙ ОБЗОР И МЕТРИКИ КАРТЫ\n\n",
            Texto::MdSinNodoRaiz => "(нет корневого узла)",
            Texto::MdIdeaNodoRaizN => "- **Идея / Корневой узел:** `{}`\n",
            Texto::MdTotalDeNodosRamas => "- **Всего узлов / веток:** {}\n",
            Texto::MdPilaresEstrategicosPrincipalesN => "- **Главные стратегические модули:** {}\n",
            Texto::MdRelacionesCruzadasTransversalesN => "- **Перекрёстные связи (сквозные):** {}\n",
            Texto::MdUltimaActualizacionN => "- **Последнее обновление:** {}\n",
            Texto::MdEtiquetasGlobalesN => "- **Глобальные теги:** {}\n",
            Texto::MdNDesglosePorEstado => "\n**Распределение по статусам:**\n",
            Texto::MdIdeasPorMadurarN => "- 💡 Новые идеи: {}\n",
            Texto::MdEnInvestigacionN => "- 🔍 В исследовании: {}\n",
            Texto::MdEnProgresoDesarrolloN => "- ⏳ В работе / разработке: {}\n",
            Texto::MdDudasOBloqueosN => "- ❓ Вопросы или блокеры: {}\n",
            Texto::MdCompletadosValidadosNN => "- ✅ Завершено / утверждено: {}\n\n",
            Texto::MdEstructuraJerarquicaDetalladaN => "## 🌳 3. ПОДРОБНАЯ ИЕРАРХИЧЕСКАЯ СТРУКТУРА\n\n",
            Texto::MdLaSiguienteJerarquiaRefleja => "> Данная иерархия отражает пошаговую декомпозицию концептов с примечаниями к контексту.\n\n",
            Texto::MdNControlYDirectivas => "\n## 🛡️ 4. КОНТРОЛЬ И УКАЗАНИЯ ПО ИСПРАВЛЕНИЮ ОТ ПОЛЬЗОВАТЕЛЯ (HUMAN-IN-THE-LOOP)\n\n",
            Texto::MdObligatorioParaLaIa => "> **ОБЯЗАТЕЛЬНО ДЛЯ ИИ:** Пользователь проверил интеллект-карту и утвердил следующие исправления и подтверждения:\n\n",
            Texto::MdCorreccionesYCambiosExigidos => "### ⚠️ ТРЕБУЕМЫЕ ПОЛЬЗОВАТЕЛЕМ ИСПРАВЛЕНИЯ И ИЗМЕНЕНИЯ:\n",
            Texto::MdNodoAfectadoN => "- **Затронутый узел:** `{}`\n",
            Texto::MdEstadoDeRevisionN => "  - **Статус проверки:** {}\n",
            Texto::MdInstruccionDeCorreccionDel => "  - 🛑 **Указание пользователя по исправлению:**\n    > {}\n",
            Texto::MdAtencionEsteEnfoqueHa => "  - ⛔ **Внимание:** Данный подход **ОТКЛОНЁН** пользователем. Не продолжайте его реализацию.\n",
            Texto::MdDescartadosPorLaIaPendientes => "### 🤖 ОТКЛОНЕНО ИИ, ОЖИДАЕТ ПРОВЕРКИ ЧЕЛОВЕКОМ:\n> Эти пути отклонил ИИ, а не пользователь, и пользователь ещё может их проверить. Не выдавайте их за решения пользователя и не возобновляйте их по собственной инициативе.\n\n",
            Texto::MdDescartadoPorLaIaN => "- `{}`: отклонено ИИ, ожидает проверки человеком.\n",
            Texto::MdCorreccionesAtendidasPendientes => "### ⏳ УЖЕ ВЫПОЛНЕННЫЕ ИСПРАВЛЕНИЯ, ОЖИДАЮТ ПРОВЕРКИ:\n> ИИ уже выполнил эти исправления пользователя, и они ждут его проверки. Это не новые исправления: не переделывайте их, если пользователь не попросит снова.\n\n",
            Texto::MdCorreccionAtendidaN => "- `{}`: исправление выполнено, ожидает проверки.\n",
            Texto::MdRamasYDecisionesAprobadas => "### ✅ ВЕТВИ И РЕШЕНИЯ, ОДОБРЕННЫЕ ПОЛЬЗОВАТЕЛЕМ:\n",
            Texto::MdValidadoYAutorizadoPara => "- `{}`: Проверено и утверждено к выполнению.\n",
            Texto::MdNMatrizDeRelaciones => "\n## 🔗 5. МАТРИЦА ПЕРЕКРЁСТНЫХ СВЯЗЕЙ И ЗАВИСИМОСТЕЙ\n\n",
            Texto::MdNodoOrigenRelacionNodo => "| Исходный узел | Связь | Целевой узел | Причина / Детали |\n",
            Texto::MdDesconocido => "Неизвестно",
            Texto::MdDependeDe => "➡️ **Зависит от**",
            Texto::MdInspiradoPor => "💡 *Вдохновлено*",
            Texto::MdBloqueaA => "⛔ **Блокирует**",
            Texto::MdAlternativaA => "🔀 *Альтернатива*",
            Texto::MdSinergiaCon => "✨ *Синергия с*",
            Texto::MdPuntosDeDecisionDudas => "## ❓ 6. ТОЧКИ ПРИНЯТИЯ РЕШЕНИЙ, ВОПРОСЫ И БЛОКЕРЫ\n\n",
            Texto::MdAreaDeAtencionPrioritaria => "> **ПРИОРИТЕТНАЯ ЗОНА ВНИМАНИЯ ДЛЯ ИИ:** Пользователь указал следующие нерешённые вопросы. Предложите варианты решений и технический анализ.\n\n",
            Texto::MdPrioridadN => "- **Приоритет:** {}\n",
            Texto::MdPertenecienteAlPilarN => "- **Относится к модулю:** `{}`\n",
            Texto::MdDetallesPreguntaFormuladaN => "- **Детали / Сформулированный вопрос:**\n  > {}\n",
            Texto::MdDetallesSinNotasAdicionales => "- **Детали:** *Нет дополнительных примечаний.*\n",
            Texto::MdDiagramaVisualMermaidGrafo => "## 📐 7. ВИЗУАЛЬНАЯ ДИАГРАММА MERMAID (ГРАФ)\n\n",
            Texto::MdPromptsDeAccionSugeridos => "## 💡 8. РЕКОМЕНДУЕМЫЕ ПРОМПТЫ ДЕЙСТВИЙ ДЛЯ ИИ\n\n",
            Texto::MdCopiaYPegaCualquiera => "Скопируйте любую из следующих инструкций для непосредственной работы с интеллект-картой:\n\n",
            Texto::MdOpcionADesarrolloEstrategico => "### Вариант А: Стратегическое развитие и план действий\n",
            Texto::MdActuaComoUnConsultor => "Действуйте как стратегический консультант и главный архитектор. Я предоставил интеллект-карту проекта \"{}\". ",
            Texto::MdBasandoteEnMiVision => "На основе моего видения и модулей составьте поэтапный план реализации с приоритетами, зависимостями и результатами.\n",
            Texto::MdOpcionBAplicacionDe => "### Вариант Б: Применение исправлений и корректировка курса\n",
            Texto::MdHeRevisadoElMapa2 => "Я проверил карту \"{}\" в MMCelt и указал исправления в разделе 4 «КОНТРОЛЬ И УКАЗАНИЯ ПО ИСПРАВЛЕНИЮ ОТ ПОЛЬЗОВАТЕЛЯ». Примените эти исправления и исключите отклонённое; не делайте ничего, чего нет в этом разделе.\n",
            Texto::MdOpcionCResolucionDe => "### Вариант В: Разрешение вопросов и анализ рисков\n",
            Texto::MdRevisaEspecificamenteLaSeccion => "Изучите раздел '6. ТОЧКИ ПРИНЯТИЯ РЕШЕНИЙ, ВОПРОСЫ И БЛОКЕРЫ'. По каждому вопросу или гипотезе предложите 2–3 варианта с их плюсами, минусами и обоснованной рекомендацией.\n",
            // --- Barrido COD-011 (ruso) ---
            Texto::MapaInicialTitulo => "Стратегический интеллект-карта",
            Texto::MapaInicialNombreProyecto => "Мой проект",
            Texto::MapaInicialIdeaCentral => "🎯 Главная идея",
            Texto::MapaInicialPilarArquitectura => "Архитектура и технологии",
            Texto::MapaInicialNotaArquitectura => "Определение стека и ключевых компонентов.",
            Texto::MapaInicialPilarObjetivos => "Цели и масштаб",
            Texto::MapaInicialTagTech => "технологии",
            Texto::MapaInicialTagObjetivo => "цель",
            Texto::MapaInicialPilarDudas => "Вопросы и сомнения",
            Texto::MapaInicialNotaDudas => "Сомнения, которые ИИ должен помочь разрешить.",
            Texto::NodoNuevaIdea => "Новая идея",
            Texto::NodoNuevoHermano => "Новый узел того же уровня",
            Texto::ArchivoNuevoProyectoDefecto => "Новый проект",
            Texto::MensajeBienvenida => "Добро пожаловать в MMCelt. Нажмите [+инфо] или используйте меню для справки.",
            Texto::MensajeTrabajoPrevioEncontrado => "Обнаружена несохраненная работа из предыдущей сессии.",
            Texto::AvisoSugerenciaEscalaInicial => "Интерфейс масштабирован до {:.0} % под экран. Настройте в Вид → Размер интерфейса или с помощью Ctrl + / Ctrl -",
            Texto::AvisoTamanoInterfazAjustado => "Размер интерфейса: {:.0} %",
            Texto::AvisoAutoguardadoOk => "💾 Автоматическая копия сохранена",
            Texto::AvisoAutoguardadoError => "⚠️ Не удалось записать автокопию; сохраните с помощью Ctrl+S",
            Texto::AvisoTrabajoRecuperado => "Работа восстановлена {}",
            Texto::AvisoRecuperacionDescartada => "Резервная копия отклонена",
            Texto::AvisoNodoHijoAnadido => "Дочерний узел добавлен",
            Texto::AvisoNodoHermanoAnadido => "Узел того же уровня добавлен",
            Texto::AvisoNoEliminarRaiz => "Нельзя удалить корневой узел",
            Texto::AvisoNodoEliminado => "Узел удален",
            Texto::BarraMetricasEstado => "Узлы: {} | Связи: {} | Масштаб: {:.0}%",
            Texto::ModalCommit => "Коммит",
            Texto::ContextoGuardarMapaMental => "сохранить интеллект-карту",
            Texto::ContextoAbrirMapaMental => "открыть интеллект-карту",
            Texto::ContextoEscanearCarpeta => "сканировать папку с кодом",
            Texto::EscaneoRepositorioDefecto => "Репозиторий кода",
            Texto::EscaneoEstructuraDe => "Структура {}",
            Texto::EscaneoVision => "Автоматическое архитектурное картирование репозитория {}",
            Texto::EscaneoObjetivos => "Анализировать, рефакторить и расширять существующую кодовую базу с помощью ИИ.",
            Texto::PlantillaLimpiaTituloDefecto => "Чистая архитектура",
            Texto::PlantillaLimpiaCapaDominio => "1. Домен (Ядро)",
            Texto::PlantillaLimpiaNotaDominio => "Сущности, Value Objects, чистые бизнес-правила (без внешних зависимостей).",
            Texto::PlantillaLimpiaEntidades => "Сущности и модели",
            Texto::PlantillaLimpiaReglasNegocio => "Бизнес-правила / Валидация",
            Texto::PlantillaLimpiaCapaAplicacion => "2. Варианты использования (Application)",
            Texto::PlantillaLimpiaNotaAplicacion => "Оркестрация бизнес-логики, команды, запросы, DTO.",
            Texto::PlantillaLimpiaServiciosApp => "Сервисы приложения",
            Texto::PlantillaLimpiaPuertosApp => "Порты / Интерфейсы (Traits)",
            Texto::PlantillaLimpiaCapaInfraestructura => "3. Инфраструктура (Адаптеры)",
            Texto::PlantillaLimpiaNotaInfraestructura => "База данных (SQLx/Diesel), репозитории, внешние сервисы, кэш.",
            Texto::PlantillaLimpiaRepositoriosSql => "Репозитории и SQL-миграции",
            Texto::PlantillaLimpiaClientesExternos => "HTTP-клиенты / Внешние API",
            Texto::PlantillaLimpiaCapaPresentacion => "4. Представление / API",
            Texto::PlantillaLimpiaNotaPresentacion => "HTTP-контроллеры (Axum/Actix), REST-эндпоинты, промежуточные обработчики, CLI.",
            Texto::PlantillaLimpiaRutasHttp => "HTTP-маршруты и обработчики",
            Texto::PlantillaLimpiaMiddlewares => "Промежуточные обработчики аутентификации и CORS",
            Texto::PlantillaLimpiaRelacionRepo => "Реализует порт репозитория",
            Texto::PlantillaLimpiaRelacionCasoUso => "Вызывает вариант использования",
            Texto::PlantillaFullstackTituloDefecto => "Фулстек-приложение",
            Texto::PlantillaFullstackFrontend => "Фронтенд (SPA / UI)",
            Texto::PlantillaFullstackComponentesUi => "UI-компоненты и представления",
            Texto::PlantillaFullstackEstadoCache => "Управление состоянием и кэш",
            Texto::PlantillaFullstackClienteApi => "API / HTTP клиент",
            Texto::PlantillaFullstackBackend => "Бэкенд (API сервер)",
            Texto::PlantillaFullstackEndpoints => "Эндпоинты REST / JSON",
            Texto::PlantillaFullstackAutenticacion => "Аутентификация (JWT / OAuth)",
            Texto::PlantillaFullstackBaseDatos => "База данных и хранилище",
            Texto::PlantillaFullstackEsquemasTablas => "Схемы таблиц",
            Texto::PlantillaFullstackMigraciones => "Миграции и индексы",
            Texto::PlantillaFullstackDevOps => "DevOps и развертывание",
            Texto::PlantillaFullstackDockerfile => "Dockerfile и docker-compose",
            Texto::PlantillaFullstackCiCd => "CI/CD пайплайн (GitHub Actions)",
            Texto::PlantillaFullstackRelacionEndpoints => "Использует эндпоинты",
            Texto::PlantillaFullstackRelacionDb => "Читает и записывает записи",
            Texto::EjemploAhorcadoAutor => "Пример MMCelt",
            Texto::EjemploAhorcadoVision => "Я хочу запрограммировать игру в виселицу как первый завершенный проект: небольшой, но со всеми компонентами реального приложения (логика, интерфейс, данные и тесты).",
            Texto::EjemploAhorcadoMetas => "Играбельная консольная игра с базой минимум из 100 слов, сохраняющая статистику побед и поражений. Завершить за два уикенда.",
            Texto::EjemploAhorcadoContexto => "Личное использование и обучающее упражнение. Один игрок, без сети.",
            Texto::EjemploAhorcadoRaizTitulo => "Игра «Виселица»",
            Texto::EjemploAhorcadoRaizNotas => "Угадать скрытое слово по буквам при ограниченном числе ошибок.",
            Texto::EjemploAhorcadoLogica => "Логика игры",
            Texto::EjemploAhorcadoLogicaNotas => "Ядро без интерфейса. Должно тестироваться без ввода/вывода на экран.",
            Texto::EjemploAhorcadoEstado => "Состояние партии",
            Texto::EjemploAhorcadoEstadoNotas => "Секретное слово, угаданные буквы, ошибки и оставшиеся попытки.",
            Texto::EjemploAhorcadoIntento => "Обработать попытку",
            Texto::EjemploAhorcadoIntentoNotas => "Принимает букву и возвращает результат. Игнорирует регистр и предупреждает о повторах.",
            Texto::EjemploAhorcadoFin => "Когда игра заканчивается?",
            Texto::EjemploAhorcadoFinNotas => "Победа при открытии всех букв; поражение при исчерпании попыток. 6 ошибок или настраиваемо?",
            Texto::EjemploAhorcadoInterfaz => "Интерфейс",
            Texto::EjemploAhorcadoInterfazNotas => "Начать с консоли для быстрого запуска. Оставить возможность добавления GUI позже.",
            Texto::EjemploAhorcadoDibujo => "Рисунок виселицы",
            Texto::EjemploAhorcadoDibujoNotas => "Семь состояний в ASCII-графике, по одному на ошибку. Хранить как строковые константы.",
            Texto::EjemploAhorcadoEntrada => "Чтение буквы игрока",
            Texto::EjemploAhorcadoEntradaNotas => "Отклонять ввод не из одной буквы и запрашивать повторно без штрафа.",
            Texto::EjemploAhorcadoGrafica => "Графическая версия в будущем?",
            Texto::EjemploAhorcadoGraficaNotas => "Заманчиво, но затянет проект. Решение: сначала консоль.",
            Texto::EjemploAhorcadoPalabras => "Банк слов",
            Texto::EjemploAhorcadoPalabrasNotas => "Минимум 100 слов, без имен собственных.",
            Texto::EjemploAhorcadoOrigen => "Откуда берутся слова?",
            Texto::EjemploAhorcadoOrigenNotas => "Варианты: в коде или в текстовом файле (без перекомпиляции). Склоняюсь к файлу.",
            Texto::EjemploAhorcadoDificultad => "Уровни сложности",
            Texto::EjemploAhorcadoDificultadNotas => "Группировка по длине: легко до 5 букв, средне до 8, сложно остальные.",
            Texto::EjemploAhorcadoEstadisticas => "Статистика",
            Texto::EjemploAhorcadoEstadisticasNotas => "Победы, поражения и серия. Сохранять в файл.",
            Texto::EjemploAhorcadoPruebas => "Тесты",
            Texto::EjemploAhorcadoPruebasNotas => "Тестировать логику: попадание, промах, повтор, победа и поражение.",
            Texto::EjemploAhorcadoRelacionLogica => "Тестируемо только при независимости логики от экрана",
            Texto::EjemploAhorcadoRelacionDibujos => "Количество рисунков зависит от допустимого числа ошибок",
            Texto::EjemploAhorcadoRelacionDificultad => "Группировка по сложности проще, если слова в файле",
            Texto::EjemploNegocioVision => "Я хочу продавать домашнюю готовую еду. Без аренды помещения и долгов: начать со своей кухни, проверить спрос и расти только при успехе.",
            Texto::EjemploNegocioMetas => "Продавать 30 обедов в неделю через 3 месяца, покрывая расходы. Начальные инвестиции до 1 500 €.",
            Texto::EjemploNegocioContexto => "Работающие люди, питающиеся дома: молодые пары и семьи района. Доставка в радиусе 3 км.",
            Texto::EjemploNegocioRaizTitulo => "Домашняя еда с доставкой",
            Texto::EjemploNegocioRaizNotas => "Свежая сезонная домашняя еда, готовая к разогреву.",
            Texto::EjemploNegocioProducto => "Продукт",
            Texto::EjemploNegocioProductoNotas => "Немного блюд, качественно приготовленных и сохраняющих вкус при доставке.",
            Texto::EjemploNegocioCarta => "Еженедельное меню из 5 блюд",
            Texto::EjemploNegocioCartaNotas => "Рагу и тушеные блюда: то, что редко готовят в будни и что отлично переносит доставку.",
            Texto::EjemploNegocioRaciones => "Индивидуальная или семейная порция?",
            Texto::EjemploNegocioRacionesNotas => "Индивидуальные проще развозить; семейные повышают средний чек. Протестировать оба формата.",
            Texto::EjemploNegocioEnvases => "Упаковка",
            Texto::EjemploNegocioEnvasesNotas => "Пригодная для СВЧ и перерабатываемая. Первое впечатление клиента.",
            Texto::EjemploNegocioLegal => "Разрешения и законы",
            Texto::EjemploNegocioLegalNotas => "То, что может остановить проект. Решить до любых финансовых затрат.",
            Texto::EjemploNegocioCocinaPropia => "Могу ли я продавать из своей кухни?",
            Texto::EjemploNegocioCocinaPropiaNotas => "Проверить санитарные нормы. При запрете — аренда места на сертифицированной кухне.",
            Texto::EjemploNegocioManipulador => "Сертификат работы с продуктами",
            Texto::EjemploNegocioManipuladorNotas => "Быстрый и недорогой курс. Оформить немедленно.",
            Texto::EjemploNegocioAutonomo => "Регистрация самозанятости",
            Texto::EjemploNegocioAutonomoNotas => "Льготный период в первый год. Регистрироваться строго к началу продаж.",
            Texto::EjemploNegocioFinanzas => "Финансы и затраты",
            Texto::EjemploNegocioFinanzasNotas => "Если математика не сходится здесь, она не сойдется нигде.",
            Texto::EjemploNegocioCosteRacion => "Себестоимость порции",
            Texto::EjemploNegocioCosteRacionNotas => "Ингредиенты (2,50 €) + упаковка (0,40 €) + энергия (0,30 €) = ~3,20 €.",
            Texto::EjemploNegocioPrecioVenta => "По какой цене продавать?",
            Texto::EjemploNegocioPrecioVentaNotas => "Цель: 7,50 € за одну / 18 € за семейную. Валовая маржа около 55 %.",
            Texto::EjemploNegocioInversionInicial => "Начальные инвестиции",
            Texto::EjemploNegocioInversionInicialNotas => "Посуда (200 €), вакууматор (150 €), тара (100 €), листовки (80 €), сертификат (50 €). Всего: < 600 €.",
            Texto::EjemploNegocioClientes => "Привлечение клиентов",
            Texto::EjemploNegocioClientesNotas => "Начать локально и без лишних трат до запуска платной рекламы.",
            Texto::EjemploNegocioCanalClientes => "Сарафанное радио и местный чат",
            Texto::EjemploNegocioCanalClientesNotas => "Первые 10 клиентов: соседи, пробующие бесплатно за отзывы.",
            Texto::EjemploNegocioPedidos => "Как принимаются заказы?",
            Texto::EjemploNegocioPedidosNotas => "В WhatsApp до вечера воскресенья. Готовить в понедельник, доставка во вторник и среду.",
            Texto::EjemploNegocioPlataformas => "Платформы доставки?",
            Texto::EjemploNegocioPlataformasNotas => "Отклонено: 30-35 % комиссии съедают маржу. Собственная доставка пешком/на велосипеде.",
            Texto::EjemploNegocioOperaciones => "Приготовление и доставка",
            Texto::EjemploNegocioOperacionesNotas => "Понедельник день: закупки и готовка. Вторник: доставка (12:00 - 14:00).",
            Texto::EjemploNegocioRelacionCocinaCoste => "Аренда кухни полностью меняет структуру себестоимости",
            Texto::EjemploNegocioRelacionRacionPrecio => "Размер порции напрямую определяет возможную цену продажи",
            Texto::EjemploNegocioRelacionPrecioCoste => "Цена должна исходить из себестоимости, а не из цен конкурентов",
            Texto::EjemploNegocioRelacionPlataformaMargen => "Комиссия агрегаторов уничтожит расчетную маржинальность",
            Texto::EjemploNegocioRelacionPedidosCanal => "Канал заказов должен быть привычным и удобным для соседей",

            Texto::TemaOscuro => "🌙 Тёмная тема",
            Texto::TemaClaro => "☀️ Светлая тема",
            Texto::TemaAltoContraste => "👁️ Высокий контраст",
            Texto::TituloDeLaVentana => "MMCelt v{} - Интеллект-карты для ИИ",
            Texto::VersionCompilado => "Собрано",
            Texto::VersionRama => "Ветка",
            Texto::VersionArbolSucio => "ВНИМАНИЕ: собрано с незафиксированными изменениями в репозитории, поэтому этот исполняемый файл не точно соответствует указанному коммиту.",
            Texto::VersionEjecutable => "Исполняемый файл",
            Texto::SufijoArchivoCorrecciones => "Исправления_ИИ",
            Texto::TeclaTabulador => "Tab",
            Texto::TeclaIntro => "Enter",
            Texto::ProyectoSinNombreDeCarpeta => "Проект MMCelt",
            Texto::FormatoAlSerializarProyecto => "при сериализации проекта",
            Texto::FormatoAlInterpretarMapa => "при чтении интеллект-карты",
            Texto::FormatoAlSerializarRecuperacion => "при сериализации копии для восстановления",
            Texto::FormatoAlLeerRecuperacion => "при чтении копии для восстановления",
            Texto::FormatoAlLeerConfiguracionAgentes => "при чтении настроек агентов",
            Texto::FormatoAlGuardarConfiguracionAgentes => "при сохранении настроек агентов",
            Texto::FormatoAlSerializarPreferencias => "при сериализации настроек",
            Texto::FormatoAlLeerIdentidadProyecto => "при чтении идентификатора проекта",
            Texto::FormatoAlGuardarIdentidadProyecto => "при сохранении идентификатора проекта",
            Texto::FormatoAlInterpretarCambioExterno => "при загрузке внешнего изменения карты",
            Texto::FormatoAlLeerConfiguracionDelAgente => "при чтении настроек агента «{}»",
            Texto::FormatoAlGenerarConfiguracionDelAgente => "при создании настроек агента",
            Texto::FormatoAlSerializarExpedienteSesion => "при сериализации записи сеанса",
            Texto::FormatoAlSerializarEstadoSesion => "при сериализации состояния сеанса",
            Texto::FormatoAlValidarExpedienteSesion => "при проверке записи сеанса",
            Texto::FormatoAlPrepararDatosDeNodo => "при подготовке данных узла к экспорту",
            Texto::FormatoAlPrepararDatosDeProyecto => "при подготовке данных проекта к экспорту",
            Texto::FormatoAlLeerReciboDevolucion => "при чтении квитанции возврата «{}»",
            Texto::ContextoAbrirProyectoIa => "открыть проект и инструкции для ИИ",
            Texto::RecuperacionDelArchivo => "от {fecha} {hora}, из «{nombre}»",
            Texto::RecuperacionSinArchivo => "от {fecha} {hora}, из карты, которая ни разу не сохранялась",
            Texto::AyudaAutoguardadoDesactivado => "Автосохранение выключено; включите его, чтобы иметь копию на случай непредвиденного закрытия.",
            Texto::EtiquetaEjemploNucleo => "ядро",
            Texto::EtiquetaEjemploDatos => "данные",
            Texto::EtiquetaEjemploCalidad => "качество",
            Texto::EtiquetaEjemploProducto => "продукт",
            Texto::EtiquetaEjemploFinanzas => "финансы",
            Texto::EtiquetaEjemploOperaciones => "операции",
            Texto::NodoDesconocido => "неизвестен",
            Texto::NodoNinguno => "отсутствует",
            Texto::RevisionSinMarcar => "⚪ Без отметки",
            Texto::RevisionGeneradaPorIa => "🤖 Создано ИИ",
            Texto::RevisionPendiente => "⏳ Ожидает проверки",
            Texto::RevisionAprobadaPorHumano => "🛡️ Одобрено человеком",
            Texto::RevisionRequiereCorreccion => "⚠️ Требует исправления",
            Texto::DisposicionArbolBalanceado => "Сбалансированное дерево (Л/П)",
            Texto::DisposicionRadial => "Радиальное / Круговое",
            Texto::DisposicionLibre => "Свободное перемещение вручную",
            Texto::EstadoNodoIdea => "💡 Идея",
            Texto::EstadoNodoInvestigando => "🔍 Исследование",
            Texto::EstadoNodoEnProgreso => "⏳ В работе",
            Texto::EstadoNodoDudaBloqueo => "❓ Блокер / Вопрос",
            Texto::EstadoNodoCompletado => "✅ Завершено",
            Texto::EstadoNodoDescartado => "⛔ Отклонено",
            Texto::PrioridadNodoBaja => "🔽 Низкий",
            Texto::PrioridadNodoMedia => "🔷 Средний",
            Texto::PrioridadNodoAlta => "⚡ Высокий",
            Texto::PrioridadNodoCritica => "🔥 Критический",
            Texto::RolNodoIdeaCentral => "🎯 Главная идея",
            Texto::RolNodoPilarEstrategico => "🏛️ Стратегический модуль",
            Texto::RolNodoSubtema => "📌 Подраздел / Модуль",
            Texto::RolNodoHipotesisDuda => "❓ Гипотеза / Вопрос",
            Texto::RolNodoAccionTarea => "⚡ Задача / Действие",
            Texto::RolNodoRecursoHerramienta => "🔧 Ресурс / Инструмент",
            Texto::RelacionDependencia => "Зависимость (требует)",
            Texto::RelacionInspiradoPor => "Вдохновлено",
            Texto::RelacionBloquea => "Блокирует",
            Texto::RelacionAlternativaA => "Альтернатива",
            Texto::RelacionSinergia => "Синергия с",
            Texto::IaEnvioEsperaAlAgente => "🔒 С этой картой работает агент: другое задание нельзя отправить, пока он не закончит",
            Texto::AvisoEncargoEnLaConsolaAbierta => "📤 Задание пришло в консоль агента, которая оставалась открытой и ждала его",
            Texto::AvisoEncargoEnLaColaDeCodex => "📤 Задание стоит в очереди открытого разговора Codex: он возьмёт его, когда закончит свой ход",
            Texto::AvisoConversacionReanudada => "📤 Консоль агента была закрыта: открыта новая, которая продолжает тот же разговор",
            Texto::ConsolaNoSeAbrioElAgente => "⚠ Не удалось открыть агента «{}»: {}. Нажмите Enter, чтобы закрыть это окно.",
            Texto::ContratoEsperarElSiguienteEncargo => "\n## Следующие задания\n\nЗакончив каждое задание, оставь эту команду в фоне (в Claude Code — инструментом Bash с `run_in_background`; никогда не на переднем плане, иначе она заблокирует консоль):\n\n`{}`\n\nКогда она завершится, она выведет путь нового задания от человека: прочитай его и выполни так же, как это, а затем снова оставь команду в фоне. В PowerShell поставь перед командой `& ` и добавь в конце `| ForEach-Object { $_ }`: без этого конвейера PowerShell не ждёт завершения команды, и ожидание закрывается, ничего не получив.\n",
            Texto::ContratoAnotarElHiloDeCodex => "\n## Следующие задания\n\nПрежде чем начать, выполни один раз эту команду, чтобы MMCelt мог присылать следующие задания в этот же разговор (в PowerShell поставь перед ней `& `):\n\n`{}`\n",
            Texto::ModalPermitirHerramientasSinPreguntar => "Разрешить агенту использовать инструменты MMCelt без запроса",
            Texto::ModalPermitirHerramientasSinPreguntarAyuda => "При подключении Codex одобрит инструменты MMCelt и будет доверять рабочей папке, а Claude Code разрешит их в локальных настройках этой папки. Это одна настройка для всех агентов: при её изменении MMCelt сразу применяет её к агентам, уже подключённым к этой папке. Снятие флажка удаляет одобрение, записанное MMCelt; доверие Codex к папке остаётся и удаляется вручную в его config.toml.",
            Texto::SesionAgenteClaudeCodePreguntaPorLaCarpeta => "Claude Code один раз спросит, доверяете ли вы этой папке: ответьте «да».",

        }
    }

    /// La version en chino simplificado.
    fn chino(self) -> &'static str {
        match self {
            Texto::MenuArchivo => "📁 文件",
            Texto::ArchivoNuevoMapa => "📄 新建思维导图",
            Texto::ArchivoEjemplos => "📚 示例（完整导图）",
            Texto::ArchivoPlantillas => "✨ 架构模板",
            Texto::ArchivoEscanearCarpeta => "🔍 扫描代码文件夹...",
            Texto::ArchivoEscanearCarpetaAyuda => "自动将磁盘上的现有代码文件夹映射为思维导图",
            Texto::ArchivoAbrirMapa => "📂 打开导图 (.mmcelt / .json)...",
            Texto::ArchivoGuardar => "💾 保存",
            Texto::ArchivoGuardarComo => "💾 另存为...",
            Texto::MenuEdicion => "✏️ 编辑",
            Texto::EdicionDeshacer => "↩️ 撤销",
            Texto::EdicionRehacer => "↪️ 重做",
            Texto::PanelBuscarNodo => "🔍 按标题或标签搜索",
            Texto::PanelBusquedaSinResultados => "没有匹配的节点",
            Texto::PanelFiltroTodosLosEstados => "全部状态",
            Texto::PanelFiltroTodasLasPrioridades => "全部优先级",
            Texto::VerAutoguardado => "💾 自动保存",
            Texto::AutoguardadoDesactivado => "关闭",
            Texto::AutoguardadoCadaMinuto => "每分钟",
            Texto::AutoguardadoCadaNMinutos => "每 {} 分钟",
            Texto::EdicionAnadirHijo => "➕ 添加子节点",
            Texto::EdicionAnadirHermano => "➕ 添加同级节点",
            Texto::EdicionEliminarNodo => "🗑️ 删除选中节点",
            Texto::EdicionCrearConexionCruzada => "🔗 创建交叉关联 / 依赖关系...",
            Texto::AvisoProyectoNuevo => "新项目已创建。",
            Texto::AvisoSeleccionaNodoDeOrigen => "请先选择起始节点",
            Texto::AvisoMapaImportado => "导图已导入。",
            Texto::AvisoCopiaDelAnterior => "先前的导图已保存为恢复副本。",
            Texto::AvisoSinCopiaDelAnterior => "无法保存先前导图的副本。",
            Texto::AvisoRelacionAnadida => "已添加交叉关联",
            Texto::AvisoRelacionNoCreada => "无法创建关联：请检查目标节点是否存在于导图中",
            Texto::EjemploAhorcado => "🎮 电子游戏：猜单词游戏（绞刑架）",
            Texto::EjemploAhorcadoAyuda => "小型编程项目：逻辑、界面、数据与测试，包含待决疑问",
            Texto::EjemploNegocio => "🍲 外卖餐饮业务",
            Texto::EjemploNegocioAyuda => "非技术示例：产品、许可、成本与客户，包含已否决的决策",
            Texto::AvisoEjemploTecnicoCargado => "示例已加载。请查看备注以及标记为疑问的节点。",
            Texto::AvisoEjemploNegocioCargado => "示例已加载。MMCelt 同样适用于商业业务与软件项目。",
            Texto::PlantillaArquitecturaLimpia => "🏛️ Clean Architecture (Hexagonal)",
            Texto::PlantillaFullstack => "🌐 Fullstack Web App（全栈 Web 应用）",
            Texto::AvisoPlantillaArquitecturaCargada => "整洁架构模板已加载。",
            Texto::AvisoPlantillaFullstackCargada => "Fullstack 模板已加载。",
            Texto::AvisoRepositorioMapeado => "仓库 {} 已成功映射。",
            Texto::AvisoRepositorioMapeadoConOmisiones => "仓库 {} 已映射；有 {n} 个文件夹或文件无法读取，未包含在导图中。",
            Texto::AvisoArchivoAbierto => "已打开 {}。",
            Texto::AvisoNodosReorganizados => "节点已重新排列",
            Texto::AvisoReorganizarNoAplica => "在自由手动布局下需自行放置节点：请切换布局模式以让程序自动排列",
            Texto::AvisoEligeUnDestino => "请先选择目标节点",
            Texto::AvisoSeleccionaUnNodo => "请先选择一个节点",
            Texto::AvisoArrastreEnModoAutomatico => "当前为自动布局模式：请切换至“自由手动拖拽”以手动固定节点位置",
            Texto::BotonCancelar => "取消",
            Texto::BotonCerrar => "关闭",
            Texto::BotonEntendido => "我知道了",
            Texto::SesionAgenteTitulo => "发送给智能代理",
            Texto::SesionAgenteContrato => "MMCelt 协议（受保护）",
            Texto::SesionAgenteReglas => "项目通用规则",
            Texto::SesionAgenteContexto => "思维导图上下文（自动生成）",
            Texto::SesionAgenteEncargo => "本次会话任务",
            Texto::SesionAgenteFuentes => "已检测到原生指令（不会自动加入）",
            Texto::SesionAgenteGuardarReglas => "保存为通用规则",
            Texto::SesionAgenteIniciar => "在控制台中启动",
            Texto::SesionAgenteEjecutable => "将打开此可执行文件",
            Texto::SesionAgenteSoloMcpAviso => "仅 MCP：MMCelt 会准备文件并监视思维导图，但不会打开控制台。",
            Texto::SesionAgenteEncargoVacioAviso => {
                "任务为空。要发送给智能代理，请先定义要执行的任务。"
            }
            Texto::SesionAgenteBotonConfigurarEncargo => "配置任务...",
            Texto::SesionAgentePrepararMcp => "为 MCP 做准备",
            Texto::SesionAgentePreparando => "正在准备思维导图和会话文件…",
            Texto::MenuInteligenciaArtificial => "🤖 人工智能",
            Texto::MenuVerYDiseno => "🎨 视图与设计",
            Texto::MenuAyuda => "❓ 帮助",
            Texto::BarraCerrarAyudaDetallada => "📖 关闭帮助",
            Texto::BarraAbrirAyudaDetallada => "📖 详细帮助",
            Texto::BarraSinGuardar => "📄 [未保存]",
            Texto::BarraMapaSinNombre => "导图",
            Texto::GalletaGuiaRapida => "🍪 快速指南：",
            Texto::GalletaMasInfo => "+详情",
            Texto::GalletaMasInfoAyuda => "打开右侧面板以查看完整详细信息、可选操作与操作步骤",
            Texto::GalletaOcultarAyuda => "隐藏引导提示（可在“帮助”菜单中重新开启）",
            Texto::ArchivoExportarMarkdown => "🤖 导出面向 AI 的 Markdown (.md)",
            Texto::ArchivoExportarOpml => "🧭 导出为 OPML (.opml)...",
            Texto::ArchivoImportarOpml => "🧭 从 OPML 导入 (.opml)...",
            Texto::ModalOpmlEsquemaOpml => "OPML 大纲 (*.opml)",
            Texto::AvisoOpmlExportado => "已导出到 {}。",
            Texto::AvisoOpmlImportado => "已导入 {}。",
            Texto::AvisoOpmlImportadoSinMetadatos => {
                "已导入 {}。该文件不含 MMCelt 元数据，已使用默认值。"
            }
            Texto::AvisoOpmlNoSePudoInterpretar => "无法将该文件解析为 OPML。",
            Texto::ContextoExportarOpml => "导出为 OPML",
            Texto::ContextoImportarOpml => "从 OPML 导入",
            Texto::ArchivoExportarFreemind => "🧭 导出为 FreeMind (.mm)...",
            Texto::ArchivoImportarFreemind => "🧭 从 FreeMind 导入 (.mm)...",
            Texto::ModalFreemindEsquemaMm => "FreeMind 导图 (*.mm)",
            Texto::AvisoFreemindExportado => "已导出到 {}。",
            Texto::AvisoFreemindImportado => "已导入 {}。",
            Texto::AvisoFreemindImportadoSinMetadatos => {
                "已导入 {}。该文件不含 MMCelt 元数据，已使用默认值。"
            }
            Texto::AvisoFreemindNoSePudoInterpretar => "无法将该文件解析为 FreeMind (.mm)。",
            Texto::ContextoExportarFreemind => "导出为 FreeMind",
            Texto::ContextoImportarFreemind => "从 FreeMind 导入",
            Texto::ArchivoDialogoSeleccionarCarpeta => "选择要映射的代码文件夹",
            Texto::EjemplosEncabezado => "包含真实备注与待决疑问的示例导图：",
            Texto::EdicionEditarTextoDelNodo => "✏️ 编辑节点文本",
            Texto::TeclaSuprimir => "Del",
            Texto::TeclaEspacio => "空格",
            Texto::TeclaInicio => "Home",
            Texto::TeclaInsertar => "Insert",
            Texto::BarraVersionNuevaDisponible => "⬆ 有新版本可用：",
            Texto::VerComprobarVersionNueva => "启动时检查是否有新版本",
            Texto::SueltaHacerHijo => "➕ 设为子节点",
            Texto::SueltaConectar => "🔗 用连接线关联",
            Texto::SueltaMoverSinTapar => "➡ 移到此处且不遮挡",
            Texto::SueltaCancelar => "↩ 取消",
            Texto::SueltaHacerHermano => "↔ 设为同级节点",
            Texto::SueltaNoSePuedeConectar => "无需连接：它们已通过层级关系或其他连接相连。",
            Texto::SueltaNoSePuedeHacerHijo => "无法执行：这是根节点、已是该节点的子节点，或会形成循环。",
            Texto::SueltaNoSePuedeHacerHermano => "无法执行：下方节点是根节点、两者已是同级节点，或会形成循环。",
            Texto::SueltaNoSePuedeMover => "无法移动：两个节点已不是同级节点，或其中一个已不在导图中。",
            Texto::MenuContextualTitulo => "节点操作",
            Texto::IconoTieneNotas => "📝 包含备注：选中该节点即可在检查器中阅读",
            Texto::IaConectarConMisIas => "🔌 将MMCelt连接到我的AI...",
            Texto::IaConectarConMisIasAyuda => "自动检测已安装的控制台智能体（Claude Code、Codex CLI、Antigravity CLI (agy)）并一键连接到MMCelt",
            Texto::IaMenuEnviarA => "📤 发送到...",
            Texto::IaMenuEnviarAAyuda => "保存思维导图，导出 AI 文档并启用自动跟踪",
            Texto::IaSinAgentesDetectados => "未检测到已安装的智能体。",
            Texto::IaDetenerSeguimiento => "⏹ 停止跟踪",
            Texto::IaVigilandoCambios => "🟢 正在监视 AI 更改",
            Texto::BloqueoAgenteTrabajando => "🔒 有代理正在处理此导图：完成前无法编辑",
            Texto::BloqueoRecuperarControl => "收回控制权",
            Texto::AvisoBloqueoEdicionRechazada => "代理工作期间导图已锁定：更改未应用",
            Texto::AvisoBloqueoCierreEnEspera => "代理交付导图或你收回控制权后才能关闭 MMCelt",
            Texto::AvisoIaNodosDemasiadoHondos => "{} 个节点超出最大深度，未导入",
            Texto::AvisoIaConexionSinExtremo => "未创建与“{}”的连接：没有该标题的节点",
            Texto::AvisoIaConexionAmbigua => "未创建与“{}”的连接：有多个节点使用该标题",
            Texto::AvisoIaRelacionDesconocida => "无法识别关系类型“{}”，已改用“{}”",
            Texto::AvisoMapaDelAgenteNoValido => "代理留下的导图无法打开，保留原导图。详情见错误日志",
            Texto::AvisoImportacionVariasRaices => "文档有 {} 个根节点：已全部挂到以文档标题命名的新根节点下",
            Texto::ContextoImportarOpmlVariasRaicesAlTope => "从 OPML 导入：将文档的多个根节点合并到新根节点下后，有一个分支超出了层级上限",
            Texto::ContextoImportarFreemindVariasRaicesAlTope => "从 FreeMind 导入：将文档的多个根节点合并到新根节点下后，有一个分支超出了层级上限",
            Texto::AvisoIaYMas => "另有 {} 条提示",
            Texto::MdAlcanceSoloElMapa => "只处理这张思维导图：不要编写代码，也不要创建或修改项目文件，并通过 MMCelt 的 MCP 工具把结果写回导图。\n",
            Texto::MdSinCorrecciones => "导图中没有记录任何修正或已批准的分支。\n\n",
            Texto::MdSinDudas => "导图中没有记录任何疑问、假设或阻碍。\n\n",
            Texto::ContratoAlcance => "范围：只做任务要求的事，不做任务之外的事。如果任务只涉及导图，不要编写代码，也不要修改项目文件。\n\n",
            Texto::ContratoIdioma => "语言：请用简体中文回复用户，并用简体中文撰写你添加到导图中的内容（标题、备注和进度）。工具名称、JSON 键和规范值保持原样，不要翻译。\n\n",
            Texto::ContratoValoresCanonicos => "必须原样发送的规范值：\n",
            Texto::PromptCabeceraContrato => "# MMCELT 约定\n\n",
            Texto::PromptPrecedencia => "优先级：人工修正 > MMCelt 约定 > 任务 > 项目规则。\n\n",
            Texto::PromptCabeceraReglas => "\n# 项目通用规则\n\n",
            Texto::PromptCabeceraContexto => "\n# 导图上下文\n\n",
            Texto::PromptCabeceraEncargo => "\n# 本次会话的任务\n\n",
            Texto::PromptCabeceraFuenteNativa => "\n\n## 已接受的原生来源：",
            Texto::PlantillaEncargoOpcionD => "选项 D：根据导图编写应用程序",
            Texto::MdOpcionDProgramar => "### 选项 D：根据导图编写应用程序\n",
            Texto::MdProgramarAPartirDelMapa => "我想编写 MMCelt 思维导图“{}”所描述的应用程序。只在导图文件旁边的子文件夹“{}”中编写代码，除导图外不要修改该文件夹以外的任何内容。\n在编写代码之前：\n1. 用 MMCelt 的 MCP 工具读完整张导图，不要问我导图里已经写明的内容。\n2. 询问我的需求，每次只问一个问题，并为每个问题给出你推荐的选项：在哪里使用（电脑、手机、浏览器或多种：Windows、Linux、网页、Android）；如何获取（安装、无需安装直接打开，或是网页）；是否需要离线工作；保存哪些数据（不保存、保存在设备上，或通过账户共享）；由谁维护（我是否会编程）；以及有哪些限制（只用免费的、许可证、不用付费服务）。\n3. 不要问我技术问题：由你提出编程语言和框架，说明优缺点并给出一个替代方案，然后等我批准或要求换一个。\n4. 分步骤向我展示计划，用 MCP 工具把每个决定记录到导图中，安装任何东西之前先征得我的同意。\n5. 不运行测试就不要认为任何工作已完成；完成后，向我说明如何启动程序。\n",
            Texto::VerVisionPasoAPaso => "逐步查看",
            Texto::BarraVisionPasoAPasoActiva => "逐步查看：点击卡片即可逐步浏览导图；按 Esc 或点击空白处可取消焦点。",
            Texto::AvisoAgenteTermino => "✅ 代理已完成：导图可以再次编辑",
            Texto::HistorialEncargosTitulo => "任务历史\n\n每次向代理发送任务时，MMCelt 都会在此添加一条记录；代理宣布完成时，再添加一行。每个任务的原文写在其记录下面。\n",
            Texto::HistorialEncargoEnviado => {
                "\n{}：已向 {} 发送关于导图“{}”的任务。发送状态：{}。\n任务原文：\n{}\n"
            }
            Texto::HistorialEncargoTerminado => "\n{}：{} 已完成关于导图“{}”的任务。\n",
            Texto::HistorialEstadoPreparado => "已准备，未打开控制台",
            Texto::HistorialEstadoIniciado => "已打开控制台",
            Texto::HistorialEstadoFallido => "无法打开控制台",
            Texto::HistorialEstadoTerminado => "已完成",
            Texto::CarpetaTrabajoConAgentes => "代理工作",
            Texto::NombreDelLeemeDeLaCarpeta => "说明.txt",
            Texto::NombreDelHistorialDeEncargos => "任务历史.txt",
            Texto::CarpetaDeLosEnvios => "已发送任务",
            Texto::CarpetaDeLasCopiasDeSeguridad => "备份",
            Texto::NombreDelEncargoDelEnvio => "任务.txt",
            Texto::NombreDeLasInstruccionesDelEnvio => "给代理的完整说明.md",
            Texto::NombreDeLosDatosDelEnvio => "发送数据.json",
            Texto::LeemeDeLaCarpetaDeTrabajo => "MMCelt 工作文件夹里有什么\n\nMMCelt 创建了这个文件夹，方便你跟进与人工智能代理一起完成的工作，查找所需内容，并在以后继续。本文件说明工作文件夹中的每一项是什么；工作文件夹就是包含本文件夹的那个文件夹。\n\n导图\n\n工作文件夹中扩展名为 .mmcelt 的文件就是你的导图。它们是你的工作成果：请用 MMCelt 打开。\n\n给 AI 的文档\n\n每个导图旁边都有一个同名、以 _AI.md 结尾的文档；例如，plan_AI.md 对应 plan.mmcelt。它是写给代理阅读的导图。每次你把导图发送给代理、每次代理保存导图时，MMCelt 都会重新生成它，所以请勿手动编辑：你的修改会丢失。\n\n任务历史\n\n本文件夹中的“{historial}”文件依次列出 MMCelt 发送给代理的每个任务：日期、代理、导图、发送结果和任务原文。它也会记录代理何时完成。\n\n任务历史中的日期以及发送文件夹和备份名称中的日期都使用本计算机的本地时间。在任务历史中，每个日期后面的括号里还写有它与 UTC 的时差；例如，2026-12-15 16.19 (UTC+01:00)。\n\n已发送任务\n\n“{envios}”文件夹为每次发送保存一个文件夹。文件夹名称包含日期和时间、代理和导图；例如，2026-12-15 16.11 Codex CLI - plan。里面有三个文件。“{encargo}”是你写下的任务原文。“{instrucciones}”是代理收到的完整说明，包括任务、项目规则和导图。“{datos}”保存发送的技术数据，MMCelt 用它判断代理何时完成。\n\n备份\n\n“{copias}”文件夹保存导图及其给 AI 的文档的副本，在代理覆盖它们之前生成。每个导图有一个文件夹，每个副本的名称里写有生成的日期和时间；例如，plan 2026-12-15 16.11.05.mmcelt。要恢复副本，请用 MMCelt 打开它，例如双击，再以导图的名称保存；或者把它复制到工作文件夹，并用导图的名称替换原文件。\n\nMMCelt 为每个文件保留最新的 {copias_por_archivo} 个副本，并删除更早的副本。这个数目可以在 MMCelt 的偏好设置文件 {preferencias} 中通过 copias_de_seguridad_por_archivo 值修改。\n\n.mmcelt 文件夹\n\n工作文件夹中的 .mmcelt 文件夹是 MMCelt 的内部文件夹：它保存项目的身份、项目配置以及与代理的对话。请勿编辑或删除它，否则 MMCelt 和代理将无法继续之前的工作。\n\n可以删除的内容\n\n你可以放心删除不再需要的备份、代理已经完成的发送文件夹、任务历史和本文件；MMCelt 会在需要时重新开始任务历史并重新写入本文件。请勿删除导图：它们是你的工作成果。\n",
            Texto::IaImportarDesdeIa => "📥 从AI导入（ChatGPT、Claude、Gemini）...",
            Texto::IaCopiarPromptMaestro => "📋 复制供AI使用的主提示词...",
            Texto::IaEnviarCorrecciones => "🛑 向AI发送修正意见与指令...",
            Texto::IaPrevisualizarMarkdown => "👁️ 预览AI Markdown (.md)...",
            Texto::IaExportarArchivoMd => "💾 导出供AI使用的.md文件...",
            Texto::AvisoMapaActualizadoPorIA => "思维导图已根据 AI 的更改自动更新。",
            Texto::AvisoCambioExternoConCambiosLocales => "AI 修改了文件，但您有未保存的本地更改。您的工作已保留。",
            Texto::AvisoSeguimientoIniciado => "已为此思维导图启用自动跟踪。",
            Texto::AvisoSeguimientoDetenido => "自动跟踪已停止。",
            Texto::VerTamanoDeLaInterfaz => "界面大小：",
            Texto::VerEscalaCompacto => "紧凑 — 屏幕容纳更多内容",
            Texto::VerEscalaNormal => "标准 — 系统原生尺寸",
            Texto::VerEscalaComodo => "舒适 — 大屏幕或缓解眼疲劳",
            Texto::VerEscalaGrande => "较大 — 4K屏幕或中等视距",
            Texto::VerEscalaTelevisor => "电视 — 适合远距离观看",
            Texto::VerReducirTamanoAyuda => "缩小界面尺寸 (Ctrl -)",
            Texto::VerAumentarTamanoAyuda => "放大界面尺寸 (Ctrl +)",
            Texto::VerTamanoSeRecuerda => "支持使用 Ctrl + 和 Ctrl - 快捷键。重启程序后保留设置。",
            Texto::VerDisposicionEspacial => "空间布局：",
            Texto::VerCentrarVista => "🎯 将视图居中到中心节点",
            Texto::VerReorganizarLosNodos => "🔄 重新排列节点",
            Texto::VerIdioma => "语言 / Language：",
            Texto::VerTemaVisual => "视觉主题：",
            Texto::AyudaAcercaDe => "ℹ️ 关于 MMCelt（版本与编译信息）",
            Texto::AyudaAcercaDeAyuda => "显示程序版本、编译日期以及当前可执行文件的运行路径",
            Texto::AyudaGalletasPrincipiantes => "🍪 初学者引导提示",
            Texto::AyudaGuiasRapidas => "快速指南（+详情）：",
            Texto::AyudaPrimerosPasos => "🏁 入门与导航...",
            Texto::AyudaAtajosYCreacion => "⌨️ 快速创建与快捷键...",
            Texto::AyudaVisionDelCreador => "🧭 创建者愿景（供AI参考）...",
            Texto::AyudaMapeoDeArchivos => "📁 代码文件映射 (file_path)...",
            Texto::AyudaControlHumano => "🛑 人工把控与修正指令...",
            Texto::AyudaExportarMarkdown => "🤖 包含元提示词的Markdown导出...",
            Texto::AyudaImportarDesdeIa => "📥 从AI双向导入...",
            Texto::AyudaIntegracionesConIas => "AI 集成：",
            Texto::AyudaServidorMcp => "🟣 MCP 服务器与 AI 智能体...",
            Texto::AyudaClaudeCode => "🟣 Claude Code（终端 CLI）...",
            Texto::AyudaChatGpt => "🟢 Codex CLI 与 ChatGPT...",
            Texto::AyudaGemini => "🔵 Antigravity CLI (agy)...",
            Texto::AyudaVerTodosLosAtajos => "⌨️ 查看所有键盘快捷键...",

            Texto::ModalSeEncontroTrabajoSin => "🛟 发现未保存的内容",
            Texto::ModalLaSesionAnteriorTermino => "上一会话结束时未保存更改。",
            Texto::ModalHayUnaCopiaAutomatica => "有可用的自动备份 {descripcion}。",
            Texto::ModalContieneTitulomapaConTotalnodos => "包含“{titulo_mapa}”，共 {total_nodos} 个节点。",
            Texto::ModalRecuperarEseTrabajo => "🛟 恢复该内容",
            Texto::ModalCargaLaCopiaAutomatica => "加载自动备份并放弃示例导图",
            Texto::ModalDescartarlaYEmpezarDe => "放弃并重新开始",
            Texto::ModalBorraLaCopiaAutomatica => "删除自动备份。此操作无法撤销",
            Texto::ModalLaCopiaSeGuarda => "备份保存在 MMCelt 数据目录中，而非您的项目文件中。",
            Texto::ModalAcercaDeMmcelt => "ℹ️ 关于 MMCelt",
            Texto::ModalMmcelt => "🧠 MMCelt",
            Texto::ModalMapasMentalesParaDirigir => "用于引导AI模型的思维导图",
            Texto::ModalVersion => "版本",
            Texto::ModalCompilado => "构建时间",
            Texto::ModalRama => "分支",
            Texto::ModalSeCompiloConCambios => "⚠️ 包含未提交的更改进行构建：此可执行文件与指定的提交不完全对应。",
            Texto::ModalEjecutableEnUso => "当前运行程序",
            Texto::ModalNoSePudoDeterminar => "(无法确定)",
            Texto::ModalCopiarEstosDatos => "📋 复制这些信息",
            Texto::ModalUtilParaIncluirlosAl => "用于在反馈问题时提供技术详情",
            Texto::ModalTambienPuedesComprobarloSin => "您也可以在终端中运行“mmcelt --version”直接查看。",
            Texto::ModalDatosDeLaCompilacion => "构建详情已复制到剪贴板",
            Texto::ModalImportarMapaMentalDesde => "📥 从AI导入思维导图 (ChatGPT, Claude, Gemini)",
            Texto::ModalPegaAContinuacionEl => "请在下方粘贴由任意AI模型生成的文本或JSON数据块：",
            Texto::ModalMmceltInterpretaraAutomaticamenteLa => "MMCelt 将自动解析层级结构、备注、状态、优先级及关联。",
            Texto::ModalEstoSustituyeElMapa => "⚠️ 这将完全替换当前打开的导图。替换前会自动保存可恢复的备份。",
            Texto::ModalPegaAquiElJson => "在此粘贴AI返回的JSON或大纲...",
            Texto::ModalSustituirElMapaPor => "✨ 使用AI生成内容替换导图",
            Texto::ModalImportacionDesdeIa => "从AI导入",
            Texto::ModalPegaAquiConCtrl => "按 Ctrl + V 在此粘贴模型的回复。",
            Texto::ModalInstruccionMaestraParaModelos => "📋 供AI模型使用的提示词指令",
            Texto::ModalUsaEstaInstruccionPara => "使用此提示词让 ChatGPT、Claude 或 Gemini 将对话或代码转换为 MMCelt 导图：",
            Texto::ModalCopiarPromptAlPortapapeles => "📋 复制提示词到剪贴板",
            Texto::ModalPromptMaestroCopiadoAl => "主提示词已复制到剪贴板",
            Texto::ModalVistaPreviaDelArchivo => "👁️ 供AI使用的 .md 文件预览",
            Texto::ModalEsteEsElDocumento => "这是将发送给AI模型的提示词工程结构化文档：",
            Texto::ModalCopiarTodoElMarkdown => "📋 复制全部 Markdown",
            Texto::ModalMarkdownCopiadoAlPortapapeles => "Markdown 已复制到剪贴板",
            Texto::ModalGuardarComoArchivoMd => "💾 另存为 .md 文件",
            Texto::ModalGuardadoEn => "已保存至 {}",
            Texto::EstadoGuardandoElMapa => "正在保存导图…",
            Texto::EstadoAbriendoElMapa => "正在打开导图…",
            Texto::EstadoBuscandoAgentes => "正在查找智能体…",
            Texto::EstadoPreparandoLaSesion => "正在准备会话…",
            Texto::ModalExportarElMarkdownPara => "导出供AI使用的 Markdown",
            Texto::ModalDirectivasDeCorreccionY => "🛑 要求AI修正的指令与反馈",
            Texto::ModalUsaEsteDocumentoPara => "使用此文档将项目交回AI并附带您的强制修正要求：",
            Texto::ModalResaltaAutomaticamenteLosNodos => "自动突出显示弃用的节点、修正备注和已核准的决策。",
            Texto::ModalCopiarDirectivasDeCorreccion => "📋 复制修正指令",
            Texto::ModalDirectivasDeCorreccionCopiadas => "修正指令已复制到剪贴板",
            Texto::ModalGuardarComoArchivo => "💾 另存为文件",
            Texto::ModalGuardarLasDirectivasDe => "保存修正指令",
            Texto::ModalVisionDelCreadorY => "🧭 创建者愿景与项目目标（供AI参考）",
            Texto::ModalProyectoEInstruccionesIa => "🧭 项目与 AI 指令",
            Texto::PestanaProyectoIaProyecto => "项目",
            Texto::PestanaProyectoIaInstrucciones => "指令",
            Texto::PestanaProyectoIaPlantillas => "任务模板",
            Texto::PestanaProyectoIaVistaCompleta => "完整预览",
            Texto::ProyectoIaAyudaInicial => "开始时只需填写“项目”。指令、模板和来源均为可选项，之后仍可检查。",
            Texto::ProyectoIaGuardarComoPlantilla => "将当前任务保存为模板",
            Texto::ProyectoIaAplicarPlantilla => "应用",
            Texto::PlantillaEncargoOpcionA => "选项 A：战略规划与执行方案",
            Texto::PlantillaEncargoOpcionB => "选项 B：应用更正与方向重调",
            Texto::PlantillaEncargoOpcionC => "选项 C：疑点排查与风险审计",
            Texto::ProyectoIaNombrePlantillaHint => "模板名称...",
            Texto::ProyectoIaPlantillaGuardadaAviso => "模板保存成功",
            Texto::ProyectoIaTextosPropiosSinTraducir => "您编写的规则或任务仍保持原语言：它们不会自动翻译。",
            Texto::ProyectoIaRestaurarPlantilla => "恢复推荐规则",
            Texto::ProyectoIaPlantillaRecomendadaContenido => "目标：在遵守项目人工决定的前提下完成所需结果。采用小步、可验证的更改。未检查结果并说明所得证据前，不得宣布任务完成。保护用户数据，并在执行任何不可逆操作前请求确认。",
            Texto::ProyectoIaIdiomaDocumento => "AI 文档语言",
            Texto::ProyectoIaCarpetaTrabajo => "项目工作文件夹",
            Texto::ProyectoIaExplicacionCarpetaTrabajo => "项目指令和来源均在此文件夹中读取和保存。如需使用其他文件夹，请将导图保存在所需文件夹中。",
            Texto::ProyectoIaFuentesVacias => "未找到原生指令文件。如需加入，请在此文件夹中手动创建一个受支持名称的文件：",
            Texto::ProyectoIaFuenteNueva => "新来源（待接受）",
            Texto::ProyectoIaFuenteAceptada => "已接受且未更改的来源",
            Texto::ProyectoIaFuenteModificada => "来源已修改，需要重新审核",
            Texto::ProyectoIaAceptarFuente => "接受此版本",
            Texto::ProyectoIaVersionAnterior => "之前接受的版本",
            Texto::ProyectoIaVersionActual => "当前版本",
            Texto::ProyectoIaConfirmacionCaducada => "确认已失效。请在启动智能体前重新审核内容。",
            Texto::ProyectoIaErrorAlAbrir => "无法打开“项目与 AI 指令”，因为项目工作文件夹无效或不存在。",
            Texto::ProyectoIaErrorAccionRecomendada => "要解决此问题，请通过“另存为”将导图保存到可访问的文件夹中，或打开位于有效文件夹中的导图。",
            Texto::ModalErrorAperturaProyectoTitulo => "⚠️ 项目文件夹不可用",
            Texto::BotonIrAConexiones => "连接我的 AI...",
            Texto::ModalMapaEnRaizTitulo => "⚠️ 导图位于驱动器根目录下",
            Texto::ModalMapaEnRaizExplicacion => "此思维导图位于驱动器或卷的根目录中。出于安全考虑以及为了严格限制对文件的访问范围，AI 项目不能将整个卷的根目录作为工作区。\n\n为了安全地配合 AI 智能体工作，导图必须存放在专用项目文件夹内。",
            Texto::BotonMoverMapaACarpeta => "将此导图移动到项目文件夹...",
            Texto::BotonCrearNuevoEnCarpeta => "在文件夹内创建新导图...",
            Texto::BotonMantenerEnRaizSinIa => "保留在根目录（不启用 AI 功能）",
            Texto::AvisoMapaMovidoConExito => "思维导图已成功移至项目文件夹",
            Texto::ErrorDestinoYaExiste => "目标文件夹中已存在同名文件",
            Texto::ErrorNoSePudoMoverMapa => "无法将思维导图文件移动到所选文件夹",
            Texto::MotivoNoSePudoCrearLaCarpetaPorDefecto => "无法创建 MMCelt 默认使用的导图文件夹",
            Texto::ModalGuardarComoOtraCarpetaTitulo => {
                "您想移动项目还是保存副本？"
            }
            Texto::ModalGuardarComoOtraCarpetaExplicacion => {
                "您选择将思维导图保存在与当前项目不同的文件夹中。\n\n您可以保存副本而不移动当前项目，或者保存并将工作会话迁移至新文件夹。"
            }
            Texto::BotonGuardarCopiaAqui => "在此保存副本",
            Texto::BotonGuardarYTrabajarEnNueva => "保存并在新文件夹中工作",
            Texto::CierreConCambiosTitulo => "关闭前保存更改？",
            Texto::CierreConCambiosExplicacion => "导图中有尚未保存的更改。如果不保存就关闭，这些更改将会丢失。",
            Texto::CierreBotonGuardar => "保存",
            Texto::CierreBotonNoGuardar => "不保存",
            Texto::CierreBotonCancelar => "取消",
            Texto::ModalSinCarpetaDeProyecto => "(无项目文件夹)",
            Texto::ModalEstaInformacionSeColocara => "此信息将置于 Markdown 核心区域，以便AI精确理解您的预期目标：",
            Texto::ModalQueHasIntentadoPlasmar => "🎯 您希望通过此导图表达什么？（创建者愿景）：",
            Texto::ModalExplicaConTusPropias => "请用自己的话描述项目核心、解决的问题以及分支结构的设计初衷...",
            Texto::ModalQueObjetivosYResultados => "🏁 您希望通过此构想达成哪些目标与成果？：",
            Texto::ModalEntregablesEsperadosMetricasDe => "预期交付物、成功指标以及希望AI协助规划的关键里程碑...",
            Texto::ModalPublicoObjetivoContextoDe => "👥 目标受众 / 应用场景：",
            Texto::ModalEjDesarrolladoresRustEmprendedores => "例如：Rust开发者、创业团队、B2B客户、个人使用...",
            Texto::ModalAutorCreador => "👤 作者 / 创建者：",
            Texto::ModalGuardarMetadatosDelProyecto => "✅ 保存项目元数据",
            Texto::ModalMetadatosYVisionDel => "项目元数据与愿景已更新",
            Texto::ModalAtajosDeTecladoY => "❓ 键盘快捷键与 MMCelt 帮助",
            Texto::ModalAtajosDeCreacionY => "创建与导航快捷键",
            Texto::ModalAnadirNodoHijoAl => "为选中节点添加子节点",
            Texto::ModalAnadirNodoHermanoMismo => "添加同级节点（同层级）",
            Texto::ModalEliminarElNodoSeleccionado => "删除选中节点及其子分支",
            Texto::ModalEditarTextoDelNodo => "编辑选中节点的文本",
            Texto::ModalArrastrarConClicCentral => "按住鼠标中键 / 右键拖拽",
            Texto::ModalMoversePorElLienzo => "在无限画布中平移视角",
            Texto::ModalRuedaDelRaton => "鼠标滚轮",
            Texto::ModalZoomInZoomOut => "放大 / 缩小",
            Texto::ModalEmpezarUnMapaNuevo => "新建导图（已自动备份上份内容）",
            Texto::ModalGuardarMapaMentalMmcelt => "保存思维导图 (.mmcelt)",
            Texto::ModalExportarArchivoMarkdownMd => "导出供AI使用的 Markdown 文件 (.md)",
            Texto::ModalCentrarLaVistaEn => "视角居中于根节点",
            Texto::ModalBuscarUnNodo => "按标题或标签搜索节点",
            Texto::ModalDeshacerElUltimoCambio => "撤销上一次更改",
            Texto::ModalRehacerLoDeshecho => "重做已撤销的更改",
            Texto::ModalAgrandarOReducirToda => "缩放完整界面（字体、按钮与面板）",
            Texto::ModalDevolverLaInterfazA => "重置界面为默认大小",
            Texto::ModalVesLaAplicacionPequena => "在高清大屏上界面显得过小？请按 Ctrl + 进行放大，或通过“视图与设计 → 界面缩放”调整。设置将自动保持。",
            Texto::ModalInteroperabilidadConIa => "AI互操作性",
            Texto::ModalUsaElBotonExportar => "• 点击“🤖 导出面向 AI 的 Markdown (.md)”按钮生成结构化文件，可直接提供给 ChatGPT、Claude、Gemini 或 DeepSeek。",
            Texto::ModalUsaPromptParaIa => "• 点击“📋 复制供AI使用的主提示词...”获取指令，让模型将笔记转换为 MMCelt 格式。",
            Texto::ModalUsaImportarDesdeIa => "• 点击“📥 从AI导入（ChatGPT、Claude、Gemini）...”粘贴回复，秒级生成思维导图。",
            Texto::ModalCrearRelacionCruzadaTransversal => "🔗 创建交叉关联",
            Texto::ModalDesdeElNodo => "起始节点：`{}`",
            Texto::ModalSeleccionarNodoDestino => "选择目标节点：",
            Texto::ModalEligeNodoDeDestino => "-- 请选择目标节点 --",
            Texto::ModalTipoDeRelacion => "关联类型：",
            Texto::ModalMotivoExplicacionDelVinculo => "关联原因 / 说明：",
            Texto::ModalCrearRelacion => "创建关联",
            Texto::ModalNombredelarelacion => "{}: {nombre_de_la_relacion}",
            Texto::ModalConectarMmceltConMis => "🔌 将 MMCelt 连接至我的AI",
            Texto::ModalRegistraMmceltEnTus => "将 MMCelt 注册至AI代理，以便其直接读写您的思维导图。",
            Texto::ModalNoHaceFaltaInstalar => "无需安装额外组件：程序将自行完成配置注册。",
            Texto::ModalCarpetaDeTrabajo => "工作目录",
            Texto::ModalLosAgentesSoloPodran => "AI代理仅允许读写该目录内的文件。任何外部路径均会被严格拒绝。",
            Texto::ModalNoSeEncontroNingun => "在此计算机上未检测到AI代理。",
            Texto::ModalMmceltReconoceClaudeCode => {
                "MMCelt 支持 Claude Code、Codex CLI 与 Antigravity CLI (agy)。"
            }
            Texto::ModalInstalaAlgunoYPulsa => "请安装相应代理后点击“重新扫描”：无需重启 MMCelt。",
            Texto::ModalAgentesEncontrados => "已检测到的代理",
            Texto::ModalVolverABuscar => "🔄 重新扫描",
            Texto::ModalBuscaDeNuevoPor => "重新检索已安装的AI代理",
            Texto::ModalDespuesDeConectarO => "⚠️ 连接或断开后，请重启该AI代理以加载最新配置。",
            Texto::ModalBusquedaDeAgentesActualizada => "代理检索列表已刷新",
            Texto::ModalElArchivoSeCreara => "文件将在建立连接时自动生成。",
            Texto::ModalDesconectar => "断开连接",
            Texto::ModalQuitaMmceltDeEste => "从此AI代理中移除 MMCelt",
            Texto::ModalConectar => "🔌 建立连接",
            Texto::ModalRegistraMmceltEnEste => "在此AI代理中注册 MMCelt",
            Texto::ModalCrearLaCarpetaDe => "创建工作目录",
            Texto::ModalConectadoCon => "已连接至",
            Texto::ModalConectado => "已连接",
            Texto::ModalConectadoAOtraCarpeta => "⚠ 已连接至其他文件夹",
            Texto::ModalRegistradoPorOtraCopia => "⚠ 由另一个 MMCelt 副本注册",
            Texto::ModalActualizarLaConexion => "🔄 更新连接",
            Texto::ModalApuntaALaCarpeta => "其配置中的文件夹是：",
            Texto::ModalActualizarLaCarpeta => "🔄 更新文件夹",
            Texto::ModalProgramaDelAgente => "程序：{}",
            Texto::ModalProgramaDetectado => "自动检测",
            Texto::ModalProgramaElegidoAMano => "手动选择",
            Texto::ModalProgramaNoEncontrado => "未找到此代理的程序。",
            Texto::ModalCambiarRuta => "📂 更改路径...",
            Texto::ModalCambiarRutaAyuda => "如果此代理的程序安装在其他文件夹中，请手动选择",
            Texto::ModalUsarLaDeteccion => "使用自动检测",
            Texto::ModalCuentaDelAgente => "账户“{}”",
            Texto::ModalAnadirCuenta => "添加账户",
            Texto::ModalAnadirCuentaAyuda => "手动添加智能体另一个账户的配置文件夹。",
            Texto::ModalElegirCarpetaDeCuenta => "选择 {} 的账户文件夹",
            Texto::ModalAltaNoAdmitida => "{} 不支持手动添加的账户：它的控制台不会使用该文件夹。",
            Texto::ModalAltaCarpetaYaUsada => "该文件夹已是 {} 的账户：不会再次添加。",
            Texto::ModalQuitarCuenta => "移除账户",
            Texto::ModalQuitarCuentaAyuda => "不再显示这个手动添加的账户；不会从磁盘删除任何内容。",
            Texto::AgenteDescripcionClaudeCode => "Anthropic 的终端编程助手",
            Texto::AgenteDescripcionCodexCli => "OpenAI 的终端编程代理",
            Texto::AgenteDescripcionAgy => "Google 的终端编程代理",
            Texto::ModalPreferenciasNoGuardadas => "无法保存偏好设置",
            Texto::ContratoDevolverIntroduccion => "## 🔄 9. 如何将工作返回此思维导图\n\nMMCelt 提供 MCP 服务器。请勿直接编辑 `.mmcelt` 文件；请使用其工具，以保留人工监督和备份。\n\n",
            Texto::ContratoDevolverFlujo => "1. `mmcelt_workspace_info`：查找授权文件夹和可用导图。\n2. `mmcelt_read_mindmap`：读取节点、UUID、标题和连接。\n3. `mmcelt_get_human_feedback`：读取人工修正和决定。\n4. `mmcelt_sync_ai_progress`：将进度返回现有导图，不替换导图。\n5. `mmcelt_create_mindmap`：创建新导图，不替换人工导图。\n6. `mmcelt_export_ai_markdown`：在需要时重新生成本文档。\n\n标识：标题重复时使用 UUID；同时发送 UUID 和标题时两者必须一致。不得声称人工批准或更改 `review_status`；AI 新增内容标记为 `GeneradoPorIA`。全部工作完成后，请在最后一次调用 `mmcelt_sync_ai_progress`（或 `mmcelt_create_mindmap`）时设置 `work_finished: true`：在此之前，MMCelt 会为用户锁定该导图。\n\n编辑：要重命名节点，请发送其 `id` 和 `new_title`；要移除标签，请使用 `remove_tags`。只能删除（`delete: true`）你自己创建、无人改动过且没有子节点的节点；其他情况请用 `status` `Descartado` 标记。\n\n",
            Texto::ModalRutaElegidaNoValida => "所选路径“{}”不存在或不是程序；将使用自动检测。",
            Texto::ModalElegirProgramaDe => "选择 {} 的程序",
            Texto::ModalDesconectadoDe => "已断开与",
            Texto::ModalMmceltAccionReinicialoPara => "MMCelt {accion} {}。请重启该代理以使更改生效。",
            Texto::ModalCopiaDeSeguridad => "备份路径：{}",
            Texto::ModalConectarConUnAgente => "连接至AI代理",
            Texto::ModalDesconectarDeUnAgente => "断开与AI代理的连接",
            Texto::ModalMapaMentalMmceltMmcelt => "MMCelt 思维导图 (*.mmcelt, *.json)",
            Texto::ModalGuardarMapaMental => "保存思维导图",
            Texto::ModalAbrirMapaMental => "打开思维导图",
            Texto::ModalExportarMarkdownOptimizadoPara => "导出AI优化版 Markdown",
            Texto::ModalArchivoMarkdownMd => "Markdown 文件 (*.md)",

            Texto::InspectorSeleccionaUnNodo => "👈 选择一个节点",
            Texto::InspectorSeleccionaUnNodoDetalle => "点击导图中的任意节点以编辑其详细信息、AI备注、标签与状态。",
            Texto::InspectorTitulo => "📝 节点检查器",
            Texto::InspectorTituloDelConcepto => "概念名称：",
            Texto::InspectorRol => "角色：",
            Texto::InspectorRolAyuda => "查看架构角色指南",
            Texto::InspectorArchivoRuta => "📁 文件/路径：",
            Texto::InspectorArchivoRutaPista => "例如 src/auth/jwt.rs",
            Texto::InspectorArchivoRutaAyuda => "查看如何关联代码文件",
            Texto::InspectorEstado => "状态：",
            Texto::InspectorEstadoAyuda => "查看状态与进度指南",
            Texto::InspectorControlHumano => "人工把控：",
            Texto::InspectorControlHumanoAyuda => "查看人工把控与AI修正指南",
            Texto::InspectorCorreccionExigida => "🛑 要求AI修正 / 执行指令：",
            Texto::InspectorCorreccionExigidaPista => "在此说明AI需要调整或修正的具体内容...",
            Texto::InspectorPrioridad => "优先级：",
            Texto::InspectorEtiquetas => "🏷️ 标签：",
            Texto::InspectorEliminarTagAyuda => "点击删除标签",
            Texto::InspectorAnadirTagPista => "添加标签（例如 frontend）...",
            Texto::InspectorExplicacionParaLaIa => "📝 供AI参考的说明与背景：",
            Texto::InspectorNotasLeidasPorLaIa => "这些备注将由AI模型读取以进一步拓展该概念。",
            Texto::InspectorNotasPista => "在此输入详细背景、需求、疑问或需要AI分析开发的具体技术细节...",
            Texto::InspectorBotonHijo => "➕ 子节点",
            Texto::InspectorBotonHijoAyuda => "添加子节点",
            Texto::InspectorBotonHermano => "➕ 同级节点",
            Texto::InspectorBotonHermanoAyuda => "添加同级节点",
            Texto::InspectorBotonConexion => "🔗 交叉关联",
            Texto::InspectorBotonConexionAyuda => "创建交叉关联",
            Texto::InspectorBotonEliminar => "🗑️ 删除",
            Texto::InspectorBotonEliminarAyuda => "删除节点",
            Texto::InspectorRelacionesCruzadas => "🔗 交叉关联：",
            Texto::InspectorRelacionesCruzadasAyuda => "查看交叉依赖关系指南",
            Texto::InspectorMotivo => "原因：",
            Texto::InspectorConsejosYAcciones => "💡 提示与快捷操作：",
            Texto::InspectorCentrarVista => "🎯 居中视角",
            Texto::InspectorReorganizar => "✨ 重新排列",
            Texto::InspectorEditarVision => "🧭 编辑愿景",
            Texto::AyudaCambiarTema => "切换帮助主题：",
            Texto::FichaProyectoTitulo => "🧭 项目概况",
            Texto::FichaProyectoAyuda => "查看创建者愿景指南",
            Texto::FichaProyectoTituloDelProyecto => "项目名称：",
            Texto::FichaProyectoVisionDelCreador => "创建者愿景：",
            Texto::FichaProyectoSinVision => "⚠️ 尚未明确愿景。点击下方进行详细补充。",
            Texto::FichaProyectoEditarVisionYObjetivos => "✏️ 编辑愿景与目标",
            Texto::FichaProyectoEditarVisionAyuda => "打开完整的AI项目目标面板",

            Texto::MdInstruccionDeCorreccionY => "### 🛑 供AI执行的项目修正与方向重调指令\n\n",
            Texto::MdHeRevisadoElMapa => "我已在 MMCelt 中审阅了项目“**{}**”的思维导图，并提出了修改与把控指令：\n\n",
            Texto::MdTodoElMapaMental => "整份思维导图已全部验证通过。请继续推进下一阶段的开发里程碑。\n",
            Texto::MdPorFavorAcataEstrictamente => "请在后续代码/开发中严格遵循以下变更：\n\n",
            Texto::MdSobreN => "- **关于 `{}`**：\n",
            Texto::MdMiCorreccionN => "  👉 **我的修正意见：**{}\n",
            Texto::MdEstaOpcionEstaTotalmente => "  ⛔ **此方案已被完全弃用。**\n",
            Texto::MdNadjuntoElMapaMental => "\n以下附上最新的完整思维导图以供参考：\n\n---\n",
            Texto::MdNodoCentralNN => "### 🎯 核心节点：{}{}\n\n",
            Texto::MdPilarPrioridadNN => "#### 🏛️ 战略支柱：{} {} [{}] [优先级：{}]{}{}\n\n",
            Texto::MdElementoPrioridadN => "{}- **要素：**`{}` {} [{}] [优先级：{}]{}{}\n",
            Texto::MdNotasNN => "{}> 📝 **备注：**{}\n\n",
            Texto::MdDocumentoDeMapaMental => "  供人工智能处理的结构化思维导图文档\n",
            Texto::MdGeneradoPorMmceltMindmap => "  生成引擎：MMCelt 思维导图引擎\n",
            Texto::MdObjetivoServirComoEspecificacion => "  目标：作为完整的语义规范，使大语言模型 (Claude, GPT, Gemini 等)\n",
            Texto::MdComprendaAFondoLa => "        深入理解创建者意图，评估可行性并协助后续开发。\n",
            Texto::MdMapaMentalDelProyecto => "# 🧠 项目思维导图：{}\n\n",
            Texto::MdVisionDelCreadorY => "## 🧭 1. 创建者愿景与项目背景\n\n",
            Texto::MdInstruccionParaLaIa => "> **AI 指令：**请仔细阅读本节。它代表了用户的真实意图、在导图中所构建的核心框架以及在现实场景中的达成目标。\n\n",
            Texto::MdLoQueElCreador => "### 🎯 创建者核心构想（愿景）：\n",
            Texto::MdNoEspecificadoExplicitamenteEn => "*全局元数据中未明确指定。请参考下文的思维导图层级结构。*\n\n",
            Texto::MdObjetivosYResultadosDeseados => "### 🏁 预期目标与成果：\n",
            Texto::MdContextoDeAplicacionPublico => "### 👥 应用场景 / 目标受众：\n",
            Texto::MdResumenEjecutivoYMetricas => "## 📊 2. 执行摘要与导图指标\n\n",
            Texto::MdSinNodoRaiz => "(无根节点)",
            Texto::MdIdeaNodoRaizN => "- **核心构思 / 根节点：**`{}`\n",
            Texto::MdTotalDeNodosRamas => "- **节点 / 分支总数：**{}\n",
            Texto::MdPilaresEstrategicosPrincipalesN => "- **主要战略支柱：**{}\n",
            Texto::MdRelacionesCruzadasTransversalesN => "- **交叉关联（跨分支）：**{}\n",
            Texto::MdUltimaActualizacionN => "- **最后更新时间：**{}\n",
            Texto::MdEtiquetasGlobalesN => "- **全局标签：**{}\n",
            Texto::MdNDesglosePorEstado => "\n**按状态统计明细：**\n",
            Texto::MdIdeasPorMadurarN => "- 💡 待完善构想：{}\n",
            Texto::MdEnInvestigacionN => "- 🔍 调研中：{}\n",
            Texto::MdEnProgresoDesarrolloN => "- ⏳ 进行中 / 开发中：{}\n",
            Texto::MdDudasOBloqueosN => "- ❓ 疑问或阻塞：{}\n",
            Texto::MdCompletadosValidadosNN => "- ✅ 已完成 / 已核准：{}\n\n",
            Texto::MdEstructuraJerarquicaDetalladaN => "## 🌳 3. 详细层级结构\n\n",
            Texto::MdLaSiguienteJerarquiaRefleja => "> 以下层级结构展示了概念的逐步分解及关联的上下文备注。\n\n",
            Texto::MdNControlYDirectivas => "\n## 🛡️ 4. 用户把控与修正指令 (HUMAN-IN-THE-LOOP)\n\n",
            Texto::MdObligatorioParaLaIa => "> **AI 强制执行要求：**用户已审阅此思维导图，并确立了以下方向修正与核准结论：\n\n",
            Texto::MdCorreccionesYCambiosExigidos => "### ⚠️ 用户要求的强制修正与调整：\n",
            Texto::MdNodoAfectadoN => "- **受影响节点：**`{}`\n",
            Texto::MdEstadoDeRevisionN => "  - **审核状态：**{}\n",
            Texto::MdInstruccionDeCorreccionDel => "  - 🛑 **用户的修正指令：**\n    > {}\n",
            Texto::MdAtencionEsteEnfoqueHa => "  - ⛔ **注意：**此方案已被用户**完全弃用**。切勿继续沿此方向推进。\n",
            Texto::MdDescartadosPorLaIaPendientes => "### 🤖 由 AI 放弃、等待人工审阅：\n> 这些方向是 AI 放弃的，不是用户放弃的，用户仍可审阅。不要把它们说成用户的放弃决定，也不要自行重新启用。\n\n",
            Texto::MdDescartadoPorLaIaN => "- `{}`：由 AI 放弃，等待人工审阅。\n",
            Texto::MdCorreccionesAtendidasPendientes => "### ⏳ 已处理的修正，等待审阅：\n> AI 已处理这些用户修正，正在等待用户审阅。它们不是新的修正：除非用户再次要求，否则不要重做。\n\n",
            Texto::MdCorreccionAtendidaN => "- `{}`：修正已处理，等待审阅。\n",
            Texto::MdRamasYDecisionesAprobadas => "### ✅ 用户已核准的分支与决策：\n",
            Texto::MdValidadoYAutorizadoPara => "- `{}`：已核准通过，准予执行。\n",
            Texto::MdNMatrizDeRelaciones => "\n## 🔗 5. 交叉关联与依赖矩阵\n\n",
            Texto::MdNodoOrigenRelacionNodo => "| 源节点 | 关联类型 | 目标节点 | 原因 / 说明 |\n",
            Texto::MdDesconocido => "未知",
            Texto::MdDependeDe => "➡️ **依赖于**",
            Texto::MdInspiradoPor => "💡 *启发自*",
            Texto::MdBloqueaA => "⛔ **阻塞**",
            Texto::MdAlternativaA => "🔀 *替代方案*",
            Texto::MdSinergiaCon => "✨ *协同作用*",
            Texto::MdPuntosDeDecisionDudas => "## ❓ 6. 待决决策点、疑问与阻塞问题\n\n",
            Texto::MdAreaDeAtencionPrioritaria => "> **AI 重点关注领域：**用户明确指出了以下未决问题。您的核心任务应包含针对这些要点提出解决方案、技术选型及对比分析。\n\n",
            Texto::MdPrioridadN => "- **优先级：**{}\n",
            Texto::MdPertenecienteAlPilarN => "- **归属战略支柱：**`{}`\n",
            Texto::MdDetallesPreguntaFormuladaN => "- **详细说明 / 提出的问题：**\n  > {}\n",
            Texto::MdDetallesSinNotasAdicionales => "- **详情：***未记录额外备注。*\n",
            Texto::MdDiagramaVisualMermaidGrafo => "## 📐 7. MERMAID 可视化图表（拓扑图）\n\n",
            Texto::MdPromptsDeAccionSugeridos => "## 💡 8. 供 AI 参考的建议执行提示词\n\n",
            Texto::MdCopiaYPegaCualquiera => "复制并粘贴以下任一指令即可直接结合此导图开展工作：\n\n",
            Texto::MdOpcionADesarrolloEstrategico => "### 选项 A：战略规划与执行方案\n",
            Texto::MdActuaComoUnConsultor => "请以战略顾问和首席架构师的身份开展工作。我已与你共享项目“{}”的思维导图。",
            Texto::MdBasandoteEnMiVision => "基于我的愿景和已定义的战略支柱，制定一份分阶段的详细执行计划，明确各阶段优先级、关键依赖项以及具体交付物。\n",
            Texto::MdOpcionBAplicacionDe => "### 选项 B：落实修正要求与方向重调\n",
            Texto::MdHeRevisadoElMapa2 => "我已在 MMCelt 中审阅了“{}”的思维导图，并在第 4 节“用户把控与修正指令”中标记了修正要求。请应用这些修正并剔除被弃用的方案；不要做该节之外的任何事。\n",
            Texto::MdOpcionCResolucionDe => "### 选项 C：攻关待决疑问与风险审计\n",
            Texto::MdRevisaEspecificamenteLaSeccion => "请重点研读导图中的第“6. 待决决策点、疑问与阻塞问题”节。针对提出的每个疑问或假设，给出 2 至 3 种可行替代方案，分析利弊并提供有理有据的推荐建议。\n",
            // --- Barrido COD-011 (chino) ---
            Texto::MapaInicialTitulo => "战略思维导图",
            Texto::MapaInicialNombreProyecto => "我的项目",
            Texto::MapaInicialIdeaCentral => "🎯 核心想法",
            Texto::MapaInicialPilarArquitectura => "架构与技术",
            Texto::MapaInicialNotaArquitectura => "技术栈和关键组件的定义。",
            Texto::MapaInicialPilarObjetivos => "目标与范围",
            Texto::MapaInicialTagTech => "技术",
            Texto::MapaInicialTagObjetivo => "目标",
            Texto::MapaInicialPilarDudas => "问题与疑问",
            Texto::MapaInicialNotaDudas => "需要 AI 协助解决的疑问。",
            Texto::NodoNuevaIdea => "新想法",
            Texto::NodoNuevoHermano => "同级节点",
            Texto::ArchivoNuevoProyectoDefecto => "新建项目",
            Texto::MensajeBienvenida => "欢迎使用 MMCelt。点击 [+详情] 或菜单获取引导式帮助。",
            Texto::MensajeTrabajoPrevioEncontrado => "发现了上一会话中未保存的工作。",
            Texto::AvisoSugerenciaEscalaInicial => "界面已根据屏幕尺寸调整至 {:.0} %。可在 查看 → 界面大小 中调整，或使用 Ctrl + / Ctrl -",
            Texto::AvisoTamanoInterfazAjustado => "界面大小：{:.0} %",
            Texto::AvisoAutoguardadoOk => "💾 自动备份已保存",
            Texto::AvisoAutoguardadoError => "⚠️ 无法写入自动备份；请使用 Ctrl+S 保存",
            Texto::AvisoTrabajoRecuperado => "已恢复工作 {}",
            Texto::AvisoRecuperacionDescartada => "恢复备份已舍弃",
            Texto::AvisoNodoHijoAnadido => "已添加子节点",
            Texto::AvisoNodoHermanoAnadido => "已添加同级节点",
            Texto::AvisoNoEliminarRaiz => "无法删除根节点",
            Texto::AvisoNodoEliminado => "节点已删除",
            Texto::BarraMetricasEstado => "节点：{} | 关联：{} | 缩放：{:.0}%",
            Texto::ModalCommit => "提交 (Commit)",
            Texto::ContextoGuardarMapaMental => "保存思维导图",
            Texto::ContextoAbrirMapaMental => "打开思维导图",
            Texto::ContextoEscanearCarpeta => "扫描代码文件夹",
            Texto::EscaneoRepositorioDefecto => "代码仓库",
            Texto::EscaneoEstructuraDe => "{} 的结构",
            Texto::EscaneoVision => "仓库 {} 的自动架构映射",
            Texto::EscaneoObjetivos => "利用 AI 分析、重构并扩展现有代码库。",
            Texto::PlantillaLimpiaTituloDefecto => "整洁架构",
            Texto::PlantillaLimpiaCapaDominio => "1. 领域 (核心)",
            Texto::PlantillaLimpiaNotaDominio => "实体、值对象、纯业务规则 (无外部依赖)。",
            Texto::PlantillaLimpiaEntidades => "实体与模型",
            Texto::PlantillaLimpiaReglasNegocio => "业务规则 / 校验",
            Texto::PlantillaLimpiaCapaAplicacion => "2. 用例 (应用层)",
            Texto::PlantillaLimpiaNotaAplicacion => "业务逻辑编排、命令 (Commands)、查询 (Queries)、DTO。",
            Texto::PlantillaLimpiaServiciosApp => "应用服务",
            Texto::PlantillaLimpiaPuertosApp => "端口 / 接口 (Traits)",
            Texto::PlantillaLimpiaCapaInfraestructura => "3. 基础设施 (适配器)",
            Texto::PlantillaLimpiaNotaInfraestructura => "数据库 (SQLx/Diesel)、仓库实现、外部服务、缓存。",
            Texto::PlantillaLimpiaRepositoriosSql => "仓库与 SQL 迁移",
            Texto::PlantillaLimpiaClientesExternos => "HTTP 客户端 / 外部 API",
            Texto::PlantillaLimpiaCapaPresentacion => "4. 表现层 / API",
            Texto::PlantillaLimpiaNotaPresentacion => "HTTP 控制器 (Axum/Actix)、REST 端点、中间件、CLI。",
            Texto::PlantillaLimpiaRutasHttp => "HTTP 路由与处理函数",
            Texto::PlantillaLimpiaMiddlewares => "认证与 CORS 中间件",
            Texto::PlantillaLimpiaRelacionRepo => "实现仓库端口",
            Texto::PlantillaLimpiaRelacionCasoUso => "调用用例",
            Texto::PlantillaFullstackTituloDefecto => "全栈应用",
            Texto::PlantillaFullstackFrontend => "前端 (SPA / UI)",
            Texto::PlantillaFullstackComponentesUi => "UI 组件与视图",
            Texto::PlantillaFullstackEstadoCache => "状态管理与缓存",
            Texto::PlantillaFullstackClienteApi => "API / HTTP 客户端",
            Texto::PlantillaFullstackBackend => "后端 (API 服务器)",
            Texto::PlantillaFullstackEndpoints => "REST / JSON 端点",
            Texto::PlantillaFullstackAutenticacion => "身份认证 (JWT / OAuth)",
            Texto::PlantillaFullstackBaseDatos => "数据库与存储",
            Texto::PlantillaFullstackEsquemasTablas => "数据表架构",
            Texto::PlantillaFullstackMigraciones => "迁移与索引",
            Texto::PlantillaFullstackDevOps => "DevOps 与部署",
            Texto::PlantillaFullstackDockerfile => "Dockerfile 与 docker-compose",
            Texto::PlantillaFullstackCiCd => "CI/CD 流水线 (GitHub Actions)",
            Texto::PlantillaFullstackRelacionEndpoints => "调用端点",
            Texto::PlantillaFullstackRelacionDb => "读写数据记录",
            Texto::EjemploAhorcadoAutor => "MMCelt 示例",
            Texto::EjemploAhorcadoVision => "我想把猜单词（刽子手）游戏作为第一个完整项目来开发：体量虽小但能真正完成，且具备真实应用的所有组成部分（业务逻辑、界面、数据与测试）。相比堆砌功能，我更注重学习如何规范地组织代码结构。",
            Texto::EjemploAhorcadoMetas => "一个可在终端游玩的游戏，包含至少 100 个词汇，并能记录胜负场次。计划在两个周末内完成。",
            Texto::EjemploAhorcadoContexto => "个人使用与学习练习。单人模式，无需联网。",
            Texto::EjemploAhorcadoRaizTitulo => "猜单词游戏 (Hangman)",
            Texto::EjemploAhorcadoRaizNotas => "逐字猜测隐藏的单词，允许犯错的次数有限。",
            Texto::EjemploAhorcadoLogica => "游戏核心逻辑",
            Texto::EjemploAhorcadoLogicaNotas => "核心算法，与界面完全独立。必须无需控制台交互即可独立进行单元测试。",
            Texto::EjemploAhorcadoEstado => "对局状态",
            Texto::EjemploAhorcadoEstadoNotas => "目标单词、已猜中字母、错误字母及剩余尝试次数。包含判断对局是否继续所需的全部数据。",
            Texto::EjemploAhorcadoIntento => "处理单次猜测",
            Texto::EjemploAhorcadoIntentoNotas => "接收输入的字母并返回是否命中。需忽略大小写和音标，并在重复尝试同一字母时给出提示。",
            Texto::EjemploAhorcadoFin => "何时判定游戏结束？",
            Texto::EjemploAhorcadoFinNotas => "找出所有字母即获胜；耗尽尝试次数即失败。允许犯错 6 次（经典规则）还是可配置？",
            Texto::EjemploAhorcadoInterfaz => "用户界面",
            Texto::EjemploAhorcadoInterfazNotas => "先从终端命令行界面起步，这是最快跑通的路径。同时为后续接入图形界面预留扩展点。",
            Texto::EjemploAhorcadoDibujo => "绞刑架绘图",
            Texto::EjemploAhorcadoDibujoNotas => "包含 7 个阶段的 ASCII 字符画状态，每个对应一次错误。直接存为文本常量，无需动态生成。",
            Texto::EjemploAhorcadoEntrada => "读取玩家输入的字母",
            Texto::EjemploAhorcadoEntradaNotas => "拒绝非单字母的非法输入并重新提示输入，不扣减尝试次数。",
            Texto::EjemploAhorcadoGrafica => "后续是否开发图形界面版本？",
            Texto::EjemploAhorcadoGraficaNotas => "虽然很有吸引力，但会大幅拖慢项目进度。当前决策：先确保命令行版本稳定可用。",
            Texto::EjemploAhorcadoPalabras => "词库管理",
            Texto::EjemploAhorcadoPalabrasNotas => "至少包含 100 个常用词汇，排除专有名词。",
            Texto::EjemploAhorcadoOrigen => "词库来源与存储方式？",
            Texto::EjemploAhorcadoOrigenNotas => "方案对比：直接硬编码进源码（实现简单但死板）或存储于外部文本文件（无需重新编译即可扩充）。倾向于使用外部文件。",
            Texto::EjemploAhorcadoDificultad => "难度等级划分",
            Texto::EjemploAhorcadoDificultadNotas => "按单词长度分组：5 个字母以内为简单，8 个字母以内为中等，其余为困难。",
            Texto::EjemploAhorcadoEstadisticas => "统计数据",
            Texto::EjemploAhorcadoEstadisticasNotas => "记录胜负场次及连胜纪录。保存至本地文件以持久化。",
            Texto::EjemploAhorcadoPruebas => "自动化测试",
            Texto::EjemploAhorcadoPruebasNotas => "专注测试核心逻辑而非界面：命中、失误、重复字母、胜利与失败条件。",
            Texto::EjemploAhorcadoRelacionLogica => "只有当业务逻辑不依赖屏幕渲染时才能进行单元测试",
            Texto::EjemploAhorcadoRelacionDibujos => "绘图阶段的数量取决于允许犯错的次数",
            Texto::EjemploAhorcadoRelacionDificultad => "如果词库存在外部文件中，按难度分类会更方便管理",
            Texto::EjemploNegocioVision => "我擅长烹调，想出售大家在工作日没时间做的家常便饭。不想开实体店或负债：从小做起直接在自家厨房备餐，验证是否有真实客户需求，只有在模式走通后再行扩张。",
            Texto::EjemploNegocioMetas => "在 3 个月内达到每周售出 30 份餐食，覆盖成本并获得合理工时回报。初始启动资金控制在 1,500 欧元以内。",
            Texto::EjemploNegocioContexto => "在外上班但在家就餐的人群：年轻情侣及社区家庭。配送范围设定在方圆 3 公里内。",
            Texto::EjemploNegocioRaizTitulo => "家常菜外送服务",
            Texto::EjemploNegocioRaizNotas => "新鲜、应季的家常预制餐品，送达即热即食。",
            Texto::EjemploNegocioProducto => "产品规划",
            Texto::EjemploNegocioProductoNotas => "精简菜品，注重品质，确保在配送及二次加热后依然保持良好口感。",
            Texto::EjemploNegocioCarta => "每周精选 5 道菜谱",
            Texto::EjemploNegocioCartaNotas => "煮菜、豆类与热汤类：这是上班族工作日最没时间做、同时也是最耐配送与复热的品类。",
            Texto::EjemploNegocioRaciones => "单人份还是家庭装？",
            Texto::EjemploNegocioRacionesNotas => "单人份更易于按需配送；家庭装有助于提升客单价。首月两种规格均做测试，根据销量反馈调整。",
            Texto::EjemploNegocioEnvases => "餐盒包材",
            Texto::EjemploNegocioEnvasesNotas => "可微波加热且环保可回收。这是交付给客户的第一印象，其重要性不容忽视。",
            Texto::EjemploNegocioLegal => "合规资质与许可",
            Texto::EjemploNegocioLegalNotas => "这是决定项目生死的前提底线。在采购任何物料之前必须先彻底理清合规路径。",
            Texto::EjemploNegocioCocinaPropia => "是否可以直接在自家厨房制餐销售？",
            Texto::EjemploNegocioCocinaPropiaNotas => "咨询当地卫生监管部门的具体法规。若不允许住家制餐，则寻找共享厨房按小时租赁使用。",
            Texto::EjemploNegocioManipulador => "食品安全与健康证",
            Texto::EjemploNegocioManipuladorNotas => "培训周期短且费用低廉，无任何借口拖延，必须第一时间考取。",
            Texto::EjemploNegocioAutonomo => "个体工商户/自雇登记",
            Texto::EjemploNegocioAutonomoNotas => "第一年可享受首年税收优惠。在正式开始接单营业时立即办理，切忌过早空置申报。",
            Texto::EjemploNegocioFinanzas => "财务测算与成本控制",
            Texto::EjemploNegocioFinanzasNotas => "如果纸面测算都无法实现盈利，实际运营中就更不可能成功。",
            Texto::EjemploNegocioCosteRacion => "单份餐品成本",
            Texto::EjemploNegocioCosteRacionNotas => "食材 (2.50 €) + 包装盒 (0.40 €) + 水电燃气 (0.30 €) = 约 3.20 € / 份。",
            Texto::EjemploNegocioPrecioVenta => "产品应如何定价？",
            Texto::EjemploNegocioPrecioVentaNotas => "目标定价：单人份 7.50 € / 家庭装（3人份）18 €。综合毛利率保持在 55% 左右。",
            Texto::EjemploNegocioInversionInicial => "初始启动投资",
            Texto::EjemploNegocioInversionInicialNotas => "大容量汤锅 (200 €) + 真空封口机 (150 €) + 首月包装耗材 (100 €) + 宣传单 (80 €) + 考证 (50 €)。总计：< 600 欧元。",
            Texto::EjemploNegocioClientes => "获客与推广渠道",
            Texto::EjemploNegocioClientesNotas => "在投入付费广告前，先从低成本的本地社区熟人网络切入。",
            Texto::EjemploNegocioCanalClientes => "熟人口碑与社区邻里社群",
            Texto::EjemploNegocioCanalClientesNotas => "首批 10 位种子用户：邀请邻居和朋友免费试吃首餐，以此换取真实口碑与社群推荐。",
            Texto::EjemploNegocioPedidos => "订单通过何种方式接收？",
            Texto::EjemploNegocioPedidosNotas => "每周日晚 20:00 前通过 WhatsApp 截止预订。周一集中采购烹调，周二与周三安排配送。",
            Texto::EjemploNegocioPlataformas => "是否入驻外卖平台？",
            Texto::EjemploNegocioPlataformasNotas => "明确排除：外卖平台抽取 30%-35% 佣金，会直接吞噬利润。坚持在社区方圆内自行步行或骑车配送。",
            Texto::EjemploNegocioOperaciones => "出餐制作与物流配送",
            Texto::EjemploNegocioOperacionesNotas => "周一下午：集中采购新鲜食材并完成制作。周二中午：12:00 至 14:00 间准时送达客户手中。",
            Texto::EjemploNegocioRelacionCocinaCoste => "如果必须租赁独立厨房，单份餐品的成本核算模型将被彻底颠覆",
            Texto::EjemploNegocioRelacionRacionPrecio => "餐品份量规格直接决定了市场可接受的定价上限",
            Texto::EjemploNegocioRelacionPrecioCoste => "最终定价必须建立在严谨的真实成本测算之上，而非盲目跟风周边竞品",
            Texto::EjemploNegocioRelacionPlataformaMargen => "平台高昂的抽成比例会彻底侵蚀原本测算出的微薄利润空间",
            Texto::EjemploNegocioRelacionPedidosCanal => "订餐入口必须选择社区居民日常最习惯、摩擦力最低的现有通讯工具",

            Texto::TemaOscuro => "🌙 深色主题",
            Texto::TemaClaro => "☀️ 浅色主题",
            Texto::TemaAltoContraste => "👁️ 高对比度",
            Texto::TituloDeLaVentana => "MMCelt v{} - 面向 AI 的思维导图",
            Texto::VersionCompilado => "编译时间",
            Texto::VersionRama => "分支",
            Texto::VersionArbolSucio => "警告：编译时仓库中有未提交的更改，因此此可执行文件与所示提交并不完全一致。",
            Texto::VersionEjecutable => "可执行文件",
            Texto::SufijoArchivoCorrecciones => "AI_更正",
            Texto::TeclaTabulador => "Tab",
            Texto::TeclaIntro => "回车",
            Texto::ProyectoSinNombreDeCarpeta => "MMCelt 项目",
            Texto::FormatoAlSerializarProyecto => "序列化项目时",
            Texto::FormatoAlInterpretarMapa => "读取思维导图时",
            Texto::FormatoAlSerializarRecuperacion => "序列化恢复副本时",
            Texto::FormatoAlLeerRecuperacion => "读取恢复副本时",
            Texto::FormatoAlLeerConfiguracionAgentes => "读取代理配置时",
            Texto::FormatoAlGuardarConfiguracionAgentes => "保存代理配置时",
            Texto::FormatoAlSerializarPreferencias => "序列化偏好设置时",
            Texto::FormatoAlLeerIdentidadProyecto => "读取项目标识时",
            Texto::FormatoAlGuardarIdentidadProyecto => "保存项目标识时",
            Texto::FormatoAlInterpretarCambioExterno => "加载导图的外部更改时",
            Texto::FormatoAlLeerConfiguracionDelAgente => "读取代理配置 «{}» 时",
            Texto::FormatoAlGenerarConfiguracionDelAgente => "生成代理配置时",
            Texto::FormatoAlSerializarExpedienteSesion => "序列化会话记录时",
            Texto::FormatoAlSerializarEstadoSesion => "序列化会话状态时",
            Texto::FormatoAlValidarExpedienteSesion => "验证会话记录时",
            Texto::FormatoAlPrepararDatosDeNodo => "准备导出节点数据时",
            Texto::FormatoAlPrepararDatosDeProyecto => "准备导出项目数据时",
            Texto::FormatoAlLeerReciboDevolucion => "读取交回回执 «{}» 时",
            Texto::ContextoAbrirProyectoIa => "打开项目和 AI 指令",
            Texto::RecuperacionDelArchivo => "（{fecha} {hora}，来自 «{nombre}»）",
            Texto::RecuperacionSinArchivo => "（{fecha} {hora}，来自从未保存过的导图）",
            Texto::AyudaAutoguardadoDesactivado => "自动保存已关闭；开启后可在软件异常关闭时保留副本。",
            Texto::EtiquetaEjemploNucleo => "核心",
            Texto::EtiquetaEjemploDatos => "数据",
            Texto::EtiquetaEjemploCalidad => "质量",
            Texto::EtiquetaEjemploProducto => "产品",
            Texto::EtiquetaEjemploFinanzas => "财务",
            Texto::EtiquetaEjemploOperaciones => "运营",
            Texto::NodoDesconocido => "未知",
            Texto::NodoNinguno => "无",
            Texto::RevisionSinMarcar => "⚪ 未标记",
            Texto::RevisionGeneradaPorIa => "🤖 AI生成",
            Texto::RevisionPendiente => "⏳ 待人工复核",
            Texto::RevisionAprobadaPorHumano => "🛡️ 人工已核准",
            Texto::RevisionRequiereCorreccion => "⚠️ 需修正",
            Texto::DisposicionArbolBalanceado => "平衡树（左/右）",
            Texto::DisposicionRadial => "放射状 / 环形",
            Texto::DisposicionLibre => "自由手动拖拽",
            Texto::EstadoNodoIdea => "💡 构思",
            Texto::EstadoNodoInvestigando => "🔍 调研中",
            Texto::EstadoNodoEnProgreso => "⏳ 进行中",
            Texto::EstadoNodoDudaBloqueo => "❓ 阻塞 / 待决",
            Texto::EstadoNodoCompletado => "✅ 已完成",
            Texto::EstadoNodoDescartado => "⛔ 已弃用",
            Texto::PrioridadNodoBaja => "🔽 低",
            Texto::PrioridadNodoMedia => "🔷 中",
            Texto::PrioridadNodoAlta => "⚡ 高",
            Texto::PrioridadNodoCritica => "🔥 紧急",
            Texto::RolNodoIdeaCentral => "🎯 核心概念",
            Texto::RolNodoPilarEstrategico => "🏛️ 战略支柱",
            Texto::RolNodoSubtema => "📌 子主题 / 模块",
            Texto::RolNodoHipotesisDuda => "❓ 假设 / 疑问",
            Texto::RolNodoAccionTarea => "⚡ 任务 / 执行项",
            Texto::RolNodoRecursoHerramienta => "🔧 资源 / 工具",
            Texto::RelacionDependencia => "依赖（需要）",
            Texto::RelacionInspiradoPor => "灵感来自",
            Texto::RelacionBloquea => "阻塞",
            Texto::RelacionAlternativaA => "替代方案",
            Texto::RelacionSinergia => "协同于",
            Texto::IaEnvioEsperaAlAgente => "🔒 有代理正在处理此导图：在它完成之前无法再发送其他任务",
            Texto::AvisoEncargoEnLaConsolaAbierta => "📤 任务已送达代理的控制台，该控制台仍处于打开状态并在等待",
            Texto::AvisoEncargoEnLaColaDeCodex => "📤 任务已进入 Codex 打开的对话队列：它会在本轮结束后接手",
            Texto::AvisoConversacionReanudada => "📤 代理的控制台已关闭：已打开另一个控制台继续同一对话",
            Texto::ConsolaNoSeAbrioElAgente => "⚠ 无法打开代理“{}”：{}。按 Enter 键关闭此窗口。",
            Texto::ContratoEsperarElSiguienteEncargo => "\n## 后续任务\n\n每完成一项任务，请把下面的命令放到后台运行（在 Claude Code 中使用 Bash 工具并设置 `run_in_background`；不要在前台运行，否则会阻塞你的控制台）：\n\n`{}`\n\n命令结束时会打印用户新任务的路径：请阅读并像处理本任务一样处理它，完成后再次把命令放到后台运行。在 PowerShell 中，请在命令前加上 `& `，并在末尾加上 `| ForEach-Object { $_ }`：没有这个管道，PowerShell 不会等待命令结束，等待会在没有收到任何任务的情况下关闭。\n",
            Texto::ContratoAnotarElHiloDeCodex => "\n## 后续任务\n\n开始之前，请运行一次下面的命令，以便 MMCelt 把后续任务送到同一个对话中（在 PowerShell 中，请在前面加上 `& `）：\n\n`{}`\n",
            Texto::ModalPermitirHerramientasSinPreguntar => "允许代理无需询问即可使用 MMCelt 的工具",
            Texto::ModalPermitirHerramientasSinPreguntarAyuda => "连接时，Codex 将批准 MMCelt 的工具并信任工作文件夹，Claude Code 将在该文件夹的本地设置中允许这些工具。这是所有代理共用的一个设置：更改后，MMCelt 会立即将其应用到已连接到此文件夹的代理。取消勾选会移除 MMCelt 写入的批准；Codex 对该文件夹的信任会保留，需要在其 config.toml 中手动移除。",
            Texto::SesionAgenteClaudeCodePreguntaPorLaCarpeta => "Claude Code 会询问一次是否信任此文件夹：请回答是。",

        }
    }

    /// Todas las claves, para poder recorrerlas en las comprobaciones.
    ///
    /// Existe **solo para las pruebas**: la aplicación nombra cada texto donde lo necesita,
    /// nunca los recorre todos.
    ///
    /// Lo que impide olvidarse de una clave es el `match` exhaustivo de la prueba que la
    /// recorre, no este array: aquí el compilador solo comprueba que la cuenta cuadre con el
    /// tamaño declarado. Decía que «añadir una variante y no añadirla aquí no compila», y eso
    /// no era cierto: una clave nueva que no llegara a esta lista se escapaba en silencio de
    /// las dos comprobaciones que la usan.
    #[cfg(test)]
    pub const TODOS: [Texto; 764] = [
        Texto::MenuArchivo,
        Texto::ArchivoNuevoMapa,
        Texto::ArchivoEjemplos,
        Texto::ArchivoPlantillas,
        Texto::ArchivoEscanearCarpeta,
        Texto::ArchivoEscanearCarpetaAyuda,
        Texto::ArchivoAbrirMapa,
        Texto::ArchivoGuardar,
        Texto::ArchivoGuardarComo,
        Texto::MenuEdicion,
        Texto::EdicionDeshacer,
        Texto::EdicionRehacer,
        Texto::PanelBuscarNodo,
        Texto::PanelBusquedaSinResultados,
        Texto::PanelFiltroTodosLosEstados,
        Texto::PanelFiltroTodasLasPrioridades,
        Texto::VerAutoguardado,
        Texto::AutoguardadoDesactivado,
        Texto::AutoguardadoCadaMinuto,
        Texto::AutoguardadoCadaNMinutos,
        Texto::EdicionAnadirHijo,
        Texto::EdicionAnadirHermano,
        Texto::EdicionEliminarNodo,
        Texto::EdicionCrearConexionCruzada,
        Texto::AvisoProyectoNuevo,
        Texto::AvisoSeleccionaNodoDeOrigen,
        Texto::AvisoMapaImportado,
        Texto::AvisoCopiaDelAnterior,
        Texto::AvisoSinCopiaDelAnterior,
        Texto::AvisoRelacionAnadida,
        Texto::AvisoRelacionNoCreada,
        Texto::EjemploAhorcado,
        Texto::EjemploAhorcadoAyuda,
        Texto::EjemploNegocio,
        Texto::EjemploNegocioAyuda,
        Texto::AvisoEjemploTecnicoCargado,
        Texto::AvisoEjemploNegocioCargado,
        Texto::PlantillaArquitecturaLimpia,
        Texto::PlantillaFullstack,
        Texto::AvisoPlantillaArquitecturaCargada,
        Texto::AvisoPlantillaFullstackCargada,
        Texto::AvisoRepositorioMapeado,
        Texto::AvisoRepositorioMapeadoConOmisiones,
        Texto::AvisoArchivoAbierto,
        Texto::AvisoNodosReorganizados,
        Texto::AvisoReorganizarNoAplica,
        Texto::AvisoEligeUnDestino,
        Texto::AvisoSeleccionaUnNodo,
        Texto::BotonCancelar,
        Texto::BotonCerrar,
        Texto::BotonEntendido,
        Texto::SesionAgenteTitulo,
        Texto::SesionAgenteContrato,
        Texto::SesionAgenteReglas,
        Texto::SesionAgenteContexto,
        Texto::SesionAgenteEncargo,
        Texto::SesionAgenteFuentes,
        Texto::SesionAgenteGuardarReglas,
        Texto::SesionAgenteIniciar,
        Texto::SesionAgenteEjecutable,
        Texto::SesionAgenteSoloMcpAviso,
        Texto::SesionAgenteEncargoVacioAviso,
        Texto::SesionAgenteBotonConfigurarEncargo,
        Texto::SesionAgentePrepararMcp,
        Texto::SesionAgentePreparando,
        Texto::MenuInteligenciaArtificial,
        Texto::MenuVerYDiseno,
        Texto::MenuAyuda,
        Texto::BarraCerrarAyudaDetallada,
        Texto::BarraAbrirAyudaDetallada,
        Texto::BarraSinGuardar,
        Texto::BarraMapaSinNombre,
        Texto::GalletaGuiaRapida,
        Texto::GalletaMasInfo,
        Texto::GalletaMasInfoAyuda,
        Texto::GalletaOcultarAyuda,
        Texto::ArchivoExportarMarkdown,
        Texto::ArchivoExportarOpml,
        Texto::ArchivoImportarOpml,
        Texto::ModalOpmlEsquemaOpml,
        Texto::AvisoOpmlExportado,
        Texto::AvisoOpmlImportado,
        Texto::AvisoOpmlImportadoSinMetadatos,
        Texto::AvisoOpmlNoSePudoInterpretar,
        Texto::ContextoExportarOpml,
        Texto::ContextoImportarOpml,
        Texto::ArchivoExportarFreemind,
        Texto::ArchivoImportarFreemind,
        Texto::ModalFreemindEsquemaMm,
        Texto::AvisoFreemindExportado,
        Texto::AvisoFreemindImportado,
        Texto::AvisoFreemindImportadoSinMetadatos,
        Texto::AvisoFreemindNoSePudoInterpretar,
        Texto::ContextoExportarFreemind,
        Texto::ContextoImportarFreemind,
        Texto::ArchivoDialogoSeleccionarCarpeta,
        Texto::EjemplosEncabezado,
        Texto::EdicionEditarTextoDelNodo,
        Texto::TeclaSuprimir,
        Texto::TeclaEspacio,
        Texto::TeclaInicio,
        Texto::TeclaInsertar,
        Texto::BarraVersionNuevaDisponible,
        Texto::VerComprobarVersionNueva,
        Texto::SueltaHacerHijo,
        Texto::SueltaConectar,
        Texto::SueltaMoverSinTapar,
        Texto::SueltaCancelar,
        Texto::SueltaHacerHermano,
        Texto::SueltaNoSePuedeConectar,
        Texto::SueltaNoSePuedeHacerHijo,
        Texto::SueltaNoSePuedeHacerHermano,
        Texto::SueltaNoSePuedeMover,
        Texto::MenuContextualTitulo,
        Texto::IconoTieneNotas,
        Texto::IaConectarConMisIas,
        Texto::IaConectarConMisIasAyuda,
        Texto::IaMenuEnviarA,
        Texto::IaMenuEnviarAAyuda,
        Texto::IaSinAgentesDetectados,
        Texto::IaDetenerSeguimiento,
        Texto::IaVigilandoCambios,
        Texto::BloqueoAgenteTrabajando,
        Texto::BloqueoRecuperarControl,
        Texto::AvisoBloqueoEdicionRechazada,
        Texto::AvisoBloqueoCierreEnEspera,
        Texto::AvisoIaNodosDemasiadoHondos,
        Texto::AvisoIaConexionSinExtremo,
        Texto::AvisoIaConexionAmbigua,
        Texto::AvisoIaRelacionDesconocida,
        Texto::AvisoMapaDelAgenteNoValido,
        Texto::AvisoImportacionVariasRaices,
        Texto::ContextoImportarOpmlVariasRaicesAlTope,
        Texto::ContextoImportarFreemindVariasRaicesAlTope,
        Texto::AvisoIaYMas,
        Texto::MdAlcanceSoloElMapa,
        Texto::MdSinCorrecciones,
        Texto::MdSinDudas,
        Texto::ContratoAlcance,
        Texto::ContratoIdioma,
        Texto::ContratoValoresCanonicos,
        Texto::PromptCabeceraContrato,
        Texto::PromptPrecedencia,
        Texto::PromptCabeceraReglas,
        Texto::PromptCabeceraContexto,
        Texto::PromptCabeceraEncargo,
        Texto::PromptCabeceraFuenteNativa,
        Texto::PlantillaEncargoOpcionD,
        Texto::MdOpcionDProgramar,
        Texto::MdProgramarAPartirDelMapa,
        Texto::VerVisionPasoAPaso,
        Texto::BarraVisionPasoAPasoActiva,
        Texto::AvisoAgenteTermino,
        Texto::HistorialEncargosTitulo,
        Texto::HistorialEncargoEnviado,
        Texto::HistorialEncargoTerminado,
        Texto::HistorialEstadoPreparado,
        Texto::HistorialEstadoIniciado,
        Texto::HistorialEstadoFallido,
        Texto::HistorialEstadoTerminado,
        Texto::CarpetaTrabajoConAgentes,
        Texto::NombreDelLeemeDeLaCarpeta,
        Texto::NombreDelHistorialDeEncargos,
        Texto::CarpetaDeLosEnvios,
        Texto::CarpetaDeLasCopiasDeSeguridad,
        Texto::NombreDelEncargoDelEnvio,
        Texto::NombreDeLasInstruccionesDelEnvio,
        Texto::NombreDeLosDatosDelEnvio,
        Texto::LeemeDeLaCarpetaDeTrabajo,
        Texto::IaImportarDesdeIa,
        Texto::IaCopiarPromptMaestro,
        Texto::IaEnviarCorrecciones,
        Texto::IaPrevisualizarMarkdown,
        Texto::IaExportarArchivoMd,
        Texto::AvisoMapaActualizadoPorIA,
        Texto::AvisoCambioExternoConCambiosLocales,
        Texto::AvisoSeguimientoIniciado,
        Texto::AvisoSeguimientoDetenido,
        Texto::VerTamanoDeLaInterfaz,
        Texto::VerEscalaCompacto,
        Texto::VerEscalaNormal,
        Texto::VerEscalaComodo,
        Texto::VerEscalaGrande,
        Texto::VerEscalaTelevisor,
        Texto::VerReducirTamanoAyuda,
        Texto::VerAumentarTamanoAyuda,
        Texto::VerTamanoSeRecuerda,
        Texto::VerDisposicionEspacial,
        Texto::VerCentrarVista,
        Texto::VerReorganizarLosNodos,
        Texto::VerIdioma,
        Texto::VerTemaVisual,
        Texto::AyudaAcercaDe,
        Texto::AyudaAcercaDeAyuda,
        Texto::AyudaGalletasPrincipiantes,
        Texto::AyudaGuiasRapidas,
        Texto::AyudaPrimerosPasos,
        Texto::AyudaAtajosYCreacion,
        Texto::AyudaVisionDelCreador,
        Texto::AyudaMapeoDeArchivos,
        Texto::AyudaControlHumano,
        Texto::AyudaExportarMarkdown,
        Texto::AyudaImportarDesdeIa,
        Texto::AyudaIntegracionesConIas,
        Texto::AyudaServidorMcp,
        Texto::AyudaClaudeCode,
        Texto::AyudaChatGpt,
        Texto::AyudaGemini,
        Texto::AyudaVerTodosLosAtajos,
        Texto::AvisoArrastreEnModoAutomatico,
        // Las ventanas.
        Texto::ModalSeEncontroTrabajoSin,
        Texto::ModalLaSesionAnteriorTermino,
        Texto::ModalHayUnaCopiaAutomatica,
        Texto::ModalContieneTitulomapaConTotalnodos,
        Texto::ModalRecuperarEseTrabajo,
        Texto::ModalCargaLaCopiaAutomatica,
        Texto::ModalDescartarlaYEmpezarDe,
        Texto::ModalBorraLaCopiaAutomatica,
        Texto::ModalLaCopiaSeGuarda,
        Texto::ModalAcercaDeMmcelt,
        Texto::ModalMmcelt,
        Texto::ModalMapasMentalesParaDirigir,
        Texto::ModalVersion,
        Texto::ModalCompilado,
        Texto::ModalRama,
        Texto::ModalSeCompiloConCambios,
        Texto::ModalEjecutableEnUso,
        Texto::ModalNoSePudoDeterminar,
        Texto::ModalCopiarEstosDatos,
        Texto::ModalUtilParaIncluirlosAl,
        Texto::ModalTambienPuedesComprobarloSin,
        Texto::ModalDatosDeLaCompilacion,
        Texto::ModalImportarMapaMentalDesde,
        Texto::ModalPegaAContinuacionEl,
        Texto::ModalMmceltInterpretaraAutomaticamenteLa,
        Texto::ModalEstoSustituyeElMapa,
        Texto::ModalPegaAquiElJson,
        Texto::ModalSustituirElMapaPor,
        Texto::ModalImportacionDesdeIa,
        Texto::ModalPegaAquiConCtrl,
        Texto::ModalInstruccionMaestraParaModelos,
        Texto::ModalUsaEstaInstruccionPara,
        Texto::ModalCopiarPromptAlPortapapeles,
        Texto::ModalPromptMaestroCopiadoAl,
        Texto::ModalVistaPreviaDelArchivo,
        Texto::ModalEsteEsElDocumento,
        Texto::ModalCopiarTodoElMarkdown,
        Texto::ModalMarkdownCopiadoAlPortapapeles,
        Texto::ModalGuardarComoArchivoMd,
        Texto::ModalGuardadoEn,
        Texto::EstadoGuardandoElMapa,
        Texto::EstadoAbriendoElMapa,
        Texto::EstadoBuscandoAgentes,
        Texto::EstadoPreparandoLaSesion,
        Texto::ModalExportarElMarkdownPara,
        Texto::ModalDirectivasDeCorreccionY,
        Texto::ModalUsaEsteDocumentoPara,
        Texto::ModalResaltaAutomaticamenteLosNodos,
        Texto::ModalCopiarDirectivasDeCorreccion,
        Texto::ModalDirectivasDeCorreccionCopiadas,
        Texto::ModalGuardarComoArchivo,
        Texto::ModalGuardarLasDirectivasDe,
        Texto::ModalVisionDelCreadorY,
        Texto::ModalProyectoEInstruccionesIa,
        Texto::PestanaProyectoIaProyecto,
        Texto::PestanaProyectoIaInstrucciones,
        Texto::PestanaProyectoIaPlantillas,
        Texto::PestanaProyectoIaVistaCompleta,
        Texto::ProyectoIaAyudaInicial,
        Texto::ProyectoIaGuardarComoPlantilla,
        Texto::ProyectoIaAplicarPlantilla,
        Texto::PlantillaEncargoOpcionA,
        Texto::PlantillaEncargoOpcionB,
        Texto::PlantillaEncargoOpcionC,
        Texto::ProyectoIaNombrePlantillaHint,
        Texto::ProyectoIaPlantillaGuardadaAviso,
        Texto::ProyectoIaTextosPropiosSinTraducir,
        Texto::ProyectoIaRestaurarPlantilla,
        Texto::ProyectoIaPlantillaRecomendadaContenido,
        Texto::ProyectoIaIdiomaDocumento,
        Texto::ProyectoIaCarpetaTrabajo,
        Texto::ProyectoIaExplicacionCarpetaTrabajo,
        Texto::ProyectoIaFuentesVacias,
        Texto::ProyectoIaFuenteNueva,
        Texto::ProyectoIaFuenteAceptada,
        Texto::ProyectoIaFuenteModificada,
        Texto::ProyectoIaAceptarFuente,
        Texto::ProyectoIaVersionAnterior,
        Texto::ProyectoIaVersionActual,
        Texto::ProyectoIaConfirmacionCaducada,
        Texto::ProyectoIaErrorAlAbrir,
        Texto::ProyectoIaErrorAccionRecomendada,
        Texto::ModalErrorAperturaProyectoTitulo,
        Texto::BotonIrAConexiones,
        Texto::ModalMapaEnRaizTitulo,
        Texto::ModalMapaEnRaizExplicacion,
        Texto::BotonMoverMapaACarpeta,
        Texto::BotonCrearNuevoEnCarpeta,
        Texto::BotonMantenerEnRaizSinIa,
        Texto::AvisoMapaMovidoConExito,
        Texto::ErrorDestinoYaExiste,
        Texto::ErrorNoSePudoMoverMapa,
        Texto::MotivoNoSePudoCrearLaCarpetaPorDefecto,
        Texto::ModalGuardarComoOtraCarpetaTitulo,
        Texto::ModalGuardarComoOtraCarpetaExplicacion,
        Texto::BotonGuardarCopiaAqui,
        Texto::BotonGuardarYTrabajarEnNueva,
        Texto::CierreConCambiosTitulo,
        Texto::CierreConCambiosExplicacion,
        Texto::CierreBotonGuardar,
        Texto::CierreBotonNoGuardar,
        Texto::CierreBotonCancelar,
        Texto::ModalSinCarpetaDeProyecto,
        Texto::ModalEstaInformacionSeColocara,
        Texto::ModalQueHasIntentadoPlasmar,
        Texto::ModalExplicaConTusPropias,
        Texto::ModalQueObjetivosYResultados,
        Texto::ModalEntregablesEsperadosMetricasDe,
        Texto::ModalPublicoObjetivoContextoDe,
        Texto::ModalEjDesarrolladoresRustEmprendedores,
        Texto::ModalAutorCreador,
        Texto::ModalGuardarMetadatosDelProyecto,
        Texto::ModalMetadatosYVisionDel,
        Texto::ModalAtajosDeTecladoY,
        Texto::ModalAtajosDeCreacionY,
        Texto::ModalAnadirNodoHijoAl,
        Texto::ModalAnadirNodoHermanoMismo,
        Texto::ModalEliminarElNodoSeleccionado,
        Texto::ModalEditarTextoDelNodo,
        Texto::ModalArrastrarConClicCentral,
        Texto::ModalMoversePorElLienzo,
        Texto::ModalRuedaDelRaton,
        Texto::ModalZoomInZoomOut,
        Texto::ModalEmpezarUnMapaNuevo,
        Texto::ModalGuardarMapaMentalMmcelt,
        Texto::ModalExportarArchivoMarkdownMd,
        Texto::ModalCentrarLaVistaEn,
        Texto::ModalBuscarUnNodo,
        Texto::ModalDeshacerElUltimoCambio,
        Texto::ModalRehacerLoDeshecho,
        Texto::ModalAgrandarOReducirToda,
        Texto::ModalDevolverLaInterfazA,
        Texto::ModalVesLaAplicacionPequena,
        Texto::ModalInteroperabilidadConIa,
        Texto::ModalUsaElBotonExportar,
        Texto::ModalUsaPromptParaIa,
        Texto::ModalUsaImportarDesdeIa,
        Texto::ModalCrearRelacionCruzadaTransversal,
        Texto::ModalDesdeElNodo,
        Texto::ModalSeleccionarNodoDestino,
        Texto::ModalEligeNodoDeDestino,
        Texto::ModalTipoDeRelacion,
        Texto::ModalMotivoExplicacionDelVinculo,
        Texto::ModalCrearRelacion,
        Texto::ModalNombredelarelacion,
        Texto::ModalConectarMmceltConMis,
        Texto::ModalRegistraMmceltEnTus,
        Texto::ModalNoHaceFaltaInstalar,
        Texto::ModalCarpetaDeTrabajo,
        Texto::ModalLosAgentesSoloPodran,
        Texto::ModalNoSeEncontroNingun,
        Texto::ModalMmceltReconoceClaudeCode,
        Texto::ModalInstalaAlgunoYPulsa,
        Texto::ModalAgentesEncontrados,
        Texto::ModalVolverABuscar,
        Texto::ModalBuscaDeNuevoPor,
        Texto::ModalDespuesDeConectarO,
        Texto::ModalBusquedaDeAgentesActualizada,
        Texto::ModalElArchivoSeCreara,
        Texto::ModalDesconectar,
        Texto::ModalQuitaMmceltDeEste,
        Texto::ModalConectar,
        Texto::ModalRegistraMmceltEnEste,
        Texto::ModalCrearLaCarpetaDe,
        Texto::ModalConectadoCon,
        Texto::ModalConectado,
        Texto::ModalConectadoAOtraCarpeta,
        Texto::ModalRegistradoPorOtraCopia,
        Texto::ModalActualizarLaConexion,
        Texto::ModalApuntaALaCarpeta,
        Texto::ModalActualizarLaCarpeta,
        Texto::ModalProgramaDelAgente,
        Texto::ModalProgramaDetectado,
        Texto::ModalProgramaElegidoAMano,
        Texto::ModalProgramaNoEncontrado,
        Texto::ModalCambiarRuta,
        Texto::ModalCambiarRutaAyuda,
        Texto::ModalUsarLaDeteccion,
        Texto::ModalCuentaDelAgente,
        Texto::ModalAnadirCuenta,
        Texto::ModalAnadirCuentaAyuda,
        Texto::ModalElegirCarpetaDeCuenta,
        Texto::ModalAltaNoAdmitida,
        Texto::ModalAltaCarpetaYaUsada,
        Texto::ModalQuitarCuenta,
        Texto::ModalQuitarCuentaAyuda,
        Texto::AgenteDescripcionClaudeCode,
        Texto::AgenteDescripcionCodexCli,
        Texto::AgenteDescripcionAgy,
        Texto::ModalPreferenciasNoGuardadas,
        Texto::ContratoDevolverIntroduccion,
        Texto::ContratoDevolverFlujo,
        Texto::ModalRutaElegidaNoValida,
        Texto::ModalElegirProgramaDe,
        Texto::ModalDesconectadoDe,
        Texto::ModalMmceltAccionReinicialoPara,
        Texto::ModalCopiaDeSeguridad,
        Texto::ModalConectarConUnAgente,
        Texto::ModalDesconectarDeUnAgente,
        Texto::ModalMapaMentalMmceltMmcelt,
        Texto::ModalGuardarMapaMental,
        Texto::ModalAbrirMapaMental,
        Texto::ModalExportarMarkdownOptimizadoPara,
        Texto::ModalArchivoMarkdownMd,
        // El inspector de nodo.
        Texto::InspectorSeleccionaUnNodo,
        Texto::InspectorSeleccionaUnNodoDetalle,
        Texto::InspectorTitulo,
        Texto::InspectorTituloDelConcepto,
        Texto::InspectorRol,
        Texto::InspectorRolAyuda,
        Texto::InspectorArchivoRuta,
        Texto::InspectorArchivoRutaPista,
        Texto::InspectorArchivoRutaAyuda,
        Texto::InspectorEstado,
        Texto::InspectorEstadoAyuda,
        Texto::InspectorControlHumano,
        Texto::InspectorControlHumanoAyuda,
        Texto::InspectorCorreccionExigida,
        Texto::InspectorCorreccionExigidaPista,
        Texto::InspectorPrioridad,
        Texto::InspectorEtiquetas,
        Texto::InspectorEliminarTagAyuda,
        Texto::InspectorAnadirTagPista,
        Texto::InspectorExplicacionParaLaIa,
        Texto::InspectorNotasLeidasPorLaIa,
        Texto::InspectorNotasPista,
        Texto::InspectorBotonHijo,
        Texto::InspectorBotonHijoAyuda,
        Texto::InspectorBotonHermano,
        Texto::InspectorBotonHermanoAyuda,
        Texto::InspectorBotonConexion,
        Texto::InspectorBotonConexionAyuda,
        Texto::InspectorBotonEliminar,
        Texto::InspectorBotonEliminarAyuda,
        Texto::InspectorRelacionesCruzadas,
        Texto::InspectorRelacionesCruzadasAyuda,
        Texto::InspectorMotivo,
        Texto::InspectorConsejosYAcciones,
        Texto::InspectorCentrarVista,
        Texto::InspectorReorganizar,
        Texto::InspectorEditarVision,
        Texto::AyudaCambiarTema,
        Texto::FichaProyectoTitulo,
        Texto::FichaProyectoAyuda,
        Texto::FichaProyectoTituloDelProyecto,
        Texto::FichaProyectoVisionDelCreador,
        Texto::FichaProyectoSinVision,
        Texto::FichaProyectoEditarVisionYObjetivos,
        Texto::FichaProyectoEditarVisionAyuda,
        Texto::MdInstruccionDeCorreccionY,
        Texto::MdHeRevisadoElMapa,
        Texto::MdTodoElMapaMental,
        Texto::MdPorFavorAcataEstrictamente,
        Texto::MdSobreN,
        Texto::MdMiCorreccionN,
        Texto::MdEstaOpcionEstaTotalmente,
        Texto::MdNadjuntoElMapaMental,
        Texto::MdNodoCentralNN,
        Texto::MdPilarPrioridadNN,
        Texto::MdElementoPrioridadN,
        Texto::MdNotasNN,
        Texto::MdDocumentoDeMapaMental,
        Texto::MdGeneradoPorMmceltMindmap,
        Texto::MdObjetivoServirComoEspecificacion,
        Texto::MdComprendaAFondoLa,
        Texto::MdMapaMentalDelProyecto,
        Texto::MdVisionDelCreadorY,
        Texto::MdInstruccionParaLaIa,
        Texto::MdLoQueElCreador,
        Texto::MdNoEspecificadoExplicitamenteEn,
        Texto::MdObjetivosYResultadosDeseados,
        Texto::MdContextoDeAplicacionPublico,
        Texto::MdResumenEjecutivoYMetricas,
        Texto::MdSinNodoRaiz,
        Texto::MdIdeaNodoRaizN,
        Texto::MdTotalDeNodosRamas,
        Texto::MdPilaresEstrategicosPrincipalesN,
        Texto::MdRelacionesCruzadasTransversalesN,
        Texto::MdUltimaActualizacionN,
        Texto::MdEtiquetasGlobalesN,
        Texto::MdNDesglosePorEstado,
        Texto::MdIdeasPorMadurarN,
        Texto::MdEnInvestigacionN,
        Texto::MdEnProgresoDesarrolloN,
        Texto::MdDudasOBloqueosN,
        Texto::MdCompletadosValidadosNN,
        Texto::MdEstructuraJerarquicaDetalladaN,
        Texto::MdLaSiguienteJerarquiaRefleja,
        Texto::MdNControlYDirectivas,
        Texto::MdObligatorioParaLaIa,
        Texto::MdCorreccionesYCambiosExigidos,
        Texto::MdNodoAfectadoN,
        Texto::MdEstadoDeRevisionN,
        Texto::MdInstruccionDeCorreccionDel,
        Texto::MdAtencionEsteEnfoqueHa,
        Texto::MdDescartadosPorLaIaPendientes,
        Texto::MdDescartadoPorLaIaN,
        Texto::MdCorreccionesAtendidasPendientes,
        Texto::MdCorreccionAtendidaN,
        Texto::MdRamasYDecisionesAprobadas,
        Texto::MdValidadoYAutorizadoPara,
        Texto::MdNMatrizDeRelaciones,
        Texto::MdNodoOrigenRelacionNodo,
        Texto::MdDesconocido,
        Texto::MdDependeDe,
        Texto::MdInspiradoPor,
        Texto::MdBloqueaA,
        Texto::MdAlternativaA,
        Texto::MdSinergiaCon,
        Texto::MdPuntosDeDecisionDudas,
        Texto::MdAreaDeAtencionPrioritaria,
        Texto::MdPrioridadN,
        Texto::MdPertenecienteAlPilarN,
        Texto::MdDetallesPreguntaFormuladaN,
        Texto::MdDetallesSinNotasAdicionales,
        Texto::MdDiagramaVisualMermaidGrafo,
        Texto::MdPromptsDeAccionSugeridos,
        Texto::MdCopiaYPegaCualquiera,
        Texto::MdOpcionADesarrolloEstrategico,
        Texto::MdActuaComoUnConsultor,
        Texto::MdBasandoteEnMiVision,
        Texto::MdOpcionBAplicacionDe,
        Texto::MdHeRevisadoElMapa2,
        Texto::MdOpcionCResolucionDe,
        Texto::MdRevisaEspecificamenteLaSeccion,
        Texto::MapaInicialTitulo,
        Texto::MapaInicialNombreProyecto,
        Texto::MapaInicialIdeaCentral,
        Texto::MapaInicialPilarArquitectura,
        Texto::MapaInicialNotaArquitectura,
        Texto::MapaInicialPilarObjetivos,
        Texto::MapaInicialTagTech,
        Texto::MapaInicialTagObjetivo,
        Texto::MapaInicialPilarDudas,
        Texto::MapaInicialNotaDudas,
        Texto::NodoNuevaIdea,
        Texto::NodoNuevoHermano,
        Texto::ArchivoNuevoProyectoDefecto,
        Texto::MensajeBienvenida,
        Texto::MensajeTrabajoPrevioEncontrado,
        Texto::AvisoSugerenciaEscalaInicial,
        Texto::AvisoTamanoInterfazAjustado,
        Texto::AvisoAutoguardadoOk,
        Texto::AvisoAutoguardadoError,
        Texto::AvisoTrabajoRecuperado,
        Texto::AvisoRecuperacionDescartada,
        Texto::AvisoNodoHijoAnadido,
        Texto::AvisoNodoHermanoAnadido,
        Texto::AvisoNoEliminarRaiz,
        Texto::AvisoNodoEliminado,
        Texto::BarraMetricasEstado,
        Texto::ModalCommit,
        Texto::ContextoGuardarMapaMental,
        Texto::ContextoAbrirMapaMental,
        Texto::ContextoEscanearCarpeta,
        Texto::EscaneoRepositorioDefecto,
        Texto::EscaneoEstructuraDe,
        Texto::EscaneoVision,
        Texto::EscaneoObjetivos,
        Texto::PlantillaLimpiaTituloDefecto,
        Texto::PlantillaLimpiaCapaDominio,
        Texto::PlantillaLimpiaNotaDominio,
        Texto::PlantillaLimpiaEntidades,
        Texto::PlantillaLimpiaReglasNegocio,
        Texto::PlantillaLimpiaCapaAplicacion,
        Texto::PlantillaLimpiaNotaAplicacion,
        Texto::PlantillaLimpiaServiciosApp,
        Texto::PlantillaLimpiaPuertosApp,
        Texto::PlantillaLimpiaCapaInfraestructura,
        Texto::PlantillaLimpiaNotaInfraestructura,
        Texto::PlantillaLimpiaRepositoriosSql,
        Texto::PlantillaLimpiaClientesExternos,
        Texto::PlantillaLimpiaCapaPresentacion,
        Texto::PlantillaLimpiaNotaPresentacion,
        Texto::PlantillaLimpiaRutasHttp,
        Texto::PlantillaLimpiaMiddlewares,
        Texto::PlantillaLimpiaRelacionRepo,
        Texto::PlantillaLimpiaRelacionCasoUso,
        Texto::PlantillaFullstackTituloDefecto,
        Texto::PlantillaFullstackFrontend,
        Texto::PlantillaFullstackComponentesUi,
        Texto::PlantillaFullstackEstadoCache,
        Texto::PlantillaFullstackClienteApi,
        Texto::PlantillaFullstackBackend,
        Texto::PlantillaFullstackEndpoints,
        Texto::PlantillaFullstackAutenticacion,
        Texto::PlantillaFullstackBaseDatos,
        Texto::PlantillaFullstackEsquemasTablas,
        Texto::PlantillaFullstackMigraciones,
        Texto::PlantillaFullstackDevOps,
        Texto::PlantillaFullstackDockerfile,
        Texto::PlantillaFullstackCiCd,
        Texto::PlantillaFullstackRelacionEndpoints,
        Texto::PlantillaFullstackRelacionDb,
        Texto::EjemploAhorcadoAutor,
        Texto::EjemploAhorcadoVision,
        Texto::EjemploAhorcadoMetas,
        Texto::EjemploAhorcadoContexto,
        Texto::EjemploAhorcadoRaizTitulo,
        Texto::EjemploAhorcadoRaizNotas,
        Texto::EjemploAhorcadoLogica,
        Texto::EjemploAhorcadoLogicaNotas,
        Texto::EjemploAhorcadoEstado,
        Texto::EjemploAhorcadoEstadoNotas,
        Texto::EjemploAhorcadoIntento,
        Texto::EjemploAhorcadoIntentoNotas,
        Texto::EjemploAhorcadoFin,
        Texto::EjemploAhorcadoFinNotas,
        Texto::EjemploAhorcadoInterfaz,
        Texto::EjemploAhorcadoInterfazNotas,
        Texto::EjemploAhorcadoDibujo,
        Texto::EjemploAhorcadoDibujoNotas,
        Texto::EjemploAhorcadoEntrada,
        Texto::EjemploAhorcadoEntradaNotas,
        Texto::EjemploAhorcadoGrafica,
        Texto::EjemploAhorcadoGraficaNotas,
        Texto::EjemploAhorcadoPalabras,
        Texto::EjemploAhorcadoPalabrasNotas,
        Texto::EjemploAhorcadoOrigen,
        Texto::EjemploAhorcadoOrigenNotas,
        Texto::EjemploAhorcadoDificultad,
        Texto::EjemploAhorcadoDificultadNotas,
        Texto::EjemploAhorcadoEstadisticas,
        Texto::EjemploAhorcadoEstadisticasNotas,
        Texto::EjemploAhorcadoPruebas,
        Texto::EjemploAhorcadoPruebasNotas,
        Texto::EjemploAhorcadoRelacionLogica,
        Texto::EjemploAhorcadoRelacionDibujos,
        Texto::EjemploAhorcadoRelacionDificultad,
        Texto::EjemploNegocioVision,
        Texto::EjemploNegocioMetas,
        Texto::EjemploNegocioContexto,
        Texto::EjemploNegocioRaizTitulo,
        Texto::EjemploNegocioRaizNotas,
        Texto::EjemploNegocioProducto,
        Texto::EjemploNegocioProductoNotas,
        Texto::EjemploNegocioCarta,
        Texto::EjemploNegocioCartaNotas,
        Texto::EjemploNegocioRaciones,
        Texto::EjemploNegocioRacionesNotas,
        Texto::EjemploNegocioEnvases,
        Texto::EjemploNegocioEnvasesNotas,
        Texto::EjemploNegocioLegal,
        Texto::EjemploNegocioLegalNotas,
        Texto::EjemploNegocioCocinaPropia,
        Texto::EjemploNegocioCocinaPropiaNotas,
        Texto::EjemploNegocioManipulador,
        Texto::EjemploNegocioManipuladorNotas,
        Texto::EjemploNegocioAutonomo,
        Texto::EjemploNegocioAutonomoNotas,
        Texto::EjemploNegocioFinanzas,
        Texto::EjemploNegocioFinanzasNotas,
        Texto::EjemploNegocioCosteRacion,
        Texto::EjemploNegocioCosteRacionNotas,
        Texto::EjemploNegocioPrecioVenta,
        Texto::EjemploNegocioPrecioVentaNotas,
        Texto::EjemploNegocioInversionInicial,
        Texto::EjemploNegocioInversionInicialNotas,
        Texto::EjemploNegocioClientes,
        Texto::EjemploNegocioClientesNotas,
        Texto::EjemploNegocioCanalClientes,
        Texto::EjemploNegocioCanalClientesNotas,
        Texto::EjemploNegocioPedidos,
        Texto::EjemploNegocioPedidosNotas,
        Texto::EjemploNegocioPlataformas,
        Texto::EjemploNegocioPlataformasNotas,
        Texto::EjemploNegocioOperaciones,
        Texto::EjemploNegocioOperacionesNotas,
        Texto::EjemploNegocioRelacionCocinaCoste,
        Texto::EjemploNegocioRelacionRacionPrecio,
        Texto::EjemploNegocioRelacionPrecioCoste,
        Texto::EjemploNegocioRelacionPlataformaMargen,
        Texto::EjemploNegocioRelacionPedidosCanal,
        Texto::TemaOscuro,
        Texto::TemaClaro,
        Texto::TemaAltoContraste,
        Texto::TituloDeLaVentana,
        Texto::VersionCompilado,
        Texto::VersionRama,
        Texto::VersionArbolSucio,
        Texto::VersionEjecutable,
        Texto::SufijoArchivoCorrecciones,
        Texto::TeclaTabulador,
        Texto::TeclaIntro,
        Texto::ProyectoSinNombreDeCarpeta,
        Texto::FormatoAlSerializarProyecto,
        Texto::FormatoAlInterpretarMapa,
        Texto::FormatoAlSerializarRecuperacion,
        Texto::FormatoAlLeerRecuperacion,
        Texto::FormatoAlLeerConfiguracionAgentes,
        Texto::FormatoAlGuardarConfiguracionAgentes,
        Texto::FormatoAlSerializarPreferencias,
        Texto::FormatoAlLeerIdentidadProyecto,
        Texto::FormatoAlGuardarIdentidadProyecto,
        Texto::FormatoAlInterpretarCambioExterno,
        Texto::FormatoAlLeerConfiguracionDelAgente,
        Texto::FormatoAlGenerarConfiguracionDelAgente,
        Texto::FormatoAlSerializarExpedienteSesion,
        Texto::FormatoAlSerializarEstadoSesion,
        Texto::FormatoAlValidarExpedienteSesion,
        Texto::FormatoAlPrepararDatosDeNodo,
        Texto::FormatoAlPrepararDatosDeProyecto,
        Texto::FormatoAlLeerReciboDevolucion,
        Texto::ContextoAbrirProyectoIa,
        Texto::RecuperacionDelArchivo,
        Texto::RecuperacionSinArchivo,
        Texto::AyudaAutoguardadoDesactivado,
        Texto::EtiquetaEjemploNucleo,
        Texto::EtiquetaEjemploDatos,
        Texto::EtiquetaEjemploCalidad,
        Texto::EtiquetaEjemploProducto,
        Texto::EtiquetaEjemploFinanzas,
        Texto::EtiquetaEjemploOperaciones,
        Texto::NodoDesconocido,
        Texto::NodoNinguno,
        Texto::RevisionSinMarcar,
        Texto::RevisionGeneradaPorIa,
        Texto::RevisionPendiente,
        Texto::RevisionAprobadaPorHumano,
        Texto::RevisionRequiereCorreccion,
        Texto::DisposicionArbolBalanceado,
        Texto::DisposicionRadial,
        Texto::DisposicionLibre,
        Texto::EstadoNodoIdea,
        Texto::EstadoNodoInvestigando,
        Texto::EstadoNodoEnProgreso,
        Texto::EstadoNodoDudaBloqueo,
        Texto::EstadoNodoCompletado,
        Texto::EstadoNodoDescartado,
        Texto::PrioridadNodoBaja,
        Texto::PrioridadNodoMedia,
        Texto::PrioridadNodoAlta,
        Texto::PrioridadNodoCritica,
        Texto::RolNodoIdeaCentral,
        Texto::RolNodoPilarEstrategico,
        Texto::RolNodoSubtema,
        Texto::RolNodoHipotesisDuda,
        Texto::RolNodoAccionTarea,
        Texto::RolNodoRecursoHerramienta,
        Texto::RelacionDependencia,
        Texto::RelacionInspiradoPor,
        Texto::RelacionBloquea,
        Texto::RelacionAlternativaA,
        Texto::RelacionSinergia,
        Texto::IaEnvioEsperaAlAgente,
        Texto::AvisoEncargoEnLaConsolaAbierta,
        Texto::AvisoEncargoEnLaColaDeCodex,
        Texto::AvisoConversacionReanudada,
        Texto::ConsolaNoSeAbrioElAgente,
        Texto::ContratoEsperarElSiguienteEncargo,
        Texto::ContratoAnotarElHiloDeCodex,
        Texto::ModalPermitirHerramientasSinPreguntar,
        Texto::ModalPermitirHerramientasSinPreguntarAyuda,
        Texto::SesionAgenteClaudeCodePreguntaPorLaCarpeta,
    ];
}

/// Cabeceras del encargo de una sesión en el idioma del documento.
///
/// `sesiones_agentes` compone el encargo sin depender del idioma; quien prepara el borrador le
/// entrega con esta función las cabeceras ya traducidas.
pub fn cabeceras_del_encargo(idioma: Idioma) -> crate::sesiones_agentes::CabecerasDelEncargo {
    crate::sesiones_agentes::CabecerasDelEncargo {
        contrato: Texto::PromptCabeceraContrato.en(idioma),
        precedencia: Texto::PromptPrecedencia.en(idioma),
        reglas: Texto::PromptCabeceraReglas.en(idioma),
        contexto: Texto::PromptCabeceraContexto.en(idioma),
        encargo: Texto::PromptCabeceraEncargo.en(idioma),
        fuente_nativa: Texto::PromptCabeceraFuenteNativa.en(idioma),
    }
}

impl MotivoCarpetaInvalida {
    /// Traduce el motivo de carpeta inválida al idioma seleccionado.
    pub fn en(&self, idioma: Idioma) -> String {
        match self {
            MotivoCarpetaInvalida::RaizDeVolumenONoValida => match idioma {
                Idioma::Espanol => "la ubicación es la raíz de un volumen o no es una carpeta de proyecto válida".to_string(),
                Idioma::Ingles => "the location is a volume root or not a valid project folder".to_string(),
                Idioma::Frances => "l'emplacement est la racine d'un volume ou n'est pas un dossier de projet valide".to_string(),
                Idioma::Aleman => "der Speicherort ist ein Laufwerksstamm oder kein gültiger Projektordner".to_string(),
                Idioma::Ruso => "расположение является корнем диска или недопустимой папкой проекта".to_string(),
                Idioma::ChinoSimplificado => "该位置是卷的根目录或不是有效的项目文件夹".to_string(),
            },
            MotivoCarpetaInvalida::ContieneOtrosProyectos => match idioma {
                Idioma::Espanol => "la carpeta contiene otros proyectos en subdirectorios; cada proyecto debe conectarse en su propia carpeta".to_string(),
                Idioma::Ingles => "the folder contains other projects in subdirectories; each project must be connected in its own folder".to_string(),
                Idioma::Frances => "le dossier contient d'autres projets dans des sous-dossiers ; chaque projet doit être connecté dans son propre dossier".to_string(),
                Idioma::Aleman => "der Ordner enthält andere Projekte in Unterordnern; jedes Projekt muss in einem eigenen Ordner verbunden werden".to_string(),
                Idioma::Ruso => "папка содержит другие проекты в подпапках; каждый проект должен подключаться в собственной папке".to_string(),
                Idioma::ChinoSimplificado => "该文件夹在子目录中包含其他项目；每个项目必须在自己的文件夹中连接".to_string(),
            },
            MotivoCarpetaInvalida::MapaEnRaizDebeTrasladarse => match idioma {
                Idioma::Espanol => "el mapa reside en la raíz de una unidad; debe trasladarse a una carpeta de proyecto".to_string(),
                Idioma::Ingles => "the map resides at the root of a drive; it must be moved to a project folder".to_string(),
                Idioma::Frances => "la carte réside à la racine d'un lecteur ; elle doit être déplacée vers un dossier de projet".to_string(),
                Idioma::Aleman => "die Map befindet sich im Stammverzeichnis eines Laufwerks; sie muss in einen Projektordner verschoben werden".to_string(),
                Idioma::Ruso => "интеллект-карта находится в корне диска; её необходимо переместить в папку проекта".to_string(),
                Idioma::ChinoSimplificado => "导图位于驱动器的根目录中；必须将其移动到项目文件夹".to_string(),
            },
            MotivoCarpetaInvalida::AgenteRegistradoParaOtraCarpeta => match idioma {
                Idioma::Espanol => "el agente MCP está registrado para otra carpeta; actualiza la conexión".to_string(),
                Idioma::Ingles => "the MCP agent is registered for another folder; update the connection".to_string(),
                Idioma::Frances => "l'agent MCP est enregistré pour un autre dossier ; mettez à jour la connexion".to_string(),
                Idioma::Aleman => "der MCP-Agent ist für einen anderen Ordner registriert; aktualisieren Sie die Verbindung".to_string(),
                Idioma::Ruso => "агент MCP зарегистрирован для другой папки; обновите подключение".to_string(),
                Idioma::ChinoSimplificado => "MCP代理已注册到另一个文件夹；请更新连接".to_string(),
            },
            MotivoCarpetaInvalida::AgenteRegistradoPorOtraCopia => match idioma {
                Idioma::Espanol => "el agente tiene registrada otra copia de MMCelt; actualiza la conexión".to_string(),
                Idioma::Ingles => "the agent has another copy of MMCelt registered; update the connection".to_string(),
                Idioma::Frances => "l'agent a une autre copie de MMCelt enregistrée ; mettez à jour la connexion".to_string(),
                Idioma::Aleman => "beim Agenten ist eine andere Kopie von MMCelt registriert; aktualisieren Sie die Verbindung".to_string(),
                Idioma::Ruso => "у агента зарегистрирована другая копия MMCelt; обновите подключение".to_string(),
                Idioma::ChinoSimplificado => "代理已注册另一个 MMCelt 副本；请更新连接".to_string(),
            },
            MotivoCarpetaInvalida::CarpetaAgenteNoExiste => match idioma {
                Idioma::Espanol => "la carpeta declarada por el agente no existe".to_string(),
                Idioma::Ingles => "the folder declared by the agent does not exist".to_string(),
                Idioma::Frances => "le dossier déclaré par l'agent n'existe pas".to_string(),
                Idioma::Aleman => "der vom Agenten angegebene Ordner existiert nicht".to_string(),
                Idioma::Ruso => "папка, указанная агентом, не существует".to_string(),
                Idioma::ChinoSimplificado => "代理声明的文件夹不存在".to_string(),
            },
            MotivoCarpetaInvalida::ReciboAgenteIncompleto => match idioma {
                Idioma::Espanol => "el recibo del agente está incompleto".to_string(),
                Idioma::Ingles => "the agent receipt is incomplete".to_string(),
                Idioma::Frances => "le reçu de l'agent est incomplet".to_string(),
                Idioma::Aleman => "die Quittung des Agenten ist unvollständig".to_string(),
                Idioma::Ruso => "квитанция агента неполная".to_string(),
                Idioma::ChinoSimplificado => "代理回执不完整".to_string(),
            },
            MotivoCarpetaInvalida::EjecutableDentroDeCarpetaDirigida { ruta_ejecutable } => match idioma {
                Idioma::Espanol => format!("el ejecutable del agente está dentro de la carpeta dirigida: {}", ruta_ejecutable.display()),
                Idioma::Ingles => format!("the agent executable is inside the targeted folder: {}", ruta_ejecutable.display()),
                Idioma::Frances => format!("l'exécutable de l'agent se trouve dans le dossier ciblé : {}", ruta_ejecutable.display()),
                Idioma::Aleman => format!("die ausführbare Datei des Agenten befindet sich im Zielordner: {}", ruta_ejecutable.display()),
                Idioma::Ruso => format!("исполняемый файл агента находится внутри целевой папки: {}", ruta_ejecutable.display()),
                Idioma::ChinoSimplificado => format!("代理可执行文件位于目标文件夹内：{}", ruta_ejecutable.display()),
            },
            MotivoCarpetaInvalida::NombreVacio => match idioma {
                Idioma::Espanol => "el nombre está vacío".to_string(),
                Idioma::Ingles => "the name is empty".to_string(),
                Idioma::Frances => "le nom est vide".to_string(),
                Idioma::Aleman => "der Name ist leer".to_string(),
                Idioma::Ruso => "имя пустое".to_string(),
                Idioma::ChinoSimplificado => "名称为空".to_string(),
            },
            MotivoCarpetaInvalida::NoExisteONoSePuedeLeer => match idioma {
                Idioma::Espanol => "la carpeta no existe o no se puede leer".to_string(),
                Idioma::Ingles => "the folder does not exist or cannot be read".to_string(),
                Idioma::Frances => "le dossier n'existe pas ou ne peut pas être lu".to_string(),
                Idioma::Aleman => "der Ordner existiert nicht oder kann nicht gelesen werden".to_string(),
                Idioma::Ruso => "папка не существует или недоступна для чтения".to_string(),
                Idioma::ChinoSimplificado => "文件夹不存在或无法读取".to_string(),
            },
            MotivoCarpetaInvalida::UbicacionDemasiadoAmplia => match idioma {
                Idioma::Espanol => "la ubicación es demasiado amplia o no es una carpeta".to_string(),
                Idioma::Ingles => "the location is too broad or not a folder".to_string(),
                Idioma::Frances => "l'emplacement est trop large ou n'est pas un dossier".to_string(),
                Idioma::Aleman => "der Speicherort ist zu weit gefasst oder kein Ordner".to_string(),
                Idioma::Ruso => "расположение слишком широкое или не является папкой".to_string(),
                Idioma::ChinoSimplificado => "位置范围过大或不是文件夹".to_string(),
            },
            MotivoCarpetaInvalida::VersionNoCompatible => match idioma {
                Idioma::Espanol => "la configuración usa una versión no compatible".to_string(),
                Idioma::Ingles => "the configuration uses an unsupported version".to_string(),
                Idioma::Frances => "la configuration utilise une version non prise en charge".to_string(),
                Idioma::Aleman => "die Konfiguration verwendet eine nicht unterstützte Version".to_string(),
                Idioma::Ruso => "конфигурация использует несовместимую версию".to_string(),
                Idioma::ChinoSimplificado => "配置使用了不受支持的版本".to_string(),
            },
            MotivoCarpetaInvalida::IdentidadIncompleta => match idioma {
                Idioma::Espanol => "la identidad portable está incompleta".to_string(),
                Idioma::Ingles => "the portable identity is incomplete".to_string(),
                Idioma::Frances => "l'identité portable est incomplète".to_string(),
                Idioma::Aleman => "die portable Identität ist unvollständig".to_string(),
                Idioma::Ruso => "переносимая идентичность неполная".to_string(),
                Idioma::ChinoSimplificado => "便携标识不完整".to_string(),
            },
            MotivoCarpetaInvalida::UbicacionNoConfirmada => match idioma {
                Idioma::Espanol => "la nueva ubicación del proyecto todavía no está confirmada".to_string(),
                Idioma::Ingles => "the new project location is not yet confirmed".to_string(),
                Idioma::Frances => "le nouvel emplacement du projet n'est pas encore confirmé".to_string(),
                Idioma::Aleman => "der neue Projektspeicherort ist noch nicht bestätigt".to_string(),
                Idioma::Ruso => "новое расположение проекта ещё не подтверждено".to_string(),
                Idioma::ChinoSimplificado => "新项目位置尚未确认".to_string(),
            },
            MotivoCarpetaInvalida::DestinoYaExiste => {
                Texto::ErrorDestinoYaExiste.en(idioma).to_string()
            }
            MotivoCarpetaInvalida::NoSePudoMoverMapa => {
                Texto::ErrorNoSePudoMoverMapa.en(idioma).to_string()
            }
            MotivoCarpetaInvalida::NoSePudoCrearLaCarpetaPorDefecto { causa } => {
                format!("{} ({causa})", Texto::MotivoNoSePudoCrearLaCarpetaPorDefecto.en(idioma))
            }
            MotivoCarpetaInvalida::ErrorGeneral(clave) => clave.en(idioma),
        }
    }
}

/// Mensaje de un contenido que no tiene el formato esperado.
///
/// # Parámetros
/// - `contexto`: qué se estaba haciendo, ya en el idioma del usuario.
/// - `origen`: el detalle de `serde_json`, con la línea y la columna.
/// - `idioma`: el del usuario.
fn mensaje_de_formato(contexto: &str, origen: &str, idioma: Idioma) -> String {
    match idioma {
        Idioma::Espanol => format!("El archivo no tiene el formato esperado ({contexto}): {origen}. Si lo ha generado una IA, revisa que los campos «status», «priority» y «role» usen los valores admitidos."),
        Idioma::Ingles => format!("The file does not have the expected format ({contexto}): {origen}. If generated by an AI, verify that «status», «priority» and «role» use accepted values."),
        Idioma::Frances => format!("Le fichier n'a pas le format attendu ({contexto}) : {origen}. S'il a été généré par une IA, vérifiez que «status», «priority» et «role» utilisent des valeurs admises."),
        Idioma::Aleman => format!("Die Datei hat nicht das erwartete Format ({contexto}): {origen}. Falls von einer KI erzeugt, prüfen Sie, ob «status», «priority» und «role» zulässige Werte nutzen."),
        Idioma::Ruso => format!("Файл имеет непредвиденный формат ({contexto}): {origen}. Если он создан ИИ, проверьте допустимость значений полей «status», «priority» и «role»."),
        Idioma::ChinoSimplificado => format!("文件格式不符合预期 ({contexto})：{origen}。如果是由 AI 生成的，请检查 «status»、«priority» 和 «role» 字段是否使用允许的值。"),
    }
}

impl OperacionDeFormato {
    /// Qué se estaba haciendo, en el idioma del usuario y con el archivo, si lo hay.
    pub fn en(&self, idioma: Idioma) -> String {
        let texto = match self {
            OperacionDeFormato::SerializarProyecto => Texto::FormatoAlSerializarProyecto,
            OperacionDeFormato::InterpretarMapa => Texto::FormatoAlInterpretarMapa,
            OperacionDeFormato::SerializarRecuperacion => Texto::FormatoAlSerializarRecuperacion,
            OperacionDeFormato::LeerRecuperacion => Texto::FormatoAlLeerRecuperacion,
            OperacionDeFormato::LeerConfiguracionAgentes => {
                Texto::FormatoAlLeerConfiguracionAgentes
            }
            OperacionDeFormato::GuardarConfiguracionAgentes => {
                Texto::FormatoAlGuardarConfiguracionAgentes
            }
            OperacionDeFormato::SerializarPreferencias => Texto::FormatoAlSerializarPreferencias,
            OperacionDeFormato::LeerIdentidadProyecto => Texto::FormatoAlLeerIdentidadProyecto,
            OperacionDeFormato::GuardarIdentidadProyecto => {
                Texto::FormatoAlGuardarIdentidadProyecto
            }
            OperacionDeFormato::InterpretarCambioExterno => {
                Texto::FormatoAlInterpretarCambioExterno
            }
            OperacionDeFormato::LeerConfiguracionDelAgente(ruta) => {
                return Texto::FormatoAlLeerConfiguracionDelAgente
                    .en(idioma)
                    .replacen("{}", &ruta.display().to_string(), 1);
            }
            OperacionDeFormato::GenerarConfiguracionDelAgente => {
                Texto::FormatoAlGenerarConfiguracionDelAgente
            }
            OperacionDeFormato::SerializarExpedienteSesion => {
                Texto::FormatoAlSerializarExpedienteSesion
            }
            OperacionDeFormato::SerializarEstadoSesion => Texto::FormatoAlSerializarEstadoSesion,
            OperacionDeFormato::ValidarExpedienteSesion => Texto::FormatoAlValidarExpedienteSesion,
            OperacionDeFormato::PrepararDatosDeNodo => Texto::FormatoAlPrepararDatosDeNodo,
            OperacionDeFormato::PrepararDatosDeProyecto => Texto::FormatoAlPrepararDatosDeProyecto,
            OperacionDeFormato::LeerReciboDevolucion(ruta) => {
                return Texto::FormatoAlLeerReciboDevolucion.en(idioma).replacen(
                    "{}",
                    &ruta.display().to_string(),
                    1,
                );
            }
        };
        texto.en(idioma).to_string()
    }
}

impl NodoSenalado {
    /// El nodo en el idioma del usuario: su identificador, o la palabra que dice que no lo hay.
    pub fn en(&self, idioma: Idioma) -> String {
        match self {
            NodoSenalado::Id(id) => id.clone(),
            NodoSenalado::Desconocido => Texto::NodoDesconocido.en(idioma).to_string(),
            NodoSenalado::Ninguno => Texto::NodoNinguno.en(idioma).to_string(),
        }
    }
}

impl FalloEstructural {
    /// Traduce la descripción del fallo estructural al idioma seleccionado.
    pub fn en(&self, idioma: Idioma) -> String {
        match self {
            FalloEstructural::RaizInexistente { root_id } => match idioma {
                Idioma::Espanol => format!("el nodo raíz declarado ({root_id}) no existe entre los nodos del mapa"),
                Idioma::Ingles => format!("the declared root node ({root_id}) does not exist among map nodes"),
                Idioma::Frances => format!("le nœud racine déclaré ({root_id}) n'existe pas parmi les nœuds de la carte"),
                Idioma::Aleman => format!("der deklarierte Stammknoten ({root_id}) existiert nicht unter den Map-Knoten"),
                Idioma::Ruso => format!("объявленный корневой узел ({root_id}) отсутствует среди узлов карты"),
                Idioma::ChinoSimplificado => format!("声明的根节点 ({root_id}) 在导图节点中不存在"),
            },
            FalloEstructural::HijoInexistente { padre, hijo } => {
                let padre = padre.en(idioma);
                match idioma {
                    Idioma::Espanol => format!("el nodo {padre} declara un hijo ({hijo}) que no existe"),
                    Idioma::Ingles => format!("node {padre} declares a child ({hijo}) that does not exist"),
                    Idioma::Frances => format!("le nœud {padre} déclare un enfant ({hijo}) qui n'existe pas"),
                    Idioma::Aleman => format!("Knoten {padre} deklariert ein untergeordnetes Element ({hijo}), das nicht existiert"),
                    Idioma::Ruso => format!("узел {padre} объявляет дочерний узел ({hijo}), который не существует"),
                    Idioma::ChinoSimplificado => format!("节点 {padre} 声明了不存在的子节点 ({hijo})"),
                }
            }
            FalloEstructural::PadreInexistente { nodo, padre } => match idioma {
                Idioma::Espanol => format!("el nodo {nodo} declara un padre ({padre}) que no existe"),
                Idioma::Ingles => format!("node {nodo} declares a parent ({padre}) that does not exist"),
                Idioma::Frances => format!("le nœud {nodo} déclare un parent ({padre}) qui n'existe pas"),
                Idioma::Aleman => format!("Knoten {nodo} deklariert ein übergeordnetes Element ({padre}), das nicht existiert"),
                Idioma::Ruso => format!("узел {nodo} объявляет родительский узел ({padre}), который не существует"),
                Idioma::ChinoSimplificado => format!("节点 {nodo} 声明了不存在的父节点 ({padre})"),
            },
            FalloEstructural::CicloDetectado { nodo } => match idioma {
                Idioma::Espanol => format!("el mapa contiene un ciclo: se llega dos veces al nodo {nodo}"),
                Idioma::Ingles => format!("the map contains a cycle: node {nodo} is reached twice"),
                Idioma::Frances => format!("la carte contient un cycle : le nœud {nodo} est atteint deux fois"),
                Idioma::Aleman => format!("die Map enthält einen Zyklus: Knoten {nodo} wird zweimal erreicht"),
                Idioma::Ruso => format!("карта содержит цикл: к узлу {nodo} переходят дважды"),
                Idioma::ChinoSimplificado => format!("导图包含循环：节点 {nodo} 被到达了两次"),
            },
            FalloEstructural::NodosHuerfanos { cantidad, ejemplo } => {
                let ejemplo = ejemplo.en(idioma);
                match idioma {
                    Idioma::Espanol => format!("hay {cantidad} nodo(s) que no cuelgan de la raíz (por ejemplo {ejemplo})"),
                    Idioma::Ingles => format!("there are {cantidad} orphaned node(s) not attached to root (e.g. {ejemplo})"),
                    Idioma::Frances => format!("il y a {cantidad} nœud(s) orphelin(s) non rattaché(s) à la racine (ex. {ejemplo})"),
                    Idioma::Aleman => format!("es gibt {cantidad} verwaiste(n) Knoten, die nicht am Stamm hängen (z. B. {ejemplo})"),
                    Idioma::Ruso => format!("имеется {cantidad} изолированных узлов, не присоединённых к корню (например, {ejemplo})"),
                    Idioma::ChinoSimplificado => format!("有 {cantidad} 个未连接到根节点的孤立节点（例如 {ejemplo}）"),
                }
            }
            FalloEstructural::PosicionNoFinita { nodo } => match idioma {
                Idioma::Espanol => format!("el nodo {nodo} tiene una posición no finita o no válida"),
                Idioma::Ingles => format!("node {nodo} has an invalid or non-finite position"),
                Idioma::Frances => format!("le nœud {nodo} a une position non finie ou invalide"),
                Idioma::Aleman => format!("Knoten {nodo} hat eine nicht endliche oder ungültige Position"),
                Idioma::Ruso => format!("узел {nodo} имеет бесконечные или недопустимые координаты"),
                Idioma::ChinoSimplificado => format!("节点 {nodo} 的位置坐标无效或非有限数"),
            },
            FalloEstructural::ProfundidadExcesiva { limite } => match idioma {
                Idioma::Espanol => format!("el mapa supera la profundidad máxima admitida ({limite} niveles)"),
                Idioma::Ingles => format!("the map exceeds maximum allowed depth ({limite} levels)"),
                Idioma::Frances => format!("la carte dépasse la profondeur maximale autorisée ({limite} niveaux)"),
                Idioma::Aleman => format!("die Map überschreitet die maximal zulässige Tiefe ({limite} Ebenen)"),
                Idioma::Ruso => format!("карта превышает максимально допустимую глубину ({limite} уровней)"),
                Idioma::ChinoSimplificado => format!("导图超过了最大允许深度（{limite} 层）"),
            },
            FalloEstructural::DemasiadosNodos { cantidad, limite } => match idioma {
                Idioma::Espanol => format!("el mapa tiene {cantidad} nodos y el máximo admitido es {limite}"),
                Idioma::Ingles => format!("the map has {cantidad} nodes and maximum allowed is {limite}"),
                Idioma::Frances => format!("la carte contient {cantidad} nœuds alors que le maximum autorisé est {limite}"),
                Idioma::Aleman => format!("die Map hat {cantidad} Knoten; maximal zulässig sind {limite}"),
                Idioma::Ruso => format!("в карте {cantidad} узлов, максимально допустимо {limite}"),
                Idioma::ChinoSimplificado => format!("导图包含 {cantidad} 个节点，最大允许值为 {limite}"),
            },
            FalloEstructural::RaizConPadre { root_id, padre } => match idioma {
                Idioma::Espanol => format!("el nodo raíz {root_id} declara tener como padre a {padre}, pero la raíz no puede tener padre"),
                Idioma::Ingles => format!("root node {root_id} declares parent {padre}, but root cannot have a parent"),
                Idioma::Frances => format!("le nœud racine {root_id} déclare le parent {padre}, mais la racine ne peut pas avoir de parent"),
                Idioma::Aleman => format!("Stammknoten {root_id} deklariert übergeordnetes Element {padre}, aber der Stamm darf keines haben"),
                Idioma::Ruso => format!("корневой узел {root_id} указывает родителя {padre}, но корень не может иметь родителя"),
                Idioma::ChinoSimplificado => format!("根节点 {root_id} 声明了父节点 {padre}，但根节点不能有父节点"),
            },
            FalloEstructural::PadreNoReciproco { nodo, padre } => {
                let padre = padre.en(idioma);
                match idioma {
                    Idioma::Espanol => format!("el nodo {nodo} declara como padre a {padre}, pero ese padre no lo incluye en sus hijos"),
                    Idioma::Ingles => format!("node {nodo} declares parent {padre}, but that parent does not list it as a child"),
                    Idioma::Frances => format!("le nœud {nodo} déclare le parent {padre}, mais ce parent ne l'inclut pas dans ses enfants"),
                    Idioma::Aleman => format!("Knoten {nodo} deklariert {padre} als Elternknoten, aber dieser führt ihn nicht als Kind"),
                    Idioma::Ruso => format!("узел {nodo} объявляет родителем {padre}, но родитель не содержит его в списке детей"),
                    Idioma::ChinoSimplificado => format!("节点 {nodo} 声明父节点为 {padre}，但该父节点未将其列为子节点"),
                }
            }
            FalloEstructural::HijoNoReciproco { padre, hijo } => match idioma {
                Idioma::Espanol => format!("el padre {padre} declara como hijo a {hijo}, pero el hijo no apunta a él como su padre"),
                Idioma::Ingles => format!("parent {padre} declares child {hijo}, but child does not point to it as parent"),
                Idioma::Frances => format!("le parent {padre} déclare l'enfant {hijo}, mais l'enfant ne pointe pas vers lui comme parent"),
                Idioma::Aleman => format!("Elternknoten {padre} deklariert Kind {hijo}, aber das Kind verweist nicht auf ihn als Eltern"),
                Idioma::Ruso => format!("родитель {padre} объявляет ребёнком {hijo}, но дочерний узел не указывает на него как на родителя"),
                Idioma::ChinoSimplificado => format!("父节点 {padre} 声明子节点为 {hijo}，但子节点未将其指向为父节点"),
            },
            FalloEstructural::ConexionConOrigenInexistente { conexion, origen } => match idioma {
                Idioma::Espanol => format!("la conexión {conexion} declara como origen un nodo ({origen}) que no existe"),
                Idioma::Ingles => format!("connection {conexion} declares source node ({origen}) that does not exist"),
                Idioma::Frances => format!("la connexion {conexion} déclare un nœud source ({origen}) qui n'existe pas"),
                Idioma::Aleman => format!("Verbindung {conexion} deklariert einen Quellknoten ({origen}), der nicht existiert"),
                Idioma::Ruso => format!("соединение {conexion} указывает исходный узел ({origen}), который не существует"),
                Idioma::ChinoSimplificado => format!("连接 {conexion} 声明了不存在的源节点 ({origen})"),
            },
            FalloEstructural::ConexionConDestinoInexistente { conexion, destino } => match idioma {
                Idioma::Espanol => format!("la conexión {conexion} declara como destino un nodo ({destino}) que no existe"),
                Idioma::Ingles => format!("connection {conexion} declares target node ({destino}) that does not exist"),
                Idioma::Frances => format!("la connexion {conexion} déclare un nœud cible ({destino}) qui n'existe pas"),
                Idioma::Aleman => format!("Verbindung {conexion} deklariert einen Zielknoten ({destino}), der nicht existiert"),
                Idioma::Ruso => format!("соединение {conexion} указывает целевой узел ({destino}), который не существует"),
                Idioma::ChinoSimplificado => format!("连接 {conexion} 声明了不存在的目标节点 ({destino})"),
            },
            FalloEstructural::TextoDemasiadoLargo { nodo, campo, longitud, limite } => match idioma {
                Idioma::Espanol => format!("el campo «{campo}» en {nodo} tiene {longitud} caracteres y supera el límite de {limite}"),
                Idioma::Ingles => format!("field «{campo}» in {nodo} has {longitud} characters and exceeds limit of {limite}"),
                Idioma::Frances => format!("le champ «{campo}» dans {nodo} compte {longitud} caractères et dépasse la limite de {limite}"),
                Idioma::Aleman => format!("Feld «{campo}» in {nodo} hat {longitud} Zeichen und überschreitet das Limit von {limite}"),
                Idioma::Ruso => format!("поле «{campo}» в {nodo} содержит {longitud} символов и превышает лимит {limite}"),
                Idioma::ChinoSimplificado => format!("节点 {nodo} 中的字段 «{campo}» 包含 {longitud} 个字符，超过了 {limite} 的限制"),
            },
        }
    }
}

impl FalloJsonIa {
    /// Traduce la causa del fallo de interpretación JSON al idioma seleccionado.
    pub fn en(&self, idioma: Idioma) -> String {
        match self {
            FalloJsonIa::TextoVacio => match idioma {
                Idioma::Espanol => "el texto proporcionado está vacío".to_string(),
                Idioma::Ingles => "the provided text is empty".to_string(),
                Idioma::Frances => "le texte fourni est vide".to_string(),
                Idioma::Aleman => "der bereitgestellte Text ist leer".to_string(),
                Idioma::Ruso => "предоставленный текст пуст".to_string(),
                Idioma::ChinoSimplificado => "提供的文本为空".to_string(),
            },
            FalloJsonIa::FaltaNodoRaiz => match idioma {
                Idioma::Espanol => {
                    "el JSON no contiene el campo obligatorio «root_node»".to_string()
                }
                Idioma::Ingles => {
                    "the JSON does not contain the required «root_node» field".to_string()
                }
                Idioma::Frances => {
                    "le JSON ne contient pas le champ obligatoire «root_node»".to_string()
                }
                Idioma::Aleman => {
                    "das JSON enthält nicht das erforderliche Feld «root_node»".to_string()
                }
                Idioma::Ruso => "JSON не содержит обязательное поле «root_node»".to_string(),
                Idioma::ChinoSimplificado => "JSON 不包含必填的 «root_node» 字段".to_string(),
            },
            FalloJsonIa::Sintaxis(err) => match idioma {
                Idioma::Espanol => format!("error de sintaxis JSON ({err})"),
                Idioma::Ingles => format!("JSON syntax error ({err})"),
                Idioma::Frances => format!("erreur de syntaxe JSON ({err})"),
                Idioma::Aleman => format!("JSON-Syntaxfehler ({err})"),
                Idioma::Ruso => format!("ошибка синтаксиса JSON ({err})"),
                Idioma::ChinoSimplificado => format!("JSON 语法错误 ({err})"),
            },
        }
    }
}

impl FalloEsquemaMarkdown {
    /// Traduce la causa del fallo de interpretación del esquema Markdown al idioma seleccionado.
    pub fn en(&self, idioma: Idioma) -> &'static str {
        match self {
            FalloEsquemaMarkdown::TextoVacio => match idioma {
                Idioma::Espanol => "el texto proporcionado está vacío",
                Idioma::Ingles => "the provided text is empty",
                Idioma::Frances => "le texte fourni est vide",
                Idioma::Aleman => "der bereitgestellte Text ist leer",
                Idioma::Ruso => "предоставленный текст пуст",
                Idioma::ChinoSimplificado => "提供的文本为空",
            },
            FalloEsquemaMarkdown::SinLineasDeContenido => match idioma {
                Idioma::Espanol => "no hay líneas con contenido que procesar",
                Idioma::Ingles => "there are no content lines to process",
                Idioma::Frances => "il n'y a aucune ligne de contenu à traiter",
                Idioma::Aleman => "keine Inhaltszeilen zur Verarbeitung vorhanden",
                Idioma::Ruso => "нет строк с содержимым для обработки",
                Idioma::ChinoSimplificado => "没有可供处理的内容行",
            },
            FalloEsquemaMarkdown::SinTitulosNiVinetas => match idioma {
                Idioma::Espanol => {
                    "no se reconoció ningún título («# …») ni viñeta («- …») en el texto"
                }
                Idioma::Ingles => {
                    "no headings («# …») or bullet points («- …») were recognized in the text"
                }
                Idioma::Frances => {
                    "aucun titre («# …») ni puce («- …») n'a été reconnu dans le texte"
                }
                Idioma::Aleman => {
                    "weder Überschriften («# …») noch Aufzählungspunkte («- …») im Text erkannt"
                }
                Idioma::Ruso => {
                    "в тексте не распознаны заголовки («# …») или маркеры списка («- …»)"
                }
                Idioma::ChinoSimplificado => "文本中未识别出任何标题 («# …») 或列表项 («- …»)",
            },
            FalloEsquemaMarkdown::NoIntentadoPorJsonIncompleto => match idioma {
                Idioma::Espanol => "no se intentó porque el análisis JSON descartó la respuesta",
                Idioma::Ingles => "not attempted because JSON analysis rejected the response",
                Idioma::Frances => "non tenté car l'analyse JSON a rejeté la réponse",
                Idioma::Aleman => "nicht versucht, da die JSON-Analyse die Antwort verworfen hat",
                Idioma::Ruso => "не предпринималось, так как разбор JSON отклонил ответ",
                Idioma::ChinoSimplificado => "未尝试，因为 JSON 解析已拒绝该响应",
            },
        }
    }
}

impl CampoEntrada {
    /// Traduce el nombre del campo de entrada al idioma seleccionado.
    pub fn en(&self, idioma: Idioma) -> &'static str {
        match self {
            CampoEntrada::FuenteNativa => match idioma {
                Idioma::Espanol => "fuente nativa",
                Idioma::Ingles => "native source",
                Idioma::Frances => "source native",
                Idioma::Aleman => "native Quelle",
                Idioma::Ruso => "исходный файл инструкций",
                Idioma::ChinoSimplificado => "原生来源",
            },
            CampoEntrada::ConfiguracionAgentes => match idioma {
                Idioma::Espanol => "configuración de agentes",
                Idioma::Ingles => "agent configuration",
                Idioma::Frances => "configuration des agents",
                Idioma::Aleman => "Agentenkonfiguration",
                Idioma::Ruso => "конфигурация агентов",
                Idioma::ChinoSimplificado => "代理配置",
            },
            CampoEntrada::ContratoMmcelt => match idioma {
                Idioma::Espanol => "contrato MMCelt",
                Idioma::Ingles => "MMCelt contract",
                Idioma::Frances => "contrat MMCelt",
                Idioma::Aleman => "MMCelt-Vertrag",
                Idioma::Ruso => "контракт MMCelt",
                Idioma::ChinoSimplificado => "MMCelt 契约",
            },
            CampoEntrada::Encargo => match idioma {
                Idioma::Espanol => "encargo",
                Idioma::Ingles => "task assignment",
                Idioma::Frances => "mission",
                Idioma::Aleman => "Auftrag",
                Idioma::Ruso => "задание",
                Idioma::ChinoSimplificado => "任务要求",
            },
            CampoEntrada::Reglas => match idioma {
                Idioma::Espanol => "reglas del proyecto",
                Idioma::Ingles => "project rules",
                Idioma::Frances => "règles du projet",
                Idioma::Aleman => "Projektregeln",
                Idioma::Ruso => "правила проекта",
                Idioma::ChinoSimplificado => "项目规则",
            },
            CampoEntrada::Contexto => match idioma {
                Idioma::Espanol => "contexto del mapa",
                Idioma::Ingles => "map context",
                Idioma::Frances => "contexte de la carte",
                Idioma::Aleman => "Map-Kontext",
                Idioma::Ruso => "контекст карты",
                Idioma::ChinoSimplificado => "导图上下文",
            },
        }
    }
}

impl MotivoEntradaInvalida {
    /// Traduce el motivo de rechazo de entrada al idioma seleccionado.
    pub fn en(&self, idioma: Idioma) -> &'static str {
        match self {
            MotivoEntradaInvalida::NombreNoPermitido => match idioma {
                Idioma::Espanol => "el nombre no pertenece al catálogo permitido",
                Idioma::Ingles => "name does not belong to allowed catalog",
                Idioma::Frances => "le nom n'appartient pas au catalogue autorisé",
                Idioma::Aleman => "Name gehört nicht zum zulässigen Katalog",
                Idioma::Ruso => "имя не входит в каталог разрешённых",
                Idioma::ChinoSimplificado => "名称不属于允许的目录",
            },
            MotivoEntradaInvalida::VersionNoCompatible => match idioma {
                Idioma::Espanol => "usa una versión no compatible",
                Idioma::Ingles => "uses an unsupported version",
                Idioma::Frances => "utilise une version non prise en charge",
                Idioma::Aleman => "verwendet eine nicht unterstützte Version",
                Idioma::Ruso => "использует несовместимую версию",
                Idioma::ChinoSimplificado => "使用了不受支持的版本",
            },
            MotivoEntradaInvalida::FuenteNoReconocida => match idioma {
                Idioma::Espanol => "contiene una fuente no reconocida",
                Idioma::Ingles => "contains an unrecognized source",
                Idioma::Frances => "contient une source non reconnue",
                Idioma::Aleman => "enthält eine nicht erkannte Quelle",
                Idioma::Ruso => "содержит нераспознанный источник",
                Idioma::ChinoSimplificado => "包含无法识别的来源",
            },
            MotivoEntradaInvalida::HuellaNoCorresponde => match idioma {
                Idioma::Espanol => "la huella no corresponde al contenido",
                Idioma::Ingles => "checksum does not match content",
                Idioma::Frances => "l'empreinte ne correspond pas au contenu",
                Idioma::Aleman => "Prüfsumme stimmt nicht mit Inhalt überein",
                Idioma::Ruso => "контрольная сумма не соответствует содержимому",
                Idioma::ChinoSimplificado => "哈希指纹与内容不符",
            },
            MotivoEntradaInvalida::CaracteresDeControlInvisibles => match idioma {
                Idioma::Espanol => "contiene caracteres de control invisibles",
                Idioma::Ingles => "contains invisible control characters",
                Idioma::Frances => "contient des caractères de contrôle invisibles",
                Idioma::Aleman => "enthält unsichtbare Steuerzeichen",
                Idioma::Ruso => "содержит невидимые управляющие символы",
                Idioma::ChinoSimplificado => "包含不可见的控制字符",
            },
        }
    }
}

impl MotivoAgenteNoDisponible {
    /// Traduce el motivo por el que no se puede usar el agente al idioma seleccionado.
    pub fn en(&self, idioma: Idioma) -> String {
        match self {
            MotivoAgenteNoDisponible::SinConsolaNiMcp => match idioma {
                Idioma::Espanol => {
                    "el agente no tiene consola ni conexión MCP disponibles".to_string()
                }
                Idioma::Ingles => {
                    "the agent has no console or MCP connection available".to_string()
                }
                Idioma::Frances => {
                    "l'agent n'a ni console ni connexion MCP disponibles".to_string()
                }
                Idioma::Aleman => {
                    "der Agent hat weder eine Konsole noch eine MCP-Verbindung".to_string()
                }
                Idioma::Ruso => "у агента нет ни консоли, ни подключения MCP".to_string(),
                Idioma::ChinoSimplificado => "该代理没有可用的控制台或 MCP 连接".to_string(),
            },
            MotivoAgenteNoDisponible::ConsolaNoCompatible => match idioma {
                Idioma::Espanol => {
                    "el producto seleccionado no ofrece una consola compatible".to_string()
                }
                Idioma::Ingles => {
                    "the selected product does not offer a compatible console".to_string()
                }
                Idioma::Frances => {
                    "le produit sélectionné ne propose pas de console compatible".to_string()
                }
                Idioma::Aleman => {
                    "das gewählte Produkt bietet keine kompatible Konsole".to_string()
                }
                Idioma::Ruso => {
                    "выбранный продукт не предоставляет совместимую консоль".to_string()
                }
                Idioma::ChinoSimplificado => "所选产品不提供兼容的控制台".to_string(),
            },
            MotivoAgenteNoDisponible::SinConsola => match idioma {
                Idioma::Espanol => "el agente no tiene una consola disponible".to_string(),
                Idioma::Ingles => "the agent has no console available".to_string(),
                Idioma::Frances => "l'agent n'a pas de console disponible".to_string(),
                Idioma::Aleman => "der Agent hat keine verfügbare Konsole".to_string(),
                Idioma::Ruso => "у агента нет доступной консоли".to_string(),
                Idioma::ChinoSimplificado => "该代理没有可用的控制台".to_string(),
            },
            MotivoAgenteNoDisponible::ConsolaNoEsUnArchivo { ruta } => match idioma {
                Idioma::Espanol => {
                    format!("la ruta de la consola no es un archivo: {}", ruta.display())
                }
                Idioma::Ingles => format!("the console path is not a file: {}", ruta.display()),
                Idioma::Frances => format!(
                    "le chemin de la console n'est pas un fichier : {}",
                    ruta.display()
                ),
                Idioma::Aleman => format!("der Konsolenpfad ist keine Datei: {}", ruta.display()),
                Idioma::Ruso => format!("путь к консоли не является файлом: {}", ruta.display()),
                Idioma::ChinoSimplificado => format!("控制台路径不是文件：{}", ruta.display()),
            },
            MotivoAgenteNoDisponible::ConsolaCambiada { ruta } => match idioma {
                Idioma::Espanol => format!(
                    "la consola {} cambió después de mostrar la vista previa",
                    ruta.display()
                ),
                Idioma::Ingles => format!(
                    "the console {} changed after the preview was shown",
                    ruta.display()
                ),
                Idioma::Frances => format!(
                    "la console {} a changé après l'affichage de l'aperçu",
                    ruta.display()
                ),
                Idioma::Aleman => format!(
                    "die Konsole {} hat sich nach der Vorschau geändert",
                    ruta.display()
                ),
                Idioma::Ruso => format!(
                    "консоль {} изменилась после показа предпросмотра",
                    ruta.display()
                ),
                Idioma::ChinoSimplificado => {
                    format!("控制台 {} 在显示预览后发生了变化", ruta.display())
                }
            },
            MotivoAgenteNoDisponible::ConsolaAbiertaSinEspera => match idioma {
                Idioma::Espanol => "la consola del agente sigue abierta, pero el agente no está esperando encargos; termina o cierra esa consola y vuelve a enviar".to_string(),
                Idioma::Ingles => "the agent's console is still open, but the agent is not waiting for tasks; finish or close that console and send again".to_string(),
                Idioma::Frances => "la console de l'agent est toujours ouverte, mais l'agent n'attend pas de tâches ; terminez ou fermez cette console et renvoyez".to_string(),
                Idioma::Aleman => "die Konsole des Agenten ist noch geöffnet, aber der Agent wartet nicht auf Aufträge; beenden oder schließen Sie diese Konsole und senden Sie erneut".to_string(),
                Idioma::Ruso => "консоль агента всё ещё открыта, но агент не ждёт заданий; завершите или закройте эту консоль и отправьте снова".to_string(),
                Idioma::ChinoSimplificado => "代理的控制台仍然打开，但代理没有在等待任务；请完成或关闭该控制台后再发送".to_string(),
            },
            #[cfg(unix)]
            MotivoAgenteNoDisponible::SinTerminal => match idioma {
                Idioma::Espanol => "no hay ninguna terminal compatible instalada".to_string(),
                Idioma::Ingles => "no compatible terminal is installed".to_string(),
                Idioma::Frances => "aucun terminal compatible n'est installé".to_string(),
                Idioma::Aleman => "es ist kein kompatibles Terminal installiert".to_string(),
                Idioma::Ruso => "не установлен совместимый терминал".to_string(),
                Idioma::ChinoSimplificado => "未安装兼容的终端".to_string(),
            },
            #[cfg(unix)]
            MotivoAgenteNoDisponible::TerminalNoAdmitida { terminal } => match idioma {
                Idioma::Espanol => format!("la terminal {} no está admitida", terminal.display()),
                Idioma::Ingles => format!("the terminal {} is not supported", terminal.display()),
                Idioma::Frances => format!(
                    "le terminal {} n'est pas pris en charge",
                    terminal.display()
                ),
                Idioma::Aleman => {
                    format!("das Terminal {} wird nicht unterstützt", terminal.display())
                }
                Idioma::Ruso => format!("терминал {} не поддерживается", terminal.display()),
                Idioma::ChinoSimplificado => format!("不支持终端 {}", terminal.display()),
            },
        }
    }
}

impl MotivoSesionInvalida {
    /// Traduce el motivo por el que no se puede usar la sesión al idioma seleccionado.
    pub fn en(&self, idioma: Idioma) -> String {
        match self {
            MotivoSesionInvalida::ExpedienteAlterado => match idioma {
                Idioma::Espanol => {
                    "el expediente de la sesión no es el que preparó MMCelt".to_string()
                }
                Idioma::Ingles => "the session record is not the one MMCelt prepared".to_string(),
                Idioma::Frances => {
                    "le dossier de session n'est pas celui préparé par MMCelt".to_string()
                }
                Idioma::Aleman => {
                    "die Sitzungsakte ist nicht die von MMCelt vorbereitete".to_string()
                }
                Idioma::Ruso => "файл сеанса не тот, что подготовил MMCelt".to_string(),
                Idioma::ChinoSimplificado => "会话记录不是 MMCelt 准备的那份".to_string(),
            },
            MotivoSesionInvalida::NoEsUnMapa => match idioma {
                Idioma::Espanol => "no es un archivo de mapa".to_string(),
                Idioma::Ingles => "it is not a map file".to_string(),
                Idioma::Frances => "ce n'est pas un fichier de carte".to_string(),
                Idioma::Aleman => "es ist keine Map-Datei".to_string(),
                Idioma::Ruso => "это не файл карты".to_string(),
                Idioma::ChinoSimplificado => "不是导图文件".to_string(),
            },
        }
    }
}

impl ClaveError {
    /// Traduce la clave de error al idioma seleccionado.
    pub fn en(&self, idioma: Idioma) -> String {
        match self {
            ClaveError::Lectura { ruta, origen } => match idioma {
                Idioma::Espanol => format!("No se pudo leer «{}»: {origen}. Comprueba que el archivo existe y que tienes permiso para abrirlo.", ruta.display()),
                Idioma::Ingles => format!("Could not read «{}»: {origen}. Check that the file exists and you have permission to open it.", ruta.display()),
                Idioma::Frances => format!("Impossible de lire «{}» : {origen}. Vérifiez que le fichier existe et que vous avez la permission de l'ouvrir.", ruta.display()),
                Idioma::Aleman => format!("Konnte «{}» nicht lesen: {origen}. Prüfen Sie, ob die Datei existiert und Sie über die nötigen Leserechte verfügen.", ruta.display()),
                Idioma::Ruso => format!("Не удалось прочитать «{}»: {origen}. Убедитесь, что файл существует и у вас есть разрешение на его открытие.", ruta.display()),
                Idioma::ChinoSimplificado => format!("无法读取 «{}»：{origen}。请检查文件是否存在且您具有打开它的权限。", ruta.display()),
            },
            ClaveError::Escritura { ruta, origen } => match idioma {
                Idioma::Espanol => format!("No se pudo guardar en «{}»: {origen}. Comprueba que la carpeta existe y que tienes permiso de escritura.", ruta.display()),
                Idioma::Ingles => format!("Could not save to «{}»: {origen}. Check that the folder exists and you have write permission.", ruta.display()),
                Idioma::Frances => format!("Impossible d'enregistrer dans «{}» : {origen}. Vérifiez que le dossier existe et que vous avez la permission d'écriture.", ruta.display()),
                Idioma::Aleman => format!("Konnte nicht in «{}» speichern: {origen}. Prüfen Sie, ob der Ordner existiert und Sie über Schreibrechte verfügen.", ruta.display()),
                Idioma::Ruso => format!("Не удалось сохранить в «{}»: {origen}. Убедитесь, что папка существует и у вас есть права на запись.", ruta.display()),
                Idioma::ChinoSimplificado => format!("无法保存到 «{}»：{origen}。请检查文件夹是否存在且您具有写入权限。", ruta.display()),
            },
            ClaveError::Formato { operacion, origen } => {
                mensaje_de_formato(&operacion.en(idioma), origen, idioma)
            }
            ClaveError::EstructuraInvalida(fallo) => {
                let desc = fallo.en(idioma);
                match idioma {
                    Idioma::Espanol => format!("El mapa mental está dañado y no se puede abrir: {desc}. Se ha impedido su carga para no bloquear la aplicación."),
                    Idioma::Ingles => format!("The mind map is corrupted and cannot be opened: {desc}. Loading was aborted to prevent application lockup."),
                    Idioma::Frances => format!("La carte mentale est endommagée et ne peut pas être ouverte : {desc}. Son chargement a été bloqué pour ne pas figer l'application."),
                    Idioma::Aleman => format!("Die Mindmap ist beschädigt und kann nicht geöffnet werden: {desc}. Das Laden wurde verhindert, um ein Blockieren der Anwendung zu vermeiden."),
                    Idioma::Ruso => format!("Интеллект-карта повреждена и не может быть открыта: {desc}. Загрузка предотвращена во избежание сбоя приложения."),
                    Idioma::ChinoSimplificado => format!("思维导图已损坏且无法打开：{desc}。已阻止其加载以防止应用程序被锁定。"),
                }
            }
            ClaveError::ImportacionIa { error_json, error_esquema } => {
                let err_j = error_json.en(idioma);
                let err_e = error_esquema.en(idioma);
                match idioma {
                    Idioma::Espanol => format!("No se pudo interpretar la respuesta de la IA.\n· Como JSON: {err_j}\n· Como esquema Markdown: {err_e}\nPide al modelo que genere únicamente el bloque JSON del prompt maestro."),
                    Idioma::Ingles => format!("Could not interpret AI response.\n· As JSON: {err_j}\n· As Markdown outline: {err_e}\nAsk the model to generate only the JSON block from the master prompt."),
                    Idioma::Frances => format!("Impossible d'interpréter la réponse de l'IA.\n· En tant que JSON : {err_j}\n· En tant que plan Markdown : {err_e}\nDemandez au modèle de générer uniquement le bloc JSON du prompt maître."),
                    Idioma::Aleman => format!("Die Antwort der KI konnte nicht interpretiert werden.\n· Als JSON: {err_j}\n· Als Markdown-Gliederung: {err_e}\nBitten Sie das Modell, nur den JSON-Block aus dem Master-Prompt zu erzeugen."),
                    Idioma::Ruso => format!("Не удалось интерпретировать ответ ИИ.\n· Как JSON: {err_j}\n· Как разметку Markdown: {err_e}\nПопросите модель сгенерировать только блок JSON из главного промпта."),
                    Idioma::ChinoSimplificado => format!("无法解析 AI 的回复。\n· 作为 JSON：{err_j}\n· 作为 Markdown 大纲：{err_e}\n请让模型仅生成主提示词中的 JSON 代码块。"),
                }
            }
            ClaveError::CarpetaInvalida { ruta, motivo } => {
                let mot = motivo.en(idioma);
                match idioma {
                    Idioma::Espanol => format!("La carpeta «{}» no puede usarse como proyecto: {mot}. Elige una carpeta concreta con permiso de lectura y escritura.", ruta.display()),
                    Idioma::Ingles => format!("The folder «{}» cannot be used as a project: {mot}. Choose a specific folder with read and write permissions.", ruta.display()),
                    Idioma::Frances => format!("Le dossier «{}» ne peut pas être utilisé comme projet : {mot}. Choisissez un dossier spécifique avec autorisations de lecture et écriture.", ruta.display()),
                    Idioma::Aleman => format!("Der Ordner «{}» kann nicht als Projekt genutzt werden: {mot}. Wählen Sie einen konkreten Ordner mit Lese- und Schreibzugriff.", ruta.display()),
                    Idioma::Ruso => format!("Папка «{}» не может использоваться в качестве проекта: {mot}. Выберите определённую папку с правами чтения и записи.", ruta.display()),
                    Idioma::ChinoSimplificado => format!("文件夹 «{}» 无法用作项目：{mot}。请选择具有读写权限的具体文件夹。", ruta.display()),
                }
            }
            ClaveError::IdentidadProyectoDistinta => match idioma {
                Idioma::Espanol => "La entrega pertenece a otro proyecto y no se aplicará al mapa activo.".to_string(),
                Idioma::Ingles => "The delivery belongs to another project and will not be applied to the active map.".to_string(),
                Idioma::Frances => "La livraison appartient à un autre projet et ne sera pas appliquée à la carte active.".to_string(),
                Idioma::Aleman => "Die Lieferung gehört zu einem anderen Projekt und wird nicht auf die aktive Map angewendet.".to_string(),
                Idioma::Ruso => "Результат принадлежит другому проекту и не будет применён к активной карте.".to_string(),
                Idioma::ChinoSimplificado => "交付内容属于另一个项目，不会应用到当前活动导图中。".to_string(),
            },
            ClaveError::RutaFueraDelProyecto => match idioma {
                Idioma::Espanol => "La operación se ha detenido porque la ruta sale de la carpeta del proyecto.".to_string(),
                Idioma::Ingles => "Operation halted because the path leaves the project folder.".to_string(),
                Idioma::Frances => "L'opération s'est arrêtée car le chemin sort du dossier du projet.".to_string(),
                Idioma::Aleman => "Vorgang abgebrochen, da der Pfad den Projektordner verlässt.".to_string(),
                Idioma::Ruso => "Операция остановлена, так как путь выходит за пределы папки проекта.".to_string(),
                Idioma::ChinoSimplificado => "操作已中止，因为路径超出了项目文件夹的范围。".to_string(),
            },
            ClaveError::EntradaDemasiadoGrande { origen, limite } => {
                let mib = limite / (1024 * 1024);
                match idioma {
                    Idioma::Espanol => format!("No se puede abrir «{origen}» porque supera el límite de seguridad de {mib} MiB. Reduce su tamaño y vuelve a intentarlo."),
                    Idioma::Ingles => format!("Cannot open «{origen}» because it exceeds safety limit of {mib} MiB. Reduce size and try again."),
                    Idioma::Frances => format!("Impossible d'ouvrir «{origen}» car la taille dépasse la limite de sécurité de {mib} Mio. Réduisez sa taille et réessayez."),
                    Idioma::Aleman => format!("Kann «{origen}» nicht öffnen, da Sicherheitslimit von {mib} MiB überschritten ist. Größe verringern und erneut versuchen."),
                    Idioma::Ruso => format!("Невозможно открыть «{origen}», так как размер превышает безопасный предел в {mib} МиБ. Уменьшите размер и повторите попытку."),
                    Idioma::ChinoSimplificado => format!("无法打开 «{origen}»，因为超过了 {mib} MiB 的安全限制。请减小其大小并重试。"),
                }
            }
            ClaveError::EntradaInvalida { campo, motivo } => {
                let cmp = campo.en(idioma);
                let mot = motivo.en(idioma);
                match idioma {
                    Idioma::Espanol => format!("El campo «{cmp}» no puede utilizarse: {mot}. Corrígelo y vuelve a intentarlo."),
                    Idioma::Ingles => format!("Field «{cmp}» cannot be used: {mot}. Correct it and try again."),
                    Idioma::Frances => format!("Le champ «{cmp}» ne peut pas être utilisé : {mot}. Corrigez-le et réessayez."),
                    Idioma::Aleman => format!("Feld «{cmp}» kann nicht verwendet werden: {mot}. Korrigieren und erneut versuchen."),
                    Idioma::Ruso => format!("Поле «{cmp}» не может использоваться: {mot}. Исправьте его и повторите попытку."),
                    Idioma::ChinoSimplificado => format!("无法使用字段 «{cmp}»：{mot}。请更正后重试。"),
                }
            }
            ClaveError::ConfirmacionCaducada => match idioma {
                Idioma::Espanol => "La vista previa ha caducado porque cambió el mapa o alguna instrucción. Revísala de nuevo antes de iniciar el agente.".to_string(),
                Idioma::Ingles => "Preview expired because the map or instructions changed. Review again before launching the agent.".to_string(),
                Idioma::Frances => "L'aperçu a expiré car la carte ou une instruction a changé. Révisez à nouveau avant de lancer l'agent.".to_string(),
                Idioma::Aleman => "Vorschau abgelaufen, da Map oder Anweisungen geändert wurden. Vor dem Start des Agenten erneut prüfen.".to_string(),
                Idioma::Ruso => "Предпросмотр устарел из-за изменений в карте или инструкциях. Проверьте заново перед запуском агента.".to_string(),
                Idioma::ChinoSimplificado => "预览已过期，因为导图或指令已更改。在启动代理前请重新检查。".to_string(),
            },
            ClaveError::Vigilancia { ruta, origen } => match idioma {
                Idioma::Espanol => format!("No se pudo vigilar «{}»: {origen}. Comprueba que la carpeta exista y siga disponible.", ruta.display()),
                Idioma::Ingles => format!("Could not watch «{}»: {origen}. Check that the folder exists and remains accessible.", ruta.display()),
                Idioma::Frances => format!("Impossible de surveiller «{}» : {origen}. Vérifiez que le dossier existe et reste disponible.", ruta.display()),
                Idioma::Aleman => format!("Konnte «{}» nicht überwachen: {origen}. Prüfen Sie, ob der Ordner existiert und verfügbar bleibt.", ruta.display()),
                Idioma::Ruso => format!("Не удалось отслеживать «{}»: {origen}. Убедитесь, что папка существует и остаётся доступной.", ruta.display()),
                Idioma::ChinoSimplificado => format!("无法监视 «{}»：{origen}。请检查文件夹是否存在且可用。", ruta.display()),
            },
            ClaveError::AgenteNoDisponible(motivo) => {
                let mot = motivo.en(idioma);
                match idioma {
                    Idioma::Espanol => format!("No se puede iniciar el agente: {mot}."),
                    Idioma::Ingles => format!("Cannot start the agent: {mot}."),
                    Idioma::Frances => format!("Impossible de lancer l'agent : {mot}."),
                    Idioma::Aleman => format!("Der Agent kann nicht gestartet werden: {mot}."),
                    Idioma::Ruso => format!("Не удаётся запустить агента: {mot}."),
                    Idioma::ChinoSimplificado => format!("无法启动代理：{mot}。"),
                }
            }
            ClaveError::SesionInvalida { ruta, motivo } => {
                let mot = motivo.en(idioma);
                match idioma {
                    Idioma::Espanol => format!("No se puede usar la sesión «{}»: {mot}. Vuelve a preparar el envío.", ruta.display()),
                    Idioma::Ingles => format!("Cannot use the session «{}»: {mot}. Prepare the send again.", ruta.display()),
                    Idioma::Frances => format!("Impossible d'utiliser la session «{}» : {mot}. Préparez à nouveau l'envoi.", ruta.display()),
                    Idioma::Aleman => format!("Die Sitzung «{}» kann nicht verwendet werden: {mot}. Bereiten Sie das Senden erneut vor.", ruta.display()),
                    Idioma::Ruso => format!("Невозможно использовать сеанс «{}»: {mot}. Подготовьте отправку заново.", ruta.display()),
                    Idioma::ChinoSimplificado => format!("无法使用会话 «{}»：{mot}。请重新准备发送。", ruta.display()),
                }
            }
            ClaveError::ComprobacionDeVersion { detalle } => match idioma {
                Idioma::Espanol => format!("No se pudo comprobar si hay una versión nueva: {detalle}."),
                Idioma::Ingles => format!("Could not check for a new version: {detalle}."),
                Idioma::Frances => format!("Impossible de vérifier s'il existe une nouvelle version : {detalle}."),
                Idioma::Aleman => format!("Es konnte nicht geprüft werden, ob es eine neue Version gibt: {detalle}."),
                Idioma::Ruso => format!("Не удалось проверить наличие новой версии: {detalle}."),
                Idioma::ChinoSimplificado => format!("无法检查是否有新版本：{detalle}。"),
            },
            ClaveError::ConfianzaDeCodexEscritaAMano { carpeta } => match idioma {
                Idioma::Espanol => format!("La configuración de Codex ya dice si confía en la carpeta «{carpeta}», pero escrita a mano de una forma que MMCelt no cambia. MMCelt no ha modificado nada: si quieres que Codex confíe en la carpeta, cambia su trust_level a mano en el config.toml de Codex."),
                Idioma::Ingles => format!("The Codex configuration already says whether it trusts the folder «{carpeta}», but written by hand in a way MMCelt does not change. MMCelt has not modified anything: if you want Codex to trust the folder, change its trust_level by hand in the Codex config.toml."),
                Idioma::Frances => format!("La configuration de Codex indique déjà s'il fait confiance au dossier «{carpeta}», mais écrite à la main d'une façon que MMCelt ne modifie pas. MMCelt n'a rien modifié : si vous voulez que Codex fasse confiance au dossier, changez son trust_level à la main dans le config.toml de Codex."),
                Idioma::Aleman => format!("Die Konfiguration von Codex legt bereits fest, ob es dem Ordner «{carpeta}» vertraut, aber von Hand in einer Form geschrieben, die MMCelt nicht ändert. MMCelt hat nichts geändert: Wenn Codex dem Ordner vertrauen soll, ändern Sie dessen trust_level von Hand in der config.toml von Codex."),
                Idioma::Ruso => format!("В конфигурации Codex уже указано, доверяет ли он папке «{carpeta}», но это записано вручную в форме, которую MMCelt не изменяет. MMCelt ничего не изменил: если вы хотите, чтобы Codex доверял папке, измените её trust_level вручную в файле config.toml Codex."),
                Idioma::ChinoSimplificado => format!("Codex 的配置中已写明是否信任文件夹 «{carpeta}»，但它是以 MMCelt 不会修改的方式手动写入的。MMCelt 未做任何修改：如果希望 Codex 信任该文件夹，请在 Codex 的 config.toml 中手动修改它的 trust_level。"),
            },
        }
    }
}

/// Quita los dos puntos finales de un rótulo pensado para ir delante de un campo.
///
/// Los rótulos del inspector («Estado:», «Prioridad:») se reutilizan como título de submenú y
/// como categoría de un texto emergente, donde los dos puntos sobran o se ponen aparte. Se
/// quitan también los espacios que el francés pone antes de ellos y los dos puntos de ancho
/// completo «：» del chino, que la primera versión dejaba («状态：: …»).
///
/// # Parámetros
/// - `rotulo`: el rótulo tal cual sale de [`Texto::en`].
pub fn sin_dos_puntos(rotulo: &str) -> &str {
    rotulo.trim_end_matches(|c: char| c == ':' || c == '：' || c.is_whitespace())
}

// ============================================================================
// Textos que el servidor MCP dirige al agente de IA
// ============================================================================

/// Lo que el servidor MCP le dice al agente de IA, en el idioma de la persona.
///
/// El agente trabaja para una persona que ha elegido un idioma en MMCelt, y lo que el servidor
/// le cuenta —el saludo, las descripciones de las herramientas, los rechazos y los avisos— acaba
/// casi siempre delante de esa persona, citado por el agente. Si cada respuesta mezclara
/// idiomas, la persona recibiría la mitad de las explicaciones en una lengua que no ha elegido.
///
/// # Qué no se traduce
///
/// Dentro de cada traducción se conservan tal cual los nombres de las herramientas
/// (`mmcelt_read_mindmap`…), las claves JSON (`file_path`, `node_updates`…), los valores
/// canónicos de las enumeraciones (`EnProgreso`, `IdeaCentral`, `Dependencia`…), la variable
/// `MMCELT_WORKSPACE`, la carpeta `.mmcelt` y el valor `true`. Son contrato: el agente tiene que
/// poder copiarlos en su siguiente llamada.
///
/// # Marcadores
///
/// Los datos variables entran por marcadores con nombre (`{ruta}`, `{id}`…), idénticos en los
/// seis idiomas, y solo [`componer_para_el_agente`] los sustituye. Un marcador con nombre deja
/// que cada idioma coloque el dato donde su gramática lo pida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextoAgente {
    // --- Catálogo de herramientas (`tools/list`) ---
    /// Ayuda común al campo `file_path` de las herramientas que reciben una ruta. Es una sola
    /// porque una explicación de dónde puede escribir un agente no puede decir cosas distintas
    /// según la herramienta por la que se pregunte.
    CatalogoAyudaCampoRuta,
    /// Descripción de `mmcelt_workspace_info`.
    CatalogoInformacionDelEspacio,
    /// Descripción de `mmcelt_create_mindmap`.
    CatalogoCrearMapa,
    /// Campo `agent_name` de `mmcelt_create_mindmap`.
    CatalogoNombreDelAgenteQueCrea,
    /// Campo `work_finished`, igual en las dos herramientas que escriben un mapa.
    CatalogoTrabajoTerminado,
    /// Campo `title` de `mmcelt_create_mindmap`.
    CatalogoTituloDelProyecto,
    /// Campo `creator_vision`.
    CatalogoVisionDelCreador,
    /// Campo `project_goals`.
    CatalogoObjetivosDelProyecto,
    /// Campo `target_audience`.
    CatalogoPublicoObjetivo,
    /// Campo `mindmap_data`.
    CatalogoDatosDelMapa,
    /// Campo `mindmap_data.root_node`.
    CatalogoNodoRaiz,
    /// Campo `mindmap_data.cross_connections`.
    CatalogoConexionesAlCrear,
    /// Descripción de `mmcelt_read_mindmap`.
    CatalogoLeerMapa,
    /// Descripción de `mmcelt_get_human_feedback`.
    CatalogoCorreccionesHumanas,
    /// Descripción de `mmcelt_sync_ai_progress`.
    CatalogoSincronizar,
    /// Campo `agent_name` de `mmcelt_sync_ai_progress`.
    CatalogoNombreDelAgenteQueModifica,
    /// Campo `node_updates`.
    CatalogoActualizacionesDeNodos,
    /// Campo `node_updates[].id`.
    CatalogoIdDelNodo,
    /// Campo `node_updates[].title`.
    CatalogoTituloDelNodo,
    /// Campo `node_updates[].parent_id`.
    CatalogoIdDelPadre,
    /// Campo `node_updates[].parent_title`.
    CatalogoTituloDelPadre,
    /// Campo `node_updates[].status`: los valores canónicos del estado.
    CatalogoEstadoDelNodo,
    /// Campo `node_updates[].priority`: los valores canónicos de la prioridad.
    CatalogoPrioridadDelNodo,
    /// Campo `node_updates[].role`: los valores canónicos del rol.
    CatalogoRolDelNodo,
    /// Campo `node_updates[].tags`.
    CatalogoEtiquetasDelNodo,
    /// Campo `node_updates[].file_path`.
    CatalogoRutaDeCodigoDelNodo,
    /// Campo `node_updates[].new_title`: renombra el nodo señalado por `id`.
    CatalogoNuevoTituloDelNodo,
    /// Campo `node_updates[].remove_tags`.
    CatalogoEtiquetasQueQuitar,
    /// Campo `node_updates[].delete`.
    CatalogoBorrarElNodo,
    /// Campo `cross_connections` de `mmcelt_sync_ai_progress`.
    CatalogoConexionesAlSincronizar,
    /// Campo `cross_connections[].from_id`.
    CatalogoIdDeOrigen,
    /// Campo `cross_connections[].to_id`.
    CatalogoIdDeDestino,
    /// Campo `cross_connections[].from_title`.
    CatalogoTituloDeOrigen,
    /// Campo `cross_connections[].to_title`.
    CatalogoTituloDeDestino,
    /// Campo `cross_connections[].label`.
    CatalogoMotivoDeLaRelacion,
    /// Campo `cross_connections[].relation_type`: los valores canónicos de la relación.
    CatalogoTipoDeRelacion,
    /// Descripción de `mmcelt_export_ai_markdown`.
    CatalogoExportarMarkdown,

    // --- Saludo (`initialize`) ---
    /// Recorrido recomendado por las herramientas; se inserta en los dos saludos.
    SaludoRecorrido,
    /// Saludo con carpeta autorizada. Marcadores: `{carpeta}`, `{recorrido}`.
    SaludoConCarpeta,
    /// Saludo sin carpeta definida. Marcadores: `{variable}`, `{menu}`, `{opcion}`,
    /// `{recorrido}`; `{menu}` y `{opcion}` son los rótulos de la interfaz en el mismo idioma.
    SaludoSinCarpeta,

    // --- Llamada a una herramienta (`tools/call`) ---
    /// Falta el nombre de la herramienta.
    LlamadaSinNombre,
    /// `arguments` no es un objeto.
    ArgumentosNoSonUnObjeto,
    /// No se pudo convertir el resultado en texto. Marcador: `{error}`.
    RespuestaNoComponible,
    /// Los argumentos no se pudieron deserializar. Marcador: `{error}`, el detalle de serde.
    ArgumentosNoValidos,
    /// Herramienta que no existe. Marcador: `{nombre}`.
    HerramientaDesconocida,
    /// Una actualización de nodo sin `id` ni `title`. Marcador: `{numero}`, contado desde uno.
    ActualizacionSinIdentidad,
    /// El origen de una conexión sin identidad. Marcador: `{numero}`, contado desde uno.
    OrigenDeConexionSinIdentidad,
    /// El destino de una conexión sin identidad. Marcador: `{numero}`, contado desde uno.
    DestinoDeConexionSinIdentidad,
    /// Una actualización con `new_title` y sin `id`. Marcador: `{numero}`, contado desde uno.
    NuevoTituloSinId,
    /// Una actualización con `new_title` vacío. Marcador: `{numero}`, contado desde uno.
    NuevoTituloVacio,
    /// Una etiqueta que está a la vez en `tags` y en `remove_tags`. Marcadores: `{numero}`,
    /// contado desde uno, y `{etiqueta}`.
    EtiquetaParaAnadirYQuitar,
    /// Una actualización con `delete` y sin `id`. Marcador: `{numero}`, contado desde uno.
    BorradoSinId,
    /// Una actualización con `delete` y otros cambios. Marcador: `{numero}`, contado desde uno.
    BorradoConOtrosCampos,

    // --- Inventario y lectura ---
    /// Instrucciones que acompañan al inventario de `mmcelt_workspace_info`.
    InstruccionesDelInventario,
    /// Título que se muestra de un nodo que no lo tiene.
    SinTitulo,
    /// Un identificador que no es un UUID. Marcadores: `{campo}`, `{valor}`.
    IdentificadorNoValido,
    /// Un UUID que no está en el mapa. Marcador: `{id}`.
    IdentificadorInexistente,
    /// Un UUID cuyo nodo no lleva el título que lo acompaña. Marcadores: `{id}`,
    /// `{titulo_real}`, `{titulo}`.
    IdentificadorDeOtroTitulo,
    /// Un título que llevan varios nodos. Marcadores: `{titulo}`, `{cuantos}`, `{campo}`,
    /// `{candidatos}`.
    TituloAmbiguo,
    /// Nombre que se da al destino cuando la ruta no tiene nombre de archivo.
    ElDestino,
    /// El destino de un mapa nuevo es un archivo ajeno. Marcador: `{nombre}`.
    ArchivoAjenoNoEsUnMapa,
    /// El destino tiene nodos supervisados por la persona. Marcador: `{nodos}`.
    MapaConNodosSupervisados,
    /// El destino tiene nodos escritos por la persona. Marcador: `{nodos}`.
    MapaConNodosDeLaPersona,
    /// La ruta llegó vacía.
    RutaVacia,
    /// El título del proyecto llegó vacío.
    TituloDelProyectoVacio,
    /// Autor del mapa y modelo del recibo cuando el agente no dice su nombre. Es un dato que
    /// se guarda en el mapa, en el idioma de la persona que lo verá.
    AutorPorDefecto,
    /// Mapa creado. Marcadores: `{ruta}`, `{ruta_md}`.
    MapaCreado,
    /// Fallo al serializar el mapa. Marcador: `{error}`.
    NoSePudoSerializar,
    /// El archivo pedido no existe. Marcador: `{ruta}`.
    ArchivoNoEncontrado,
    /// Fallo al leer un documento. Marcador: `{error}`.
    NoSePudoLeer,
    /// Instrucciones que acompañan a las correcciones de la persona.
    InstruccionesDeLasCorrecciones,

    // --- Sincronización ---
    /// Valor de enumeración no reconocido en un nodo. Marcadores: `{campo}` (la clave JSON),
    /// `{valor}`, `{titulo}`.
    ValorNoReconocidoEnNodo,
    /// El mapa ya tiene el máximo de nodos. Marcador: `{maximo}`.
    MapaEnElMaximoDeNodos,
    /// Nombre que se da a un extremo de conexión que no se indicó.
    SinIndicar,
    /// Conexión con un extremo ausente. Marcadores: `{origen}`, `{destino}`.
    ConexionSinExtremo,
    /// Conexión de un nodo consigo mismo. Marcadores: `{origen}`, `{destino}`.
    ConexionConsigoMismo,
    /// Conexión con un extremo descartado. Marcadores: `{origen}`, `{destino}`.
    ConexionConExtremoDescartado,
    /// Valor de enumeración no reconocido en una conexión. Marcadores: `{campo}`, `{valor}`,
    /// `{origen}`, `{destino}`.
    ValorNoReconocidoEnConexion,
    /// Conexión que ya estaba en el mapa. Marcadores: `{origen}`, `{destino}`.
    ConexionDuplicada,
    /// Conexión que el modelo rechazó. Marcadores: `{origen}`, `{destino}`.
    ConexionRechazadaPorElMapa,
    /// Un nodo resuelto que desaparece antes de escribir. Marcador: `{id}`.
    NodoAusenteAlSincronizar,
    /// Primera frase del mensaje de sincronización. Marcador: `{actualizaciones}`.
    SincronizacionResumen,
    /// Frase añadida al mensaje si se crearon conexiones. Marcador: `{conexiones}`.
    ///
    /// Esta y las tres siguientes se encadenan detrás del resumen, así que llevan delante el
    /// espacio que separa frases en cada idioma; en chino no lo llevan.
    SincronizacionConexionesAnadidas,
    /// Frase añadida si hubo conexiones rechazadas. Marcador: `{lista}`.
    SincronizacionConexionesNoCreadas,
    /// Frase añadida si hubo padres que no existían. Marcador: `{lista}`.
    SincronizacionPadresNoEncontrados,
    /// Frase añadida si hubo valores no reconocidos. Marcador: `{lista}`.
    SincronizacionValoresNoReconocidos,
    /// Se pidió borrar la raíz del mapa. Marcador: `{titulo}`.
    BorradoDeLaRaiz,
    /// Se pidió borrar un nodo con hijos. Marcadores: `{titulo}`, `{hijos}`.
    BorradoDeNodoConHijos,
    /// Se pidió borrar un nodo que no es solo de la IA. Marcador: `{titulo}`.
    BorradoDeNodoAjeno,

    // --- Exportación ---
    /// El destino de la exportación es un Markdown ajeno. Marcador: `{nombre}`.
    MarkdownAjeno,
    /// Markdown exportado. Marcador: `{ruta}`.
    MarkdownExportado,

    // --- Sobre JSON-RPC ---
    /// Método que el servidor no ofrece. Marcador: `{metodo}`.
    MetodoNoSoportado,
    /// La respuesta no se pudo convertir a JSON.
    RespuestaNoConvertible,
    /// La petición supera el tope de tamaño. Marcador: `{limite}`.
    PeticionDemasiadoGrande,
    /// El `id` del sobre no es texto, número ni nulo.
    IdentificadorJsonRpcNoValido,
    /// El `jsonrpc` del sobre falta o no vale la versión. Marcador: `{version}`.
    VersionJsonRpcNoValida,
    /// El `method` del sobre falta o no es texto.
    MetodoJsonRpcNoValido,
    /// El texto es JSON pero no un objeto de petición. Marcador: `{error}`.
    PeticionNoEsUnObjeto,
    /// El texto no es JSON. Marcador: `{error}`.
    JsonMalFormado,

    // --- Seguridad de rutas ---
    /// No hay carpeta de trabajo definida. Marcadores: `{variable}`, `{menu}`, `{opcion}`.
    EspacioSinDefinir,
    /// La carpeta de trabajo no existe. Marcadores: `{carpeta}`, `{variable}`.
    EspacioInexistente,
    /// La carpeta de trabajo no se pudo resolver. Marcadores: `{carpeta}`, `{error}`.
    EspacioIrresoluble,
    /// La carpeta conserva la identidad de otro sitio.
    IdentidadDeOtroEmplazamiento,
    /// El mapa queda fuera del proyecto activo.
    MapaFueraDelProyecto,
    /// No se pudo serializar el recibo. Marcador: `{error}`.
    ReciboNoCreado,
    /// Ninguna carpeta de la ruta existe.
    RutaSinAntepasado,
    /// La ruta resuelta cae fuera del espacio.
    RutaFueraDelEspacio,
    /// La ruta entra en la carpeta `.mmcelt`.
    CarpetaDeControlReservada,
    /// Una escritura entra en la carpeta visible de la persona. Marcador: `{carpeta}`, el
    /// nombre tal como lo escribió el agente.
    CarpetaParaPersonasReservada,
    /// La ruta contiene `..`.
    RutaQueSubeDeCarpeta,
    /// Un nombre de la ruta lleva dos puntos.
    NombreConDosPuntos,
    /// Un nombre acaba en punto o espacio, o es solo puntos.
    NombreIngobernable,
    /// Extensión no admitida para el uso. Marcadores: `{extension}`, `{admitidas}`.
    ExtensionNoPermitida,
    /// Fallo al crear la copia de seguridad. Marcador: `{error}`.
    CopiaDeSeguridadNoCreada,
    /// Fallo al crear la carpeta destino. Marcador: `{error}`.
    CarpetaDestinoNoCreada,
    /// Fallo al escribir el archivo. Marcador: `{error}`.
    ArchivoNoEscrito,

    // --- Fuera del servidor MCP ---
    /// Instrucción maestra que la persona copia y pega en un modelo de IA para que le devuelva
    /// el mapa en el JSON que MMCelt importa. Se muestra en la ventana del prompt maestro.
    ///
    /// Las llaves del JSON de ejemplo van escritas como marcadores `{llave_abierta}` y
    /// `{llave_cerrada}`: una llave suelta abriría un falso marcador que encerraría los valores
    /// de ejemplo, y esos valores sí se traducen. Las claves JSON y los valores canónicos se
    /// conservan tal cual en los seis idiomas.
    PromptMaestro,
    /// Mensaje con el que se abre la consola de un agente para que lea su expediente de inicio.
    /// Marcador: `{referencia}`, la ruta relativa de las instrucciones completas del envío.
    OrdenDeInicioPorConsola,
    /// Título de un mapa que llega de una IA sin título. Queda como dato del mapa.
    TituloPorDefectoDeUnMapaDeIa,
    /// Autor de un mapa que llega de una IA sin autor. Queda como dato del mapa.
    AutorPorDefectoDeUnMapaDeIa,
    /// Título de un mapa importado de un esquema de títulos y viñetas. Queda como dato del mapa.
    TituloPorDefectoDeUnEsquemaImportado,
}

impl TextoAgente {
    /// Todos los textos, para que las pruebas recorran el catálogo entero en cada idioma.
    #[cfg(test)]
    pub const TODOS: [TextoAgente; 121] = [
        TextoAgente::CatalogoAyudaCampoRuta,
        TextoAgente::CatalogoInformacionDelEspacio,
        TextoAgente::CatalogoCrearMapa,
        TextoAgente::CatalogoNombreDelAgenteQueCrea,
        TextoAgente::CatalogoTrabajoTerminado,
        TextoAgente::CatalogoTituloDelProyecto,
        TextoAgente::CatalogoVisionDelCreador,
        TextoAgente::CatalogoObjetivosDelProyecto,
        TextoAgente::CatalogoPublicoObjetivo,
        TextoAgente::CatalogoDatosDelMapa,
        TextoAgente::CatalogoNodoRaiz,
        TextoAgente::CatalogoConexionesAlCrear,
        TextoAgente::CatalogoLeerMapa,
        TextoAgente::CatalogoCorreccionesHumanas,
        TextoAgente::CatalogoSincronizar,
        TextoAgente::CatalogoNombreDelAgenteQueModifica,
        TextoAgente::CatalogoActualizacionesDeNodos,
        TextoAgente::CatalogoIdDelNodo,
        TextoAgente::CatalogoTituloDelNodo,
        TextoAgente::CatalogoIdDelPadre,
        TextoAgente::CatalogoTituloDelPadre,
        TextoAgente::CatalogoEstadoDelNodo,
        TextoAgente::CatalogoPrioridadDelNodo,
        TextoAgente::CatalogoRolDelNodo,
        TextoAgente::CatalogoEtiquetasDelNodo,
        TextoAgente::CatalogoRutaDeCodigoDelNodo,
        TextoAgente::CatalogoNuevoTituloDelNodo,
        TextoAgente::CatalogoEtiquetasQueQuitar,
        TextoAgente::CatalogoBorrarElNodo,
        TextoAgente::CatalogoConexionesAlSincronizar,
        TextoAgente::CatalogoIdDeOrigen,
        TextoAgente::CatalogoIdDeDestino,
        TextoAgente::CatalogoTituloDeOrigen,
        TextoAgente::CatalogoTituloDeDestino,
        TextoAgente::CatalogoMotivoDeLaRelacion,
        TextoAgente::CatalogoTipoDeRelacion,
        TextoAgente::CatalogoExportarMarkdown,
        TextoAgente::SaludoRecorrido,
        TextoAgente::SaludoConCarpeta,
        TextoAgente::SaludoSinCarpeta,
        TextoAgente::LlamadaSinNombre,
        TextoAgente::ArgumentosNoSonUnObjeto,
        TextoAgente::RespuestaNoComponible,
        TextoAgente::ArgumentosNoValidos,
        TextoAgente::HerramientaDesconocida,
        TextoAgente::ActualizacionSinIdentidad,
        TextoAgente::OrigenDeConexionSinIdentidad,
        TextoAgente::DestinoDeConexionSinIdentidad,
        TextoAgente::NuevoTituloSinId,
        TextoAgente::NuevoTituloVacio,
        TextoAgente::EtiquetaParaAnadirYQuitar,
        TextoAgente::BorradoSinId,
        TextoAgente::BorradoConOtrosCampos,
        TextoAgente::InstruccionesDelInventario,
        TextoAgente::SinTitulo,
        TextoAgente::IdentificadorNoValido,
        TextoAgente::IdentificadorInexistente,
        TextoAgente::IdentificadorDeOtroTitulo,
        TextoAgente::TituloAmbiguo,
        TextoAgente::ElDestino,
        TextoAgente::ArchivoAjenoNoEsUnMapa,
        TextoAgente::MapaConNodosSupervisados,
        TextoAgente::MapaConNodosDeLaPersona,
        TextoAgente::RutaVacia,
        TextoAgente::TituloDelProyectoVacio,
        TextoAgente::AutorPorDefecto,
        TextoAgente::MapaCreado,
        TextoAgente::NoSePudoSerializar,
        TextoAgente::ArchivoNoEncontrado,
        TextoAgente::NoSePudoLeer,
        TextoAgente::InstruccionesDeLasCorrecciones,
        TextoAgente::ValorNoReconocidoEnNodo,
        TextoAgente::MapaEnElMaximoDeNodos,
        TextoAgente::SinIndicar,
        TextoAgente::ConexionSinExtremo,
        TextoAgente::ConexionConsigoMismo,
        TextoAgente::ConexionConExtremoDescartado,
        TextoAgente::ValorNoReconocidoEnConexion,
        TextoAgente::ConexionDuplicada,
        TextoAgente::ConexionRechazadaPorElMapa,
        TextoAgente::NodoAusenteAlSincronizar,
        TextoAgente::SincronizacionResumen,
        TextoAgente::SincronizacionConexionesAnadidas,
        TextoAgente::SincronizacionConexionesNoCreadas,
        TextoAgente::SincronizacionPadresNoEncontrados,
        TextoAgente::SincronizacionValoresNoReconocidos,
        TextoAgente::BorradoDeLaRaiz,
        TextoAgente::BorradoDeNodoConHijos,
        TextoAgente::BorradoDeNodoAjeno,
        TextoAgente::MarkdownAjeno,
        TextoAgente::MarkdownExportado,
        TextoAgente::MetodoNoSoportado,
        TextoAgente::RespuestaNoConvertible,
        TextoAgente::PeticionDemasiadoGrande,
        TextoAgente::IdentificadorJsonRpcNoValido,
        TextoAgente::VersionJsonRpcNoValida,
        TextoAgente::MetodoJsonRpcNoValido,
        TextoAgente::PeticionNoEsUnObjeto,
        TextoAgente::JsonMalFormado,
        TextoAgente::EspacioSinDefinir,
        TextoAgente::EspacioInexistente,
        TextoAgente::EspacioIrresoluble,
        TextoAgente::IdentidadDeOtroEmplazamiento,
        TextoAgente::MapaFueraDelProyecto,
        TextoAgente::ReciboNoCreado,
        TextoAgente::RutaSinAntepasado,
        TextoAgente::RutaFueraDelEspacio,
        TextoAgente::CarpetaDeControlReservada,
        TextoAgente::CarpetaParaPersonasReservada,
        TextoAgente::RutaQueSubeDeCarpeta,
        TextoAgente::NombreConDosPuntos,
        TextoAgente::NombreIngobernable,
        TextoAgente::ExtensionNoPermitida,
        TextoAgente::CopiaDeSeguridadNoCreada,
        TextoAgente::CarpetaDestinoNoCreada,
        TextoAgente::ArchivoNoEscrito,
        TextoAgente::PromptMaestro,
        TextoAgente::OrdenDeInicioPorConsola,
        TextoAgente::TituloPorDefectoDeUnMapaDeIa,
        TextoAgente::AutorPorDefectoDeUnMapaDeIa,
        TextoAgente::TituloPorDefectoDeUnEsquemaImportado,
    ];

    /// Devuelve la plantilla del texto en el idioma pedido, con sus marcadores sin sustituir.
    ///
    /// Para componer el texto final con sus datos se usa [`componer_para_el_agente`]. Cada
    /// idioma es un `match` exhaustivo: un texto nuevo no compila hasta tener los seis.
    pub fn en(self, idioma: Idioma) -> &'static str {
        match idioma {
            Idioma::Espanol => self.espanol(),
            Idioma::Ingles => self.ingles(),
            Idioma::Frances => self.frances(),
            Idioma::Aleman => self.aleman(),
            Idioma::Ruso => self.ruso(),
            Idioma::ChinoSimplificado => self.chino_simplificado(),
        }
    }

    /// Plantillas en castellano.
    fn espanol(self) -> &'static str {
        match self {
            TextoAgente::CatalogoAyudaCampoRuta => "Ruta del archivo, relativa al espacio de trabajo de MMCelt. No se admiten rutas que salgan de él.",
            TextoAgente::CatalogoInformacionDelEspacio => "Devuelve la carpeta de trabajo autorizada y la lista de mapas mentales (.mmcelt) que contiene. Llámala antes que ninguna otra: las rutas que devuelve son las que hay que reenviar tal cual en «file_path». No modifica nada.",
            TextoAgente::CatalogoCrearMapa => "Crea y guarda un nuevo mapa mental MMCelt (.mmcelt) y su archivo Markdown (.md) optimizado para IA.",
            TextoAgente::CatalogoNombreDelAgenteQueCrea => "Nombre del agente que devolverá el mapa, por ejemplo Claude Code, ChatGPT Codex o Gemini Antigravity.",
            TextoAgente::CatalogoTrabajoTerminado => "Ponlo a true solo en tu última entrega, cuando hayas terminado todo el trabajo. Mientras no llega, MMCelt mantiene el mapa bloqueado para que la persona no edite a la vez que tú.",
            TextoAgente::CatalogoTituloDelProyecto => "Título del proyecto",
            TextoAgente::CatalogoVisionDelCreador => "Qué busca plasmar el usuario y la visión del proyecto",
            TextoAgente::CatalogoObjetivosDelProyecto => "Objetivos y entregables deseados",
            TextoAgente::CatalogoPublicoObjetivo => "Público objetivo o contexto de aplicación",
            TextoAgente::CatalogoDatosDelMapa => "El mapa. Lleva «root_node» con la jerarquía y, si procede, «cross_connections».",
            TextoAgente::CatalogoNodoRaiz => "Nodo raíz. Cada nodo admite: title, notes, file_path (ruta del archivo de código), role, status, priority, tags y children. Los campos «review_status» y «correction_feedback» se descartan aquí: un mapa que crea un agente nace entero como trabajo de la IA, y las correcciones las escribe la persona en el programa.",
            TextoAgente::CatalogoConexionesAlCrear => "Relaciones entre ramas distintas, expresadas por título: from_title, to_title, label y relation_type (Dependencia, InspiradoPor, Bloquea, AlternativaA o Sinergia).",
            TextoAgente::CatalogoLeerMapa => "Lee un mapa mental de MMCelt (.mmcelt o .md) y devuelve su jerarquía, notas, dudas abiertas y conexiones. Cada nodo trae su «id»: es el UUID con el que «mmcelt_sync_ai_progress» señala un nodo sin ambigüedad cuando su título se repite. Cada conexión trae los dos idiomas a la vez —«from» y «to» con los UUID, y «from_title» y «to_title» con los títulos—, así que no hace falta cruzar tablas a mano para escribir después.",
            TextoAgente::CatalogoCorreccionesHumanas => "Obtiene las correcciones, directivas y decisiones tomadas por el usuario humano en el mapa mental para ajustar el rumbo del trabajo.",
            TextoAgente::CatalogoSincronizar => "Desarrolla un mapa mental que ya existe: actualiza nodos y añade los tuyos, con su rol, sus etiquetas y sus conexiones cruzadas. Es la herramienta para enriquecer el mapa de una persona sin sustituirlo; «mmcelt_create_mindmap» es solo para mapas nuevos. Los nodos se señalan por su UUID o por su título indistintamente: usa el UUID que devuelve «mmcelt_read_mindmap» siempre que puedas, porque los títulos se repiten y un título repetido rechaza la llamada en vez de elegir por su cuenta. Lo que añadas nace marcado como generado por la IA, no se mueve ningún nodo, solo se pueden borrar hojas tuyas que nadie haya tocado, y no se reabre ningún camino que el usuario haya descartado.",
            TextoAgente::CatalogoNombreDelAgenteQueModifica => "Nombre del agente que devuelve la modificación.",
            TextoAgente::CatalogoActualizacionesDeNodos => "Nodos a actualizar. Cada entrada señala su nodo con «id», con «title» o con los dos; hay que indicar al menos uno. Si el título no existe en el mapa, el nodo se crea colgando de «parent_id» o de «parent_title», o de la raíz si no se indica ninguno. Un título que corresponde a varios nodos rechaza la llamada entera sin escribir nada, y la respuesta enumera los candidatos con su UUID: repite entonces la llamada con «id». Para añadir solo conexiones, manda una lista vacía.",
            TextoAgente::CatalogoIdDelNodo => "UUID del nodo, tal como lo devuelve «mmcelt_read_mindmap». Es la forma inequívoca de señalarlo, y la única que sirve cuando hay títulos repetidos. Si no existe en el mapa, la llamada se rechaza: no se crea nada.",
            TextoAgente::CatalogoTituloDelNodo => "Título del nodo. Basta por sí solo mientras sea único en el mapa. Si acompaña a «id», tiene que ser el título de ese nodo: si no coincide, la llamada se rechaza. Si no hay ningún nodo con ese título, se crea uno nuevo.",
            TextoAgente::CatalogoIdDelPadre => "Solo si el nodo es nuevo: UUID del nodo del que colgará. Manda sobre «parent_title».",
            TextoAgente::CatalogoTituloDelPadre => "Solo si el nodo es nuevo: título del nodo del que colgará. Si no existe ninguno con ese título, el nodo cuelga de la raíz y se avisa en «parents_not_found»; si lo llevan varios, la llamada se rechaza.",
            TextoAgente::CatalogoEstadoDelNodo => "Idea, Investigando, EnProgreso, DudaBloqueo, Completado o Descartado.",
            TextoAgente::CatalogoPrioridadDelNodo => "Baja, Media, Alta o Critica.",
            TextoAgente::CatalogoRolDelNodo => "IdeaCentral, PilarEstrategico, Subtema, HipotesisDuda, AccionTarea o RecursoHerramienta. Un valor que no esté en la lista se rechaza con aviso: no se adivina.",
            TextoAgente::CatalogoEtiquetasDelNodo => "Etiquetas temáticas. Se suman a las que ya tenga el nodo; nunca sustituyen a las que puso el usuario.",
            TextoAgente::CatalogoRutaDeCodigoDelNodo => "Ruta del archivo de código al que corresponde el nodo, relativa a la raíz del proyecto.",
            TextoAgente::CatalogoNuevoTituloDelNodo => "Título nuevo para el nodo señalado por «id», que es obligatorio para renombrar; no puede estar vacío. «title», si lo mandas, sigue siendo el título actual y sirve para comprobar el UUID. Renombrar cuenta como un cambio de la IA: si la persona había aprobado el nodo, vuelve a quedar pendiente de su revisión.",
            TextoAgente::CatalogoEtiquetasQueQuitar => "Etiquetas que se quitan del nodo, sin distinguir mayúsculas de minúsculas. Las que no tenga se ignoran, y la etiqueta de origen «ia_progress» se conserva siempre. Una misma etiqueta no puede ir a la vez en «tags» y en «remove_tags». Quitar una etiqueta cuenta como un cambio de la IA, igual que añadirla.",
            TextoAgente::CatalogoBorrarElNodo => "Ponlo a true para borrar el nodo señalado por «id». Solo se admite sobre una hoja que creó la IA y que nadie ha tocado (revisión «GeneradoPorIA», sin hijos ni corrección de la persona), y sin ningún otro campo salvo «title». Se borran también sus conexiones cruzadas. En cualquier otro caso no borres: márcalo con «status» Descartado y la persona decidirá.",
            TextoAgente::CatalogoConexionesAlSincronizar => "Relaciones entre ramas distintas. Cada extremo se señala con su UUID —«from_id», «to_id»— o con su título —«from_title», «to_title»—, o con los dos, que entonces tienen que concordar. Se resuelven después de «node_updates», así que pueden apuntar a un nodo creado en esta misma llamada. Un extremo ambiguo, un UUID inexistente o un UUID que no case con su título rechazan la llamada entera sin escribir nada. Se descartan una a una, informando en «connections_not_created», las que nombren un título inexistente, unan un nodo consigo mismo, toquen un nodo descartado o repitan una relación que ya está.",
            TextoAgente::CatalogoIdDeOrigen => "UUID del nodo de origen, tal como lo devuelve «mmcelt_read_mindmap». Manda sobre «from_title».",
            TextoAgente::CatalogoIdDeDestino => "UUID del nodo de destino. Manda sobre «to_title».",
            TextoAgente::CatalogoTituloDeOrigen => "Título del nodo de origen. Basta por sí solo mientras sea único en el mapa.",
            TextoAgente::CatalogoTituloDeDestino => "Título del nodo de destino. Basta por sí solo mientras sea único en el mapa.",
            TextoAgente::CatalogoMotivoDeLaRelacion => "Por qué se relacionan.",
            TextoAgente::CatalogoTipoDeRelacion => "Dependencia, InspiradoPor, Bloquea, AlternativaA o Sinergia.",
            TextoAgente::CatalogoExportarMarkdown => "Convierte un archivo de mapa mental .mmcelt a un documento Markdown enriquecido para IA.",
            TextoAgente::SaludoRecorrido => "Recorrido habitual: «mmcelt_workspace_info» para saber qué mapas hay, «mmcelt_read_mindmap» para leer uno, «mmcelt_get_human_feedback» para conocer las correcciones de la persona —acátalas y no sigas ningún camino descartado— y «mmcelt_sync_ai_progress» para devolver tu avance al mismo archivo.",
            TextoAgente::SaludoConCarpeta => "MMCelt es un programa de mapas mentales con el que una persona dirige y supervisa tu trabajo.\n\nCarpeta de trabajo autorizada: {carpeta}\n\nSolo puedes leer y escribir dentro de esa carpeta. Las rutas que envíes en «file_path» son relativas a ella y no pueden contener «..». No inventes rutas: pide primero «mmcelt_workspace_info», que devuelve la carpeta autorizada y la lista de mapas «.mmcelt» accesibles, y reutiliza tal cual las rutas que te devuelva.\n\n{recorrido}",
            TextoAgente::SaludoSinCarpeta => "MMCelt es un programa de mapas mentales con el que una persona dirige y supervisa tu trabajo.\n\nAhora mismo **no hay carpeta de trabajo definida**, así que este servidor no puede leer ni escribir nada y rechazará cualquier operación con archivos. No supongas ninguna ruta. La carpeta se define en la variable de entorno {variable}, que MMCelt escribe en la configuración de este agente al conectarlo desde «{menu} → {opcion}»; dile a la persona que vuelva a conectar el agente desde ahí y que lo reinicie.\n\nCuando esté definida, «mmcelt_workspace_info» te dirá cuál es y qué mapas contiene. {recorrido}",
            TextoAgente::LlamadaSinNombre => "Falta «name» o no es texto",
            TextoAgente::ArgumentosNoSonUnObjeto => "«arguments» debe ser un objeto JSON",
            TextoAgente::RespuestaNoComponible => "No se pudo componer la respuesta: {error}",
            TextoAgente::ArgumentosNoValidos => "Argumentos no válidos: {error}",
            TextoAgente::HerramientaDesconocida => "Herramienta desconocida: {nombre}",
            TextoAgente::ActualizacionSinIdentidad => "La actualización número {numero} debe indicar un «id» o un «title» no vacío",
            TextoAgente::OrigenDeConexionSinIdentidad => "El origen de la conexión número {numero} debe indicar un identificador o un título no vacío",
            TextoAgente::DestinoDeConexionSinIdentidad => "El destino de la conexión número {numero} debe indicar un identificador o un título no vacío",
            TextoAgente::NuevoTituloSinId => "La actualización número {numero} trae «new_title» sin «id». Para renombrar un nodo hay que señalarlo por el UUID que devuelve «mmcelt_read_mindmap». No se ha escrito nada.",
            TextoAgente::NuevoTituloVacio => "La actualización número {numero} trae un «new_title» vacío: un nodo no puede quedarse sin título. No se ha escrito nada.",
            TextoAgente::EtiquetaParaAnadirYQuitar => "La actualización número {numero} pide a la vez añadir y quitar la etiqueta «{etiqueta}» (en «tags» y en «remove_tags»). Elige una de las dos cosas. No se ha escrito nada.",
            TextoAgente::BorradoSinId => "La actualización número {numero} pide «delete» sin «id». Para borrar un nodo hay que señalarlo por el UUID que devuelve «mmcelt_read_mindmap». No se ha escrito nada.",
            TextoAgente::BorradoConOtrosCampos => "La actualización número {numero} pide «delete» junto con otros cambios. Un borrado va solo: «id», «delete» y, si quieres comprobarlo, «title». No se ha escrito nada.",
            TextoAgente::InstruccionesDelInventario => "Estas rutas son relativas a «workspace» y se envían tal cual en «file_path». No compongas rutas absolutas ni salgas de la carpeta: cualquier ruta con «..» se rechaza.",
            TextoAgente::SinTitulo => "(sin título)",
            TextoAgente::IdentificadorNoValido => "«{campo}» no es un identificador válido: «{valor}». Los identificadores son los UUID que devuelve «mmcelt_read_mindmap» en cada nodo. No se ha escrito nada.",
            TextoAgente::IdentificadorInexistente => "No hay ningún nodo con el identificador {id} en este mapa. Vuelve a leerlo con «mmcelt_read_mindmap»: puede que el nodo ya no exista o que ese identificador sea de otro mapa. No se ha escrito nada.",
            TextoAgente::IdentificadorDeOtroTitulo => "El identificador {id} corresponde al nodo «{titulo_real}», no a «{titulo}». Si el mapa ha cambiado, vuelve a leerlo con «mmcelt_read_mindmap». No se ha escrito nada.",
            TextoAgente::TituloAmbiguo => "El título «{titulo}» corresponde a {cuantos} nodos de este mapa, así que no basta para señalar uno y no se elige por su cuenta. Repite la llamada indicando «{campo}» con el UUID del nodo que quieres. Candidatos: {candidatos}. No se ha escrito nada.",
            TextoAgente::ElDestino => "el destino",
            TextoAgente::ArchivoAjenoNoEsUnMapa => "«{nombre}» ya existe y no es un mapa mental de MMCelt. No se sobrescribe: si de verdad quieres escribir ahí, elige otro nombre o retira antes ese archivo.",
            TextoAgente::MapaConNodosSupervisados => "Ese archivo ya contiene un mapa con {nodos} nodos revisados por la persona (correcciones exigidas, descartes o aprobaciones). Crear uno nuevo encima los borraría todos. Usa «mmcelt_sync_ai_progress» para actualizar el mapa existente, o crea el nuevo en otra ruta.",
            TextoAgente::MapaConNodosDeLaPersona => "Ese archivo contiene un mapa con {nodos} nodos que no ha escrito la IA. Crear uno nuevo encima lo sustituiría entero. Usa «mmcelt_sync_ai_progress» para añadir tu trabajo al mapa existente, o crea el nuevo en otra ruta.",
            TextoAgente::RutaVacia => "La ruta del archivo no puede estar vacía.",
            TextoAgente::TituloDelProyectoVacio => "El título del proyecto no puede estar vacío.",
            TextoAgente::AutorPorDefecto => "Agente MCP",
            TextoAgente::MapaCreado => "Mapa mental creado en {ruta} y versión IA en {ruta_md}",
            TextoAgente::NoSePudoSerializar => "No se pudo serializar: {error}",
            TextoAgente::ArchivoNoEncontrado => "Archivo no encontrado: {ruta}",
            TextoAgente::NoSePudoLeer => "No se pudo leer: {error}",
            TextoAgente::InstruccionesDeLasCorrecciones => "Acata inmediatamente las corrections_required y no sigas ningún camino marcado como discarded. Lo que hay en discarded_by_ai_pending_review lo descartó la IA y la persona todavía puede revisarlo: no lo presentes como una decisión de la persona ni lo reabras por tu cuenta. Lo que hay en corrections_attended_pending_review ya está atendido y espera la revisión de la persona: no lo rehagas salvo que ella vuelva a pedirlo.",
            TextoAgente::ValorNoReconocidoEnNodo => "{campo} «{valor}» en «{titulo}»",
            TextoAgente::MapaEnElMaximoDeNodos => "El mapa ha alcanzado el máximo de {maximo} nodos.",
            TextoAgente::SinIndicar => "(sin indicar)",
            TextoAgente::ConexionSinExtremo => "«{origen}» → «{destino}»: falta un extremo o no existe en el mapa; indica su título o su UUID.",
            TextoAgente::ConexionConsigoMismo => "«{origen}» → «{destino}»: un nodo no se conecta consigo mismo.",
            TextoAgente::ConexionConExtremoDescartado => "«{origen}» → «{destino}»: uno de los extremos está descartado, y el agente no reabre un camino que descartó el usuario.",
            TextoAgente::ValorNoReconocidoEnConexion => "{campo} «{valor}» en «{origen}» → «{destino}»",
            TextoAgente::ConexionDuplicada => "«{origen}» → «{destino}»: esa relación ya estaba en el mapa, no se duplica.",
            TextoAgente::ConexionRechazadaPorElMapa => "«{origen}» → «{destino}»: el mapa la ha rechazado.",
            TextoAgente::NodoAusenteAlSincronizar => "El nodo {id} no está en el mapa que se iba a sincronizar. No se ha escrito nada.",
            TextoAgente::SincronizacionResumen => "Mapa mental sincronizado con {actualizaciones} actualizaciones. El usuario puede verlo en MMCelt.",
            TextoAgente::SincronizacionConexionesAnadidas => " Se han añadido {conexiones} conexiones cruzadas.",
            TextoAgente::SincronizacionConexionesNoCreadas => " Atención: estas conexiones cruzadas no se crearon: {lista}",
            TextoAgente::SincronizacionPadresNoEncontrados => " Atención: estos «parent_title» no existían en el mapa, así que sus nodos han quedado colgando de la raíz: {lista}.",
            TextoAgente::SincronizacionValoresNoReconocidos => " Atención: estos valores de enumeración no se reconocieron y se ignoraron o degradaron por omisión: {lista}.",
            TextoAgente::BorradoDeLaRaiz => "El nodo «{titulo}» es la raíz del mapa y no se puede borrar. No se ha escrito nada.",
            TextoAgente::BorradoDeNodoConHijos => "El nodo «{titulo}» tiene {hijos} nodos hijos y no se puede borrar. Borra antes sus hijos o, si ese camino ya no sirve, márcalo con «status» Descartado. No se ha escrito nada.",
            TextoAgente::BorradoDeNodoAjeno => "El nodo «{titulo}» no se puede borrar: solo se borran los nodos que creó la IA y que ninguna persona ha tocado. Si ese camino ya no sirve, márcalo con «status» Descartado; la persona lo verá y decidirá. No se ha escrito nada.",
            TextoAgente::MarkdownAjeno => "«{nombre}» ya existe y no lo escribió MMCelt. No se sobrescribe: elige otro nombre para el documento exportado.",
            TextoAgente::MarkdownExportado => "Markdown exportado a {ruta}",
            TextoAgente::MetodoNoSoportado => "Método no soportado: {metodo}",
            TextoAgente::RespuestaNoConvertible => "La respuesta no se pudo convertir a JSON",
            TextoAgente::PeticionDemasiadoGrande => "La petición supera el límite de seguridad de {limite} bytes",
            TextoAgente::IdentificadorJsonRpcNoValido => "El campo «id» solo admite texto, número o nulo",
            TextoAgente::VersionJsonRpcNoValida => "El campo «jsonrpc» debe estar y valer «{version}»",
            TextoAgente::MetodoJsonRpcNoValido => "El campo «method» debe estar y ser el nombre del método, en texto",
            TextoAgente::PeticionNoEsUnObjeto => "La petición no es un objeto JSON-RPC: {error}",
            TextoAgente::JsonMalFormado => "JSON mal formado: {error}",
            TextoAgente::EspacioSinDefinir => "El servidor no tiene definida la carpeta de trabajo ({variable}), así que no puede leer ni escribir nada. Vuelve a conectar el agente desde MMCelt, en «{menu} → {opcion}», para que quede escrita en su configuración.",
            TextoAgente::EspacioInexistente => "La carpeta de trabajo configurada («{carpeta}») no existe en el disco. Crea la carpeta o actualiza la variable de entorno {variable}.",
            TextoAgente::EspacioIrresoluble => "No se pudo resolver la carpeta de trabajo («{carpeta}»): {error}",
            TextoAgente::IdentidadDeOtroEmplazamiento => "La carpeta conserva la identidad de otro emplazamiento. Vuelve a conectarla desde MMCelt para confirmar el traslado.",
            TextoAgente::MapaFueraDelProyecto => "El mapa queda fuera del proyecto activo.",
            TextoAgente::ReciboNoCreado => "No se pudo crear el recibo: {error}",
            TextoAgente::RutaSinAntepasado => "No se puede comprobar dónde acabaría esa ruta: ninguna de sus carpetas existe. Crea la carpeta destino dentro del espacio de trabajo y vuelve a intentarlo.",
            TextoAgente::RutaFueraDelEspacio => "Ruta fuera del espacio de trabajo permitido. Solo se permite operar dentro de la carpeta asignada al agente.",
            TextoAgente::CarpetaDeControlReservada => "La carpeta «.mmcelt» está reservada para los datos de control de MMCelt y no se puede modificar desde una herramienta MCP.",
            TextoAgente::CarpetaParaPersonasReservada => "La carpeta «{carpeta}» es la carpeta de trabajo de la persona, con su historial de encargos, los envíos y las copias de seguridad, y no se puede modificar desde una herramienta MCP. Escribe los mapas y sus documentos fuera de ella.",
            TextoAgente::RutaQueSubeDeCarpeta => "La ruta no puede contener «..». Indica la ruta dentro del espacio de trabajo.",
            TextoAgente::NombreConDosPuntos => "El nombre de un archivo o de una carpeta no puede llevar dos puntos. En Windows eso no nombra un archivo, sino un flujo de datos oculto dentro de otro.",
            TextoAgente::NombreIngobernable => "El nombre de un archivo o carpeta no puede terminar en punto ni en espacio, ni estar compuesto únicamente de puntos. En Windows estos nombres no se pueden gestionar ni borrar con las herramientas habituales del sistema.",
            TextoAgente::ExtensionNoPermitida => "Extensión no permitida para esta operación: «{extension}». Solo se admiten: {admitidas}.",
            TextoAgente::CopiaDeSeguridadNoCreada => "No se pudo crear la copia de seguridad: {error}",
            TextoAgente::CarpetaDestinoNoCreada => "No se pudo crear la carpeta destino: {error}",
            TextoAgente::ArchivoNoEscrito => "No se pudo escribir el archivo: {error}",
            TextoAgente::PromptMaestro => r#"### 🤖 INSTRUCCIÓN / PROMPT MAESTRO PARA CONVERTIR CUALQUIER PROYECTO EN UN MAPA MENTAL MMCELT

Copia y pega este mensaje en cualquier modelo de Inteligencia Artificial (ChatGPT, Claude, Gemini, DeepSeek, etc.) junto con la información de tu proyecto o conversación:

---
"Actúa como un Arquitecto de Información y Estratega de Proyectos. Necesito que analices el proyecto/documento/conversación que te proporcionaré a continuación y lo conviertas en un Mapa Mental estructurado y compatible con la aplicación MMCelt.

Cuando el proyecto tenga código, añade a cada nodo el campo `file_path` con la ruta del archivo o la carpeta que le corresponde. Es lo que permite luego seguir el mapa hasta el código real.

Genera ÚNICAMENTE un bloque de código JSON con la siguiente estructura exacta:

```json
{llave_abierta}
  "title": "Nombre del Proyecto",
  "creator_vision": "Explicación detallada de lo que se busca plasmar y la visión estratégica",
  "project_goals": "Objetivos concretos, hitos y resultados esperados",
  "target_audience_or_context": "Público objetivo, usuarios o entorno de aplicación",
  "root_node": {llave_abierta}
    "title": "Idea Central",
    "notes": "Descripción conceptual central",
    "children": [
      {llave_abierta}
        "title": "Pilar 1: Arquitectura Técnica",
        "notes": "Detalles del pilar técnico...",
        "file_path": "src/backend/",
        "role": "PilarEstrategico",
        "status": "EnProgreso",
        "priority": "Alta",
        "tags": ["backend", "rust"],
        "children": [
          {llave_abierta}
            "title": "¿Qué base de datos usar?",
            "notes": "Evaluar SQLite vs PostgreSQL según carga esperada",
            "role": "HipotesisDuda",
            "status": "DudaBloqueo",
            "priority": "Critica",
            "tags": ["database", "duda"]
          {llave_cerrada}
        ]
      {llave_cerrada},
      {llave_abierta}
        "title": "Pilar 2: Modelo de Negocio",
        "notes": "Estrategia de monetización y distribución",
        "role": "PilarEstrategico",
        "status": "Idea",
        "priority": "Media",
        "tags": ["negocio"]
      {llave_cerrada}
    ]
  {llave_cerrada},
  "cross_connections": [
    {llave_abierta}
      "from_title": "¿Qué base de datos usar?",
      "to_title": "Pilar 2: Modelo de Negocio",
      "label": "Costes de hosting afectan al precio",
      "relation_type": "Dependencia"
    {llave_cerrada}
  ]
{llave_cerrada}
```

Valores válidos para los campos:
- `role`: "IdeaCentral", "PilarEstrategico", "Subtema", "HipotesisDuda", "AccionTarea", "RecursoHerramienta"
- `status`: "Idea", "Investigando", "EnProgreso", "DudaBloqueo", "Completado", "Descartado"
- `priority`: "Baja", "Media", "Alta", "Critica"
- `relation_type`: "Dependencia", "InspiradoPor", "Bloquea", "AlternativaA", "Sinergia"

Aquí tienes la información de mi proyecto para convertir:
[PEGA AQUÍ TU TEXTO, CÓDIGO O DESCRIPCIÓN DEL PROYECTO]"
---"#,
            TextoAgente::OrdenDeInicioPorConsola => "Lee y sigue el expediente de inicio `{referencia}`. Usa MCP para devolver avances al mapa.",
            TextoAgente::TituloPorDefectoDeUnMapaDeIa => "Proyecto IA",
            TextoAgente::AutorPorDefectoDeUnMapaDeIa => "IA Copilot",
            TextoAgente::TituloPorDefectoDeUnEsquemaImportado => "Mapa Mental Importado",
        }
    }

    /// Plantillas en inglés.
    fn ingles(self) -> &'static str {
        match self {
            TextoAgente::CatalogoAyudaCampoRuta => "File path, relative to the MMCelt workspace. Paths that leave it are not accepted.",
            TextoAgente::CatalogoInformacionDelEspacio => "Returns the authorized working folder and the list of mind maps (.mmcelt) it contains. Call it before any other: the paths it returns are the ones to send back unchanged in «file_path». It does not modify anything.",
            TextoAgente::CatalogoCrearMapa => "Creates and saves a new MMCelt mind map (.mmcelt) and its AI-optimized Markdown file (.md).",
            TextoAgente::CatalogoNombreDelAgenteQueCrea => "Name of the agent that will return the map, for example Claude Code, ChatGPT Codex or Gemini Antigravity.",
            TextoAgente::CatalogoTrabajoTerminado => "Set it to true only in your last delivery, when you have finished all the work. Until it arrives, MMCelt keeps the map locked so that the person does not edit it at the same time as you.",
            TextoAgente::CatalogoTituloDelProyecto => "Project title",
            TextoAgente::CatalogoVisionDelCreador => "What the user wants to capture and the vision of the project",
            TextoAgente::CatalogoObjetivosDelProyecto => "Desired goals and deliverables",
            TextoAgente::CatalogoPublicoObjetivo => "Target audience or context of use",
            TextoAgente::CatalogoDatosDelMapa => "The map. It carries «root_node» with the hierarchy and, where appropriate, «cross_connections».",
            TextoAgente::CatalogoNodoRaiz => "Root node. Each node accepts: title, notes, file_path (path of the code file), role, status, priority, tags and children. The fields «review_status» and «correction_feedback» are discarded here: a map created by an agent is born entirely as AI work, and corrections are written by the person in the program.",
            TextoAgente::CatalogoConexionesAlCrear => "Relations between different branches, expressed by title: from_title, to_title, label and relation_type (Dependencia, InspiradoPor, Bloquea, AlternativaA or Sinergia).",
            TextoAgente::CatalogoLeerMapa => "Reads an MMCelt mind map (.mmcelt or .md) and returns its hierarchy, notes, open questions and connections. Each node carries its «id»: it is the UUID with which «mmcelt_sync_ai_progress» points to a node unambiguously when its title is repeated. Each connection carries both forms at once —«from» and «to» with the UUIDs, and «from_title» and «to_title» with the titles—, so there is no need to cross-reference tables by hand before writing.",
            TextoAgente::CatalogoCorreccionesHumanas => "Gets the corrections, directives and decisions made by the human user on the mind map, to adjust the course of the work.",
            TextoAgente::CatalogoSincronizar => "Develops a mind map that already exists: updates nodes and adds your own, with their role, tags and cross connections. It is the tool for enriching a person's map without replacing it; «mmcelt_create_mindmap» is only for new maps. Nodes are identified by their UUID or by their title interchangeably: use the UUID returned by «mmcelt_read_mindmap» whenever you can, because titles repeat and a repeated title rejects the call instead of choosing on its own. What you add is marked as generated by the AI, no node is moved, only your own leaves that nobody has touched can be deleted, and no path that the user has discarded is reopened.",
            TextoAgente::CatalogoNombreDelAgenteQueModifica => "Name of the agent returning the modification.",
            TextoAgente::CatalogoActualizacionesDeNodos => "Nodes to update. Each entry identifies its node with «id», with «title» or with both; at least one is required. If the title does not exist in the map, the node is created under «parent_id» or «parent_title», or under the root if neither is given. A title that matches several nodes rejects the whole call without writing anything, and the response lists the candidates with their UUID: then repeat the call with «id». To add only connections, send an empty list.",
            TextoAgente::CatalogoIdDelNodo => "UUID of the node, as returned by «mmcelt_read_mindmap». It is the unambiguous way to identify it, and the only one that works when titles are repeated. If it does not exist in the map, the call is rejected: nothing is created.",
            TextoAgente::CatalogoTituloDelNodo => "Title of the node. It is enough on its own as long as it is unique in the map. If it accompanies «id», it must be the title of that node: if it does not match, the call is rejected. If no node has that title, a new one is created.",
            TextoAgente::CatalogoIdDelPadre => "Only if the node is new: UUID of the node it will hang from. Takes precedence over «parent_title».",
            TextoAgente::CatalogoTituloDelPadre => "Only if the node is new: title of the node it will hang from. If no node has that title, the node hangs from the root and this is reported in «parents_not_found»; if several have it, the call is rejected.",
            TextoAgente::CatalogoEstadoDelNodo => "Idea, Investigando, EnProgreso, DudaBloqueo, Completado or Descartado.",
            TextoAgente::CatalogoPrioridadDelNodo => "Baja, Media, Alta or Critica.",
            TextoAgente::CatalogoRolDelNodo => "IdeaCentral, PilarEstrategico, Subtema, HipotesisDuda, AccionTarea or RecursoHerramienta. A value that is not in the list is rejected with a warning: it is not guessed.",
            TextoAgente::CatalogoEtiquetasDelNodo => "Thematic tags. They are added to the ones the node already has; they never replace the ones the user set.",
            TextoAgente::CatalogoRutaDeCodigoDelNodo => "Path of the code file the node corresponds to, relative to the project root.",
            TextoAgente::CatalogoNuevoTituloDelNodo => "New title for the node identified by «id», which is required to rename; it cannot be empty. «title», if you send it, is still the current title and is used to check the UUID. Renaming counts as an AI change: if the person had approved the node, it goes back to pending their review.",
            TextoAgente::CatalogoEtiquetasQueQuitar => "Tags to remove from the node, case-insensitively. Tags the node does not have are ignored, and the origin tag «ia_progress» is always kept. The same tag cannot be in both «tags» and «remove_tags». Removing a tag counts as an AI change, just like adding one.",
            TextoAgente::CatalogoBorrarElNodo => "Set it to true to delete the node identified by «id». It is only allowed on a leaf created by the AI that nobody has touched (review «GeneradoPorIA», no children and no correction from the person), and with no other field except «title». Its cross connections are deleted too. In any other case do not delete: mark it with «status» Descartado and the person will decide.",
            TextoAgente::CatalogoConexionesAlSincronizar => "Relations between different branches. Each end is identified by its UUID —«from_id», «to_id»— or by its title —«from_title», «to_title»—, or by both, which must then agree. They are resolved after «node_updates», so they can point to a node created in this same call. An ambiguous end, a non-existent UUID or a UUID that does not match its title rejects the whole call without writing anything. Those that name a non-existent title, join a node to itself, touch a discarded node or repeat a relation that already exists are discarded one by one and reported in «connections_not_created».",
            TextoAgente::CatalogoIdDeOrigen => "UUID of the source node, as returned by «mmcelt_read_mindmap». Takes precedence over «from_title».",
            TextoAgente::CatalogoIdDeDestino => "UUID of the target node. Takes precedence over «to_title».",
            TextoAgente::CatalogoTituloDeOrigen => "Title of the source node. It is enough on its own as long as it is unique in the map.",
            TextoAgente::CatalogoTituloDeDestino => "Title of the target node. It is enough on its own as long as it is unique in the map.",
            TextoAgente::CatalogoMotivoDeLaRelacion => "Why they are related.",
            TextoAgente::CatalogoTipoDeRelacion => "Dependencia, InspiradoPor, Bloquea, AlternativaA or Sinergia.",
            TextoAgente::CatalogoExportarMarkdown => "Converts a .mmcelt mind map file into an enriched Markdown document for AI.",
            TextoAgente::SaludoRecorrido => "Usual route: «mmcelt_workspace_info» to find out which maps there are, «mmcelt_read_mindmap» to read one, «mmcelt_get_human_feedback» to learn the person's corrections —abide by them and do not follow any discarded path— and «mmcelt_sync_ai_progress» to return your progress to the same file.",
            TextoAgente::SaludoConCarpeta => "MMCelt is a mind-mapping program with which a person directs and supervises your work.\n\nAuthorized working folder: {carpeta}\n\nYou can only read and write inside that folder. The paths you send in «file_path» are relative to it and cannot contain «..». Do not invent paths: first call «mmcelt_workspace_info», which returns the authorized folder and the list of accessible «.mmcelt» maps, and reuse the paths it returns exactly as they are.\n\n{recorrido}",
            TextoAgente::SaludoSinCarpeta => "MMCelt is a mind-mapping program with which a person directs and supervises your work.\n\nRight now **no working folder is defined**, so this server cannot read or write anything and will reject any file operation. Do not assume any path. The folder is defined in the environment variable {variable}, which MMCelt writes into this agent's configuration when connecting it from «{menu} → {opcion}»; tell the person to reconnect the agent from there and to restart it.\n\nOnce it is defined, «mmcelt_workspace_info» will tell you which folder it is and which maps it contains. {recorrido}",
            TextoAgente::LlamadaSinNombre => "«name» is missing or is not text",
            TextoAgente::ArgumentosNoSonUnObjeto => "«arguments» must be a JSON object",
            TextoAgente::RespuestaNoComponible => "The response could not be composed: {error}",
            TextoAgente::ArgumentosNoValidos => "Invalid arguments: {error}",
            TextoAgente::HerramientaDesconocida => "Unknown tool: {nombre}",
            TextoAgente::ActualizacionSinIdentidad => "Update number {numero} must give a non-empty «id» or «title»",
            TextoAgente::OrigenDeConexionSinIdentidad => "The source of connection number {numero} must give a non-empty identifier or title",
            TextoAgente::DestinoDeConexionSinIdentidad => "The target of connection number {numero} must give a non-empty identifier or title",
            TextoAgente::NuevoTituloSinId => "Update number {numero} has «new_title» without «id». To rename a node you must identify it by the UUID returned by «mmcelt_read_mindmap». Nothing has been written.",
            TextoAgente::NuevoTituloVacio => "Update number {numero} has an empty «new_title»: a node cannot be left without a title. Nothing has been written.",
            TextoAgente::EtiquetaParaAnadirYQuitar => "Update number {numero} asks to both add and remove the tag «{etiqueta}» (in «tags» and in «remove_tags»). Choose one of the two. Nothing has been written.",
            TextoAgente::BorradoSinId => "Update number {numero} asks for «delete» without «id». To delete a node you must identify it by the UUID returned by «mmcelt_read_mindmap». Nothing has been written.",
            TextoAgente::BorradoConOtrosCampos => "Update number {numero} asks for «delete» together with other changes. A deletion goes alone: «id», «delete» and, if you want to check it, «title». Nothing has been written.",
            TextoAgente::InstruccionesDelInventario => "These paths are relative to «workspace» and are sent unchanged in «file_path». Do not compose absolute paths or leave the folder: any path with «..» is rejected.",
            TextoAgente::SinTitulo => "(untitled)",
            TextoAgente::IdentificadorNoValido => "«{campo}» is not a valid identifier: «{valor}». Identifiers are the UUIDs that «mmcelt_read_mindmap» returns for each node. Nothing has been written.",
            TextoAgente::IdentificadorInexistente => "There is no node with the identifier {id} in this map. Read it again with «mmcelt_read_mindmap»: the node may no longer exist or that identifier may belong to another map. Nothing has been written.",
            TextoAgente::IdentificadorDeOtroTitulo => "The identifier {id} belongs to the node «{titulo_real}», not to «{titulo}». If the map has changed, read it again with «mmcelt_read_mindmap». Nothing has been written.",
            TextoAgente::TituloAmbiguo => "The title «{titulo}» matches {cuantos} nodes in this map, so it is not enough to identify one, and none is chosen on its own. Repeat the call giving «{campo}» with the UUID of the node you want. Candidates: {candidatos}. Nothing has been written.",
            TextoAgente::ElDestino => "the destination",
            TextoAgente::ArchivoAjenoNoEsUnMapa => "«{nombre}» already exists and is not an MMCelt mind map. It is not overwritten: if you really want to write there, choose another name or remove that file first.",
            TextoAgente::MapaConNodosSupervisados => "That file already contains a map with {nodos} nodes reviewed by the person (required corrections, discards or approvals). Creating a new one on top would erase them all. Use «mmcelt_sync_ai_progress» to update the existing map, or create the new one at another path.",
            TextoAgente::MapaConNodosDeLaPersona => "That file contains a map with {nodos} nodes that the AI did not write. Creating a new one on top would replace it entirely. Use «mmcelt_sync_ai_progress» to add your work to the existing map, or create the new one at another path.",
            TextoAgente::RutaVacia => "The file path cannot be empty.",
            TextoAgente::TituloDelProyectoVacio => "The project title cannot be empty.",
            TextoAgente::AutorPorDefecto => "MCP agent",
            TextoAgente::MapaCreado => "Mind map created at {ruta} and AI version at {ruta_md}",
            TextoAgente::NoSePudoSerializar => "Could not serialize: {error}",
            TextoAgente::ArchivoNoEncontrado => "File not found: {ruta}",
            TextoAgente::NoSePudoLeer => "Could not read: {error}",
            TextoAgente::InstruccionesDeLasCorrecciones => "Comply immediately with the corrections_required and do not follow any path marked as discarded. The items in discarded_by_ai_pending_review were discarded by the AI and the person may still review them: do not present them as the person's decision and do not reopen them on your own initiative. The items in corrections_attended_pending_review have already been addressed and await the person's review: do not redo them unless the person asks again.",
            TextoAgente::ValorNoReconocidoEnNodo => "{campo} «{valor}» in «{titulo}»",
            TextoAgente::MapaEnElMaximoDeNodos => "The map has reached the maximum of {maximo} nodes.",
            TextoAgente::SinIndicar => "(not given)",
            TextoAgente::ConexionSinExtremo => "«{origen}» → «{destino}»: an end is missing or does not exist in the map; give its title or its UUID.",
            TextoAgente::ConexionConsigoMismo => "«{origen}» → «{destino}»: a node is not connected to itself.",
            TextoAgente::ConexionConExtremoDescartado => "«{origen}» → «{destino}»: one of the ends is discarded, and the agent does not reopen a path the user discarded.",
            TextoAgente::ValorNoReconocidoEnConexion => "{campo} «{valor}» in «{origen}» → «{destino}»",
            TextoAgente::ConexionDuplicada => "«{origen}» → «{destino}»: that relation was already in the map; it is not duplicated.",
            TextoAgente::ConexionRechazadaPorElMapa => "«{origen}» → «{destino}»: the map rejected it.",
            TextoAgente::NodoAusenteAlSincronizar => "The node {id} is not in the map that was going to be synchronized. Nothing has been written.",
            TextoAgente::SincronizacionResumen => "Mind map synchronized with {actualizaciones} updates. The user can see it in MMCelt.",
            TextoAgente::SincronizacionConexionesAnadidas => " {conexiones} cross connections have been added.",
            TextoAgente::SincronizacionConexionesNoCreadas => " Warning: these cross connections were not created: {lista}",
            TextoAgente::SincronizacionPadresNoEncontrados => " Warning: these «parent_title» did not exist in the map, so their nodes have been left hanging from the root: {lista}.",
            TextoAgente::SincronizacionValoresNoReconocidos => " Warning: these enumeration values were not recognized and were ignored or fell back to the default: {lista}.",
            TextoAgente::BorradoDeLaRaiz => "The node «{titulo}» is the root of the map and cannot be deleted. Nothing has been written.",
            TextoAgente::BorradoDeNodoConHijos => "The node «{titulo}» has {hijos} child nodes and cannot be deleted. Delete its children first or, if that path is no longer useful, mark it with «status» Descartado. Nothing has been written.",
            TextoAgente::BorradoDeNodoAjeno => "The node «{titulo}» cannot be deleted: only nodes created by the AI that no person has touched can be deleted. If that path is no longer useful, mark it with «status» Descartado; the person will see it and decide. Nothing has been written.",
            TextoAgente::MarkdownAjeno => "«{nombre}» already exists and was not written by MMCelt. It is not overwritten: choose another name for the exported document.",
            TextoAgente::MarkdownExportado => "Markdown exported to {ruta}",
            TextoAgente::MetodoNoSoportado => "Method not supported: {metodo}",
            TextoAgente::RespuestaNoConvertible => "The response could not be converted to JSON",
            TextoAgente::PeticionDemasiadoGrande => "The request exceeds the security limit of {limite} bytes",
            TextoAgente::IdentificadorJsonRpcNoValido => "The «id» field only accepts text, a number or null",
            TextoAgente::VersionJsonRpcNoValida => "The «jsonrpc» field must be present and equal «{version}»",
            TextoAgente::MetodoJsonRpcNoValido => "The «method» field must be present and be the method name, as text",
            TextoAgente::PeticionNoEsUnObjeto => "The request is not a JSON-RPC object: {error}",
            TextoAgente::JsonMalFormado => "Malformed JSON: {error}",
            TextoAgente::EspacioSinDefinir => "The server has no working folder defined ({variable}), so it cannot read or write anything. Reconnect the agent from MMCelt, in «{menu} → {opcion}», so that it is written into its configuration.",
            TextoAgente::EspacioInexistente => "The configured working folder («{carpeta}») does not exist on disk. Create the folder or update the environment variable {variable}.",
            TextoAgente::EspacioIrresoluble => "The working folder («{carpeta}») could not be resolved: {error}",
            TextoAgente::IdentidadDeOtroEmplazamiento => "The folder keeps the identity of another location. Reconnect it from MMCelt to confirm the move.",
            TextoAgente::MapaFueraDelProyecto => "The map lies outside the active project.",
            TextoAgente::ReciboNoCreado => "The receipt could not be created: {error}",
            TextoAgente::RutaSinAntepasado => "It cannot be checked where that path would end up: none of its folders exists. Create the destination folder inside the workspace and try again.",
            TextoAgente::RutaFueraDelEspacio => "Path outside the permitted workspace. Operating is only allowed inside the folder assigned to the agent.",
            TextoAgente::CarpetaDeControlReservada => "The «.mmcelt» folder is reserved for MMCelt's control data and cannot be modified from an MCP tool.",
            TextoAgente::CarpetaParaPersonasReservada => "The «{carpeta}» folder is the person's work folder, with their task history, the sends and the backups, and cannot be modified from an MCP tool. Write maps and their documents outside it.",
            TextoAgente::RutaQueSubeDeCarpeta => "The path cannot contain «..». Give the path inside the workspace.",
            TextoAgente::NombreConDosPuntos => "The name of a file or folder cannot contain a colon. On Windows that does not name a file, but a data stream hidden inside another one.",
            TextoAgente::NombreIngobernable => "The name of a file or folder cannot end in a dot or a space, nor consist only of dots. On Windows these names cannot be managed or deleted with the usual system tools.",
            TextoAgente::ExtensionNoPermitida => "Extension not allowed for this operation: «{extension}». Only these are accepted: {admitidas}.",
            TextoAgente::CopiaDeSeguridadNoCreada => "The backup copy could not be created: {error}",
            TextoAgente::CarpetaDestinoNoCreada => "The destination folder could not be created: {error}",
            TextoAgente::ArchivoNoEscrito => "The file could not be written: {error}",
            TextoAgente::PromptMaestro => r#"### 🤖 MASTER INSTRUCTION / PROMPT TO TURN ANY PROJECT INTO AN MMCELT MIND MAP

Copy and paste this message into any Artificial Intelligence model (ChatGPT, Claude, Gemini, DeepSeek, etc.) together with the information about your project or conversation:

---
"Act as an Information Architect and Project Strategist. I need you to analyse the project/document/conversation I will give you below and turn it into a structured Mind Map compatible with the MMCelt application.

When the project has code, add to each node the `file_path` field with the path of the file or folder it corresponds to. This is what later lets the map be followed down to the actual code.

Generate ONLY a JSON code block with the following exact structure:

```json
{llave_abierta}
  "title": "Project Name",
  "creator_vision": "Detailed explanation of what is to be captured and of the strategic vision",
  "project_goals": "Concrete goals, milestones and expected results",
  "target_audience_or_context": "Target audience, users or application environment",
  "root_node": {llave_abierta}
    "title": "Central Idea",
    "notes": "Central conceptual description",
    "children": [
      {llave_abierta}
        "title": "Pillar 1: Technical Architecture",
        "notes": "Details of the technical pillar...",
        "file_path": "src/backend/",
        "role": "PilarEstrategico",
        "status": "EnProgreso",
        "priority": "Alta",
        "tags": ["backend", "rust"],
        "children": [
          {llave_abierta}
            "title": "Which database should we use?",
            "notes": "Evaluate SQLite vs PostgreSQL depending on the expected load",
            "role": "HipotesisDuda",
            "status": "DudaBloqueo",
            "priority": "Critica",
            "tags": ["database", "question"]
          {llave_cerrada}
        ]
      {llave_cerrada},
      {llave_abierta}
        "title": "Pillar 2: Business Model",
        "notes": "Monetisation and distribution strategy",
        "role": "PilarEstrategico",
        "status": "Idea",
        "priority": "Media",
        "tags": ["business"]
      {llave_cerrada}
    ]
  {llave_cerrada},
  "cross_connections": [
    {llave_abierta}
      "from_title": "Which database should we use?",
      "to_title": "Pillar 2: Business Model",
      "label": "Hosting costs affect the price",
      "relation_type": "Dependencia"
    {llave_cerrada}
  ]
{llave_cerrada}
```

Valid values for the fields:
- `role`: "IdeaCentral", "PilarEstrategico", "Subtema", "HipotesisDuda", "AccionTarea", "RecursoHerramienta"
- `status`: "Idea", "Investigando", "EnProgreso", "DudaBloqueo", "Completado", "Descartado"
- `priority`: "Baja", "Media", "Alta", "Critica"
- `relation_type`: "Dependencia", "InspiradoPor", "Bloquea", "AlternativaA", "Sinergia"

Here is the information about my project to convert:
[PASTE YOUR TEXT, CODE OR PROJECT DESCRIPTION HERE]"
---"#,
            TextoAgente::OrdenDeInicioPorConsola => "Read and follow the start file `{referencia}`. Use MCP to send your progress back to the map.",
            TextoAgente::TituloPorDefectoDeUnMapaDeIa => "AI project",
            TextoAgente::AutorPorDefectoDeUnMapaDeIa => "AI Copilot",
            TextoAgente::TituloPorDefectoDeUnEsquemaImportado => "Imported mind map",
        }
    }

    /// Plantillas en francés.
    fn frances(self) -> &'static str {
        match self {
            TextoAgente::CatalogoAyudaCampoRuta => "Chemin du fichier, relatif à l'espace de travail de MMCelt. Les chemins qui en sortent ne sont pas admis.",
            TextoAgente::CatalogoInformacionDelEspacio => "Renvoie le dossier de travail autorisé et la liste des cartes mentales (.mmcelt) qu'il contient. Appelle-la avant toute autre : les chemins qu'elle renvoie sont ceux qu'il faut renvoyer tels quels dans «file_path». Elle ne modifie rien.",
            TextoAgente::CatalogoCrearMapa => "Crée et enregistre une nouvelle carte mentale MMCelt (.mmcelt) et son fichier Markdown (.md) optimisé pour l'IA.",
            TextoAgente::CatalogoNombreDelAgenteQueCrea => "Nom de l'agent qui renverra la carte, par exemple Claude Code, ChatGPT Codex ou Gemini Antigravity.",
            TextoAgente::CatalogoTrabajoTerminado => "Mets-le à true uniquement dans ta dernière livraison, quand tu as terminé tout le travail. Tant qu'elle n'arrive pas, MMCelt garde la carte verrouillée pour que la personne ne la modifie pas en même temps que toi.",
            TextoAgente::CatalogoTituloDelProyecto => "Titre du projet",
            TextoAgente::CatalogoVisionDelCreador => "Ce que l'utilisateur cherche à exprimer et la vision du projet",
            TextoAgente::CatalogoObjetivosDelProyecto => "Objectifs et livrables souhaités",
            TextoAgente::CatalogoPublicoObjetivo => "Public cible ou contexte d'application",
            TextoAgente::CatalogoDatosDelMapa => "La carte. Elle contient «root_node» avec la hiérarchie et, le cas échéant, «cross_connections».",
            TextoAgente::CatalogoNodoRaiz => "Nœud racine. Chaque nœud admet : title, notes, file_path (chemin du fichier de code), role, status, priority, tags et children. Les champs «review_status» et «correction_feedback» sont ignorés ici : une carte créée par un agent naît entièrement comme travail de l'IA, et c'est la personne qui écrit les corrections dans le programme.",
            TextoAgente::CatalogoConexionesAlCrear => "Relations entre branches différentes, exprimées par titre : from_title, to_title, label et relation_type (Dependencia, InspiradoPor, Bloquea, AlternativaA ou Sinergia).",
            TextoAgente::CatalogoLeerMapa => "Lit une carte mentale MMCelt (.mmcelt ou .md) et renvoie sa hiérarchie, ses notes, ses doutes ouverts et ses connexions. Chaque nœud porte son «id» : c'est l'UUID avec lequel «mmcelt_sync_ai_progress» désigne un nœud sans ambiguïté quand son titre se répète. Chaque connexion porte les deux formes à la fois —«from» et «to» avec les UUID, et «from_title» et «to_title» avec les titres—, si bien qu'il n'est pas nécessaire de croiser des tableaux à la main avant d'écrire.",
            TextoAgente::CatalogoCorreccionesHumanas => "Obtient les corrections, directives et décisions prises par l'utilisateur humain dans la carte mentale pour ajuster le cap du travail.",
            TextoAgente::CatalogoSincronizar => "Développe une carte mentale qui existe déjà : met à jour des nœuds et ajoute les tiens, avec leur rôle, leurs étiquettes et leurs connexions croisées. C'est l'outil pour enrichir la carte d'une personne sans la remplacer ; «mmcelt_create_mindmap» ne sert qu'aux nouvelles cartes. Les nœuds se désignent indifféremment par leur UUID ou par leur titre : utilise l'UUID que renvoie «mmcelt_read_mindmap» chaque fois que tu le peux, car les titres se répètent et un titre répété fait rejeter l'appel au lieu de choisir de lui-même. Ce que tu ajoutes naît marqué comme généré par l'IA, aucun nœud n'est déplacé, seules tes propres feuilles que personne n'a touchées peuvent être supprimées, et aucun chemin que l'utilisateur a écarté n'est rouvert.",
            TextoAgente::CatalogoNombreDelAgenteQueModifica => "Nom de l'agent qui renvoie la modification.",
            TextoAgente::CatalogoActualizacionesDeNodos => "Nœuds à mettre à jour. Chaque entrée désigne son nœud par «id», par «title» ou par les deux ; il faut en indiquer au moins un. Si le titre n'existe pas dans la carte, le nœud est créé sous «parent_id» ou «parent_title», ou sous la racine si aucun n'est indiqué. Un titre qui correspond à plusieurs nœuds fait rejeter l'appel entier sans rien écrire, et la réponse énumère les candidats avec leur UUID : répète alors l'appel avec «id». Pour n'ajouter que des connexions, envoie une liste vide.",
            TextoAgente::CatalogoIdDelNodo => "UUID du nœud, tel que le renvoie «mmcelt_read_mindmap». C'est la façon univoque de le désigner, et la seule qui fonctionne quand des titres se répètent. S'il n'existe pas dans la carte, l'appel est rejeté : rien n'est créé.",
            TextoAgente::CatalogoTituloDelNodo => "Titre du nœud. Il suffit à lui seul tant qu'il est unique dans la carte. S'il accompagne «id», ce doit être le titre de ce nœud : s'il ne correspond pas, l'appel est rejeté. Si aucun nœud ne porte ce titre, un nouveau est créé.",
            TextoAgente::CatalogoIdDelPadre => "Seulement si le nœud est nouveau : UUID du nœud dont il dépendra. Prime sur «parent_title».",
            TextoAgente::CatalogoTituloDelPadre => "Seulement si le nœud est nouveau : titre du nœud dont il dépendra. Si aucun nœud ne porte ce titre, le nœud dépend de la racine et c'est signalé dans «parents_not_found» ; si plusieurs le portent, l'appel est rejeté.",
            TextoAgente::CatalogoEstadoDelNodo => "Idea, Investigando, EnProgreso, DudaBloqueo, Completado ou Descartado.",
            TextoAgente::CatalogoPrioridadDelNodo => "Baja, Media, Alta ou Critica.",
            TextoAgente::CatalogoRolDelNodo => "IdeaCentral, PilarEstrategico, Subtema, HipotesisDuda, AccionTarea ou RecursoHerramienta. Une valeur absente de la liste est rejetée avec un avertissement : elle n'est pas devinée.",
            TextoAgente::CatalogoEtiquetasDelNodo => "Étiquettes thématiques. Elles s'ajoutent à celles que le nœud a déjà ; elles ne remplacent jamais celles qu'a mises l'utilisateur.",
            TextoAgente::CatalogoRutaDeCodigoDelNodo => "Chemin du fichier de code auquel correspond le nœud, relatif à la racine du projet.",
            TextoAgente::CatalogoNuevoTituloDelNodo => "Nouveau titre du nœud désigné par «id», obligatoire pour renommer ; il ne peut pas être vide. «title», si tu l'envoies, reste le titre actuel et sert à vérifier l'UUID. Renommer compte comme une modification de l'IA : si la personne avait approuvé le nœud, il redevient en attente de sa révision.",
            TextoAgente::CatalogoEtiquetasQueQuitar => "Étiquettes à retirer du nœud, sans distinguer majuscules et minuscules. Celles qu'il n'a pas sont ignorées, et l'étiquette d'origine «ia_progress» est toujours conservée. Une même étiquette ne peut pas figurer à la fois dans «tags» et dans «remove_tags». Retirer une étiquette compte comme une modification de l'IA, tout comme en ajouter une.",
            TextoAgente::CatalogoBorrarElNodo => "Mets-le à true pour supprimer le nœud désigné par «id». N'est admis que sur une feuille créée par l'IA que personne n'a touchée (révision «GeneradoPorIA», sans enfants ni correction de la personne), et sans aucun autre champ que «title». Ses connexions croisées sont supprimées aussi. Dans tous les autres cas, ne supprime pas : marque-le avec «status» Descartado et la personne décidera.",
            TextoAgente::CatalogoConexionesAlSincronizar => "Relations entre branches différentes. Chaque extrémité se désigne par son UUID —«from_id», «to_id»— ou par son titre —«from_title», «to_title»—, ou par les deux, qui doivent alors concorder. Elles sont résolues après «node_updates» et peuvent donc viser un nœud créé dans ce même appel. Une extrémité ambiguë, un UUID inexistant ou un UUID qui ne correspond pas à son titre font rejeter l'appel entier sans rien écrire. Sont écartées une à une, avec un signalement dans «connections_not_created», celles qui nomment un titre inexistant, relient un nœud à lui-même, touchent un nœud écarté ou répètent une relation qui existe déjà.",
            TextoAgente::CatalogoIdDeOrigen => "UUID du nœud d'origine, tel que le renvoie «mmcelt_read_mindmap». Prime sur «from_title».",
            TextoAgente::CatalogoIdDeDestino => "UUID du nœud de destination. Prime sur «to_title».",
            TextoAgente::CatalogoTituloDeOrigen => "Titre du nœud d'origine. Il suffit à lui seul tant qu'il est unique dans la carte.",
            TextoAgente::CatalogoTituloDeDestino => "Titre du nœud de destination. Il suffit à lui seul tant qu'il est unique dans la carte.",
            TextoAgente::CatalogoMotivoDeLaRelacion => "Pourquoi ils sont liés.",
            TextoAgente::CatalogoTipoDeRelacion => "Dependencia, InspiradoPor, Bloquea, AlternativaA ou Sinergia.",
            TextoAgente::CatalogoExportarMarkdown => "Convertit un fichier de carte mentale .mmcelt en un document Markdown enrichi pour l'IA.",
            TextoAgente::SaludoRecorrido => "Parcours habituel : «mmcelt_workspace_info» pour savoir quelles cartes il y a, «mmcelt_read_mindmap» pour en lire une, «mmcelt_get_human_feedback» pour connaître les corrections de la personne —respecte-les et ne suis aucun chemin écarté— et «mmcelt_sync_ai_progress» pour renvoyer ton avancement dans le même fichier.",
            TextoAgente::SaludoConCarpeta => "MMCelt est un programme de cartes mentales avec lequel une personne dirige et supervise ton travail.\n\nDossier de travail autorisé : {carpeta}\n\nTu ne peux lire et écrire que dans ce dossier. Les chemins que tu envoies dans «file_path» sont relatifs à celui-ci et ne peuvent pas contenir «..». N'invente pas de chemins : demande d'abord «mmcelt_workspace_info», qui renvoie le dossier autorisé et la liste des cartes «.mmcelt» accessibles, et réutilise tels quels les chemins qu'il te renvoie.\n\n{recorrido}",
            TextoAgente::SaludoSinCarpeta => "MMCelt est un programme de cartes mentales avec lequel une personne dirige et supervise ton travail.\n\nPour l'instant, **aucun dossier de travail n'est défini**, donc ce serveur ne peut rien lire ni écrire et rejettera toute opération sur des fichiers. Ne suppose aucun chemin. Le dossier se définit dans la variable d'environnement {variable}, que MMCelt écrit dans la configuration de cet agent lorsqu'il le connecte depuis «{menu} → {opcion}» ; dis à la personne de reconnecter l'agent depuis là et de le redémarrer.\n\nUne fois le dossier défini, «mmcelt_workspace_info» te dira lequel c'est et quelles cartes il contient. {recorrido}",
            TextoAgente::LlamadaSinNombre => "«name» est absent ou n'est pas du texte",
            TextoAgente::ArgumentosNoSonUnObjeto => "«arguments» doit être un objet JSON",
            TextoAgente::RespuestaNoComponible => "Impossible de composer la réponse : {error}",
            TextoAgente::ArgumentosNoValidos => "Arguments non valides : {error}",
            TextoAgente::HerramientaDesconocida => "Outil inconnu : {nombre}",
            TextoAgente::ActualizacionSinIdentidad => "La mise à jour numéro {numero} doit indiquer un «id» ou un «title» non vide",
            TextoAgente::OrigenDeConexionSinIdentidad => "L'origine de la connexion numéro {numero} doit indiquer un identifiant ou un titre non vide",
            TextoAgente::DestinoDeConexionSinIdentidad => "La destination de la connexion numéro {numero} doit indiquer un identifiant ou un titre non vide",
            TextoAgente::NuevoTituloSinId => "La mise à jour numéro {numero} contient «new_title» sans «id». Pour renommer un nœud, il faut le désigner par l'UUID que renvoie «mmcelt_read_mindmap». Rien n'a été écrit.",
            TextoAgente::NuevoTituloVacio => "La mise à jour numéro {numero} contient un «new_title» vide : un nœud ne peut pas rester sans titre. Rien n'a été écrit.",
            TextoAgente::EtiquetaParaAnadirYQuitar => "La mise à jour numéro {numero} demande à la fois d'ajouter et de retirer l'étiquette «{etiqueta}» (dans «tags» et dans «remove_tags»). Choisis l'une des deux. Rien n'a été écrit.",
            TextoAgente::BorradoSinId => "La mise à jour numéro {numero} demande «delete» sans «id». Pour supprimer un nœud, il faut le désigner par l'UUID que renvoie «mmcelt_read_mindmap». Rien n'a été écrit.",
            TextoAgente::BorradoConOtrosCampos => "La mise à jour numéro {numero} demande «delete» avec d'autres modifications. Une suppression va seule : «id», «delete» et, si tu veux le vérifier, «title». Rien n'a été écrit.",
            TextoAgente::InstruccionesDelInventario => "Ces chemins sont relatifs à «workspace» et s'envoient tels quels dans «file_path». Ne compose pas de chemins absolus et ne sors pas du dossier : tout chemin contenant «..» est rejeté.",
            TextoAgente::SinTitulo => "(sans titre)",
            TextoAgente::IdentificadorNoValido => "«{campo}» n'est pas un identifiant valide : «{valor}». Les identifiants sont les UUID que renvoie «mmcelt_read_mindmap» pour chaque nœud. Rien n'a été écrit.",
            TextoAgente::IdentificadorInexistente => "Il n'y a aucun nœud avec l'identifiant {id} dans cette carte. Relis-la avec «mmcelt_read_mindmap» : le nœud n'existe peut-être plus, ou cet identifiant appartient à une autre carte. Rien n'a été écrit.",
            TextoAgente::IdentificadorDeOtroTitulo => "L'identifiant {id} correspond au nœud «{titulo_real}», pas à «{titulo}». Si la carte a changé, relis-la avec «mmcelt_read_mindmap». Rien n'a été écrit.",
            TextoAgente::TituloAmbiguo => "Le titre «{titulo}» correspond à {cuantos} nœuds de cette carte ; il ne suffit donc pas à en désigner un, et aucun n'est choisi d'office. Répète l'appel en indiquant «{campo}» avec l'UUID du nœud que tu veux. Candidats : {candidatos}. Rien n'a été écrit.",
            TextoAgente::ElDestino => "la destination",
            TextoAgente::ArchivoAjenoNoEsUnMapa => "«{nombre}» existe déjà et n'est pas une carte mentale MMCelt. Il n'est pas écrasé : si tu veux vraiment écrire là, choisis un autre nom ou retire d'abord ce fichier.",
            TextoAgente::MapaConNodosSupervisados => "Ce fichier contient déjà une carte avec {nodos} nœuds révisés par la personne (corrections exigées, rejets ou approbations). En créer une nouvelle par-dessus les effacerait tous. Utilise «mmcelt_sync_ai_progress» pour mettre à jour la carte existante, ou crée la nouvelle à un autre emplacement.",
            TextoAgente::MapaConNodosDeLaPersona => "Ce fichier contient une carte avec {nodos} nœuds que l'IA n'a pas écrits. En créer une nouvelle par-dessus la remplacerait entièrement. Utilise «mmcelt_sync_ai_progress» pour ajouter ton travail à la carte existante, ou crée la nouvelle à un autre emplacement.",
            TextoAgente::RutaVacia => "Le chemin du fichier ne peut pas être vide.",
            TextoAgente::TituloDelProyectoVacio => "Le titre du projet ne peut pas être vide.",
            TextoAgente::AutorPorDefecto => "Agent MCP",
            TextoAgente::MapaCreado => "Carte mentale créée dans {ruta} et version IA dans {ruta_md}",
            TextoAgente::NoSePudoSerializar => "Impossible de sérialiser : {error}",
            TextoAgente::ArchivoNoEncontrado => "Fichier introuvable : {ruta}",
            TextoAgente::NoSePudoLeer => "Impossible de lire : {error}",
            TextoAgente::InstruccionesDeLasCorrecciones => "Applique immédiatement les corrections_required et ne suis aucun chemin marqué comme discarded. Ce qui figure dans discarded_by_ai_pending_review a été écarté par l'IA et la personne peut encore le réviser : ne le présente pas comme une décision de la personne et ne le rouvre pas de ta propre initiative. Ce qui figure dans corrections_attended_pending_review a déjà été traité et attend la révision de la personne : ne le refais pas, sauf si elle le redemande.",
            TextoAgente::ValorNoReconocidoEnNodo => "{campo} «{valor}» dans «{titulo}»",
            TextoAgente::MapaEnElMaximoDeNodos => "La carte a atteint le maximum de {maximo} nœuds.",
            TextoAgente::SinIndicar => "(non indiqué)",
            TextoAgente::ConexionSinExtremo => "«{origen}» → «{destino}» : une extrémité manque ou n'existe pas dans la carte ; indique son titre ou son UUID.",
            TextoAgente::ConexionConsigoMismo => "«{origen}» → «{destino}» : un nœud ne se connecte pas à lui-même.",
            TextoAgente::ConexionConExtremoDescartado => "«{origen}» → «{destino}» : l'une des extrémités est écartée, et l'agent ne rouvre pas un chemin que l'utilisateur a écarté.",
            TextoAgente::ValorNoReconocidoEnConexion => "{campo} «{valor}» dans «{origen}» → «{destino}»",
            TextoAgente::ConexionDuplicada => "«{origen}» → «{destino}» : cette relation était déjà dans la carte ; elle n'est pas dupliquée.",
            TextoAgente::ConexionRechazadaPorElMapa => "«{origen}» → «{destino}» : la carte l'a rejetée.",
            TextoAgente::NodoAusenteAlSincronizar => "Le nœud {id} n'est pas dans la carte qui allait être synchronisée. Rien n'a été écrit.",
            TextoAgente::SincronizacionResumen => "Carte mentale synchronisée avec {actualizaciones} mises à jour. L'utilisateur peut la voir dans MMCelt.",
            TextoAgente::SincronizacionConexionesAnadidas => " {conexiones} connexions croisées ont été ajoutées.",
            TextoAgente::SincronizacionConexionesNoCreadas => " Attention : ces connexions croisées n'ont pas été créées : {lista}",
            TextoAgente::SincronizacionPadresNoEncontrados => " Attention : ces «parent_title» n'existaient pas dans la carte, leurs nœuds ont donc été rattachés à la racine : {lista}.",
            TextoAgente::SincronizacionValoresNoReconocidos => " Attention : ces valeurs d'énumération n'ont pas été reconnues et ont été ignorées ou ramenées à la valeur par défaut : {lista}.",
            TextoAgente::BorradoDeLaRaiz => "Le nœud «{titulo}» est la racine de la carte et ne peut pas être supprimé. Rien n'a été écrit.",
            TextoAgente::BorradoDeNodoConHijos => "Le nœud «{titulo}» a {hijos} nœuds enfants et ne peut pas être supprimé. Supprime d'abord ses enfants ou, si ce chemin ne sert plus, marque-le avec «status» Descartado. Rien n'a été écrit.",
            TextoAgente::BorradoDeNodoAjeno => "Le nœud «{titulo}» ne peut pas être supprimé : seuls les nœuds créés par l'IA qu'aucune personne n'a touchés peuvent l'être. Si ce chemin ne sert plus, marque-le avec «status» Descartado ; la personne le verra et décidera. Rien n'a été écrit.",
            TextoAgente::MarkdownAjeno => "«{nombre}» existe déjà et n'a pas été écrit par MMCelt. Il n'est pas écrasé : choisis un autre nom pour le document exporté.",
            TextoAgente::MarkdownExportado => "Markdown exporté vers {ruta}",
            TextoAgente::MetodoNoSoportado => "Méthode non prise en charge : {metodo}",
            TextoAgente::RespuestaNoConvertible => "La réponse n'a pas pu être convertie en JSON",
            TextoAgente::PeticionDemasiadoGrande => "La requête dépasse la limite de sécurité de {limite} octets",
            TextoAgente::IdentificadorJsonRpcNoValido => "Le champ «id» n'admet que du texte, un nombre ou null",
            TextoAgente::VersionJsonRpcNoValida => "Le champ «jsonrpc» doit être présent et valoir «{version}»",
            TextoAgente::MetodoJsonRpcNoValido => "Le champ «method» doit être présent et contenir le nom de la méthode, sous forme de texte",
            TextoAgente::PeticionNoEsUnObjeto => "La requête n'est pas un objet JSON-RPC : {error}",
            TextoAgente::JsonMalFormado => "JSON mal formé : {error}",
            TextoAgente::EspacioSinDefinir => "Le serveur n'a pas de dossier de travail défini ({variable}), il ne peut donc rien lire ni écrire. Reconnecte l'agent depuis MMCelt, dans «{menu} → {opcion}», pour qu'il soit inscrit dans sa configuration.",
            TextoAgente::EspacioInexistente => "Le dossier de travail configuré («{carpeta}») n'existe pas sur le disque. Crée le dossier ou mets à jour la variable d'environnement {variable}.",
            TextoAgente::EspacioIrresoluble => "Impossible de résoudre le dossier de travail («{carpeta}») : {error}",
            TextoAgente::IdentidadDeOtroEmplazamiento => "Le dossier conserve l'identité d'un autre emplacement. Reconnecte-le depuis MMCelt pour confirmer le déplacement.",
            TextoAgente::MapaFueraDelProyecto => "La carte se trouve hors du projet actif.",
            TextoAgente::ReciboNoCreado => "Impossible de créer le reçu : {error}",
            TextoAgente::RutaSinAntepasado => "Impossible de vérifier où aboutirait ce chemin : aucun de ses dossiers n'existe. Crée le dossier de destination dans l'espace de travail et réessaie.",
            TextoAgente::RutaFueraDelEspacio => "Chemin hors de l'espace de travail autorisé. Il n'est permis d'opérer que dans le dossier attribué à l'agent.",
            TextoAgente::CarpetaDeControlReservada => "Le dossier «.mmcelt» est réservé aux données de contrôle de MMCelt et ne peut pas être modifié depuis un outil MCP.",
            TextoAgente::CarpetaParaPersonasReservada => "Le dossier «{carpeta}» est le dossier de travail de la personne, avec son historique des tâches, les envois et les copies de sauvegarde, et ne peut pas être modifié depuis un outil MCP. Écris les cartes et leurs documents en dehors de ce dossier.",
            TextoAgente::RutaQueSubeDeCarpeta => "Le chemin ne peut pas contenir «..». Indique le chemin à l'intérieur de l'espace de travail.",
            TextoAgente::NombreConDosPuntos => "Le nom d'un fichier ou d'un dossier ne peut pas contenir de deux-points. Sous Windows, cela ne désigne pas un fichier, mais un flux de données caché dans un autre.",
            TextoAgente::NombreIngobernable => "Le nom d'un fichier ou d'un dossier ne peut pas se terminer par un point ni par une espace, ni être composé uniquement de points. Sous Windows, ces noms ne peuvent être ni gérés ni supprimés avec les outils habituels du système.",
            TextoAgente::ExtensionNoPermitida => "Extension non autorisée pour cette opération : «{extension}». Seules sont admises : {admitidas}.",
            TextoAgente::CopiaDeSeguridadNoCreada => "Impossible de créer la copie de sauvegarde : {error}",
            TextoAgente::CarpetaDestinoNoCreada => "Impossible de créer le dossier de destination : {error}",
            TextoAgente::ArchivoNoEscrito => "Impossible d'écrire le fichier : {error}",
            TextoAgente::PromptMaestro => r#"### 🤖 INSTRUCTION / PROMPT MAÎTRE POUR TRANSFORMER N’IMPORTE QUEL PROJET EN CARTE MENTALE MMCELT

Copiez et collez ce message dans n’importe quel modèle d’intelligence artificielle (ChatGPT, Claude, Gemini, DeepSeek, etc.) avec les informations de votre projet ou de votre conversation :

---
"Agis en tant qu’architecte de l’information et stratège de projets. J’ai besoin que tu analyses le projet/document/conversation que je vais te fournir ci-dessous et que tu le transformes en une carte mentale structurée et compatible avec l’application MMCelt.

Lorsque le projet contient du code, ajoute à chaque nœud le champ `file_path` avec le chemin du fichier ou du dossier qui lui correspond. C’est ce qui permet ensuite de suivre la carte jusqu’au code réel.

Génère UNIQUEMENT un bloc de code JSON avec la structure exacte suivante :

```json
{llave_abierta}
  "title": "Nom du projet",
  "creator_vision": "Explication détaillée de ce que l’on cherche à exprimer et de la vision stratégique",
  "project_goals": "Objectifs concrets, jalons et résultats attendus",
  "target_audience_or_context": "Public cible, utilisateurs ou environnement d’application",
  "root_node": {llave_abierta}
    "title": "Idée centrale",
    "notes": "Description conceptuelle centrale",
    "children": [
      {llave_abierta}
        "title": "Pilier 1 : Architecture technique",
        "notes": "Détails du pilier technique...",
        "file_path": "src/backend/",
        "role": "PilarEstrategico",
        "status": "EnProgreso",
        "priority": "Alta",
        "tags": ["backend", "rust"],
        "children": [
          {llave_abierta}
            "title": "Quelle base de données utiliser ?",
            "notes": "Évaluer SQLite ou PostgreSQL selon la charge prévue",
            "role": "HipotesisDuda",
            "status": "DudaBloqueo",
            "priority": "Critica",
            "tags": ["database", "doute"]
          {llave_cerrada}
        ]
      {llave_cerrada},
      {llave_abierta}
        "title": "Pilier 2 : Modèle économique",
        "notes": "Stratégie de monétisation et de distribution",
        "role": "PilarEstrategico",
        "status": "Idea",
        "priority": "Media",
        "tags": ["affaires"]
      {llave_cerrada}
    ]
  {llave_cerrada},
  "cross_connections": [
    {llave_abierta}
      "from_title": "Quelle base de données utiliser ?",
      "to_title": "Pilier 2 : Modèle économique",
      "label": "Les coûts d’hébergement influent sur le prix",
      "relation_type": "Dependencia"
    {llave_cerrada}
  ]
{llave_cerrada}
```

Valeurs valides pour les champs :
- `role`: "IdeaCentral", "PilarEstrategico", "Subtema", "HipotesisDuda", "AccionTarea", "RecursoHerramienta"
- `status`: "Idea", "Investigando", "EnProgreso", "DudaBloqueo", "Completado", "Descartado"
- `priority`: "Baja", "Media", "Alta", "Critica"
- `relation_type`: "Dependencia", "InspiradoPor", "Bloquea", "AlternativaA", "Sinergia"

Voici les informations de mon projet à convertir :
[COLLEZ ICI VOTRE TEXTE, VOTRE CODE OU LA DESCRIPTION DU PROJET]"
---"#,
            TextoAgente::OrdenDeInicioPorConsola => "Lis et suis le dossier de démarrage `{referencia}`. Utilise MCP pour renvoyer tes avancées vers la carte.",
            TextoAgente::TituloPorDefectoDeUnMapaDeIa => "Projet IA",
            TextoAgente::AutorPorDefectoDeUnMapaDeIa => "Copilote IA",
            TextoAgente::TituloPorDefectoDeUnEsquemaImportado => "Carte mentale importée",
        }
    }

    /// Plantillas en alemán.
    fn aleman(self) -> &'static str {
        match self {
            TextoAgente::CatalogoAyudaCampoRuta => "Pfad der Datei, relativ zum Arbeitsbereich von MMCelt. Pfade, die ihn verlassen, werden nicht angenommen.",
            TextoAgente::CatalogoInformacionDelEspacio => "Gibt den freigegebenen Arbeitsordner und die Liste der darin enthaltenen Mindmaps (.mmcelt) zurück. Rufe sie vor allen anderen auf: Die zurückgegebenen Pfade sind genau die, die du unverändert in «file_path» zurückschicken musst. Sie ändert nichts.",
            TextoAgente::CatalogoCrearMapa => "Erstellt und speichert eine neue MMCelt-Mindmap (.mmcelt) und ihre für KI optimierte Markdown-Datei (.md).",
            TextoAgente::CatalogoNombreDelAgenteQueCrea => "Name des Agenten, der die Map zurückgibt, zum Beispiel Claude Code, ChatGPT Codex oder Gemini Antigravity.",
            TextoAgente::CatalogoTrabajoTerminado => "Setze es nur in deiner letzten Lieferung auf true, wenn du die ganze Arbeit abgeschlossen hast. Solange sie nicht eintrifft, hält MMCelt die Map gesperrt, damit die Person nicht gleichzeitig mit dir daran arbeitet.",
            TextoAgente::CatalogoTituloDelProyecto => "Titel des Projekts",
            TextoAgente::CatalogoVisionDelCreador => "Was der Benutzer festhalten möchte, und die Vision des Projekts",
            TextoAgente::CatalogoObjetivosDelProyecto => "Gewünschte Ziele und Ergebnisse",
            TextoAgente::CatalogoPublicoObjetivo => "Zielgruppe oder Anwendungskontext",
            TextoAgente::CatalogoDatosDelMapa => "Die Map. Sie enthält «root_node» mit der Hierarchie und gegebenenfalls «cross_connections».",
            TextoAgente::CatalogoNodoRaiz => "Wurzelknoten. Jeder Knoten akzeptiert: title, notes, file_path (Pfad der Codedatei), role, status, priority, tags und children. Die Felder «review_status» und «correction_feedback» werden hier verworfen: Eine von einem Agenten erstellte Map entsteht vollständig als Arbeit der KI, und die Korrekturen schreibt die Person im Programm.",
            TextoAgente::CatalogoConexionesAlCrear => "Beziehungen zwischen verschiedenen Zweigen, angegeben über den Titel: from_title, to_title, label und relation_type (Dependencia, InspiradoPor, Bloquea, AlternativaA oder Sinergia).",
            TextoAgente::CatalogoLeerMapa => "Liest eine MMCelt-Mindmap (.mmcelt oder .md) und gibt ihre Hierarchie, Notizen, offenen Fragen und Verbindungen zurück. Jeder Knoten enthält seine «id»: Das ist die UUID, mit der «mmcelt_sync_ai_progress» einen Knoten eindeutig bezeichnet, wenn sich sein Titel wiederholt. Jede Verbindung enthält beide Formen zugleich —«from» und «to» mit den UUIDs sowie «from_title» und «to_title» mit den Titeln—, sodass man vor dem Schreiben keine Tabellen von Hand abgleichen muss.",
            TextoAgente::CatalogoCorreccionesHumanas => "Ruft die Korrekturen, Anweisungen und Entscheidungen ab, die der menschliche Benutzer in der Mindmap getroffen hat, um die Richtung der Arbeit anzupassen.",
            TextoAgente::CatalogoSincronizar => "Entwickelt eine bereits vorhandene Mindmap weiter: aktualisiert Knoten und fügt deine eigenen hinzu, mit ihrer Rolle, ihren Schlagwörtern und ihren Querverbindungen. Es ist das Werkzeug, um die Map einer Person zu erweitern, ohne sie zu ersetzen; «mmcelt_create_mindmap» ist nur für neue Maps. Knoten werden wahlweise über ihre UUID oder ihren Titel bezeichnet: Verwende wann immer möglich die UUID, die «mmcelt_read_mindmap» zurückgibt, denn Titel wiederholen sich, und ein mehrfach vorkommender Titel führt zur Ablehnung des Aufrufs, statt dass eigenmächtig gewählt wird. Was du hinzufügst, wird als von der KI erzeugt markiert, kein Knoten wird verschoben, nur deine eigenen Blätter, die niemand angefasst hat, können gelöscht werden, und kein Weg, den der Benutzer verworfen hat, wird wieder geöffnet.",
            TextoAgente::CatalogoNombreDelAgenteQueModifica => "Name des Agenten, der die Änderung zurückgibt.",
            TextoAgente::CatalogoActualizacionesDeNodos => "Zu aktualisierende Knoten. Jeder Eintrag bezeichnet seinen Knoten mit «id», mit «title» oder mit beiden; mindestens eines ist anzugeben. Gibt es den Titel in der Map nicht, wird der Knoten unter «parent_id» oder «parent_title» angelegt, oder unter der Wurzel, wenn keines angegeben ist. Ein Titel, der zu mehreren Knoten passt, führt zur Ablehnung des gesamten Aufrufs, ohne dass etwas geschrieben wird, und die Antwort listet die Kandidaten mit ihrer UUID auf: Wiederhole dann den Aufruf mit «id». Um nur Verbindungen hinzuzufügen, sende eine leere Liste.",
            TextoAgente::CatalogoIdDelNodo => "UUID des Knotens, so wie «mmcelt_read_mindmap» sie zurückgibt. Sie bezeichnet ihn eindeutig und ist die einzige Möglichkeit, wenn sich Titel wiederholen. Gibt es sie in der Map nicht, wird der Aufruf abgelehnt: Es wird nichts angelegt.",
            TextoAgente::CatalogoTituloDelNodo => "Titel des Knotens. Er genügt allein, solange er in der Map eindeutig ist. Begleitet er eine «id», muss er der Titel dieses Knotens sein: Stimmt er nicht überein, wird der Aufruf abgelehnt. Gibt es keinen Knoten mit diesem Titel, wird ein neuer angelegt.",
            TextoAgente::CatalogoIdDelPadre => "Nur bei einem neuen Knoten: UUID des Knotens, unter dem er hängen wird. Hat Vorrang vor «parent_title».",
            TextoAgente::CatalogoTituloDelPadre => "Nur bei einem neuen Knoten: Titel des Knotens, unter dem er hängen wird. Gibt es keinen Knoten mit diesem Titel, hängt der Knoten an der Wurzel, und das wird in «parents_not_found» gemeldet; tragen ihn mehrere, wird der Aufruf abgelehnt.",
            TextoAgente::CatalogoEstadoDelNodo => "Idea, Investigando, EnProgreso, DudaBloqueo, Completado oder Descartado.",
            TextoAgente::CatalogoPrioridadDelNodo => "Baja, Media, Alta oder Critica.",
            TextoAgente::CatalogoRolDelNodo => "IdeaCentral, PilarEstrategico, Subtema, HipotesisDuda, AccionTarea oder RecursoHerramienta. Ein Wert, der nicht in der Liste steht, wird mit einer Warnung abgelehnt: Es wird nicht geraten.",
            TextoAgente::CatalogoEtiquetasDelNodo => "Thematische Schlagwörter. Sie kommen zu denen hinzu, die der Knoten schon hat; sie ersetzen nie die, die der Benutzer gesetzt hat.",
            TextoAgente::CatalogoRutaDeCodigoDelNodo => "Pfad der Codedatei, der der Knoten entspricht, relativ zur Wurzel des Projekts.",
            TextoAgente::CatalogoNuevoTituloDelNodo => "Neuer Titel für den über «id» bezeichneten Knoten; «id» ist zum Umbenennen Pflicht, und der Titel darf nicht leer sein. «title» bleibt, wenn du es mitschickst, der aktuelle Titel und dient zur Prüfung der UUID. Umbenennen zählt als Änderung der KI: Hatte die Person den Knoten freigegeben, wartet er wieder auf ihre Prüfung.",
            TextoAgente::CatalogoEtiquetasQueQuitar => "Schlagwörter, die vom Knoten entfernt werden, ohne Unterscheidung von Groß- und Kleinschreibung. Fehlende werden ignoriert, und das Herkunfts-Schlagwort «ia_progress» bleibt immer erhalten. Dasselbe Schlagwort darf nicht zugleich in «tags» und in «remove_tags» stehen. Ein Schlagwort zu entfernen zählt als Änderung der KI, genau wie eines hinzuzufügen.",
            TextoAgente::CatalogoBorrarElNodo => "Setze es auf true, um den über «id» bezeichneten Knoten zu löschen. Nur erlaubt für ein Blatt, das die KI erstellt hat und das niemand angefasst hat (Prüfstatus «GeneradoPorIA», ohne Kinder und ohne Korrektur der Person), und ohne weiteres Feld außer «title». Seine Querverbindungen werden mitgelöscht. In jedem anderen Fall nicht löschen: Markiere ihn mit «status» Descartado, und die Person entscheidet.",
            TextoAgente::CatalogoConexionesAlSincronizar => "Beziehungen zwischen verschiedenen Zweigen. Jedes Ende wird über seine UUID —«from_id», «to_id»— oder über seinen Titel —«from_title», «to_title»— bezeichnet, oder über beide, die dann übereinstimmen müssen. Sie werden nach «node_updates» aufgelöst und können daher auf einen Knoten zeigen, der in demselben Aufruf angelegt wurde. Ein mehrdeutiges Ende, eine nicht vorhandene UUID oder eine UUID, die nicht zu ihrem Titel passt, führen zur Ablehnung des gesamten Aufrufs, ohne dass etwas geschrieben wird. Einzeln verworfen und in «connections_not_created» gemeldet werden die Verbindungen, die einen nicht vorhandenen Titel nennen, einen Knoten mit sich selbst verbinden, einen verworfenen Knoten berühren oder eine bereits bestehende Beziehung wiederholen.",
            TextoAgente::CatalogoIdDeOrigen => "UUID des Ausgangsknotens, so wie «mmcelt_read_mindmap» sie zurückgibt. Hat Vorrang vor «from_title».",
            TextoAgente::CatalogoIdDeDestino => "UUID des Zielknotens. Hat Vorrang vor «to_title».",
            TextoAgente::CatalogoTituloDeOrigen => "Titel des Ausgangsknotens. Er genügt allein, solange er in der Map eindeutig ist.",
            TextoAgente::CatalogoTituloDeDestino => "Titel des Zielknotens. Er genügt allein, solange er in der Map eindeutig ist.",
            TextoAgente::CatalogoMotivoDeLaRelacion => "Warum sie zusammenhängen.",
            TextoAgente::CatalogoTipoDeRelacion => "Dependencia, InspiradoPor, Bloquea, AlternativaA oder Sinergia.",
            TextoAgente::CatalogoExportarMarkdown => "Wandelt eine Mindmap-Datei .mmcelt in ein angereichertes Markdown-Dokument für KI um.",
            TextoAgente::SaludoRecorrido => "Üblicher Ablauf: «mmcelt_workspace_info», um zu erfahren, welche Maps es gibt, «mmcelt_read_mindmap», um eine zu lesen, «mmcelt_get_human_feedback», um die Korrekturen der Person zu kennen —befolge sie und verfolge keinen verworfenen Weg— und «mmcelt_sync_ai_progress», um deinen Fortschritt in dieselbe Datei zurückzuschreiben.",
            TextoAgente::SaludoConCarpeta => "MMCelt ist ein Mindmap-Programm, mit dem eine Person deine Arbeit lenkt und überwacht.\n\nFreigegebener Arbeitsordner: {carpeta}\n\nDu darfst nur innerhalb dieses Ordners lesen und schreiben. Die Pfade, die du in «file_path» sendest, sind relativ zu ihm und dürfen kein «..» enthalten. Erfinde keine Pfade: Frage zuerst «mmcelt_workspace_info» ab, das den freigegebenen Ordner und die Liste der zugänglichen «.mmcelt»-Maps zurückgibt, und verwende die zurückgegebenen Pfade unverändert weiter.\n\n{recorrido}",
            TextoAgente::SaludoSinCarpeta => "MMCelt ist ein Mindmap-Programm, mit dem eine Person deine Arbeit lenkt und überwacht.\n\nIm Moment ist **kein Arbeitsordner festgelegt**, daher kann dieser Server nichts lesen oder schreiben und wird jede Dateioperation ablehnen. Nimm keinen Pfad an. Der Ordner wird in der Umgebungsvariable {variable} festgelegt, die MMCelt in die Konfiguration dieses Agenten schreibt, wenn es ihn über «{menu} → {opcion}» verbindet; sage der Person, dass sie den Agenten von dort aus erneut verbinden und ihn neu starten soll.\n\nSobald er festgelegt ist, sagt dir «mmcelt_workspace_info», welcher Ordner es ist und welche Maps er enthält. {recorrido}",
            TextoAgente::LlamadaSinNombre => "«name» fehlt oder ist kein Text",
            TextoAgente::ArgumentosNoSonUnObjeto => "«arguments» muss ein JSON-Objekt sein",
            TextoAgente::RespuestaNoComponible => "Die Antwort konnte nicht zusammengestellt werden: {error}",
            TextoAgente::ArgumentosNoValidos => "Ungültige Argumente: {error}",
            TextoAgente::HerramientaDesconocida => "Unbekanntes Werkzeug: {nombre}",
            TextoAgente::ActualizacionSinIdentidad => "Die Aktualisierung Nummer {numero} muss eine nicht leere «id» oder einen nicht leeren «title» angeben",
            TextoAgente::OrigenDeConexionSinIdentidad => "Der Ausgangspunkt der Verbindung Nummer {numero} muss eine nicht leere Kennung oder einen nicht leeren Titel angeben",
            TextoAgente::DestinoDeConexionSinIdentidad => "Das Ziel der Verbindung Nummer {numero} muss eine nicht leere Kennung oder einen nicht leeren Titel angeben",
            TextoAgente::NuevoTituloSinId => "Aktualisierung Nummer {numero} enthält «new_title» ohne «id». Zum Umbenennen muss der Knoten über die UUID bezeichnet werden, die «mmcelt_read_mindmap» zurückgibt. Es wurde nichts geschrieben.",
            TextoAgente::NuevoTituloVacio => "Aktualisierung Nummer {numero} enthält ein leeres «new_title»: Ein Knoten darf nicht ohne Titel bleiben. Es wurde nichts geschrieben.",
            TextoAgente::EtiquetaParaAnadirYQuitar => "Aktualisierung Nummer {numero} will das Schlagwort «{etiqueta}» zugleich hinzufügen und entfernen (in «tags» und in «remove_tags»). Entscheide dich für eins von beiden. Es wurde nichts geschrieben.",
            TextoAgente::BorradoSinId => "Aktualisierung Nummer {numero} verlangt «delete» ohne «id». Zum Löschen muss der Knoten über die UUID bezeichnet werden, die «mmcelt_read_mindmap» zurückgibt. Es wurde nichts geschrieben.",
            TextoAgente::BorradoConOtrosCampos => "Aktualisierung Nummer {numero} verlangt «delete» zusammen mit anderen Änderungen. Ein Löschen steht allein: «id», «delete» und, wenn du es prüfen willst, «title». Es wurde nichts geschrieben.",
            TextoAgente::InstruccionesDelInventario => "Diese Pfade sind relativ zu «workspace» und werden unverändert in «file_path» gesendet. Setze keine absoluten Pfade zusammen und verlasse den Ordner nicht: Jeder Pfad mit «..» wird abgelehnt.",
            TextoAgente::SinTitulo => "(ohne Titel)",
            TextoAgente::IdentificadorNoValido => "«{campo}» ist keine gültige Kennung: «{valor}». Die Kennungen sind die UUIDs, die «mmcelt_read_mindmap» für jeden Knoten zurückgibt. Es wurde nichts geschrieben.",
            TextoAgente::IdentificadorInexistente => "In dieser Map gibt es keinen Knoten mit der Kennung {id}. Lies sie mit «mmcelt_read_mindmap» erneut: Vielleicht existiert der Knoten nicht mehr, oder die Kennung gehört zu einer anderen Map. Es wurde nichts geschrieben.",
            TextoAgente::IdentificadorDeOtroTitulo => "Die Kennung {id} gehört zum Knoten «{titulo_real}», nicht zu «{titulo}». Wenn sich die Map geändert hat, lies sie mit «mmcelt_read_mindmap» erneut. Es wurde nichts geschrieben.",
            TextoAgente::TituloAmbiguo => "Der Titel «{titulo}» passt zu {cuantos} Knoten dieser Map; er reicht also nicht aus, um einen zu bezeichnen, und es wird nicht eigenmächtig gewählt. Wiederhole den Aufruf mit «{campo}» und der UUID des gewünschten Knotens. Kandidaten: {candidatos}. Es wurde nichts geschrieben.",
            TextoAgente::ElDestino => "das Ziel",
            TextoAgente::ArchivoAjenoNoEsUnMapa => "«{nombre}» existiert bereits und ist keine MMCelt-Mindmap. Die Datei wird nicht überschrieben: Wenn du wirklich dorthin schreiben willst, wähle einen anderen Namen oder entferne die Datei vorher.",
            TextoAgente::MapaConNodosSupervisados => "Diese Datei enthält bereits eine Map mit {nodos} von der Person geprüften Knoten (verlangte Korrekturen, Verwerfungen oder Freigaben). Eine neue darüber anzulegen würde sie alle löschen. Verwende «mmcelt_sync_ai_progress», um die vorhandene Map zu aktualisieren, oder lege die neue unter einem anderen Pfad an.",
            TextoAgente::MapaConNodosDeLaPersona => "Diese Datei enthält eine Map mit {nodos} Knoten, die nicht von der KI geschrieben wurden. Eine neue darüber anzulegen würde sie vollständig ersetzen. Verwende «mmcelt_sync_ai_progress», um deine Arbeit zur vorhandenen Map hinzuzufügen, oder lege die neue unter einem anderen Pfad an.",
            TextoAgente::RutaVacia => "Der Dateipfad darf nicht leer sein.",
            TextoAgente::TituloDelProyectoVacio => "Der Titel des Projekts darf nicht leer sein.",
            TextoAgente::AutorPorDefecto => "MCP-Agent",
            TextoAgente::MapaCreado => "Mindmap erstellt in {ruta} und KI-Version in {ruta_md}",
            TextoAgente::NoSePudoSerializar => "Serialisierung fehlgeschlagen: {error}",
            TextoAgente::ArchivoNoEncontrado => "Datei nicht gefunden: {ruta}",
            TextoAgente::NoSePudoLeer => "Lesen fehlgeschlagen: {error}",
            TextoAgente::InstruccionesDeLasCorrecciones => "Befolge die corrections_required sofort und verfolge keinen Weg, der als discarded markiert ist. Was in discarded_by_ai_pending_review steht, hat die KI verworfen, und die Person kann es noch prüfen: Stelle es nicht als Entscheidung der Person dar und nimm es nicht eigenmächtig wieder auf. Was in corrections_attended_pending_review steht, ist bereits erledigt und wartet auf die Prüfung durch die Person: Mache es nicht erneut, es sei denn, sie verlangt es noch einmal.",
            TextoAgente::ValorNoReconocidoEnNodo => "{campo} «{valor}» in «{titulo}»",
            TextoAgente::MapaEnElMaximoDeNodos => "Die Map hat das Maximum von {maximo} Knoten erreicht.",
            TextoAgente::SinIndicar => "(nicht angegeben)",
            TextoAgente::ConexionSinExtremo => "«{origen}» → «{destino}»: Ein Ende fehlt oder existiert nicht in der Map; gib seinen Titel oder seine UUID an.",
            TextoAgente::ConexionConsigoMismo => "«{origen}» → «{destino}»: Ein Knoten wird nicht mit sich selbst verbunden.",
            TextoAgente::ConexionConExtremoDescartado => "«{origen}» → «{destino}»: Eines der Enden ist verworfen, und der Agent öffnet keinen Weg wieder, den der Benutzer verworfen hat.",
            TextoAgente::ValorNoReconocidoEnConexion => "{campo} «{valor}» in «{origen}» → «{destino}»",
            TextoAgente::ConexionDuplicada => "«{origen}» → «{destino}»: Diese Beziehung war bereits in der Map und wird nicht dupliziert.",
            TextoAgente::ConexionRechazadaPorElMapa => "«{origen}» → «{destino}»: Die Map hat sie abgelehnt.",
            TextoAgente::NodoAusenteAlSincronizar => "Der Knoten {id} ist nicht in der Map, die synchronisiert werden sollte. Es wurde nichts geschrieben.",
            TextoAgente::SincronizacionResumen => "Mindmap mit {actualizaciones} Aktualisierungen synchronisiert. Der Benutzer kann sie in MMCelt sehen.",
            TextoAgente::SincronizacionConexionesAnadidas => " Es wurden {conexiones} Querverbindungen hinzugefügt.",
            TextoAgente::SincronizacionConexionesNoCreadas => " Achtung: Diese Querverbindungen wurden nicht angelegt: {lista}",
            TextoAgente::SincronizacionPadresNoEncontrados => " Achtung: Diese «parent_title» gab es in der Map nicht, daher hängen ihre Knoten jetzt an der Wurzel: {lista}.",
            TextoAgente::SincronizacionValoresNoReconocidos => " Achtung: Diese Aufzählungswerte wurden nicht erkannt und ignoriert oder auf den Standardwert zurückgesetzt: {lista}.",
            TextoAgente::BorradoDeLaRaiz => "Der Knoten «{titulo}» ist die Wurzel der Map und kann nicht gelöscht werden. Es wurde nichts geschrieben.",
            TextoAgente::BorradoDeNodoConHijos => "Der Knoten «{titulo}» hat {hijos} Kindknoten und kann nicht gelöscht werden. Lösche zuerst seine Kinder oder markiere ihn, wenn dieser Weg nicht mehr taugt, mit «status» Descartado. Es wurde nichts geschrieben.",
            TextoAgente::BorradoDeNodoAjeno => "Der Knoten «{titulo}» kann nicht gelöscht werden: Gelöscht werden nur Knoten, die die KI erstellt hat und die keine Person angefasst hat. Wenn dieser Weg nicht mehr taugt, markiere ihn mit «status» Descartado; die Person sieht es und entscheidet. Es wurde nichts geschrieben.",
            TextoAgente::MarkdownAjeno => "«{nombre}» existiert bereits und wurde nicht von MMCelt geschrieben. Die Datei wird nicht überschrieben: Wähle einen anderen Namen für das exportierte Dokument.",
            TextoAgente::MarkdownExportado => "Markdown exportiert nach {ruta}",
            TextoAgente::MetodoNoSoportado => "Methode nicht unterstützt: {metodo}",
            TextoAgente::RespuestaNoConvertible => "Die Antwort konnte nicht in JSON umgewandelt werden",
            TextoAgente::PeticionDemasiadoGrande => "Die Anfrage überschreitet die Sicherheitsgrenze von {limite} Bytes",
            TextoAgente::IdentificadorJsonRpcNoValido => "Das Feld «id» akzeptiert nur Text, eine Zahl oder null",
            TextoAgente::VersionJsonRpcNoValida => "Das Feld «jsonrpc» muss vorhanden sein und «{version}» lauten",
            TextoAgente::MetodoJsonRpcNoValido => "Das Feld «method» muss vorhanden sein und den Namen der Methode als Text enthalten",
            TextoAgente::PeticionNoEsUnObjeto => "Die Anfrage ist kein JSON-RPC-Objekt: {error}",
            TextoAgente::JsonMalFormado => "Fehlerhaftes JSON: {error}",
            TextoAgente::EspacioSinDefinir => "Für den Server ist kein Arbeitsordner festgelegt ({variable}), daher kann er nichts lesen oder schreiben. Verbinde den Agenten erneut aus MMCelt, unter «{menu} → {opcion}», damit der Ordner in seine Konfiguration eingetragen wird.",
            TextoAgente::EspacioInexistente => "Der konfigurierte Arbeitsordner («{carpeta}») existiert nicht auf dem Datenträger. Lege den Ordner an oder aktualisiere die Umgebungsvariable {variable}.",
            TextoAgente::EspacioIrresoluble => "Der Arbeitsordner («{carpeta}») konnte nicht aufgelöst werden: {error}",
            TextoAgente::IdentidadDeOtroEmplazamiento => "Der Ordner trägt noch die Identität eines anderen Speicherorts. Verbinde ihn erneut aus MMCelt, um den Umzug zu bestätigen.",
            TextoAgente::MapaFueraDelProyecto => "Die Map liegt außerhalb des aktiven Projekts.",
            TextoAgente::ReciboNoCreado => "Der Beleg konnte nicht erstellt werden: {error}",
            TextoAgente::RutaSinAntepasado => "Es lässt sich nicht prüfen, wo dieser Pfad enden würde: Keiner seiner Ordner existiert. Lege den Zielordner innerhalb des Arbeitsbereichs an und versuche es erneut.",
            TextoAgente::RutaFueraDelEspacio => "Pfad außerhalb des erlaubten Arbeitsbereichs. Gearbeitet werden darf nur innerhalb des Ordners, der dem Agenten zugewiesen ist.",
            TextoAgente::CarpetaDeControlReservada => "Der Ordner «.mmcelt» ist für die Steuerdaten von MMCelt reserviert und kann nicht über ein MCP-Werkzeug geändert werden.",
            TextoAgente::CarpetaParaPersonasReservada => "Der Ordner «{carpeta}» ist der Arbeitsordner der Person mit ihrem Auftragsverlauf, den Sendungen und den Sicherungskopien und kann nicht über ein MCP-Werkzeug geändert werden. Schreibe Karten und ihre Dokumente außerhalb dieses Ordners.",
            TextoAgente::RutaQueSubeDeCarpeta => "Der Pfad darf kein «..» enthalten. Gib den Pfad innerhalb des Arbeitsbereichs an.",
            TextoAgente::NombreConDosPuntos => "Der Name einer Datei oder eines Ordners darf keinen Doppelpunkt enthalten. Unter Windows bezeichnet das keine Datei, sondern einen in einer anderen Datei versteckten Datenstrom.",
            TextoAgente::NombreIngobernable => "Der Name einer Datei oder eines Ordners darf nicht auf einen Punkt oder ein Leerzeichen enden und nicht nur aus Punkten bestehen. Unter Windows lassen sich solche Namen mit den üblichen Systemwerkzeugen weder verwalten noch löschen.",
            TextoAgente::ExtensionNoPermitida => "Für diesen Vorgang nicht erlaubte Erweiterung: «{extension}». Zulässig sind nur: {admitidas}.",
            TextoAgente::CopiaDeSeguridadNoCreada => "Die Sicherungskopie konnte nicht erstellt werden: {error}",
            TextoAgente::CarpetaDestinoNoCreada => "Der Zielordner konnte nicht erstellt werden: {error}",
            TextoAgente::ArchivoNoEscrito => "Die Datei konnte nicht geschrieben werden: {error}",
            TextoAgente::PromptMaestro => r#"### 🤖 ANWEISUNG / MASTER-PROMPT, UM JEDES PROJEKT IN EINE MMCELT-MINDMAP ZU VERWANDELN

Kopieren Sie diese Nachricht und fügen Sie sie zusammen mit den Informationen zu Ihrem Projekt oder Ihrer Unterhaltung in ein beliebiges KI-Modell ein (ChatGPT, Claude, Gemini, DeepSeek usw.):

---
"Handle als Informationsarchitekt und Projektstratege. Analysiere das Projekt/Dokument/Gespräch, das ich dir im Folgenden gebe, und verwandle es in eine strukturierte Mindmap, die mit der Anwendung MMCelt kompatibel ist.

Wenn das Projekt Code enthält, füge jedem Knoten das Feld `file_path` mit dem Pfad der zugehörigen Datei oder des zugehörigen Ordners hinzu. Damit lässt sich die Mindmap später bis zum echten Code verfolgen.

Erzeuge AUSSCHLIESSLICH einen JSON-Codeblock mit genau der folgenden Struktur:

```json
{llave_abierta}
  "title": "Projektname",
  "creator_vision": "Ausführliche Erläuterung dessen, was festgehalten werden soll, und der strategischen Vision",
  "project_goals": "Konkrete Ziele, Meilensteine und erwartete Ergebnisse",
  "target_audience_or_context": "Zielgruppe, Nutzer oder Einsatzumgebung",
  "root_node": {llave_abierta}
    "title": "Zentrale Idee",
    "notes": "Zentrale konzeptionelle Beschreibung",
    "children": [
      {llave_abierta}
        "title": "Säule 1: Technische Architektur",
        "notes": "Details der technischen Säule...",
        "file_path": "src/backend/",
        "role": "PilarEstrategico",
        "status": "EnProgreso",
        "priority": "Alta",
        "tags": ["backend", "rust"],
        "children": [
          {llave_abierta}
            "title": "Welche Datenbank verwenden?",
            "notes": "SQLite und PostgreSQL je nach erwarteter Last bewerten",
            "role": "HipotesisDuda",
            "status": "DudaBloqueo",
            "priority": "Critica",
            "tags": ["database", "frage"]
          {llave_cerrada}
        ]
      {llave_cerrada},
      {llave_abierta}
        "title": "Säule 2: Geschäftsmodell",
        "notes": "Strategie für Monetarisierung und Vertrieb",
        "role": "PilarEstrategico",
        "status": "Idea",
        "priority": "Media",
        "tags": ["geschäft"]
      {llave_cerrada}
    ]
  {llave_cerrada},
  "cross_connections": [
    {llave_abierta}
      "from_title": "Welche Datenbank verwenden?",
      "to_title": "Säule 2: Geschäftsmodell",
      "label": "Hosting-Kosten wirken sich auf den Preis aus",
      "relation_type": "Dependencia"
    {llave_cerrada}
  ]
{llave_cerrada}
```

Gültige Werte für die Felder:
- `role`: "IdeaCentral", "PilarEstrategico", "Subtema", "HipotesisDuda", "AccionTarea", "RecursoHerramienta"
- `status`: "Idea", "Investigando", "EnProgreso", "DudaBloqueo", "Completado", "Descartado"
- `priority`: "Baja", "Media", "Alta", "Critica"
- `relation_type`: "Dependencia", "InspiradoPor", "Bloquea", "AlternativaA", "Sinergia"

Hier sind die Informationen zu meinem Projekt, die umgewandelt werden sollen:
[FÜGEN SIE HIER IHREN TEXT, IHREN CODE ODER DIE PROJEKTBESCHREIBUNG EIN]"
---"#,
            TextoAgente::OrdenDeInicioPorConsola => "Lies die Startakte `{referencia}` und folge ihr. Nutze MCP, um deine Fortschritte an die Mindmap zurückzumelden.",
            TextoAgente::TituloPorDefectoDeUnMapaDeIa => "KI-Projekt",
            TextoAgente::AutorPorDefectoDeUnMapaDeIa => "KI-Copilot",
            TextoAgente::TituloPorDefectoDeUnEsquemaImportado => "Importierte Mindmap",
        }
    }

    /// Plantillas en ruso.
    ///
    /// Donde el castellano pone una cifra delante de un sustantivo («{nodos} nodos»), aquí la
    /// cifra va detrás de dos puntos: el ruso declina el sustantivo según el número, y una
    /// plantilla no sabe qué número llegará.
    fn ruso(self) -> &'static str {
        match self {
            TextoAgente::CatalogoAyudaCampoRuta => "Путь к файлу относительно рабочей области MMCelt. Пути, выходящие за её пределы, не допускаются.",
            TextoAgente::CatalogoInformacionDelEspacio => "Возвращает разрешённую рабочую папку и список интеллект-карт (.mmcelt) в ней. Вызывай её раньше всех остальных: возвращённые пути нужно без изменений передавать в «file_path». Ничего не изменяет.",
            TextoAgente::CatalogoCrearMapa => "Создаёт и сохраняет новую интеллект-карту MMCelt (.mmcelt) и её файл Markdown (.md), оптимизированный для ИИ.",
            TextoAgente::CatalogoNombreDelAgenteQueCrea => "Имя агента, который вернёт карту, например Claude Code, ChatGPT Codex или Gemini Antigravity.",
            TextoAgente::CatalogoTrabajoTerminado => "Устанавливай true только в последней поставке, когда закончишь всю работу. Пока она не пришла, MMCelt держит карту заблокированной, чтобы человек не редактировал её одновременно с тобой.",
            TextoAgente::CatalogoTituloDelProyecto => "Название проекта",
            TextoAgente::CatalogoVisionDelCreador => "Что пользователь хочет выразить и каково видение проекта",
            TextoAgente::CatalogoObjetivosDelProyecto => "Желаемые цели и результаты",
            TextoAgente::CatalogoPublicoObjetivo => "Целевая аудитория или контекст применения",
            TextoAgente::CatalogoDatosDelMapa => "Карта. Содержит «root_node» с иерархией и, при необходимости, «cross_connections».",
            TextoAgente::CatalogoNodoRaiz => "Корневой узел. Каждый узел допускает: title, notes, file_path (путь к файлу кода), role, status, priority, tags и children. Поля «review_status» и «correction_feedback» здесь отбрасываются: карта, созданная агентом, целиком считается работой ИИ, а исправления пишет человек в программе.",
            TextoAgente::CatalogoConexionesAlCrear => "Связи между разными ветвями, заданные по названию: from_title, to_title, label и relation_type (Dependencia, InspiradoPor, Bloquea, AlternativaA или Sinergia).",
            TextoAgente::CatalogoLeerMapa => "Читает интеллект-карту MMCelt (.mmcelt или .md) и возвращает её иерархию, заметки, открытые вопросы и связи. Каждый узел содержит свой «id»: это UUID, по которому «mmcelt_sync_ai_progress» однозначно указывает узел, когда его название повторяется. Каждая связь содержит обе формы сразу —«from» и «to» с UUID, а также «from_title» и «to_title» с названиями,— так что перед записью не нужно вручную сопоставлять таблицы.",
            TextoAgente::CatalogoCorreccionesHumanas => "Получает исправления, указания и решения, принятые пользователем-человеком в интеллект-карте, чтобы скорректировать направление работы.",
            TextoAgente::CatalogoSincronizar => "Развивает уже существующую интеллект-карту: обновляет узлы и добавляет твои собственные, с их ролью, тегами и перекрёстными связями. Это инструмент для обогащения карты человека без её замены; «mmcelt_create_mindmap» предназначен только для новых карт. Узлы указываются по UUID или по названию, на выбор: по возможности используй UUID, который возвращает «mmcelt_read_mindmap», потому что названия повторяются, а повторяющееся название приводит к отклонению вызова, а не к самостоятельному выбору. То, что ты добавляешь, помечается как созданное ИИ, ни один узел не перемещается, удалить можно только свои листья, которых никто не касался, и ни один путь, отброшенный пользователем, не открывается заново.",
            TextoAgente::CatalogoNombreDelAgenteQueModifica => "Имя агента, возвращающего изменение.",
            TextoAgente::CatalogoActualizacionesDeNodos => "Узлы для обновления. Каждая запись указывает свой узел через «id», через «title» или через оба; нужно указать хотя бы одно. Если названия нет в карте, узел создаётся под «parent_id» или «parent_title», а если ни то ни другое не указано — под корнем. Название, которому соответствует несколько узлов, приводит к отклонению всего вызова без какой-либо записи, а в ответе перечисляются кандидаты с их UUID: тогда повтори вызов с «id». Чтобы добавить только связи, отправь пустой список.",
            TextoAgente::CatalogoIdDelNodo => "UUID узла в том виде, в каком его возвращает «mmcelt_read_mindmap». Это однозначный способ указать узел и единственный, который работает при повторяющихся названиях. Если такого UUID нет в карте, вызов отклоняется: ничего не создаётся.",
            TextoAgente::CatalogoTituloDelNodo => "Название узла. Достаточно его одного, пока оно уникально в карте. Если оно сопровождает «id», это должно быть название именно этого узла: при несовпадении вызов отклоняется. Если узла с таким названием нет, создаётся новый.",
            TextoAgente::CatalogoIdDelPadre => "Только для нового узла: UUID узла, под которым он будет находиться. Имеет приоритет над «parent_title».",
            TextoAgente::CatalogoTituloDelPadre => "Только для нового узла: название узла, под которым он будет находиться. Если узла с таким названием нет, узел помещается под корень, и об этом сообщается в «parents_not_found»; если таких несколько, вызов отклоняется.",
            TextoAgente::CatalogoEstadoDelNodo => "Idea, Investigando, EnProgreso, DudaBloqueo, Completado или Descartado.",
            TextoAgente::CatalogoPrioridadDelNodo => "Baja, Media, Alta или Critica.",
            TextoAgente::CatalogoRolDelNodo => "IdeaCentral, PilarEstrategico, Subtema, HipotesisDuda, AccionTarea или RecursoHerramienta. Значение не из списка отклоняется с предупреждением: оно не угадывается.",
            TextoAgente::CatalogoEtiquetasDelNodo => "Тематические теги. Добавляются к уже имеющимся у узла; никогда не заменяют теги, поставленные пользователем.",
            TextoAgente::CatalogoRutaDeCodigoDelNodo => "Путь к файлу кода, которому соответствует узел, относительно корня проекта.",
            TextoAgente::CatalogoNuevoTituloDelNodo => "Новое название узла, указанного через «id», которое обязательно для переименования; оно не может быть пустым. «title», если ты его передаёшь, остаётся текущим названием и служит для проверки UUID. Переименование считается изменением ИИ: если человек одобрил узел, он снова ждёт его проверки.",
            TextoAgente::CatalogoEtiquetasQueQuitar => "Теги, которые нужно убрать из узла, без учёта регистра. Отсутствующие теги игнорируются, а исходный тег «ia_progress» сохраняется всегда. Один и тот же тег не может быть одновременно в «tags» и в «remove_tags». Удаление тега считается изменением ИИ, так же как добавление.",
            TextoAgente::CatalogoBorrarElNodo => "Установи true, чтобы удалить узел, указанный через «id». Допускается только для листа, созданного ИИ, которого никто не касался (проверка «GeneradoPorIA», без дочерних узлов и без исправления человека), и без других полей, кроме «title». Его перекрёстные связи тоже удаляются. В любом другом случае не удаляй: пометь узел через «status» Descartado, и человек решит.",
            TextoAgente::CatalogoConexionesAlSincronizar => "Связи между разными ветвями. Каждый конец указывается своим UUID —«from_id», «to_id»— или своим названием —«from_title», «to_title»—, или и тем и другим, и тогда они должны совпадать. Связи обрабатываются после «node_updates», поэтому могут указывать на узел, созданный в этом же вызове. Неоднозначный конец, несуществующий UUID или UUID, не совпадающий со своим названием, приводят к отклонению всего вызова без какой-либо записи. По одной отбрасываются, с сообщением в «connections_not_created», связи, которые называют несуществующее название, соединяют узел с самим собой, затрагивают отброшенный узел или повторяют уже существующую связь.",
            TextoAgente::CatalogoIdDeOrigen => "UUID исходного узла в том виде, в каком его возвращает «mmcelt_read_mindmap». Имеет приоритет над «from_title».",
            TextoAgente::CatalogoIdDeDestino => "UUID целевого узла. Имеет приоритет над «to_title».",
            TextoAgente::CatalogoTituloDeOrigen => "Название исходного узла. Достаточно его одного, пока оно уникально в карте.",
            TextoAgente::CatalogoTituloDeDestino => "Название целевого узла. Достаточно его одного, пока оно уникально в карте.",
            TextoAgente::CatalogoMotivoDeLaRelacion => "Почему они связаны.",
            TextoAgente::CatalogoTipoDeRelacion => "Dependencia, InspiradoPor, Bloquea, AlternativaA или Sinergia.",
            TextoAgente::CatalogoExportarMarkdown => "Преобразует файл интеллект-карты .mmcelt в обогащённый документ Markdown для ИИ.",
            TextoAgente::SaludoRecorrido => "Обычный порядок работы: «mmcelt_workspace_info» — чтобы узнать, какие есть карты, «mmcelt_read_mindmap» — чтобы прочитать одну из них, «mmcelt_get_human_feedback» — чтобы узнать исправления человека (выполняй их и не иди ни по одному отброшенному пути), и «mmcelt_sync_ai_progress» — чтобы вернуть свой прогресс в тот же файл.",
            TextoAgente::SaludoConCarpeta => "MMCelt — программа интеллект-карт, с помощью которой человек направляет и контролирует твою работу.\n\nРазрешённая рабочая папка: {carpeta}\n\nЧитать и писать можно только внутри этой папки. Пути, которые ты передаёшь в «file_path», задаются относительно неё и не могут содержать «..». Не выдумывай пути: сначала вызови «mmcelt_workspace_info», который возвращает разрешённую папку и список доступных карт «.mmcelt», и используй возвращённые пути без изменений.\n\n{recorrido}",
            TextoAgente::SaludoSinCarpeta => "MMCelt — программа интеллект-карт, с помощью которой человек направляет и контролирует твою работу.\n\nСейчас **рабочая папка не задана**, поэтому этот сервер не может ничего читать или записывать и отклонит любую операцию с файлами. Не предполагай никаких путей. Папка задаётся в переменной окружения {variable}, которую MMCelt записывает в конфигурацию этого агента при подключении через «{menu} → {opcion}»; попроси человека заново подключить агента оттуда и перезапустить его.\n\nКогда она будет задана, «mmcelt_workspace_info» сообщит тебе, какая это папка и какие карты в ней есть. {recorrido}",
            TextoAgente::LlamadaSinNombre => "«name» отсутствует или не является текстом",
            TextoAgente::ArgumentosNoSonUnObjeto => "«arguments» должен быть объектом JSON",
            TextoAgente::RespuestaNoComponible => "Не удалось составить ответ: {error}",
            TextoAgente::ArgumentosNoValidos => "Недопустимые аргументы: {error}",
            TextoAgente::HerramientaDesconocida => "Неизвестный инструмент: {nombre}",
            TextoAgente::ActualizacionSinIdentidad => "В обновлении номер {numero} должен быть указан непустой «id» или «title»",
            TextoAgente::OrigenDeConexionSinIdentidad => "Для начала связи номер {numero} должен быть указан непустой идентификатор или название",
            TextoAgente::DestinoDeConexionSinIdentidad => "Для конца связи номер {numero} должен быть указан непустой идентификатор или название",
            TextoAgente::NuevoTituloSinId => "Обновление номер {numero} содержит «new_title» без «id». Чтобы переименовать узел, укажи его по UUID, который возвращает «mmcelt_read_mindmap». Ничего не записано.",
            TextoAgente::NuevoTituloVacio => "Обновление номер {numero} содержит пустой «new_title»: узел не может остаться без названия. Ничего не записано.",
            TextoAgente::EtiquetaParaAnadirYQuitar => "Обновление номер {numero} одновременно добавляет и убирает тег «{etiqueta}» (в «tags» и в «remove_tags»). Выбери что-то одно. Ничего не записано.",
            TextoAgente::BorradoSinId => "Обновление номер {numero} запрашивает «delete» без «id». Чтобы удалить узел, укажи его по UUID, который возвращает «mmcelt_read_mindmap». Ничего не записано.",
            TextoAgente::BorradoConOtrosCampos => "Обновление номер {numero} запрашивает «delete» вместе с другими изменениями. Удаление передаётся отдельно: «id», «delete» и, если хочешь проверить, «title». Ничего не записано.",
            TextoAgente::InstruccionesDelInventario => "Эти пути заданы относительно «workspace» и передаются без изменений в «file_path». Не составляй абсолютные пути и не выходи за пределы папки: любой путь с «..» отклоняется.",
            TextoAgente::SinTitulo => "(без названия)",
            TextoAgente::IdentificadorNoValido => "«{campo}» не является допустимым идентификатором: «{valor}». Идентификаторы — это UUID, которые «mmcelt_read_mindmap» возвращает для каждого узла. Ничего не записано.",
            TextoAgente::IdentificadorInexistente => "В этой карте нет узла с идентификатором {id}. Прочитай её заново с помощью «mmcelt_read_mindmap»: возможно, узла больше нет или этот идентификатор относится к другой карте. Ничего не записано.",
            TextoAgente::IdentificadorDeOtroTitulo => "Идентификатор {id} принадлежит узлу «{titulo_real}», а не «{titulo}». Если карта изменилась, прочитай её заново с помощью «mmcelt_read_mindmap». Ничего не записано.",
            TextoAgente::TituloAmbiguo => "Название «{titulo}» носят несколько узлов этой карты (всего: {cuantos}), поэтому его недостаточно, чтобы указать один, и выбор не делается самостоятельно. Повтори вызов, указав в «{campo}» UUID нужного узла. Кандидаты: {candidatos}. Ничего не записано.",
            TextoAgente::ElDestino => "целевой файл",
            TextoAgente::ArchivoAjenoNoEsUnMapa => "«{nombre}» уже существует и не является интеллект-картой MMCelt. Файл не перезаписывается: если ты действительно хочешь писать туда, выбери другое имя или сначала убери этот файл.",
            TextoAgente::MapaConNodosSupervisados => "Этот файл уже содержит карту с узлами, проверенными человеком (затребованные исправления, отбрасывания или одобрения); их число: {nodos}. Создание новой карты поверх удалит их все. Используй «mmcelt_sync_ai_progress», чтобы обновить существующую карту, или создай новую по другому пути.",
            TextoAgente::MapaConNodosDeLaPersona => "Этот файл содержит карту с узлами, написанными не ИИ; их число: {nodos}. Создание новой карты поверх полностью заменит её. Используй «mmcelt_sync_ai_progress», чтобы добавить свою работу в существующую карту, или создай новую по другому пути.",
            TextoAgente::RutaVacia => "Путь к файлу не может быть пустым.",
            TextoAgente::TituloDelProyectoVacio => "Название проекта не может быть пустым.",
            TextoAgente::AutorPorDefecto => "Агент MCP",
            TextoAgente::MapaCreado => "Интеллект-карта создана в {ruta}, версия для ИИ — в {ruta_md}",
            TextoAgente::NoSePudoSerializar => "Не удалось сериализовать: {error}",
            TextoAgente::ArchivoNoEncontrado => "Файл не найден: {ruta}",
            TextoAgente::NoSePudoLeer => "Не удалось прочитать: {error}",
            TextoAgente::InstruccionesDeLasCorrecciones => "Немедленно выполни corrections_required и не иди ни по одному пути, помеченному как discarded. То, что указано в discarded_by_ai_pending_review, отклонил ИИ, и человек ещё может это проверить: не выдавай это за решение человека и не возобновляй по собственной инициативе. То, что указано в corrections_attended_pending_review, уже выполнено и ждёт проверки человеком: не переделывай это, если он не попросит снова.",
            TextoAgente::ValorNoReconocidoEnNodo => "{campo} «{valor}» в «{titulo}»",
            TextoAgente::MapaEnElMaximoDeNodos => "Карта достигла максимального числа узлов: {maximo}.",
            TextoAgente::SinIndicar => "(не указано)",
            TextoAgente::ConexionSinExtremo => "«{origen}» → «{destino}»: один из концов отсутствует или не существует в карте; укажи его название или UUID.",
            TextoAgente::ConexionConsigoMismo => "«{origen}» → «{destino}»: узел не соединяется сам с собой.",
            TextoAgente::ConexionConExtremoDescartado => "«{origen}» → «{destino}»: один из концов отброшен, а агент не открывает заново путь, отброшенный пользователем.",
            TextoAgente::ValorNoReconocidoEnConexion => "{campo} «{valor}» в «{origen}» → «{destino}»",
            TextoAgente::ConexionDuplicada => "«{origen}» → «{destino}»: такая связь уже была в карте и не дублируется.",
            TextoAgente::ConexionRechazadaPorElMapa => "«{origen}» → «{destino}»: карта её отклонила.",
            TextoAgente::NodoAusenteAlSincronizar => "Узла {id} нет в карте, которую предстояло синхронизировать. Ничего не записано.",
            TextoAgente::SincronizacionResumen => "Интеллект-карта синхронизирована, обновлений: {actualizaciones}. Пользователь может увидеть её в MMCelt.",
            TextoAgente::SincronizacionConexionesAnadidas => " Добавлено перекрёстных связей: {conexiones}.",
            TextoAgente::SincronizacionConexionesNoCreadas => " Внимание: эти перекрёстные связи не созданы: {lista}",
            TextoAgente::SincronizacionPadresNoEncontrados => " Внимание: этих «parent_title» не было в карте, поэтому их узлы помещены под корень: {lista}.",
            TextoAgente::SincronizacionValoresNoReconocidos => " Внимание: эти значения перечислений не распознаны и были проигнорированы или заменены значением по умолчанию: {lista}.",
            TextoAgente::BorradoDeLaRaiz => "Узел «{titulo}» является корнем карты и не может быть удалён. Ничего не записано.",
            TextoAgente::BorradoDeNodoConHijos => "У узла «{titulo}» есть дочерние узлы ({hijos}), поэтому его нельзя удалить. Сначала удали дочерние узлы или, если этот путь больше не нужен, пометь узел через «status» Descartado. Ничего не записано.",
            TextoAgente::BorradoDeNodoAjeno => "Узел «{titulo}» нельзя удалить: удаляются только узлы, созданные ИИ, которых не касался человек. Если этот путь больше не нужен, пометь узел через «status» Descartado; человек увидит это и решит. Ничего не записано.",
            TextoAgente::MarkdownAjeno => "«{nombre}» уже существует и был записан не MMCelt. Файл не перезаписывается: выбери другое имя для экспортируемого документа.",
            TextoAgente::MarkdownExportado => "Markdown экспортирован в {ruta}",
            TextoAgente::MetodoNoSoportado => "Метод не поддерживается: {metodo}",
            TextoAgente::RespuestaNoConvertible => "Не удалось преобразовать ответ в JSON",
            TextoAgente::PeticionDemasiadoGrande => "Запрос превышает предел безопасности в {limite} байт",
            TextoAgente::IdentificadorJsonRpcNoValido => "Поле «id» допускает только текст, число или null",
            TextoAgente::VersionJsonRpcNoValida => "Поле «jsonrpc» должно присутствовать и иметь значение «{version}»",
            TextoAgente::MetodoJsonRpcNoValido => "Поле «method» должно присутствовать и содержать имя метода в виде текста",
            TextoAgente::PeticionNoEsUnObjeto => "Запрос не является объектом JSON-RPC: {error}",
            TextoAgente::JsonMalFormado => "Некорректный JSON: {error}",
            TextoAgente::EspacioSinDefinir => "Для сервера не задана рабочая папка ({variable}), поэтому он не может ничего читать или записывать. Заново подключи агента из MMCelt через «{menu} → {opcion}», чтобы она была записана в его конфигурацию.",
            TextoAgente::EspacioInexistente => "Настроенная рабочая папка («{carpeta}») не существует на диске. Создай папку или обнови переменную окружения {variable}.",
            TextoAgente::EspacioIrresoluble => "Не удалось определить реальный путь рабочей папки («{carpeta}»): {error}",
            TextoAgente::IdentidadDeOtroEmplazamiento => "Папка сохраняет идентичность другого расположения. Подключи её заново из MMCelt, чтобы подтвердить перенос.",
            TextoAgente::MapaFueraDelProyecto => "Карта находится за пределами активного проекта.",
            TextoAgente::ReciboNoCreado => "Не удалось создать квитанцию: {error}",
            TextoAgente::RutaSinAntepasado => "Невозможно проверить, куда приведёт этот путь: ни одна из его папок не существует. Создай папку назначения внутри рабочей области и попробуй снова.",
            TextoAgente::RutaFueraDelEspacio => "Путь за пределами разрешённой рабочей области. Работать можно только внутри папки, назначенной агенту.",
            TextoAgente::CarpetaDeControlReservada => "Папка «.mmcelt» зарезервирована для служебных данных MMCelt и не может изменяться из инструмента MCP.",
            TextoAgente::CarpetaParaPersonasReservada => "Папка «{carpeta}» — рабочая папка человека с историей заданий, отправками и резервными копиями; её нельзя изменять из инструмента MCP. Записывай карты и их документы вне этой папки.",
            TextoAgente::RutaQueSubeDeCarpeta => "Путь не может содержать «..». Укажи путь внутри рабочей области.",
            TextoAgente::NombreConDosPuntos => "Имя файла или папки не может содержать двоеточие. В Windows это обозначает не файл, а скрытый поток данных внутри другого файла.",
            TextoAgente::NombreIngobernable => "Имя файла или папки не может заканчиваться точкой или пробелом и не может состоять только из точек. В Windows такие имена нельзя обработать или удалить обычными системными средствами.",
            TextoAgente::ExtensionNoPermitida => "Расширение не допускается для этой операции: «{extension}». Допускаются только: {admitidas}.",
            TextoAgente::CopiaDeSeguridadNoCreada => "Не удалось создать резервную копию: {error}",
            TextoAgente::CarpetaDestinoNoCreada => "Не удалось создать папку назначения: {error}",
            TextoAgente::ArchivoNoEscrito => "Не удалось записать файл: {error}",
            TextoAgente::PromptMaestro => r#"### 🤖 ИНСТРУКЦИЯ / МАСТЕР-ПРОМПТ ДЛЯ ПРЕВРАЩЕНИЯ ЛЮБОГО ПРОЕКТА В ИНТЕЛЛЕКТ-КАРТУ MMCELT

Скопируйте это сообщение и вставьте его в любую модель искусственного интеллекта (ChatGPT, Claude, Gemini, DeepSeek и т. д.) вместе с информацией о вашем проекте или разговоре:

---
"Выступи в роли информационного архитектора и стратега проектов. Мне нужно, чтобы ты проанализировал проект/документ/разговор, который я предоставлю ниже, и превратил его в структурированную интеллект-карту, совместимую с приложением MMCelt.

Если в проекте есть код, добавь к каждому узлу поле `file_path` с путём к соответствующему файлу или папке. Именно это позволяет затем пройти по карте до реального кода.

Сгенерируй ТОЛЬКО блок кода JSON со следующей точной структурой:

```json
{llave_abierta}
  "title": "Название проекта",
  "creator_vision": "Подробное объяснение того, что нужно отразить, и стратегическое видение",
  "project_goals": "Конкретные цели, этапы и ожидаемые результаты",
  "target_audience_or_context": "Целевая аудитория, пользователи или среда применения",
  "root_node": {llave_abierta}
    "title": "Центральная идея",
    "notes": "Центральное концептуальное описание",
    "children": [
      {llave_abierta}
        "title": "Опора 1: Техническая архитектура",
        "notes": "Подробности технической опоры...",
        "file_path": "src/backend/",
        "role": "PilarEstrategico",
        "status": "EnProgreso",
        "priority": "Alta",
        "tags": ["backend", "rust"],
        "children": [
          {llave_abierta}
            "title": "Какую базу данных использовать?",
            "notes": "Сравнить SQLite и PostgreSQL с учётом ожидаемой нагрузки",
            "role": "HipotesisDuda",
            "status": "DudaBloqueo",
            "priority": "Critica",
            "tags": ["database", "вопрос"]
          {llave_cerrada}
        ]
      {llave_cerrada},
      {llave_abierta}
        "title": "Опора 2: Бизнес-модель",
        "notes": "Стратегия монетизации и распространения",
        "role": "PilarEstrategico",
        "status": "Idea",
        "priority": "Media",
        "tags": ["бизнес"]
      {llave_cerrada}
    ]
  {llave_cerrada},
  "cross_connections": [
    {llave_abierta}
      "from_title": "Какую базу данных использовать?",
      "to_title": "Опора 2: Бизнес-модель",
      "label": "Стоимость хостинга влияет на цену",
      "relation_type": "Dependencia"
    {llave_cerrada}
  ]
{llave_cerrada}
```

Допустимые значения полей:
- `role`: "IdeaCentral", "PilarEstrategico", "Subtema", "HipotesisDuda", "AccionTarea", "RecursoHerramienta"
- `status`: "Idea", "Investigando", "EnProgreso", "DudaBloqueo", "Completado", "Descartado"
- `priority`: "Baja", "Media", "Alta", "Critica"
- `relation_type`: "Dependencia", "InspiradoPor", "Bloquea", "AlternativaA", "Sinergia"

Вот информация о моём проекте для преобразования:
[ВСТАВЬТЕ СЮДА ВАШ ТЕКСТ, КОД ИЛИ ОПИСАНИЕ ПРОЕКТА]"
---"#,
            TextoAgente::OrdenDeInicioPorConsola => "Прочитай стартовое досье `{referencia}` и следуй ему. Используй MCP, чтобы передавать ход работы обратно в карту.",
            TextoAgente::TituloPorDefectoDeUnMapaDeIa => "Проект ИИ",
            TextoAgente::AutorPorDefectoDeUnMapaDeIa => "ИИ-помощник",
            TextoAgente::TituloPorDefectoDeUnEsquemaImportado => "Импортированная ментальная карта",
        }
    }

    /// Plantillas en chino simplificado.
    fn chino_simplificado(self) -> &'static str {
        match self {
            TextoAgente::CatalogoAyudaCampoRuta => "文件路径，相对于 MMCelt 的工作区。不接受超出工作区的路径。",
            TextoAgente::CatalogoInformacionDelEspacio => "返回授权的工作文件夹及其中包含的思维导图（.mmcelt）列表。请在调用任何其他工具之前先调用它：它返回的路径就是需要原样填入 «file_path» 的路径。它不会修改任何内容。",
            TextoAgente::CatalogoCrearMapa => "创建并保存一个新的 MMCelt 思维导图（.mmcelt）及其为 AI 优化的 Markdown 文件（.md）。",
            TextoAgente::CatalogoNombreDelAgenteQueCrea => "将返回该导图的智能体名称，例如 Claude Code、ChatGPT Codex 或 Gemini Antigravity。",
            TextoAgente::CatalogoTrabajoTerminado => "仅在你的最后一次交付、完成全部工作时将其设为 true。在此之前，MMCelt 会锁定导图，以免用户与你同时编辑。",
            TextoAgente::CatalogoTituloDelProyecto => "项目标题",
            TextoAgente::CatalogoVisionDelCreador => "用户希望表达的内容以及项目愿景",
            TextoAgente::CatalogoObjetivosDelProyecto => "期望的目标和交付成果",
            TextoAgente::CatalogoPublicoObjetivo => "目标受众或应用场景",
            TextoAgente::CatalogoDatosDelMapa => "导图本身。包含带有层级结构的 «root_node»，以及在需要时的 «cross_connections»。",
            TextoAgente::CatalogoNodoRaiz => "根节点。每个节点可包含：title、notes、file_path（代码文件路径）、role、status、priority、tags 和 children。«review_status» 和 «correction_feedback» 字段在此处会被丢弃：由智能体创建的导图整体视为 AI 的工作，修正由用户在程序中填写。",
            TextoAgente::CatalogoConexionesAlCrear => "不同分支之间的关系，通过标题表示：from_title、to_title、label 和 relation_type（Dependencia、InspiradoPor、Bloquea、AlternativaA 或 Sinergia）。",
            TextoAgente::CatalogoLeerMapa => "读取 MMCelt 思维导图（.mmcelt 或 .md），返回其层级结构、备注、未解决的疑问和连接。每个节点都带有其 «id»：这是 «mmcelt_sync_ai_progress» 在标题重复时用来无歧义地指定节点的 UUID。每条连接同时提供两种形式——«from» 和 «to» 为 UUID，«from_title» 和 «to_title» 为标题——因此之后写入时无需手动对照表格。",
            TextoAgente::CatalogoCorreccionesHumanas => "获取人类用户在思维导图中做出的修正、指示和决定，以调整工作方向。",
            TextoAgente::CatalogoSincronizar => "扩展一个已存在的思维导图：更新节点并添加你自己的节点，包括其角色、标签和交叉连接。这是在不替换的前提下充实用户导图的工具；«mmcelt_create_mindmap» 仅用于新导图。节点可以通过 UUID 或标题来指定：请尽可能使用 «mmcelt_read_mindmap» 返回的 UUID，因为标题会重复，而重复的标题会导致调用被拒绝，而不是由程序自行选择。你添加的内容会被标记为 AI 生成，不会移动任何节点，只能删除你自己创建、无人改动过且没有子节点的节点，也不会重新开启用户已舍弃的任何路径。",
            TextoAgente::CatalogoNombreDelAgenteQueModifica => "返回此次修改的智能体名称。",
            TextoAgente::CatalogoActualizacionesDeNodos => "要更新的节点。每个条目通过 «id»、«title» 或两者来指定其节点；至少需提供其中之一。如果导图中不存在该标题，则会在 «parent_id» 或 «parent_title» 下创建该节点；若两者都未提供，则挂在根节点下。如果某个标题对应多个节点，整个调用会被拒绝且不写入任何内容，响应中会列出各候选节点及其 UUID：此时请使用 «id» 重新调用。若只想添加连接，请发送空列表。",
            TextoAgente::CatalogoIdDelNodo => "节点的 UUID，与 «mmcelt_read_mindmap» 返回的一致。这是指定节点的无歧义方式，也是标题重复时唯一可用的方式。如果导图中不存在该 UUID，调用会被拒绝：不会创建任何内容。",
            TextoAgente::CatalogoTituloDelNodo => "节点标题。只要它在导图中唯一，单独使用即可。如果与 «id» 一起提供，它必须是该节点的标题：不一致时调用会被拒绝。如果没有任何节点使用该标题，则会创建一个新节点。",
            TextoAgente::CatalogoIdDelPadre => "仅当节点为新节点时：其所属父节点的 UUID。优先于 «parent_title»。",
            TextoAgente::CatalogoTituloDelPadre => "仅当节点为新节点时：其所属父节点的标题。如果没有节点使用该标题，新节点会挂在根节点下，并在 «parents_not_found» 中提示；如果有多个节点使用该标题，调用会被拒绝。",
            TextoAgente::CatalogoEstadoDelNodo => "Idea、Investigando、EnProgreso、DudaBloqueo、Completado 或 Descartado。",
            TextoAgente::CatalogoPrioridadDelNodo => "Baja、Media、Alta 或 Critica。",
            TextoAgente::CatalogoRolDelNodo => "IdeaCentral、PilarEstrategico、Subtema、HipotesisDuda、AccionTarea 或 RecursoHerramienta。不在列表中的值会被拒绝并给出提示：程序不会猜测。",
            TextoAgente::CatalogoEtiquetasDelNodo => "主题标签。会添加到节点已有的标签中；绝不会替换用户设置的标签。",
            TextoAgente::CatalogoRutaDeCodigoDelNodo => "节点对应的代码文件路径，相对于项目根目录。",
            TextoAgente::CatalogoNuevoTituloDelNodo => "为由 «id» 指定的节点设置的新标题，重命名时必须提供 «id»；新标题不能为空。如果同时发送 «title»，它仍是当前标题，用于核对 UUID。重命名算作 AI 的更改：如果用户已批准该节点，它将重新等待用户审核。",
            TextoAgente::CatalogoEtiquetasQueQuitar => "要从节点移除的标签，不区分大小写。节点没有的标签会被忽略，来源标签 «ia_progress» 始终保留。同一标签不能同时出现在 «tags» 和 «remove_tags» 中。移除标签与添加标签一样，算作 AI 的更改。",
            TextoAgente::CatalogoBorrarElNodo => "设为 true 可删除由 «id» 指定的节点。仅允许删除由 AI 创建、无人改动过且没有子节点的节点（审核状态为 «GeneradoPorIA»，也没有用户的修正），并且除 «title» 外不能带其他字段。它的交叉连接也会一并删除。其他情况下请不要删除：用 «status» Descartado 标记它，由用户决定。",
            TextoAgente::CatalogoConexionesAlSincronizar => "不同分支之间的关系。每一端可通过其 UUID（«from_id»、«to_id»）或其标题（«from_title»、«to_title»）指定，也可两者同时提供，此时二者必须一致。连接在 «node_updates» 之后解析，因此可以指向本次调用中新建的节点。如果某一端有歧义、UUID 不存在或 UUID 与其标题不符，整个调用会被拒绝且不写入任何内容。以下连接会被逐条舍弃，并在 «connections_not_created» 中说明：引用了不存在的标题、将节点连接到自身、涉及已舍弃的节点，或重复了已有的关系。",
            TextoAgente::CatalogoIdDeOrigen => "起始节点的 UUID，与 «mmcelt_read_mindmap» 返回的一致。优先于 «from_title»。",
            TextoAgente::CatalogoIdDeDestino => "目标节点的 UUID。优先于 «to_title»。",
            TextoAgente::CatalogoTituloDeOrigen => "起始节点的标题。只要它在导图中唯一，单独使用即可。",
            TextoAgente::CatalogoTituloDeDestino => "目标节点的标题。只要它在导图中唯一，单独使用即可。",
            TextoAgente::CatalogoMotivoDeLaRelacion => "它们之间为何存在关联。",
            TextoAgente::CatalogoTipoDeRelacion => "Dependencia、InspiradoPor、Bloquea、AlternativaA 或 Sinergia。",
            TextoAgente::CatalogoExportarMarkdown => "将 .mmcelt 思维导图文件转换为面向 AI 的增强版 Markdown 文档。",
            TextoAgente::SaludoRecorrido => "常规流程：用 «mmcelt_workspace_info» 查看有哪些导图，用 «mmcelt_read_mindmap» 读取其中一个，用 «mmcelt_get_human_feedback» 了解用户的修正——请遵守这些修正，不要沿任何已舍弃的路径继续——再用 «mmcelt_sync_ai_progress» 将你的进展写回同一个文件。",
            TextoAgente::SaludoConCarpeta => "MMCelt 是一款思维导图程序，用户通过它来指导和监督你的工作。\n\n授权的工作文件夹：{carpeta}\n\n你只能在该文件夹内读写。你在 «file_path» 中发送的路径相对于该文件夹，且不能包含 «..»。不要编造路径：请先调用 «mmcelt_workspace_info»，它会返回授权文件夹以及可访问的 «.mmcelt» 导图列表，然后原样使用它返回的路径。\n\n{recorrido}",
            TextoAgente::SaludoSinCarpeta => "MMCelt 是一款思维导图程序，用户通过它来指导和监督你的工作。\n\n目前**尚未定义工作文件夹**，因此本服务器无法读写任何内容，并会拒绝任何文件操作。不要假设任何路径。该文件夹由环境变量 {variable} 定义，MMCelt 会在通过 «{menu} → {opcion}» 连接此智能体时将其写入智能体的配置；请告诉用户从那里重新连接智能体并重启它。\n\n定义之后，«mmcelt_workspace_info» 会告诉你是哪个文件夹以及其中有哪些导图。{recorrido}",
            TextoAgente::LlamadaSinNombre => "缺少 «name»，或其不是文本",
            TextoAgente::ArgumentosNoSonUnObjeto => "«arguments» 必须是 JSON 对象",
            TextoAgente::RespuestaNoComponible => "无法生成响应：{error}",
            TextoAgente::ArgumentosNoValidos => "参数无效：{error}",
            TextoAgente::HerramientaDesconocida => "未知工具：{nombre}",
            TextoAgente::ActualizacionSinIdentidad => "第 {numero} 条更新必须提供非空的 «id» 或 «title»",
            TextoAgente::OrigenDeConexionSinIdentidad => "第 {numero} 条连接的起点必须提供非空的标识符或标题",
            TextoAgente::DestinoDeConexionSinIdentidad => "第 {numero} 条连接的终点必须提供非空的标识符或标题",
            TextoAgente::NuevoTituloSinId => "第 {numero} 条更新包含 «new_title» 但没有 «id»。要重命名节点，必须用 «mmcelt_read_mindmap» 返回的 UUID 指定它。未写入任何内容。",
            TextoAgente::NuevoTituloVacio => "第 {numero} 条更新的 «new_title» 为空：节点不能没有标题。未写入任何内容。",
            TextoAgente::EtiquetaParaAnadirYQuitar => "第 {numero} 条更新同时要求添加和移除标签 «{etiqueta}»（在 «tags» 和 «remove_tags» 中）。请二选一。未写入任何内容。",
            TextoAgente::BorradoSinId => "第 {numero} 条更新要求 «delete» 但没有 «id»。要删除节点，必须用 «mmcelt_read_mindmap» 返回的 UUID 指定它。未写入任何内容。",
            TextoAgente::BorradoConOtrosCampos => "第 {numero} 条更新要求 «delete» 的同时还带有其他更改。删除必须单独发送：«id»、«delete»，如需核对可加 «title»。未写入任何内容。",
            TextoAgente::InstruccionesDelInventario => "这些路径相对于 «workspace»，请原样填入 «file_path»。不要拼接绝对路径，也不要离开该文件夹：任何包含 «..» 的路径都会被拒绝。",
            TextoAgente::SinTitulo => "（无标题）",
            TextoAgente::IdentificadorNoValido => "«{campo}» 不是有效的标识符：«{valor}»。标识符是 «mmcelt_read_mindmap» 为每个节点返回的 UUID。未写入任何内容。",
            TextoAgente::IdentificadorInexistente => "此导图中没有标识符为 {id} 的节点。请用 «mmcelt_read_mindmap» 重新读取：该节点可能已不存在，或该标识符属于另一个导图。未写入任何内容。",
            TextoAgente::IdentificadorDeOtroTitulo => "标识符 {id} 对应的节点是 «{titulo_real}»，而不是 «{titulo}»。如果导图已更改，请用 «mmcelt_read_mindmap» 重新读取。未写入任何内容。",
            TextoAgente::TituloAmbiguo => "标题 «{titulo}» 对应此导图中的 {cuantos} 个节点，因此不足以指定其中一个，程序也不会自行选择。请重新调用，并在 «{campo}» 中填入你想要的节点的 UUID。候选节点：{candidatos}。未写入任何内容。",
            TextoAgente::ElDestino => "目标文件",
            TextoAgente::ArchivoAjenoNoEsUnMapa => "«{nombre}» 已存在且不是 MMCelt 思维导图。不会覆盖它：如果你确实想写到那里，请换一个名称，或先移走该文件。",
            TextoAgente::MapaConNodosSupervisados => "该文件已包含一个导图，其中有 {nodos} 个经用户审阅的节点（要求的修正、舍弃或批准）。在其上创建新导图会将它们全部删除。请使用 «mmcelt_sync_ai_progress» 更新现有导图，或在其他路径创建新导图。",
            TextoAgente::MapaConNodosDeLaPersona => "该文件包含一个导图，其中有 {nodos} 个不是由 AI 编写的节点。在其上创建新导图会将其整体替换。请使用 «mmcelt_sync_ai_progress» 将你的工作添加到现有导图中，或在其他路径创建新导图。",
            TextoAgente::RutaVacia => "文件路径不能为空。",
            TextoAgente::TituloDelProyectoVacio => "项目标题不能为空。",
            TextoAgente::AutorPorDefecto => "MCP 智能体",
            TextoAgente::MapaCreado => "思维导图已创建于 {ruta}，AI 版本位于 {ruta_md}",
            TextoAgente::NoSePudoSerializar => "无法序列化：{error}",
            TextoAgente::ArchivoNoEncontrado => "未找到文件：{ruta}",
            TextoAgente::NoSePudoLeer => "无法读取：{error}",
            TextoAgente::InstruccionesDeLasCorrecciones => "请立即遵守 corrections_required，不要沿任何标记为 discarded 的路径继续。discarded_by_ai_pending_review 中的内容是 AI 放弃的，用户仍可审阅：不要把它说成用户的决定，也不要自行重新启用。corrections_attended_pending_review 中的内容已经处理，正在等待用户审阅：除非用户再次要求，否则不要重做。",
            TextoAgente::ValorNoReconocidoEnNodo => "{campo} «{valor}»（位于 «{titulo}»）",
            TextoAgente::MapaEnElMaximoDeNodos => "导图已达到 {maximo} 个节点的上限。",
            TextoAgente::SinIndicar => "（未指定）",
            TextoAgente::ConexionSinExtremo => "«{origen}» → «{destino}»：缺少一端或该端在导图中不存在；请提供其标题或 UUID。",
            TextoAgente::ConexionConsigoMismo => "«{origen}» → «{destino}»：节点不能连接到自身。",
            TextoAgente::ConexionConExtremoDescartado => "«{origen}» → «{destino}»：其中一端已被舍弃，智能体不会重新开启用户已舍弃的路径。",
            TextoAgente::ValorNoReconocidoEnConexion => "{campo} «{valor}»（位于 «{origen}» → «{destino}»）",
            TextoAgente::ConexionDuplicada => "«{origen}» → «{destino}»：该关系已存在于导图中，不会重复创建。",
            TextoAgente::ConexionRechazadaPorElMapa => "«{origen}» → «{destino}»：导图拒绝了该连接。",
            TextoAgente::NodoAusenteAlSincronizar => "节点 {id} 不在待同步的导图中。未写入任何内容。",
            TextoAgente::SincronizacionResumen => "思维导图已同步，共 {actualizaciones} 条更新。用户可以在 MMCelt 中查看。",
            TextoAgente::SincronizacionConexionesAnadidas => "已添加 {conexiones} 条交叉连接。",
            TextoAgente::SincronizacionConexionesNoCreadas => "注意：以下交叉连接未创建：{lista}",
            TextoAgente::SincronizacionPadresNoEncontrados => "注意：以下 «parent_title» 在导图中不存在，因此其节点已挂在根节点下：{lista}。",
            TextoAgente::SincronizacionValoresNoReconocidos => "注意：以下枚举值未被识别，已被忽略或回退为默认值：{lista}。",
            TextoAgente::BorradoDeLaRaiz => "节点 «{titulo}» 是导图的根节点，不能删除。未写入任何内容。",
            TextoAgente::BorradoDeNodoConHijos => "节点 «{titulo}» 有 {hijos} 个子节点，不能删除。请先删除其子节点；如果这条路径已不再有用，请用 «status» Descartado 标记它。未写入任何内容。",
            TextoAgente::BorradoDeNodoAjeno => "节点 «{titulo}» 不能删除：只能删除由 AI 创建且无人改动过的节点。如果这条路径已不再有用，请用 «status» Descartado 标记它；用户会看到并作出决定。未写入任何内容。",
            TextoAgente::MarkdownAjeno => "«{nombre}» 已存在且不是由 MMCelt 编写的。不会覆盖它：请为导出的文档换一个名称。",
            TextoAgente::MarkdownExportado => "Markdown 已导出到 {ruta}",
            TextoAgente::MetodoNoSoportado => "不支持的方法：{metodo}",
            TextoAgente::RespuestaNoConvertible => "无法将响应转换为 JSON",
            TextoAgente::PeticionDemasiadoGrande => "请求超过了 {limite} 字节的安全上限",
            TextoAgente::IdentificadorJsonRpcNoValido => "«id» 字段只接受文本、数字或 null",
            TextoAgente::VersionJsonRpcNoValida => "«jsonrpc» 字段必须存在且值为 «{version}»",
            TextoAgente::MetodoJsonRpcNoValido => "«method» 字段必须存在，且为文本形式的方法名",
            TextoAgente::PeticionNoEsUnObjeto => "请求不是 JSON-RPC 对象：{error}",
            TextoAgente::JsonMalFormado => "JSON 格式错误：{error}",
            TextoAgente::EspacioSinDefinir => "服务器未定义工作文件夹（{variable}），因此无法读写任何内容。请在 MMCelt 中通过 «{menu} → {opcion}» 重新连接智能体，以便将其写入智能体的配置。",
            TextoAgente::EspacioInexistente => "配置的工作文件夹（«{carpeta}»）在磁盘上不存在。请创建该文件夹或更新环境变量 {variable}。",
            TextoAgente::EspacioIrresoluble => "无法解析工作文件夹（«{carpeta}»）：{error}",
            TextoAgente::IdentidadDeOtroEmplazamiento => "该文件夹保留着另一位置的身份信息。请从 MMCelt 重新连接它以确认迁移。",
            TextoAgente::MapaFueraDelProyecto => "该导图位于当前项目之外。",
            TextoAgente::ReciboNoCreado => "无法创建回执：{error}",
            TextoAgente::RutaSinAntepasado => "无法确定该路径最终会指向哪里：它的所有文件夹都不存在。请在工作区内创建目标文件夹后重试。",
            TextoAgente::RutaFueraDelEspacio => "路径超出了允许的工作区。只允许在分配给智能体的文件夹内操作。",
            TextoAgente::CarpetaDeControlReservada => "«.mmcelt» 文件夹保留给 MMCelt 的控制数据，不能通过 MCP 工具修改。",
            TextoAgente::CarpetaParaPersonasReservada => "«{carpeta}» 文件夹是用户的工作文件夹，存放任务历史、发送记录和备份，不能通过 MCP 工具修改。请把导图及其文档写在该文件夹之外。",
            TextoAgente::RutaQueSubeDeCarpeta => "路径不能包含 «..»。请提供工作区内的路径。",
            TextoAgente::NombreConDosPuntos => "文件或文件夹的名称不能包含冒号。在 Windows 中，这表示的不是文件，而是隐藏在另一个文件中的数据流。",
            TextoAgente::NombreIngobernable => "文件或文件夹的名称不能以句点或空格结尾，也不能仅由句点组成。在 Windows 中，此类名称无法用系统常用工具管理或删除。",
            TextoAgente::ExtensionNoPermitida => "此操作不允许的扩展名：«{extension}»。仅接受：{admitidas}。",
            TextoAgente::CopiaDeSeguridadNoCreada => "无法创建备份副本：{error}",
            TextoAgente::CarpetaDestinoNoCreada => "无法创建目标文件夹：{error}",
            TextoAgente::ArchivoNoEscrito => "无法写入文件：{error}",
            TextoAgente::PromptMaestro => r#"### 🤖 将任何项目转换为 MMCELT 思维导图的指令 / 主提示词

将此消息连同你的项目或对话信息一起复制并粘贴到任意人工智能模型（ChatGPT、Claude、Gemini、DeepSeek 等）中：

---
"请扮演信息架构师和项目策略师。我需要你分析我接下来提供的项目/文档/对话，并将其转换为结构化的、与 MMCelt 应用兼容的思维导图。

如果项目包含代码，请为每个节点添加 `file_path` 字段，填写其对应的文件或文件夹路径。这样之后就能沿着导图找到真实的代码。

请只生成一个 JSON 代码块，并严格采用以下结构：

```json
{llave_abierta}
  "title": "项目名称",
  "creator_vision": "详细说明想要表达的内容和战略愿景",
  "project_goals": "具体目标、里程碑和预期成果",
  "target_audience_or_context": "目标受众、用户或应用环境",
  "root_node": {llave_abierta}
    "title": "核心理念",
    "notes": "核心概念描述",
    "children": [
      {llave_abierta}
        "title": "支柱 1：技术架构",
        "notes": "技术支柱的详细信息...",
        "file_path": "src/backend/",
        "role": "PilarEstrategico",
        "status": "EnProgreso",
        "priority": "Alta",
        "tags": ["backend", "rust"],
        "children": [
          {llave_abierta}
            "title": "使用哪种数据库？",
            "notes": "根据预期负载评估 SQLite 与 PostgreSQL",
            "role": "HipotesisDuda",
            "status": "DudaBloqueo",
            "priority": "Critica",
            "tags": ["database", "疑问"]
          {llave_cerrada}
        ]
      {llave_cerrada},
      {llave_abierta}
        "title": "支柱 2：商业模式",
        "notes": "变现与分发策略",
        "role": "PilarEstrategico",
        "status": "Idea",
        "priority": "Media",
        "tags": ["商业"]
      {llave_cerrada}
    ]
  {llave_cerrada},
  "cross_connections": [
    {llave_abierta}
      "from_title": "使用哪种数据库？",
      "to_title": "支柱 2：商业模式",
      "label": "托管成本会影响价格",
      "relation_type": "Dependencia"
    {llave_cerrada}
  ]
{llave_cerrada}
```

各字段的有效值：
- `role`: "IdeaCentral", "PilarEstrategico", "Subtema", "HipotesisDuda", "AccionTarea", "RecursoHerramienta"
- `status`: "Idea", "Investigando", "EnProgreso", "DudaBloqueo", "Completado", "Descartado"
- `priority`: "Baja", "Media", "Alta", "Critica"
- `relation_type`: "Dependencia", "InspiradoPor", "Bloquea", "AlternativaA", "Sinergia"

以下是我需要转换的项目信息：
[在此粘贴你的文本、代码或项目描述]"
---"#,
            TextoAgente::OrdenDeInicioPorConsola => "请阅读并遵循启动文件 `{referencia}`。使用 MCP 将进展回传到导图。",
            TextoAgente::TituloPorDefectoDeUnMapaDeIa => "AI 项目",
            TextoAgente::AutorPorDefectoDeUnMapaDeIa => "AI 助手",
            TextoAgente::TituloPorDefectoDeUnEsquemaImportado => "导入的思维导图",
        }
    }
}

/// Compone un texto para el agente sustituyendo cada marcador `{nombre}` por su valor.
///
/// Es el único sitio donde se componen los textos de [`TextoAgente`]. La sustitución se hace
/// en una sola pasada sobre la plantilla: el valor insertado no se vuelve a examinar, así que un
/// título o una ruta del usuario que contengan llaves —`{id}`, por ejemplo— salen tal cual y no
/// se confunden con un marcador. Una llave sin marcador conocido también se conserva.
///
/// # Parámetros
/// - `texto`: el texto que se quiere decir.
/// - `idioma`: el idioma de la persona.
/// - `datos`: pares `(nombre del marcador, valor)`; el nombre va sin llaves.
///
/// # Devuelve
/// El texto listo para entregar al agente.
pub fn componer_para_el_agente(
    texto: TextoAgente,
    idioma: Idioma,
    datos: &[(&str, &str)],
) -> String {
    let plantilla = texto.en(idioma);
    let mut compuesto = String::with_capacity(plantilla.len());
    let mut resto = plantilla;
    while let Some(apertura) = resto.find('{') {
        compuesto.push_str(&resto[..apertura]);
        let tras_apertura = &resto[apertura + 1..];
        let sustitucion = tras_apertura.find('}').and_then(|cierre| {
            let nombre = &tras_apertura[..cierre];
            datos
                .iter()
                .find(|(clave, _)| *clave == nombre)
                .map(|(_, valor)| (cierre, *valor))
        });
        match sustitucion {
            Some((cierre, valor)) => {
                compuesto.push_str(valor);
                resto = &tras_apertura[cierre + 1..];
            }
            None => {
                compuesto.push('{');
                resto = tras_apertura;
            }
        }
    }
    compuesto.push_str(resto);
    compuesto
}

#[cfg(test)]
mod pruebas {
    use super::{Idioma, Texto};
    use crate::conectores::IdAgente;

    /// Cada agente con consola tiene su propia descripción, distinta de las demás en cada
    /// idioma, y las identidades históricas no tienen ninguna.
    #[test]
    fn cada_agente_con_consola_tiene_su_propia_descripcion() {
        let con_consola = [IdAgente::ClaudeCode, IdAgente::CodexCli, IdAgente::Agy];
        for idioma in Idioma::TODOS {
            let descripciones: std::collections::HashSet<&str> = con_consola
                .iter()
                .filter_map(|agente| Texto::descripcion_del_agente(*agente))
                .map(|texto| texto.en(idioma))
                .collect();
            assert_eq!(descripciones.len(), con_consola.len(), "{idioma:?}");
        }
        assert_eq!(Texto::descripcion_del_agente(IdAgente::Cursor), None);
    }
}
