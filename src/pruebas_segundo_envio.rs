//! Pruebas de cómo llega el segundo encargo a la conversación que el agente ya tiene abierta.
//!
//! Ninguna abre una consola ni lanza Codex: el ejecutor y la cola son falsos y anotan lo que se
//! les pide. Tampoco necesitan red, cuenta ni modelo.

use crate::conectores::IdAgente;
use crate::error::{AppError, AppResult, MotivoAgenteNoDisponible};
use crate::lanzador_agentes::escucha::cola_de_codex::{
    argumentos_de_la_cola, interpretar_la_salida, ColaDeCodex, ResultadoDeLaCola,
};
use crate::lanzador_agentes::escucha::consolas::{estado_por_el_proceso, ConsolasAbiertas};
use crate::lanzador_agentes::escucha::decision::{
    argumentos_de_conversacion_nueva, argumentos_para_reanudar, decidir_el_camino,
    si_nadie_recoge_el_encargo, CaminoDelEnvio, EstadoDeLaConsola, EstadoDeLaEscucha,
    TrasNoRecogerlo,
};
use crate::lanzador_agentes::escucha::disco::{
    carpeta_del_agente, dejar_el_encargo, encargos_presentes, escribir_la_presencia,
    guardar_la_conversacion, leer_la_conversacion, recoger_el_encargo, retirar_el_encargo,
    Retirada,
};
use crate::lanzador_agentes::escucha::entrega::PlazosDeLaBandeja;
use crate::lanzador_agentes::escucha::espera::encargo_nuevo;
use crate::lanzador_agentes::escucha::protocolo::{
    latido_reciente, IdentificadorDeConversacion, Presencia,
    ANTIGUEDAD_MAXIMA_DEL_LATIDO_EN_SEGUNDOS, CARPETA_DE_LOS_ENCARGOS, CARPETA_DE_LOS_RECOGIDOS,
    CARPETA_DE_LOS_RETIRADOS, VERSION_DEL_FORMATO,
};
use crate::lanzador_agentes::escucha::{aviso_de_la_entrega, entregar, Entrega, MediosDeEntrega};
use crate::lanzador_agentes::{
    EjecutableConfirmado, EjecutorDeConsola, OrdenCli, ResultadoLanzamiento,
};
use crate::proyecto_trabajo::ContextoProyecto;
use crate::sesiones_agentes::SesionPreparada;
use crate::textos::{Idioma, Texto};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// El pid que devuelve la consola falsa.
const PID_DE_LA_CONSOLA_FALSA: u32 = 4242;

/// Antigüedad de un latido que ya no vale: un minuto, bastante más que el límite.
const SEGUNDOS_DE_UN_LATIDO_VIEJO: i64 = 60;

/// Un hilo de Codex de prueba, con la forma de un UUID.
const HILO_DE_PRUEBA: &str = "019a0000-0000-7000-8000-000000000001";

/// Plazos para cuando se espera que alguien recoja el encargo: holgados para una máquina
/// virtual lenta, porque la prueba termina en cuanto se recoge.
const PLAZOS_HOLGADOS: PlazosDeLaBandeja = PlazosDeLaBandeja {
    para_que_empiece_a_esperar: Duration::from_secs(10),
    de_recogida: Duration::from_secs(10),
    cadencia: Duration::from_millis(10),
};

/// Plazos para cuando nadie va a recoger el encargo: la prueba los agota enteros.
const PLAZOS_CORTOS: PlazosDeLaBandeja = PlazosDeLaBandeja {
    para_que_empiece_a_esperar: Duration::from_millis(200),
    de_recogida: Duration::from_millis(200),
    cadencia: Duration::from_millis(10),
};

/// Lo más que espera la espera simulada a que llegue un encargo: el mismo margen holgado.
const PLAZO_DEL_QUE_RECOGE: Duration = Duration::from_secs(10);

/// Cada cuánto mira la espera simulada su bandeja.
const CADENCIA_DEL_QUE_RECOGE: Duration = Duration::from_millis(5);

/// Lo que tarda el agente simulado en dejar su espera con la consola ya abierta.
const RETRASO_DE_LA_ESPERA: Duration = Duration::from_millis(200);

/// Una consola que no abre nada: anota cada orden que recibe y cada consola que se le anota, y
/// dice de su estado lo que la prueba le haya puesto.
#[derive(Default)]
struct ConsolaQueAnota {
    ordenes: RefCell<Vec<OrdenCli>>,
    estado: Cell<EstadoDeLaConsola>,
    anotadas: RefCell<Vec<(PathBuf, IdAgente, u32)>>,
}

impl ConsolasAbiertas for ConsolaQueAnota {
    fn anotar(&self, raiz: &Path, agente: IdAgente, pid: u32) {
        self.anotadas
            .borrow_mut()
            .push((raiz.to_path_buf(), agente, pid));
    }

    fn estado(&self, _raiz: &Path, _agente: IdAgente) -> EstadoDeLaConsola {
        self.estado.get()
    }
}

/// Una consola falsa cuyo registro dice `estado`.
fn consola_en(estado: EstadoDeLaConsola) -> ConsolaQueAnota {
    let consola = ConsolaQueAnota::default();
    consola.estado.set(estado);
    consola
}

impl EjecutorDeConsola for ConsolaQueAnota {
    fn abrir(&self, orden: &OrdenCli) -> crate::error::AppResult<ResultadoLanzamiento> {
        self.ordenes.borrow_mut().push(orden.clone());
        Ok(ResultadoLanzamiento {
            pid: PID_DE_LA_CONSOLA_FALSA,
        })
    }
}

impl ConsolaQueAnota {
    /// Los argumentos de la única orden recibida.
    fn argumentos_de_la_unica(&self) -> Vec<String> {
        let ordenes = self.ordenes.borrow();
        assert_eq!(ordenes.len(), 1, "se esperaba una sola consola");
        ordenes[0].argumentos.clone()
    }
}

/// Una cola de Codex que no lanza nada: anota la orden y responde lo que se le diga.
struct ColaQueResponde {
    respuesta: ResultadoDeLaCola,
    ordenes: RefCell<Vec<OrdenCli>>,
}

