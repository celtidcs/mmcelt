//! # Orquestación de la exportación e importación `.mm` (`exportacion_freemind_comando.rs`)
//!
//! Enlaza el diálogo de archivo, `crate::exportacion_freemind` (que solo sabe de XML) y el
//! estado de la aplicación. Vive fuera de `impl AplicacionMapaMental` a propósito, igual que
//! `exportacion_opml_comando.rs`: ver el motivo detallado ahí.

use crate::textos::Texto;
use crate::AplicacionMapaMental;

/// Exporta el mapa activo a un documento `.mm` de FreeMind/Freeplane.
///
/// Los campos de MMCelt sin equivalente nativo en `.mm` viajan como JSON dentro de la nota de
/// cada nodo, según decide el módulo interno de metadatos externos del dominio. Nada se pierde.
pub fn exportar(app: &mut AplicacionMapaMental) {
    let idioma = app.idioma();
    let nombre_propuesto = format!("{}.mm", app.mapa().proyecto().title);
    let Some(ruta) =
        crate::ui::dialogos::pedir_archivo_freemind_para_exportar(&nombre_propuesto, idioma)
    else {
        return;
    };

    let guardado = crate::exportacion_freemind::exportar_a_freemind(app.mapa().proyecto())
        .and_then(|xml| app.guardar_documento_auxiliar(&ruta, xml.as_bytes()));
    match guardado {
        Ok(()) => {
            let aviso = Texto::AvisoFreemindExportado
                .en(idioma)
                .replace("{}", &ruta.display().to_string());
            app.establecer_estado(aviso);
        }
        Err(e) => app.reportar_error(&e, Texto::ContextoExportarFreemind),
    }
}

/// Importa un mapa desde un documento `.mm`.
///
/// Si el archivo lleva el bloque JSON de MMCelt, reconstruye estado, prioridad, rol, revisión,
/// comentario, ruta, etiquetas, posición, plegado y conexiones cruzadas exactos. Si no —un
/// archivo genuinamente ajeno—, los nodos entran con valores por defecto y el aviso lo dice
/// explícitamente.
pub fn importar(app: &mut AplicacionMapaMental) {
    let idioma = app.idioma();
    let Some(ruta) = crate::ui::dialogos::pedir_archivo_freemind_para_importar(idioma) else {
        return;
    };
    crate::ui::apertura_del_mapa::pedir_apertura(
        app,
        crate::apertura_en_segundo_plano::ClaseDeApertura::ImportarFreemind,
        ruta,
    );
}

/// Importa el documento de `ruta` y, si es un mapa válido, sustituye con él el mapa abierto.
///
/// Separada de [`importar`] para comprobarla sin diálogo. El mapa reconstruido se valida
/// antes de colocarlo o sustituir nada: un documento con identificadores repetidos,
/// conexiones colgantes o más profundidad o nodos de los admitidos se guardaba sin queja y
/// después no se podía volver a abrir.
#[cfg(test)]
pub(crate) fn importar_desde_ruta(app: &mut AplicacionMapaMental, ruta: &std::path::Path) {
    let preparado = preparar_importacion(ruta, app.idioma());
    crate::ui::apertura_del_mapa::colocar_mapa_abierto(app, preparado);
}

/// Lee, interpreta y valida el documento de `ruta` y prepara el mapa y su aviso, sin tocar la
/// aplicación: es lo que hace el trabajador de aperturas.
pub(crate) fn preparar_importacion(
    ruta: &std::path::Path,
    idioma: crate::textos::Idioma,
) -> crate::apertura_en_segundo_plano::MapaAbierto {
    use crate::apertura_en_segundo_plano::MapaAbierto;
    let contenido = match crate::storage::leer_documento_de_texto(ruta) {
        Ok(texto) => texto,
        Err(error) => {
            return MapaAbierto::Fallo {
                error,
                contexto: Texto::ContextoImportarFreemind,
            }
        }
    };

    let importado = match crate::exportacion_freemind::importar_desde_freemind(&contenido) {
        Ok(importado) => importado,
        Err(_) => return MapaAbierto::SinInterpretar(Texto::AvisoFreemindNoSePudoInterpretar),
    };
    if let Err(error) = importado.proyecto.validar_estructura() {
        // Unir varias raíces añade un nivel: si es eso lo que pasa del límite, se dice.
        let contexto = if crate::exportacion_freemind::la_union_de_raices_paso_del_limite(
            &importado.proyecto,
            importado.raices_del_documento,
            &error,
        ) {
            Texto::ContextoImportarFreemindVariasRaicesAlTope
        } else {
            Texto::ContextoImportarFreemind
        };
        return MapaAbierto::Fallo { error, contexto };
    }
    let ruta_texto = ruta.display().to_string();
    let (preparado, aviso) = preparar_mapa_importado(importado, idioma, &ruta_texto);
    MapaAbierto::Listo {
        proyecto: Box::new(preparado.proyecto),
        archivo: None,
        aviso,
    }
}

