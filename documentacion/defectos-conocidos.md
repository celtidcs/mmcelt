Defectos y limitaciones conocidos de MMCelt

Este documento reúne los defectos y las limitaciones de la versión 0.18 de MMCelt que se conocen y siguen sin corregir, con lo que ocurre, a quién afecta, cómo evitarlo y, cuando sirve a quien quiera modificar el programa, en qué parte del código está; lo ya corregido se cuenta en documentacion/historial-de-cambios.md.

Dependencias sin mantenimiento en la accesibilidad de Linux

La auditoría de dependencias señala tres bibliotecas que ya no reciben mantenimiento por separado: zbus_names, zvariant y zvariant_derive (avisos RUSTSEC-2026-0371, RUSTSEC-2026-0370 y RUSTSEC-2026-0372). Son avisos de falta de mantenimiento, no vulnerabilidades conocidas: sus autores las han integrado en zbus 6.

Llegan a MMCelt solo a través de la accesibilidad, la parte que permite a los lectores de pantalla leer los botones y los menús. En Linux, esa parte habla con el escritorio mediante zbus 5, y ni la versión más reciente de la biblioteca de accesibilidad que usa egui ha pasado todavía a zbus 6. Se ha preferido conservar la accesibilidad a quitarla para silenciar el aviso. Desaparecerá al actualizar egui cuando esa biblioteca dé el paso.

Proxy con configuración automática o con autenticación integrada

El aviso de versión nueva sale por el proxy del sistema, pero solo entiende un proxy escrito a mano: el de las variables de entorno ALL_PROXY, HTTPS_PROXY y HTTP_PROXY o, en Windows, el que esté activado en las opciones de internet. No interpreta la configuración automática por PAC o WPAD ni hace la autenticación integrada NTLM o Kerberos, que son habituales en redes de empresa. Detrás de un proxy así la consulta no llega a GitHub y el aviso no aparece; el resto del programa no se ve afectado, porque la consulta es opcional. Se puede rodear definiendo HTTPS_PROXY con la dirección de un proxy que no pida esa autenticación. La lectura del proxy está en la función proxy_del_sistema de bibliotecas/aviso-version-github/src/consulta.rs.

La consola de los agentes en Linux, sin comprobar en esta versión

Al confirmar un envío, MMCelt abre la consola del agente en una ventana nueva de terminal. Ese recorrido está comprobado en Windows. En Linux, MMCelt busca en el PATH, por este orden, x-terminal-emulator, gnome-terminal, konsole y xfce4-terminal, y usa la primera que encuentra; si no hay ninguna, avisa de que no encuentra una terminal. Esa apertura todavía no está comprobada de principio a fin en esta versión, así que en Linux puede fallar sin que se sepa de antemano. Si no se abre, el envío queda igualmente guardado en su carpeta, dentro de la carpeta visible «Trabajo con agentes», y se puede abrir el agente a mano en la carpeta del proyecto y pedirle que lea el archivo de instrucciones completas de ese envío. La lista de terminales está en la función abrir_en_el_sistema de src/lanzador_agentes.rs.

Claude Code pregunta una vez si confía en la carpeta

La casilla «Permitir que el agente use las herramientas de MMCelt sin preguntar» de la ventana de conexiones evita que Claude Code pida permiso cada vez que usa una herramienta de MMCelt, pero no evita otra pregunta: la primera vez que Claude Code se abre en una carpeta, pregunta si se confía en ella. Su documentación no ofrece ningún ajuste para dar esa respuesta por adelantado, así que MMCelt no lo intenta. Hay que contestar que sí una vez por carpeta; la vista previa del envío a Claude Code lo recuerda. Con Codex CLI no ocurre, porque la casilla también marca la carpeta como de confianza en su configuración.

Desmarcar la casilla de permisos deja la confianza de Codex CLI en la carpeta

Cuando se marca la casilla «Permitir que el agente use las herramientas de MMCelt sin preguntar», MMCelt aprueba las herramientas en la configuración de Codex CLI y en los ajustes locales de Claude Code de la carpeta de trabajo, y en Codex CLI marca además la carpeta de trabajo como de confianza. Al desmarcarla, MMCelt vuelve a conectar los agentes conectados a esa carpeta y retira las dos aprobaciones que escribió, pero no la confianza de Codex CLI en la carpeta: esa marca la usa Codex para todo su trabajo en la carpeta, no solo para MMCelt, y la persona pudo ponerla por su cuenta. Tampoco retira una aprobación que la persona escribiera a mano con la misma regla de Claude Code o con el mismo valor approve de Codex CLI, porque no se distingue de la que escribe MMCelt. Para quitar la confianza hay que abrir el config.toml de Codex, en la carpeta .codex de la carpeta personal o en la que indique CODEX_HOME, y borrar la sección de la carpeta de trabajo en la tabla projects o su línea trust_level. La retirada está en las funciones retirar_la_aprobacion_de_mmcelt_toml y retirar_las_herramientas_en_claude_code de src/conectores/permiso_de_las_herramientas.rs.

Descartes hechos antes de la versión 0.18.0

Desde la 0.18.0, MMCelt recuerda en el archivo .mmcelt si una persona ha tocado un nodo desde la última vez que lo cambió un agente, y con eso decide de quién es un descarte y si un agente puede borrar el nodo; la exportación a OPML y FreeMind conserva esa marca. Los mapas guardados con versiones anteriores no la tienen. Un nodo de la IA que la persona descartó entonces sin cambiar su control humano, que sigue en Generado por IA o Pendiente de Revisión, se sigue presentando como descartado por la IA hasta que la persona vuelva a tocarlo: basta con cambiar su control humano o editar cualquiera de sus campos. La regla está en las funciones la_ultima_mano_es_de_la_ia y atribucion_de_la_revision de src/model/tipos.rs.

Si encuentras algo que falle y no esté aquí, abre una incidencia en https://github.com/celtidcs/mmcelt/issues con los pasos para reproducirlo.
