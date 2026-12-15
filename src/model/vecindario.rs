//! # Visión paso a paso (`model/vecindario.rs`)
//!
//! Qué se ve nítido cuando la persona recorre el mapa tarjeta a tarjeta.
//!
//! Toda la visión paso a paso sale de una sola regla: alrededor de la tarjeta elegida, el foco,
//! se ven nítidos su padre, sus hermanos, sus hijos y las tarjetas unidas a ella por una
//! conexión cruzada, en los dos sentidos. Avanzar por una rama, volver atrás o ir de lado es
//! solo cambiar el foco y volver a calcular; el abuelo deja de verse nítido sin que nadie lo
//! apague. Las cruzadas de las demás tarjetas no cuentan: se verían nítidos extremos que nada
//! tienen que ver con el foco. De las líneas de la jerarquía, solo se ven nítidas las de esa
//! familia cercana ([`linea_de_la_jerarquia_nitida`]).
//!
//! Aquí no hay nada de la interfaz: el lienzo pregunta y dibuja.

use super::tipos::{ConexionCruzada, Proyecto};
use std::collections::HashSet;
use uuid::Uuid;

/// Tarjetas que se ven nítidas con `foco` elegido: el foco, su padre, sus hermanos, sus hijos
/// y los extremos de las conexiones cruzadas que salen del foco o llegan a él.
///
/// Si el foco no existe en el mapa, el conjunto sale vacío.
pub fn vecindario_paso_a_paso(proyecto: &Proyecto, foco: Uuid) -> HashSet<Uuid> {
    let mut vecindario = HashSet::new();
    let Some(nodo) = proyecto.nodes.get(&foco) else {
        return vecindario;
    };
    vecindario.insert(foco);
    vecindario.extend(nodo.children.iter().copied());
    if let Some(id_padre) = nodo.parent_id {
        vecindario.insert(id_padre);
        if let Some(padre) = proyecto.nodes.get(&id_padre) {
            vecindario.extend(padre.children.iter().copied());
        }
    }
    for conexion in &proyecto.connections {
        if conexion_del_foco(conexion, foco) {
            vecindario.insert(conexion.from);
            vecindario.insert(conexion.to);
        }
    }
    vecindario
}

/// Dice si la línea de la jerarquía que baja de `padre` a uno de sus hijos se ve nítida con
/// `foco` elegido.
///
/// Solo las líneas de la familia cercana: las que salen del foco (foco-hijo) y las que salen de
/// su padre (padre-foco y padre-hermano). Que los dos extremos de una línea se vean nítidos no
/// basta: una cruzada del foco a un nieto o al abuelo deja nítidos esos extremos, y con la regla
/// de los extremos se encendían también hijo-nieto y abuelo-padre, que no son del vecindario.
///
/// # Parámetros
/// - `proyecto`: el mapa.
/// - `foco`: la tarjeta elegida.
/// - `padre`: el nodo del que sale la línea, hacia cualquiera de sus hijos.
///
/// # Devuelve
/// `false` si el foco no existe en el mapa.
pub fn linea_de_la_jerarquia_nitida(proyecto: &Proyecto, foco: Uuid, padre: Uuid) -> bool {
    let Some(nodo_del_foco) = proyecto.nodes.get(&foco) else {
        return false;
    };
    padre == foco || nodo_del_foco.parent_id == Some(padre)
}

/// Dice si una conexión cruzada sale del foco o llega a él: las únicas que se ven nítidas.
pub fn conexion_del_foco(conexion: &ConexionCruzada, foco: Uuid) -> bool {
    conexion.from == foco || conexion.to == foco
}

/// Nodos que la visión paso a paso da por desplegados para que el foco y sus hijos se vean: el
/// foco y todos sus ancestros.
///
/// Al pasar por un hijo plegado se ve lo que cuelga de él; al volver atrás o salir del modo,
/// esa rama se vuelve a ver plegada, porque el plegado del mapa no se ha tocado.
pub fn desplegados_por_el_foco(proyecto: &Proyecto, foco: Uuid) -> HashSet<Uuid> {
    let mut desplegados = HashSet::new();
    let mut actual = Some(foco);
    while let Some(id) = actual {
        // La marca de visitados corta un ciclo padre-hijo en un mapa dañado.
        if !desplegados.insert(id) {
            break;
        }
        actual = proyecto.nodes.get(&id).and_then(|nodo| nodo.parent_id);
    }
    desplegados.retain(|id| proyecto.nodes.contains_key(id));
    desplegados
}

/// Nodos que no deben verse por tener algún ancestro plegado, dando por desplegados los de
/// `desplegados` aunque estén plegados en el mapa.
///
/// Es la regla de [`Proyecto::nodos_ocultos_por_plegado`], que llama aquí con un conjunto
/// vacío. La visión paso a paso le pasa [`desplegados_por_el_foco`]: la rama que se recorre se
/// ve desplegada solo mientras se mira, y el plegado guardado en el mapa no cambia.
///
/// El recorrido es iterativo y con marca de visitados: un mapa con un ciclo padre-hijo
/// colgaría la versión recursiva.
pub fn nodos_ocultos_por_plegado_salvo(
    proyecto: &Proyecto,
    desplegados: &HashSet<Uuid>,
) -> HashSet<Uuid> {
    let mut ocultos: HashSet<Uuid> = HashSet::new();
    let mut visitados: HashSet<Uuid> = HashSet::new();
    visitados.insert(proyecto.root_id);

    // Cada entrada lleva si el nodo queda oculto por lo que hay por encima de él.
    let mut pendientes: Vec<(Uuid, bool)> = vec![(proyecto.root_id, false)];

    while let Some((actual, oculto)) = pendientes.pop() {
        if oculto {
            ocultos.insert(actual);
        }

        let Some(nodo) = proyecto.nodes.get(&actual) else {
            continue;
        };

        // Los hijos se ocultan si ya venían ocultos o si este nodo está plegado.
        let ocultar_hijos = oculto || (nodo.collapsed && !desplegados.contains(&actual));
        for &id_hijo in &nodo.children {
            if visitados.insert(id_hijo) {
                pendientes.push((id_hijo, ocultar_hijos));
            }
        }
    }

    ocultos
}
