//! Pruebas de comportamientos que ya existían sin ninguna prueba que los vigilara.
//!
//! Cubren tres cosas: que la escritura atómica suelte el temporal antes de renombrarlo y use
//! todos los intentos configurados, que los nombres visibles de las enumeraciones del modelo
//! salgan del catálogo en los seis idiomas, y que la composición de textos para el agente no
//! confunda dos marcadores cuando uno empieza como el otro.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::model::{EstadoNodo, PrioridadNodo, RolNodo, TipoRelacion};
use crate::storage::{colocar_temporal, INTENTOS_DE_RENOMBRADO};
use crate::textos::{componer_para_el_agente, Idioma, TextoAgente};

/// Hace de manejador del temporal: deja constancia de cuándo se suelta.
struct ManejadorDePrueba {
    /// Pasa a `true` cuando el manejador se suelta.
    soltado: Rc<Cell<bool>>,
}

impl Drop for ManejadorDePrueba {
    fn drop(&mut self) {
        self.soltado.set(true);
    }
}

/// Cuando se renombra, el manejador del temporal ya está soltado.
///
/// En Linux se puede renombrar un archivo abierto, así que una escritura real no delataría que
/// el temporal sigue abierto; en Windows el renombrado fallaría. Aquí el manejador es de prueba
/// y cada intento de renombrado anota si ya se había soltado.
#[test]
fn el_temporal_esta_soltado_antes_de_renombrarlo() {
    let soltado = Rc::new(Cell::new(false));
    let manejador = ManejadorDePrueba {
        soltado: Rc::clone(&soltado),
    };
    let vistos = RefCell::new(Vec::new());

    let resultado = colocar_temporal(
        manejador,
        || {},
        || {
            vistos.borrow_mut().push(soltado.get());
            Ok(())
        },
    );

    assert!(resultado.is_ok(), "{resultado:?}");
    assert_eq!(*vistos.borrow(), vec![true]);
}

/// Mientras el sistema deniegue el renombrado, se intenta tantas veces como dice la constante,
/// con una espera entre cada dos intentos.
#[test]
fn el_renombrado_usa_todos_los_intentos_configurados() {
    let intentos = Cell::new(0_u32);
    let esperas = Cell::new(0_u32);

    let resultado = colocar_temporal(
        (),
        || esperas.set(esperas.get() + 1),
        || {
            intentos.set(intentos.get() + 1);
            Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied))
        },
    );

    let error = match resultado {
        Ok(()) => panic!("un renombrado siempre denegado no puede salir bien"),
        Err(error) => error,
    };
    assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    assert_eq!(intentos.get(), INTENTOS_DE_RENOMBRADO);
    assert_eq!(esperas.get(), INTENTOS_DE_RENOMBRADO - 1);
}

/// Un renombrado denegado que acaba saliendo bien no se repite después de lograrlo.
#[test]
fn el_renombrado_para_en_cuanto_sale_bien() {
    let intentos = Cell::new(0_u32);

    let resultado = colocar_temporal(
        (),
        || {},
        || {
            intentos.set(intentos.get() + 1);
            if intentos.get() < 3 {
                Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied))
            } else {
                Ok(())
            }
        },
    );

    assert!(resultado.is_ok(), "{resultado:?}");
    assert_eq!(intentos.get(), 3);
}

/// Comprueba que una lista de rótulos no tiene vacíos ni repetidos.
fn sin_vacios_ni_repetidos(enumeracion: &str, idioma: Idioma, rotulos: &[&str]) {
    for (posicion, rotulo) in rotulos.iter().enumerate() {
        assert!(
            !rotulo.trim().is_empty(),
            "{enumeracion} tiene un rótulo vacío en {idioma:?}"
        );
        assert!(
            !rotulos[..posicion].contains(rotulo),
            "{enumeracion} repite «{rotulo}» en {idioma:?}"
        );
    }
}

/// Cada valor de cada enumeración del modelo tiene un nombre visible propio en cada idioma.
#[test]
fn cada_valor_del_modelo_tiene_su_propio_nombre_en_cada_idioma() {
    for idioma in Idioma::TODOS {
        let estados: Vec<&str> = EstadoNodo::TODOS
            .iter()
            .map(|valor| valor.nombre_para_interfaz(idioma))
            .collect();
        sin_vacios_ni_repetidos("EstadoNodo", idioma, &estados);

        let prioridades: Vec<&str> = PrioridadNodo::TODOS
            .iter()
            .map(|valor| valor.nombre_para_interfaz(idioma))
            .collect();
        sin_vacios_ni_repetidos("PrioridadNodo", idioma, &prioridades);

        let roles: Vec<&str> = RolNodo::TODOS
            .iter()
            .map(|valor| valor.nombre_para_interfaz(idioma))
            .collect();
        sin_vacios_ni_repetidos("RolNodo", idioma, &roles);

        let relaciones: Vec<&str> = TipoRelacion::TODOS
            .iter()
            .map(|valor| valor.nombre_para_interfaz(idioma))
            .collect();
        sin_vacios_ni_repetidos("TipoRelacion", idioma, &relaciones);
    }
}

/// Los nombres visibles conservan el texto que tenían, en castellano y en otro idioma.
#[test]
fn los_nombres_del_modelo_conservan_su_texto() {
    assert_eq!(
        EstadoNodo::DudaBloqueo.nombre_para_interfaz(Idioma::Espanol),
        "❓ Duda / Bloqueo"
    );
    assert_eq!(
        PrioridadNodo::Critica.nombre_para_interfaz(Idioma::Aleman),
        "🔥 Kritisch"
    );
    assert_eq!(
        RolNodo::Subtema.nombre_para_interfaz(Idioma::ChinoSimplificado),
        "📌 子主题 / 模块"
    );
    assert_eq!(
        TipoRelacion::Bloquea.nombre_para_interfaz(Idioma::Frances),
        "Bloque"
    );
}

/// Dos marcadores que empiezan igual, `{titulo}` y `{titulo_real}`, reciben cada uno su valor,
/// en los seis idiomas y en cualquier orden de los datos.
#[test]
fn dos_marcadores_con_el_mismo_principio_reciben_cada_uno_su_valor() {
    let corto = ("titulo", "Valor corto");
    let largo = ("titulo_real", "Valor largo");
    for idioma in Idioma::TODOS {
        for datos in [
            [("id", "1234"), corto, largo],
            [("id", "1234"), largo, corto],
        ] {
            let compuesto =
                componer_para_el_agente(TextoAgente::IdentificadorDeOtroTitulo, idioma, &datos);
            assert!(
                compuesto.contains("«Valor corto»") && compuesto.contains("«Valor largo»"),
                "{idioma:?}: {compuesto}"
            );
            assert!(
                !compuesto.contains('{') && !compuesto.contains('}'),
                "{idioma:?}: queda un marcador sin sustituir en {compuesto}"
            );
        }
    }
}