/// Prepara el proyecto reconstruido y el aviso tras un `importar_desde_freemind`.
///
/// Separada de [`importar`] para poder comprobarla sin diálogos de archivo: un documento ajeno no
/// trae posiciones de MMCelt, así que todos sus nodos nacen amontonados en el origen si no se
/// aplica la disposición automática. Un documento propio ya trae posiciones exactas y no se toca.
fn preparar_mapa_importado(
    mut importado: crate::exportacion_freemind::ProyectoImportadoFreemind,
    idioma: crate::textos::Idioma,
    ruta_texto: &str,
) -> (
    crate::exportacion_freemind::ProyectoImportadoFreemind,
    String,
) {
    let mut aviso = if importado.trae_metadatos_mmcelt {
        Texto::AvisoFreemindImportado
            .en(idioma)
            .replace("{}", ruta_texto)
    } else {
        crate::layout::aplicar_disposicion_automatica(&mut importado.proyecto);
        Texto::AvisoFreemindImportadoSinMetadatos
            .en(idioma)
            .replace("{}", ruta_texto)
    };
    // Con varias raíces se dice que se han unido bajo una nueva: antes se perdían en silencio.
    if importado.raices_del_documento > 1 {
        aviso.push(' ');
        aviso.push_str(
            &Texto::AvisoImportacionVariasRaices
                .en(idioma)
                .replace("{}", &importado.raices_del_documento.to_string()),
        );
    }
    (importado, aviso)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::textos::Idioma;

    /// Comprueba que un `.mm` ajeno que amontona todos los nodos en el origen
    /// quede en posiciones distintas llamando a la disposición automática.
    #[test]
    fn preparar_mapa_importado_dispone_un_mm_ajeno() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<map version="1.0.1">
  <node TEXT="Idea central" ID="ID_1">
    <node TEXT="Rama uno" ID="ID_2"/>
    <node TEXT="Rama dos" ID="ID_3"/>
    <node TEXT="Rama tres" ID="ID_4"/>
  </node>
</map>"#;
        let importado = crate::exportacion_freemind::importar_desde_freemind(xml).unwrap();
        assert!(!importado.trae_metadatos_mmcelt);

        let (preparado, _aviso) = preparar_mapa_importado(importado, Idioma::Espanol, "x.mm");

        let mut posiciones: Vec<[f32; 2]> =
            preparado.proyecto.nodes.values().map(|n| n.pos).collect();
        posiciones.dedup();
        assert!(
            posiciones.len() > 1,
            "el comando debe separar los nodos amontonados de un .mm ajeno"
        );
    }

    /// Comprueba el lado positivo: un `.mm` propio de MMCelt no se toca y sus posiciones
    /// sobreviven exactas.
    #[test]
    fn preparar_mapa_importado_no_toca_un_mm_propio() {
        let mut original = crate::model::Proyecto::nuevo_vacio("Con posiciones");
        let raiz_id = original.root_id;
        let hijo_id = original.anadir_hijo(raiz_id, "Hijo");
        original.nodes.get_mut(&hijo_id).unwrap().pos = [77.0, -33.0];

        let xml = crate::exportacion_freemind::exportar_a_freemind(&original)
            .expect("exportar el documento");
        let importado = crate::exportacion_freemind::importar_desde_freemind(&xml).unwrap();
        assert!(importado.trae_metadatos_mmcelt);

        let (preparado, _aviso) = preparar_mapa_importado(importado, Idioma::Espanol, "x.mm");

        for (id, nodo_original) in &original.nodes {
            assert_eq!(
                preparado.proyecto.nodes.get(id).unwrap().pos,
                nodo_original.pos
            );
        }
    }
}