impl ColaQueResponde {
    fn nueva(respuesta: ResultadoDeLaCola) -> Self {
        Self {
            respuesta,
            ordenes: RefCell::new(Vec::new()),
        }
    }
}

impl ColaDeCodex for ColaQueResponde {
    fn encolar(&self, orden: &OrdenCli) -> ResultadoDeLaCola {
        self.ordenes.borrow_mut().push(orden.clone());
        self.respuesta.clone()
    }
}

/// Lo que hace falta para entregar un encargo a `agente` en un proyecto temporal.
struct EnvioDePrueba {
    carpeta: PathBuf,
    contexto: ContextoProyecto,
    sesion: SesionPreparada,
    ejecutable: EjecutableConfirmado,
}

impl EnvioDePrueba {
    fn nuevo(agente: IdAgente, nombre: &str) -> Self {
        let (carpeta, contexto, mut borrador) = super::datos_de_expediente(nombre);
        borrador.agente = agente;
        let prompt = super::prompt_de_sesion(&borrador);
        let sesion = crate::sesiones_agentes::preparar_sesion(
            &contexto,
            std::path::Path::new("mapa.mmcelt"),
            &prompt,
        )
        .expect("preparar la sesión");
        let programa = std::env::current_exe().expect("localizar el ejecutable de pruebas");
        let mut detectado = super::agente_cli_para_vista_previa(programa);
        detectado.id = agente;
        let ejecutable = crate::lanzador_agentes::confirmar_ejecutable(&detectado, contexto.raiz())
            .expect("confirmar el ejecutable de pruebas");
        Self {
            carpeta,
            contexto,
            sesion,
            ejecutable,
        }
    }

    /// La carpeta de conversación del agente en este proyecto.
    fn carpeta_del(&self, agente: IdAgente) -> PathBuf {
        carpeta_del_agente(self.contexto.raiz(), agente).expect("agente con consola")
    }

    /// Deja un latido de una espera con la marca de tiempo `latido`.
    fn dejar_un_latido(&self, agente: IdAgente, latido: jiff::Timestamp) {
        escribir_un_latido(self.contexto.raiz(), &self.carpeta_del(agente), latido);
    }

    /// Anota `identificador` como la conversación del agente.
    fn anotar(&self, agente: IdAgente, identificador: &str) {
        let identificador =
            IdentificadorDeConversacion::nuevo(identificador).expect("identificador válido");
        guardar_la_conversacion(
            self.contexto.raiz(),
            &self.carpeta_del(agente),
            &identificador,
        )
        .expect("anotar la conversación");
    }

    /// Entrega el encargo con la consola y la cola dadas, con plazos holgados.
    fn entregar(
        &self,
        agente: IdAgente,
        consola: &ConsolaQueAnota,
        cola: Option<&dyn ColaDeCodex>,
    ) -> Entrega {
        entregar_con(self, agente, consola, cola, PLAZOS_HOLGADOS).expect("entregar el encargo")
    }
}

/// Entrega el encargo de `envio` con la consola, la cola y los plazos dados.
fn entregar_con(
    envio: &EnvioDePrueba,
    agente: IdAgente,
    consola: &ConsolaQueAnota,
    cola: Option<&dyn ColaDeCodex>,
    plazos: PlazosDeLaBandeja,
) -> AppResult<Entrega> {
    let medios = MediosDeEntrega {
        ejecutor: consola,
        consolas: consola,
        cola,
        plazos,
        idioma: Idioma::Espanol,
    };
    entregar(
        &medios,
        agente,
        envio.ejecutable.clone(),
        &envio.contexto,
        &envio.sesion,
    )
}

/// Escribe en `carpeta` el latido de una espera con la marca de tiempo `latido`.
fn escribir_un_latido(raiz: &Path, carpeta: &Path, latido: jiff::Timestamp) {
    let presencia = Presencia {
        version_formato: VERSION_DEL_FORMATO,
        escucha: uuid::Uuid::new_v4(),
        latido_utc: latido,
    };
    escribir_la_presencia(raiz, carpeta, &presencia).expect("escribir el latido");
}

/// Recoge, como hace la espera, el primer encargo que llegue a la bandeja de `carpeta`.
///
/// # Devuelve
/// La ruta a la que lo movió, o `None` si no llegó ninguno en [`PLAZO_DEL_QUE_RECOGE`].
fn recoger_el_primero(raiz: &Path, carpeta: &Path) -> Option<PathBuf> {
    let limite = Instant::now() + PLAZO_DEL_QUE_RECOGE;
    while Instant::now() < limite {
        let presentes = encargos_presentes(carpeta).expect("leer la bandeja");
        if let Some(encargo) = presentes.into_iter().next() {
            return recoger_el_encargo(raiz, carpeta, &encargo).expect("recoger el encargo");
        }
        std::thread::sleep(CADENCIA_DEL_QUE_RECOGE);
    }
    None
}

/// Una espera simulada de `agente`, en otro hilo, que recoge el primer encargo que le llegue.
fn recoger_en_otro_hilo(envio: &EnvioDePrueba, agente: IdAgente) -> JoinHandle<Option<PathBuf>> {
    let raiz = envio.contexto.raiz().to_path_buf();
    let carpeta = envio.carpeta_del(agente);
    std::thread::spawn(move || recoger_el_primero(&raiz, &carpeta))
}

/// Cuántos archivos hay en la subcarpeta `nombre` de la bandeja de `carpeta`.
fn archivos_en(carpeta: &Path, nombre: &str) -> usize {
    match std::fs::read_dir(carpeta.join(CARPETA_DE_LOS_ENCARGOS).join(nombre)) {
        Ok(entradas) => entradas.count(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => 0,
        Err(error) => panic!("leer {nombre}: {error}"),
    }
}

/// Si el error es el de una consola abierta cuyo agente no espera encargos.
fn es_consola_abierta_sin_espera(error: &AppError) -> bool {
    matches!(
        error,
        AppError::AgenteNoDisponible {
            motivo: MotivoAgenteNoDisponible::ConsolaAbiertaSinEspera
        }
    )
}

impl Drop for EnvioDePrueba {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.carpeta);
    }
}

fn identificador(texto: &str) -> IdentificadorDeConversacion {
    IdentificadorDeConversacion::nuevo(texto).expect("identificador válido")
}

