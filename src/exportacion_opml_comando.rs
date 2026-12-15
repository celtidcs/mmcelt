//! # Orquestación de la exportación e importación OPML (`exportacion_opml_comando.rs`)
//!
//! Enlaza el diálogo de archivo, `crate::exportacion_opml` (que solo sabe de XML) y el estado
//! de la aplicación. Vive fuera de `impl AplicacionMapaMental` a propósito, siguiendo el mismo
//! patrón que `guardado_como.rs` y `traslado.rs`: la orquestación de un flujo de usuario no es
//! responsabilidad del objeto central del mapa, así que no le suma un método más.
//!
//! No lleva la comprobación de solo lectura por raíz de volumen: exportar escribe en un archivo
//! elegido por la persona, fuera del espacio de trabajo activo, y no lo pone en riesgo; importar
//! sustituye el mapa igual que «Abrir» o «Escanear carpeta», que tampoco la llevan.

use crate::textos::Texto;
use crate::AplicacionMapaMental;

/// Exporta el mapa activo a un documento OPML.
///
/// Los campos de MMCelt sin equivalente nativo en OPML —estado, prioridad, rol, revisión,
/// comentario, ruta, conexiones cruzadas— viajan como JSON dentro de la nota de cada nodo, según
/// decide el módulo interno de metadatos externos del dominio. Nada se pierde.
pub fn exportar(app: &mut AplicacionMapaMental) {
    let idioma = app.idioma();
    let nombre_propuesto = format!("{}.opml", app.mapa().proyecto().title);
    let Some(ruta) =
        crate::ui::dialogos::pedir_archivo_opml_para_exportar(&nombre_propuesto, idioma)
    else {
        return;
    };

    let guardado = crate::exportacion_opml::exportar_a_opml(app.mapa().proyecto())
        .and_then(|xml| app.guardar_documento_auxiliar(&ruta, xml.as_bytes()));
    match guardado {
        Ok(()) => {
            let aviso = Texto::AvisoOpmlExportado
                .en(idioma)
                .replace("{}", &ruta.display().to_string());
            app.establecer_estado(aviso);
        }
        Err(e) => app.reportar_error(&e, Texto::ContextoExportarOpml),
    }
}

/// Importa un mapa desde un documento OPML.
///
/// Si el archivo lleva el bloque JSON de MMCelt, reconstruye estado, prioridad, rol, revisión,
/// comentario, ruta, etiquetas, posición, plegado y conexiones cruzadas exactos. Si no —un
/// archivo genuinamente ajeno—, los nodos entran con valores por defecto y el aviso lo dice
/// explícitamente, en vez de fingir que el mapa importado es completo.
pub fn importar(app: &mut AplicacionMapaMental) {
    let idioma = app.idioma();
    let Some(ruta) = crate::ui::dialogos::pedir_archivo_opml_para_importar(idioma) else {
        return;
    };
    crate::ui::apertura_del_mapa::pedir_apertura(
        app,
        crate::apertura_en_segundo_plano::ClaseDeApertura::ImportarOpml,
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
                contexto: Texto::ContextoImportarOpml,
            }
        }
    };

    let importado = match crate::exportacion_opml::importar_desde_opml(&contenido) {
        Ok(importado) => importado,
        Err(_) => return MapaAbierto::SinInterpretar(Texto::AvisoOpmlNoSePudoInterpretar),
    };
    if let Err(error) = importado.proyecto.validar_estructura() {
        // Unir varias raíces añade un nivel: si es eso lo que pasa del límite, se dice.
        let contexto = if crate::exportacion_opml::la_union_de_raices_paso_del_limite(
            &importado.proyecto,
            importado.raices_del_documento,
            &error,
        ) {
            Texto::ContextoImportarOpmlVariasRaicesAlTope
        } else {
            Texto::ContextoImportarOpml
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

/// Prepara el proyecto reconstruido y el aviso a mostrar tras un `importar_desde_opml`.
///
/// Separada de [`importar`] para poder comprobarla sin diálogos de archivo: un documento ajeno no
/// trae posiciones de MMCelt, así que todos sus nodos nacen amontonados en el origen si no se
/// aplica la disposición automática. Un documento propio ya trae posiciones exactas y no se toca.
fn preparar_mapa_importado(
    mut importado: crate::exportacion_opml::ProyectoImportado,
    idioma: crate::textos::Idioma,
    ruta_texto: &str,
) -> (crate::exportacion_opml::ProyectoImportado, String) {
    let mut aviso = if importado.trae_metadatos_mmcelt {
        Texto::AvisoOpmlImportado
            .en(idioma)
            .replace("{}", ruta_texto)
    } else {
        crate::layout::aplicar_disposicion_automatica(&mut importado.proyecto);
        Texto::AvisoOpmlImportadoSinMetadatos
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

    /// Comprueba que un OPML ajeno que amontona todos los nodos en el origen
    /// quede en posiciones distintas llamando a la disposición automática.
    #[test]
    fn preparar_mapa_importado_dispone_un_opml_ajeno() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<opml version="2.0">
  <head><title>Ajeno</title></head>
  <body>
    <outline text="Idea central">
      <outline text="Rama uno"/>
      <outline text="Rama dos"/>
      <outline text="Rama tres"/>
    </outline>
  </body>
</opml>"#;
        let importado = crate::exportacion_opml::importar_desde_opml(xml).unwrap();
        assert!(!importado.trae_metadatos_mmcelt);

        let (preparado, _aviso) = preparar_mapa_importado(importado, Idioma::Espanol, "x.opml");

        let mut posiciones: Vec<[f32; 2]> =
            preparado.proyecto.nodes.values().map(|n| n.pos).collect();
        posiciones.dedup();
        assert!(
            posiciones.len() > 1,
            "el comando debe separar los nodos amontonados de un OPML ajeno"
        );
    }

    /// Comprueba el lado positivo: un OPML propio de MMCelt no se toca y sus posiciones
    /// sobreviven exactas.
    #[test]
    fn preparar_mapa_importado_no_toca_un_opml_propio() {
        let mut original = crate::model::Proyecto::nuevo_vacio("Con posiciones");
        let raiz_id = original.root_id;
        let hijo_id = original.anadir_hijo(raiz_id, "Hijo");
        original.nodes.get_mut(&hijo_id).unwrap().pos = [77.0, -33.0];

        let xml =
            crate::exportacion_opml::exportar_a_opml(&original).expect("exportar el documento");
        let importado = crate::exportacion_opml::importar_desde_opml(&xml).unwrap();
        assert!(importado.trae_metadatos_mmcelt);

        let (preparado, _aviso) = preparar_mapa_importado(importado, Idioma::Espanol, "x.opml");

        for (id, nodo_original) in &original.nodes {
            assert_eq!(
                preparado.proyecto.nodes.get(id).unwrap().pos,
                nodo_original.pos
            );
        }
    }
}
