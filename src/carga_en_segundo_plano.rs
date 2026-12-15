//! Carga los mapas modificados por otro proceso sin detener la interfaz.
//!
//! El vigilante del sistema de archivos solo avisa de que algo ha cambiado. Leer el
//! archivo, analizar su JSON y validar el árbol puede tardar, sobre todo si el mapa está
//! en una unidad de red o sincronizada. Este módulo hace esas tres operaciones en un único
//! trabajador estable y devuelve a la interfaz únicamente resultados ya preparados.

use crate::error::{AppError, AppResult, OperacionDeFormato};
use crate::model::Proyecto;
use crate::trabajador_unico::TrabajadorConUnaEspera;
use std::path::PathBuf;

/// Resultado completo de intentar cargar una versión externa del mapa.
pub struct ResultadoCargaExterna {
    /// Archivo al que pertenece el resultado. Permite descartar respuestas atrasadas.
    pub ruta: PathBuf,
    /// Huella del contenido leído, o cero cuando ni siquiera fue posible leerlo.
    pub huella: u64,
    /// Mapa ya analizado y validado, o el error tipado que impidió prepararlo.
    pub proyecto: AppResult<Proyecto>,
}

/// Mantiene un único trabajador encargado de las lecturas externas.
///
/// El canal de solicitudes admite una sola espera. Si llegan muchos avisos para el mismo
/// archivo mientras se está leyendo, basta conservar una repetición: esa segunda lectura
/// verá el contenido más reciente y evita crear un hilo nuevo por cada evento de `notify`.
pub struct CargadorExterno {
    trabajador: TrabajadorConUnaEspera<PathBuf, ResultadoCargaExterna>,
}

impl CargadorExterno {
    /// Arranca el trabajador que usa el sistema de archivos real.
    pub fn nuevo(ctx: egui::Context) -> Self {
        Self::con_funcion_interna(ctx, cargar_archivo)
    }

    /// Entrega una ruta al trabajador sin esperar a que la lea.
    ///
    /// Devuelve `true` si la solicitud entró en el canal. Un `false` significa que ya hay
    /// otra lectura de esa misma clase esperando; no es un error y no bloquea la interfaz.
    pub fn solicitar(&self, ruta: PathBuf) -> bool {
        self.trabajador.solicitar(ruta)
    }

    /// Recoge el último resultado disponible sin detener el fotograma actual.
    pub fn intentar_recibir(&self) -> Option<ResultadoCargaExterna> {
        self.trabajador.recibir_el_ultimo()
    }

    fn con_funcion_interna<F>(ctx: egui::Context, cargar: F) -> Self
    where
        F: Fn(PathBuf) -> ResultadoCargaExterna + Send + 'static,
    {
        Self {
            trabajador: TrabajadorConUnaEspera::nuevo(
                ctx,
                NOMBRE_DEL_HILO,
                "crear el trabajador de carga externa; los cambios de fuera no se cargarán solos",
                cargar,
            ),
        }
    }

    #[cfg(test)]
    fn con_funcion<F>(ctx: egui::Context, cargar: F) -> Self
    where
        F: Fn(PathBuf) -> ResultadoCargaExterna + Send + 'static,
    {
        Self::con_funcion_interna(ctx, cargar)
    }
}

/// Nombre del hilo que lee los cambios de fuera.
const NOMBRE_DEL_HILO: &str = "mmcelt-carga-externa";

/// Lee, analiza y valida una versión del mapa enteramente en el trabajador.
fn cargar_archivo(ruta: PathBuf) -> ResultadoCargaExterna {
    let contenido = match crate::proyectos::leer_bytes(&ruta) {
        Ok(contenido) => contenido,
        Err(error) => {
            return ResultadoCargaExterna {
                ruta,
                huella: 0,
                proyecto: Err(error),
            };
        }
    };
    let huella = crate::vigilante::calcular_huella_bytes(&contenido);
    let proyecto = serde_json::from_slice::<Proyecto>(&contenido)
        .map_err(|origen| AppError::formato(OperacionDeFormato::InterpretarCambioExterno, origen))
        .and_then(|proyecto| {
            proyecto.validar_estructura()?;
            Ok(proyecto)
        });

    ResultadoCargaExterna {
        ruta,
        huella,
        proyecto,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Proyecto;
    use std::path::PathBuf;
    use std::sync::mpsc::sync_channel;
    use std::time::{Duration, Instant};

    #[test]
    fn solicitar_una_carga_no_espera_a_que_termine_la_lectura() {
        let (lectura_iniciada_tx, lectura_iniciada_rx) = sync_channel(0);
        let (continuar_tx, continuar_rx) = sync_channel(0);
        let ruta = PathBuf::from("mapa-lento.mmcelt");
        let ruta_del_resultado = ruta.clone();
        let cargador = CargadorExterno::con_funcion(egui::Context::default(), move |_ruta| {
            lectura_iniciada_tx.send(()).expect("avisar del inicio");
            continuar_rx.recv().expect("autorizar el final");
            ResultadoCargaExterna {
                ruta: ruta_del_resultado.clone(),
                huella: 7,
                proyecto: Ok(Proyecto::nuevo_vacio("Leido fuera de la interfaz")),
            }
        });

        let comienzo = Instant::now();
        assert!(cargador.solicitar(ruta));
        assert!(
            comienzo.elapsed() < Duration::from_millis(30),
            "solicitar no puede ejecutar la lectura en el hilo que dibuja"
        );
        lectura_iniciada_rx
            .recv_timeout(Duration::from_secs(1))
            .expect("el trabajador debe empezar la lectura");
        assert!(
            cargador.intentar_recibir().is_none(),
            "no debe inventarse un resultado mientras la lectura sigue bloqueada"
        );

        continuar_tx.send(()).expect("terminar la lectura");
        let limite = Instant::now() + Duration::from_secs(1);
        let resultado = loop {
            if let Some(resultado) = cargador.intentar_recibir() {
                break resultado;
            }
            assert!(Instant::now() < limite, "el resultado no llego a tiempo");
            std::thread::yield_now();
        };
        assert_eq!(resultado.huella, 7);
        assert_eq!(
            resultado.proyecto.expect("mapa valido").title,
            "Leido fuera de la interfaz"
        );
    }
}