fn hace_segundos(segundos: i64) -> jiff::Timestamp {
    jiff::Timestamp::from_second(jiff::Timestamp::now().as_second() - segundos)
        .expect("marca de tiempo válida")
}

// ---------------------------------------------------------------------------------------------
// La decisión, sin disco ni reloj
// ---------------------------------------------------------------------------------------------

/// Con una espera viva y sin saber nada de la consola, el encargo va a la bandeja, sea cual sea
/// el agente y lo que se sepa de su conversación.
#[test]
fn con_la_espera_viva_el_encargo_va_a_la_bandeja() {
    for agente in [IdAgente::ClaudeCode, IdAgente::CodexCli, IdAgente::Agy] {
        for conocida in [None, Some(identificador(HILO_DE_PRUEBA))] {
            assert_eq!(
                decidir_el_camino(
                    agente,
                    EstadoDeLaConsola::Desconocida,
                    EstadoDeLaEscucha::Viva,
                    conocida,
                    identificador("nueva")
                ),
                CaminoDelEnvio::DejarEnLaBandeja,
                "{agente:?}"
            );
        }
    }
}

/// El camino de cada agente cuando nadie espera y su consola no consta abierta: Claude Code
/// reanuda la conversación anotada o abre una con identificador propio; Codex reanuda su hilo o
/// abre consola; agy siempre abre consola.
fn caminos_sin_espera() -> [(IdAgente, Option<&'static str>, CaminoDelEnvio); 6] {
    [
        (
            IdAgente::ClaudeCode,
            Some("anterior"),
            CaminoDelEnvio::ReanudarEnConsolaNueva {
                identificador: identificador("anterior"),
            },
        ),
        (
            IdAgente::ClaudeCode,
            None,
            CaminoDelEnvio::ConsolaNuevaConConversacion {
                identificador: identificador("nueva"),
            },
        ),
        (
            IdAgente::CodexCli,
            Some(HILO_DE_PRUEBA),
            CaminoDelEnvio::ReanudarEnConsolaNueva {
                identificador: identificador(HILO_DE_PRUEBA),
            },
        ),
        (IdAgente::CodexCli, None, CaminoDelEnvio::ConsolaNueva),
        (
            IdAgente::Agy,
            Some("anterior"),
            CaminoDelEnvio::ConsolaNueva,
        ),
        (IdAgente::Agy, None, CaminoDelEnvio::ConsolaNueva),
    ]
}

/// Sin espera y sin saber nada de la consola, cada agente sigue su camino.
#[test]
fn sin_espera_cada_agente_sigue_su_camino() {
    for (agente, conocida, esperado) in caminos_sin_espera() {
        assert_eq!(
            decidir_el_camino(
                agente,
                EstadoDeLaConsola::Desconocida,
                EstadoDeLaEscucha::Ausente,
                conocida.map(identificador),
                identificador("nueva"),
            ),
            esperado,
            "{agente:?} con {conocida:?}"
        );
    }
}

/// Con la consola abierta, el encargo va a la bandeja haya latido o no: el agente puede estar a
/// punto de dejar su espera, y otra consola duplicaría la conversación. Codex no deja espera: con
/// hilo, el encargo va a la cola de su conversación abierta; sin hilo, a una consola nueva.
#[test]
fn con_la_consola_abierta_el_encargo_va_a_la_bandeja_haya_latido_o_no() {
    for (agente, conocida, sin_espera) in caminos_sin_espera() {
        let esperado = match (agente, conocida) {
            (IdAgente::CodexCli, Some(hilo)) => CaminoDelEnvio::EncolarEnElHilo {
                hilo: identificador(hilo),
            },
            (IdAgente::CodexCli, None) => sin_espera,
            _ => CaminoDelEnvio::DejarEnLaBandeja,
        };
        for escucha in [EstadoDeLaEscucha::Viva, EstadoDeLaEscucha::Ausente] {
            assert_eq!(
                decidir_el_camino(
                    agente,
                    EstadoDeLaConsola::Abierta,
                    escucha,
                    conocida.map(identificador),
                    identificador("nueva"),
                ),
                esperado,
                "{agente:?} con {conocida:?} y {escucha:?}"
            );
        }
    }
}

/// Con la consola cerrada, el latido no cuenta aunque parezca reciente: es de la consola que se
/// cerró, y cada agente sigue su camino sin espera.
#[test]
fn con_la_consola_cerrada_se_ignora_el_latido() {
    for (agente, conocida, esperado) in caminos_sin_espera() {
        for escucha in [EstadoDeLaEscucha::Viva, EstadoDeLaEscucha::Ausente] {
            assert_eq!(
                decidir_el_camino(
                    agente,
                    EstadoDeLaConsola::Cerrada,
                    escucha,
                    conocida.map(identificador),
                    identificador("nueva"),
                ),
                esperado,
                "{agente:?} con {conocida:?} y {escucha:?}"
            );
        }
    }
}

/// Codex con hilo conocido encola en él solo con la consola de este MMCelt abierta. Con la
/// consola cerrada, o sin saber nada de ella, el encargo no va a la cola, donde nadie lo
/// recogería sin el demonio de Codex en marcha, sino a una consola nueva que reanuda ese hilo.
#[test]
fn codex_solo_encola_en_su_hilo_con_la_consola_abierta() {
    let hilo = || Some(identificador(HILO_DE_PRUEBA));
    let reanudar = CaminoDelEnvio::ReanudarEnConsolaNueva {
        identificador: identificador(HILO_DE_PRUEBA),
    };
    assert_eq!(
        decidir_el_camino(
            IdAgente::CodexCli,
            EstadoDeLaConsola::Abierta,
            EstadoDeLaEscucha::Ausente,
            hilo(),
            identificador("nueva"),
        ),
        CaminoDelEnvio::EncolarEnElHilo {
            hilo: identificador(HILO_DE_PRUEBA)
        }
    );
    for consola in [EstadoDeLaConsola::Cerrada, EstadoDeLaConsola::Desconocida] {
        assert_eq!(
            decidir_el_camino(
                IdAgente::CodexCli,
                consola,
                EstadoDeLaEscucha::Ausente,
                hilo(),
                identificador("nueva"),
            ),
            reanudar,
            "{consola:?}"
        );
        assert_eq!(
            si_nadie_recoge_el_encargo(IdAgente::CodexCli, consola, hilo(), identificador("nueva")),
            TrasNoRecogerlo::Seguir(reanudar.clone()),
            "{consola:?}"
        );
    }
}

/// Si nadie recoge el encargo, con la consola abierta no se abre otra; si no, cada agente sigue
/// su camino sin espera.
#[test]
fn si_nadie_recoge_el_encargo_solo_la_consola_abierta_impide_abrir_otra() {
    for (agente, conocida, esperado) in caminos_sin_espera() {
        assert_eq!(
            si_nadie_recoge_el_encargo(
                agente,
                EstadoDeLaConsola::Abierta,
                conocida.map(identificador),
                identificador("nueva"),
            ),
            TrasNoRecogerlo::NoAbrirOtraConsola,
            "{agente:?} con {conocida:?}"
        );
        for consola in [EstadoDeLaConsola::Cerrada, EstadoDeLaConsola::Desconocida] {
            assert_eq!(
                si_nadie_recoge_el_encargo(
                    agente,
                    consola,
                    conocida.map(identificador),
                    identificador("nueva"),
                ),
                TrasNoRecogerlo::Seguir(esperado.clone()),
                "{agente:?} con {conocida:?} y {consola:?}"
            );
        }
    }
}

/// El estado de la consola sale de lo que dice el sistema de su proceso.
#[test]
fn el_estado_de_la_consola_sale_de_su_proceso() {
    assert_eq!(
        estado_por_el_proceso(Some(true)),
        EstadoDeLaConsola::Abierta
    );
    assert_eq!(
        estado_por_el_proceso(Some(false)),
        EstadoDeLaConsola::Cerrada
    );
    assert_eq!(estado_por_el_proceso(None), EstadoDeLaConsola::Desconocida);
}

/// Los argumentos de las órdenes son los de la documentación de cada herramienta.
#[test]
fn los_argumentos_son_los_documentados() {
    let id = identificador("abc");
    assert_eq!(
        argumentos_de_conversacion_nueva(&id, "hola".to_owned()),
        ["--session-id", "abc", "hola"]
    );
    assert_eq!(
        argumentos_para_reanudar(IdAgente::ClaudeCode, &id, "hola".to_owned()),
        Some(vec![
            "--resume".to_owned(),
            "abc".to_owned(),
            "hola".to_owned()
        ])
    );
    assert_eq!(
        argumentos_para_reanudar(IdAgente::CodexCli, &id, "hola".to_owned()),
        Some(vec![
            "resume".to_owned(),
            "abc".to_owned(),
            "hola".to_owned()
        ])
    );
    assert_eq!(
        argumentos_para_reanudar(IdAgente::Agy, &id, "hola".to_owned()),
        None
    );
    assert_eq!(
        argumentos_de_la_cola("hilo", "hola".to_owned(), "C:/p".to_owned()),
        [
            "queue",
            "--thread",
            "hilo",
            "--message",
            "hola",
            "--resume",
            "-C",
            "C:/p"
        ]
    );
}

/// Un latido vale hasta su antigüedad máxima, en los dos sentidos del reloj.
#[test]
fn el_latido_vale_hasta_su_antiguedad_maxima() {
    let ahora = jiff::Timestamp::now();
    let limite = i64::try_from(ANTIGUEDAD_MAXIMA_DEL_LATIDO_EN_SEGUNDOS).expect("cabe");
    let desplazado = |segundos: i64| {
        jiff::Timestamp::from_second(ahora.as_second() + segundos).expect("marca válida")
    };
    assert!(latido_reciente(ahora, ahora));
    assert!(latido_reciente(desplazado(-limite), ahora));
    assert!(!latido_reciente(desplazado(-limite - 1), ahora));
    assert!(!latido_reciente(desplazado(limite + 1), ahora));
}

/// Un encargo que ya estaba al empezar la espera no la termina; uno nuevo sí.
#[test]
fn solo_un_encargo_nuevo_termina_la_espera() {
    let viejo = PathBuf::from("encargo-viejo.md");
    let nuevo = PathBuf::from("encargo-nuevo.md");
    let vistos: BTreeSet<PathBuf> = [viejo.clone()].into_iter().collect();
    assert_eq!(encargo_nuevo(&vistos, &vistos), None);
    let presentes: BTreeSet<PathBuf> = [viejo, nuevo.clone()].into_iter().collect();
    assert_eq!(encargo_nuevo(&vistos, &presentes), Some(nuevo));
}

/// La espera recoge un encargo moviéndolo a los recogidos, con su nombre; el que ya no está no
/// se recoge ni falla; el recogido ya no se puede retirar, y el que nadie recogió se retira.
/// Lo recogido y lo retirado ya no cuenta como encargo de la bandeja.
#[test]
fn la_espera_recoge_el_encargo_y_mmcelt_retira_el_que_nadie_recoge() {
    let envio = EnvioDePrueba::nuevo(IdAgente::ClaudeCode, "recoger-y-retirar");
    let raiz = envio.contexto.raiz();
    let carpeta = envio.carpeta_del(IdAgente::ClaudeCode);

    let encargo = dejar_el_encargo(raiz, &carpeta, "Lee el encargo").expect("dejar el encargo");
    let recogido = recoger_el_encargo(raiz, &carpeta, &encargo)
        .expect("recoger el encargo")
        .expect("el encargo estaba en la bandeja");
    assert_eq!(
        recogido,
        carpeta
            .join(CARPETA_DE_LOS_ENCARGOS)
            .join(CARPETA_DE_LOS_RECOGIDOS)
            .join(encargo.file_name().expect("nombre del encargo"))
    );
    assert!(!encargo.exists());
    assert_eq!(
        std::fs::read_to_string(recogido).expect("leer el recogido"),
        "Lee el encargo"
    );
    assert_eq!(
        recoger_el_encargo(raiz, &carpeta, &encargo).expect("recoger uno que ya no está"),
        None
    );
    assert_eq!(
        retirar_el_encargo(raiz, &carpeta, &encargo).expect("retirar uno ya recogido"),
        Retirada::YaRecogido
    );

    let sin_recoger = dejar_el_encargo(raiz, &carpeta, "Otro").expect("dejar otro encargo");
    assert_eq!(
        retirar_el_encargo(raiz, &carpeta, &sin_recoger).expect("retirar el no recogido"),
        Retirada::Retirado
    );
    assert!(!sin_recoger.exists());
    assert_eq!(archivos_en(&carpeta, CARPETA_DE_LOS_RETIRADOS), 1);
    assert!(encargos_presentes(&carpeta)
        .expect("leer la bandeja")
        .is_empty());
}

/// Un identificador que la herramienta pudiera leer como opción, o con caracteres raros, no
/// llega nunca a una orden.
#[test]
fn el_identificador_de_conversacion_se_comprueba() {
    let largo = "a".repeat(129);
    for malo in ["", "-x", "--resume", "a b", "a;b", "á", largo.as_str()] {
        assert_eq!(IdentificadorDeConversacion::nuevo(malo), None, "{malo:?}");
    }
    for bueno in [HILO_DE_PRUEBA, "sesion_1", "A"] {
        assert!(
            IdentificadorDeConversacion::nuevo(bueno).is_some(),
            "{bueno:?}"
        );
    }
}

/// La salida de `codex queue`: solo la confirmación sin fallos cuenta como entregada.
#[test]
fn la_salida_de_la_cola_de_codex_se_interpreta() {
    assert_eq!(
        interpretar_la_salida(Some(0), "queued message 42\n"),
        ResultadoDeLaCola::Aceptada
    );
    assert_eq!(
        interpretar_la_salida(
            Some(0),
            "queued message 42\nwarning: message was queued, but could not resume: x\n"
        ),
        ResultadoDeLaCola::EnLaColaSinReanudar
    );
    assert!(matches!(
        interpretar_la_salida(
            Some(0),
            "warning: message was queued, but could not resume: x\n"
        ),
        ResultadoDeLaCola::NoAcreditada(_)
    ));
    assert!(matches!(
        interpretar_la_salida(Some(0), "error: no such thread\n"),
        ResultadoDeLaCola::NoAcreditada(_)
    ));
    assert!(matches!(
        interpretar_la_salida(Some(1), "queued message 42\n"),
        ResultadoDeLaCola::NoAcreditada(_)
    ));
    assert!(matches!(
        interpretar_la_salida(None, ""),
        ResultadoDeLaCola::NoAcreditada(_)
    ));
}

/// Cada entrega que no abre una consola nueva lo dice en la barra de estado.
#[test]
fn cada_entrega_dice_por_donde_llego() {
    assert_eq!(aviso_de_la_entrega(&Entrega::ConsolaNueva { pid: 1 }), None);
    assert_eq!(
        aviso_de_la_entrega(&Entrega::ConversacionReanudada { pid: 1 }),
        Some(Texto::AvisoConversacionReanudada)
    );
    assert_eq!(
        aviso_de_la_entrega(&Entrega::EnLaBandeja),
        Some(Texto::AvisoEncargoEnLaConsolaAbierta)
    );
    assert_eq!(
        aviso_de_la_entrega(&Entrega::EnLaColaDeCodex),
        Some(Texto::AvisoEncargoEnLaColaDeCodex)
    );
}

// ---------------------------------------------------------------------------------------------
// La regla del bloqueo
// ---------------------------------------------------------------------------------------------

/// Enviar al agente se permite sin bloqueo y se prohíbe mientras un agente trabaja.
#[test]
fn enviar_al_agente_se_prohibe_mientras_un_agente_trabaja() {
    use crate::aplicacion::AccionSobreElMapa;

    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    assert!(AccionSobreElMapa::EnviarAlAgente.se_permite_en(&app));
    let raiz = super::carpeta_temporal_contexto("envio-bloqueado");
    app.agentes
        .bloqueo
        .bloquear(&app.mapa.proyecto, &raiz, None);
    assert!(!AccionSobreElMapa::EnviarAlAgente.se_permite_en(&app));
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Con un agente trabajando, pedir un envío no prepara nada y dice por qué en la barra.
#[test]
fn con_un_agente_trabajando_no_se_prepara_otro_envio() {
    let (mut app, _ctx) = crate::arnes_interfaz::aplicacion_de_prueba();
    let raiz = super::carpeta_temporal_contexto("preparar-bloqueado");
    app.agentes
        .bloqueo
        .bloquear(&app.mapa.proyecto, &raiz, None);
    let agente = super::agente_de_prueba(
        "segundo_envio.json",
        crate::conectores::FormatoConfiguracion::Json,
    );

    app.preparar_sesion_agente(&agente);

    assert!(!app.agentes.preparacion.hay_uno_en_curso());
    assert!(app.agentes.editor_sesion.is_none());
    let barra = app
        .presentacion
        .mensaje_de_estado
        .as_ref()
        .map(|(texto, _)| texto.clone());
    assert_eq!(
        barra.as_deref(),
        Some(Texto::IaEnvioEsperaAlAgente.en(app.idioma()))
    );
    drop(agente);
    drop(app);
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

// ---------------------------------------------------------------------------------------------
// La entrega, con consola y cola falsas
// ---------------------------------------------------------------------------------------------

/// El primer envío a Claude Code abre la consola con un identificador de conversación nuevo y
/// lo anota para el proyecto.
#[test]
fn el_primer_envio_a_claude_anota_su_conversacion() {
    let envio = EnvioDePrueba::nuevo(IdAgente::ClaudeCode, "primer-envio-claude");
    let consola = ConsolaQueAnota::default();

    let entrega = envio.entregar(IdAgente::ClaudeCode, &consola, None);

    assert_eq!(
        entrega,
        Entrega::ConsolaNueva {
            pid: PID_DE_LA_CONSOLA_FALSA
        }
    );
    let argumentos = consola.argumentos_de_la_unica();
    assert_eq!(argumentos.len(), 3, "{argumentos:?}");
    assert_eq!(argumentos[0], "--session-id");
    assert!(
        uuid::Uuid::parse_str(&argumentos[1]).is_ok(),
        "{argumentos:?}"
    );
    assert_eq!(
        leer_la_conversacion(&envio.carpeta_del(IdAgente::ClaudeCode)),
        Some(identificador(&argumentos[1]))
    );
}

/// Con la conversación anotada y sin espera, Claude Code la reanuda en una consola nueva.
#[test]
fn sin_espera_claude_reanuda_su_conversacion() {
    let envio = EnvioDePrueba::nuevo(IdAgente::ClaudeCode, "reanudar-claude");
    envio.anotar(IdAgente::ClaudeCode, "conversacion-anterior");
    envio.dejar_un_latido(
        IdAgente::ClaudeCode,
        hace_segundos(SEGUNDOS_DE_UN_LATIDO_VIEJO),
    );
    let consola = ConsolaQueAnota::default();

    let entrega = envio.entregar(IdAgente::ClaudeCode, &consola, None);

    assert_eq!(
        entrega,
        Entrega::ConversacionReanudada {
            pid: PID_DE_LA_CONSOLA_FALSA
        }
    );
    let argumentos = consola.argumentos_de_la_unica();
    assert_eq!(argumentos[..2], ["--resume", "conversacion-anterior"]);
}

/// Con una espera viva que recoge el encargo, no se abre consola: el encargo llega a la espera
/// con la referencia al expediente, y la bandeja queda vacía.
#[test]
fn con_la_espera_viva_no_se_abre_consola() {
    for agente in [IdAgente::ClaudeCode, IdAgente::Agy, IdAgente::CodexCli] {
        let envio = EnvioDePrueba::nuevo(agente, "espera-viva");
        envio.dejar_un_latido(agente, jiff::Timestamp::now());
        let consola = ConsolaQueAnota::default();
        let cola = ColaQueResponde::nueva(ResultadoDeLaCola::Aceptada);
        let espera = recoger_en_otro_hilo(&envio, agente);

        let entrega = envio.entregar(agente, &consola, Some(&cola));

        let recogido = espera
            .join()
            .expect("la espera simulada no falla")
            .expect("la espera recogió el encargo");
        assert_eq!(entrega, Entrega::EnLaBandeja, "{agente:?}");
        assert!(consola.ordenes.borrow().is_empty(), "{agente:?}");
        assert!(consola.anotadas.borrow().is_empty(), "{agente:?}");
        assert!(cola.ordenes.borrow().is_empty(), "{agente:?}");
        assert!(
            encargos_presentes(&envio.carpeta_del(agente))
                .expect("leer la bandeja")
                .is_empty(),
            "{agente:?}"
        );
        let texto = std::fs::read_to_string(recogido)
            .expect("leer el encargo")
            .replace('\\', "/");
        assert!(super::nombra_la_carpeta_de_envios(&texto), "{texto}");
    }
}

/// Si nadie recoge el encargo de una espera que parecía viva, se retira de la bandeja y Claude
/// Code reanuda su conversación en una consola, que queda anotada.
#[test]
fn si_nadie_recoge_el_encargo_se_retira_y_claude_reanuda() {
    let envio = EnvioDePrueba::nuevo(IdAgente::ClaudeCode, "sin-recoger");
    envio.anotar(IdAgente::ClaudeCode, "conversacion-anterior");
    envio.dejar_un_latido(IdAgente::ClaudeCode, jiff::Timestamp::now());
    let consola = ConsolaQueAnota::default();

    let entrega = entregar_con(&envio, IdAgente::ClaudeCode, &consola, None, PLAZOS_CORTOS)
        .expect("entregar el encargo");

    assert_eq!(
        entrega,
        Entrega::ConversacionReanudada {
            pid: PID_DE_LA_CONSOLA_FALSA
        }
    );
    assert_eq!(
        consola.argumentos_de_la_unica()[..2],
        ["--resume", "conversacion-anterior"]
    );
    let carpeta = envio.carpeta_del(IdAgente::ClaudeCode);
    assert!(encargos_presentes(&carpeta)
        .expect("leer la bandeja")
        .is_empty());
    assert_eq!(archivos_en(&carpeta, CARPETA_DE_LOS_RETIRADOS), 1);
    assert_eq!(
        consola.anotadas.borrow().as_slice(),
        [(
            envio.contexto.raiz().to_path_buf(),
            IdAgente::ClaudeCode,
            PID_DE_LA_CONSOLA_FALSA
        )]
    );
}

/// Con la consola abierta y el agente sin llegar a esperar, no se deja ningún encargo ni se abre
/// otra consola: el envío falla y se le dice a la persona.
#[test]
fn con_la_consola_abierta_sin_espera_no_se_abre_otra() {
    let envio = EnvioDePrueba::nuevo(IdAgente::ClaudeCode, "abierta-sin-espera");
    envio.anotar(IdAgente::ClaudeCode, "conversacion-anterior");
    let consola = consola_en(EstadoDeLaConsola::Abierta);

    let error = entregar_con(&envio, IdAgente::ClaudeCode, &consola, None, PLAZOS_CORTOS)
        .expect_err("sin espera, la entrega falla");

    assert!(es_consola_abierta_sin_espera(&error), "{error:?}");
    assert!(consola.ordenes.borrow().is_empty());
    assert!(consola.anotadas.borrow().is_empty());
    let carpeta = envio.carpeta_del(IdAgente::ClaudeCode);
    assert!(encargos_presentes(&carpeta)
        .expect("leer la bandeja")
        .is_empty());
    assert_eq!(archivos_en(&carpeta, CARPETA_DE_LOS_RETIRADOS), 0);
}

/// Con la consola abierta, MMCelt espera a que el agente deje su espera antes de dejarle el
/// encargo, que la espera recoge: no se abre otra consola.
#[test]
fn con_la_consola_abierta_se_espera_a_que_el_agente_espere() {
    let envio = EnvioDePrueba::nuevo(IdAgente::ClaudeCode, "abierta-espera-tarde");
    envio.anotar(IdAgente::ClaudeCode, "conversacion-anterior");
    let consola = consola_en(EstadoDeLaConsola::Abierta);
    let raiz = envio.contexto.raiz().to_path_buf();
    let carpeta = envio.carpeta_del(IdAgente::ClaudeCode);
    let agente_simulado = std::thread::spawn(move || {
        std::thread::sleep(RETRASO_DE_LA_ESPERA);
        escribir_un_latido(&raiz, &carpeta, jiff::Timestamp::now());
        recoger_el_primero(&raiz, &carpeta)
    });

    let entrega = envio.entregar(IdAgente::ClaudeCode, &consola, None);

    let recogido = agente_simulado
        .join()
        .expect("el agente simulado no falla")
        .expect("la espera recogió el encargo");
    assert_eq!(entrega, Entrega::EnLaBandeja);
    assert!(recogido.is_file());
    assert!(consola.ordenes.borrow().is_empty());
    assert!(consola.anotadas.borrow().is_empty());
}

/// Con la consola cerrada, un latido reciente no lleva el encargo a la bandeja: Claude Code
/// reanuda su conversación en el acto.
#[test]
fn con_la_consola_cerrada_no_se_usa_la_bandeja_aunque_haya_latido() {
    let envio = EnvioDePrueba::nuevo(IdAgente::ClaudeCode, "cerrada-con-latido");
    envio.anotar(IdAgente::ClaudeCode, "conversacion-anterior");
    envio.dejar_un_latido(IdAgente::ClaudeCode, jiff::Timestamp::now());
    let consola = consola_en(EstadoDeLaConsola::Cerrada);

    let entrega = envio.entregar(IdAgente::ClaudeCode, &consola, None);

    assert_eq!(
        entrega,
        Entrega::ConversacionReanudada {
            pid: PID_DE_LA_CONSOLA_FALSA
        }
    );
    assert_eq!(
        consola.argumentos_de_la_unica()[..2],
        ["--resume", "conversacion-anterior"]
    );
    assert_eq!(
        archivos_en(
            &envio.carpeta_del(IdAgente::ClaudeCode),
            CARPETA_DE_LOS_RETIRADOS
        ),
        0
    );
}

/// Toda consola que abre la entrega queda anotada para su agente y su proyecto: la de siempre,
/// la de una conversación nueva, la que reanuda y la que reanuda cuando falla la cola de Codex
/// o no la hay.
#[test]
fn cada_consola_abierta_queda_anotada() {
    let fallida = ColaQueResponde::nueva(ResultadoDeLaCola::NoAcreditada("sin daemon".to_owned()));
    let casos: [(IdAgente, Option<&str>, Option<&dyn ColaDeCodex>); 5] = [
        (IdAgente::Agy, None, None),
        (IdAgente::ClaudeCode, None, None),
        (IdAgente::ClaudeCode, Some("conversacion-anterior"), None),
        (
            IdAgente::CodexCli,
            Some(HILO_DE_PRUEBA),
            Some(&fallida as &dyn ColaDeCodex),
        ),
        (IdAgente::CodexCli, Some(HILO_DE_PRUEBA), None),
    ];
    for (agente, conocida, cola) in casos {
        let envio = EnvioDePrueba::nuevo(agente, "consola-anotada");
        if let Some(conversacion) = conocida {
            envio.anotar(agente, conversacion);
        }
        let consola = ConsolaQueAnota::default();

        envio.entregar(agente, &consola, cola);

        assert_eq!(
            consola.anotadas.borrow().as_slice(),
            [(
                envio.contexto.raiz().to_path_buf(),
                agente,
                PID_DE_LA_CONSOLA_FALSA
            )],
            "{agente:?} con {conocida:?}"
        );
    }
}

/// En Windows, el registro de las consolas sabe cuándo termina el proceso de una consola, y no
/// sabe nada de un agente al que no se le anotó ninguna.
#[cfg(windows)]
#[test]
fn el_registro_de_windows_sabe_cuando_se_cierra_la_consola() {
    use crate::lanzador_agentes::escucha::consolas::{guardar_el_proceso, sigue_abierto};
    use crate::lanzador_agentes::escucha::ConsolasDelSistema;

    /// Un filtro que no nombra ninguna prueba: el proceso arranca y termina enseguida.
    const FILTRO_SIN_PRUEBAS: &str = "prueba_que_no_existe_en_mmcelt";
    let proceso = std::process::Command::new(
        std::env::current_exe().expect("localizar el ejecutable de pruebas"),
    )
    .args(["--exact", FILTRO_SIN_PRUEBAS])
    .stdin(std::process::Stdio::null())
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::null())
    .spawn()
    .expect("lanzar un proceso breve");
    let pid = guardar_el_proceso(proceso);
    let raiz = super::carpeta_temporal_contexto("registro-de-consolas");
    ConsolasDelSistema.anotar(&raiz, IdAgente::ClaudeCode, pid);

    let limite = Instant::now() + PLAZO_DEL_QUE_RECOGE;
    while sigue_abierto(pid) == Some(true) && Instant::now() < limite {
        std::thread::sleep(CADENCIA_DEL_QUE_RECOGE);
    }

    assert_eq!(sigue_abierto(pid), Some(false));
    assert_eq!(
        ConsolasDelSistema.estado(&raiz, IdAgente::ClaudeCode),
        EstadoDeLaConsola::Cerrada
    );
    assert_eq!(
        ConsolasDelSistema.estado(&raiz, IdAgente::Agy),
        EstadoDeLaConsola::Desconocida
    );
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Fuera de Windows, el registro no sabe nada de las consolas aunque se le anoten: manda el
/// latido.
#[cfg(not(windows))]
#[test]
fn fuera_de_windows_la_consola_siempre_es_desconocida() {
    use crate::lanzador_agentes::escucha::ConsolasDelSistema;

    let raiz = super::carpeta_temporal_contexto("registro-de-consolas");
    ConsolasDelSistema.anotar(&raiz, IdAgente::ClaudeCode, std::process::id());
    assert_eq!(
        ConsolasDelSistema.estado(&raiz, IdAgente::ClaudeCode),
        EstadoDeLaConsola::Desconocida
    );
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// Con el hilo de Codex anotado y su consola abierta, el encargo se encola en él y no se abre
/// consola.
#[test]
fn con_el_hilo_anotado_se_encola_en_codex() {
    let envio = EnvioDePrueba::nuevo(IdAgente::CodexCli, "cola-codex");
    envio.anotar(IdAgente::CodexCli, HILO_DE_PRUEBA);
    let consola = consola_en(EstadoDeLaConsola::Abierta);
    let cola = ColaQueResponde::nueva(ResultadoDeLaCola::EnLaColaSinReanudar);

    let entrega = envio.entregar(IdAgente::CodexCli, &consola, Some(&cola));

    assert_eq!(entrega, Entrega::EnLaColaDeCodex);
    assert!(consola.ordenes.borrow().is_empty());
    let ordenes = cola.ordenes.borrow();
    assert_eq!(ordenes.len(), 1);
    assert_eq!(
        ordenes[0].argumentos[..4],
        ["queue", "--thread", HILO_DE_PRUEBA, "--message"]
    );
}

/// Si no consta que el encargo llegara a la cola, se reanuda la conversación en una consola.
#[test]
fn si_la_cola_falla_codex_reanuda_en_una_consola() {
    let envio = EnvioDePrueba::nuevo(IdAgente::CodexCli, "cola-fallida");
    envio.anotar(IdAgente::CodexCli, HILO_DE_PRUEBA);
    let consola = consola_en(EstadoDeLaConsola::Abierta);
    let cola = ColaQueResponde::nueva(ResultadoDeLaCola::NoAcreditada("sin daemon".to_owned()));

    let entrega = envio.entregar(IdAgente::CodexCli, &consola, Some(&cola));

    assert_eq!(
        entrega,
        Entrega::ConversacionReanudada {
            pid: PID_DE_LA_CONSOLA_FALSA
        }
    );
    assert_eq!(
        consola.argumentos_de_la_unica()[..2],
        ["resume", HILO_DE_PRUEBA]
    );
}

/// Con el hilo anotado pero sin saber nada de su consola (MMCelt se reinició), Codex no encola:
/// reanuda el hilo en una consola nueva, sin pasar por `codex queue`.
#[test]
fn codex_sin_saber_de_su_consola_reanuda_el_hilo_sin_encolar() {
    let envio = EnvioDePrueba::nuevo(IdAgente::CodexCli, "codex-tras-reiniciar");
    envio.anotar(IdAgente::CodexCli, HILO_DE_PRUEBA);
    let consola = ConsolaQueAnota::default();
    let cola = ColaQueResponde::nueva(ResultadoDeLaCola::EnLaColaSinReanudar);

    let entrega = envio.entregar(IdAgente::CodexCli, &consola, Some(&cola));

    assert_eq!(
        entrega,
        Entrega::ConversacionReanudada {
            pid: PID_DE_LA_CONSOLA_FALSA
        }
    );
    assert!(cola.ordenes.borrow().is_empty());
    assert_eq!(
        consola.argumentos_de_la_unica()[..2],
        ["resume", HILO_DE_PRUEBA]
    );
}

/// agy sin espera abre una consola nueva con la orden de siempre.
#[test]
fn agy_sin_espera_abre_la_consola_de_siempre() {
    let envio = EnvioDePrueba::nuevo(IdAgente::Agy, "agy-sin-espera");
    let consola = ConsolaQueAnota::default();

    let entrega = envio.entregar(IdAgente::Agy, &consola, None);

    let de_siempre = crate::lanzador_agentes::orden_para(
        IdAgente::Agy,
        envio.ejecutable.clone(),
        &envio.contexto,
        &envio.sesion,
        Idioma::Espanol,
    )
    .expect("componer la orden");
    assert_eq!(
        entrega,
        Entrega::ConsolaNueva {
            pid: PID_DE_LA_CONSOLA_FALSA
        }
    );
    assert_eq!(consola.argumentos_de_la_unica(), de_siempre.argumentos);
}

// ---------------------------------------------------------------------------------------------
// El contrato que lee el agente
// ---------------------------------------------------------------------------------------------

/// El contrato pide la espera a Claude Code y agy, la anotación del hilo a Codex y nada a quien
/// no tiene consola, en todos los idiomas.
#[test]
fn el_contrato_pide_a_cada_agente_su_orden() {
    let raiz = super::carpeta_temporal_contexto("contrato-espera");
    for idioma in Idioma::TODOS {
        for (agente, nombre) in [(IdAgente::ClaudeCode, "claude"), (IdAgente::Agy, "agy")] {
            let texto = crate::lanzador_agentes::escucha::contrato_para(agente, &raiz, idioma);
            assert!(texto.contains("--esperar-encargo"), "{idioma:?}: {texto}");
            assert!(
                texto.contains(&format!("--agente {nombre}")),
                "{idioma:?}: {texto}"
            );
            assert!(texto.contains("run_in_background"), "{idioma:?}: {texto}");
        }
        let codex =
            crate::lanzador_agentes::escucha::contrato_para(IdAgente::CodexCli, &raiz, idioma);
        assert!(codex.contains("--anotar-hilo"), "{idioma:?}: {codex}");
        assert!(!codex.contains("--esperar-encargo"), "{idioma:?}: {codex}");
        assert!(crate::lanzador_agentes::escucha::contrato_para(
            IdAgente::ClaudeDesktop,
            &raiz,
            idioma
        )
        .is_empty());
    }
    std::fs::remove_dir_all(raiz).expect("limpiar");
}

/// La tubería que hace que PowerShell espere a `mmcelt.exe`. El ejecutable es de subsistema
/// gráfico, y PowerShell no espera a uno así salvo que su salida pase por una tubería; sin ella la
/// orden termina enseguida y la espera se cierra sin recoger el encargo (prueba real con agy en
/// Windows, 2026-12-13).
const TUBERIA_QUE_HACE_ESPERAR_A_POWERSHELL: &str = "| ForEach-Object { $_ }";

/// En todos los idiomas, el contrato de la espera dice que en PowerShell la orden lleva `& `
/// delante y la tubería detrás.
#[test]
fn el_contrato_de_la_espera_dice_como_esperar_en_powershell() {
    let raiz = super::carpeta_temporal_contexto("contrato-espera-powershell");
    for idioma in Idioma::TODOS {
        let texto = crate::lanzador_agentes::escucha::contrato_para(IdAgente::Agy, &raiz, idioma);
        assert!(texto.contains("`& `"), "{idioma:?}: {texto}");
        assert!(
            texto.contains(TUBERIA_QUE_HACE_ESPERAR_A_POWERSHELL),
            "{idioma:?}: {texto}"
        );
    }
    std::fs::remove_dir_all(raiz).expect("limpiar");
}
