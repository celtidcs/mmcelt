# 🛑 Control Humano y Directivas de Corrección (Human-in-the-Loop)

Convierte a MMCelt en tu **consola de supervisión y veto** frente a lo que la IA propone.

### 🛡️ El Flujo de Corrección:
1. La IA te presenta un mapa mental o un plan de trabajo.
2. Si detectas un error arquitectónico o una librería que no deseas:
   - Cambia el nodo a **`⛔ Descartado`** o **`⚠️ Requiere Corrección`**.
   - En el campo **"🛑 Corrección / Instrucción Exigida a la IA"**, escribe tu orden explícita (ej. *"No usar librerías externas, implementar con la librería estándar de Rust"*).
3. Abre el menú **`🤖 Inteligencia Artificial` > `🛑 Enviar Correcciones y Directivas a la IA...`**.
4. Pulsa **`📋 Copiar Directivas de Corrección`** y pégalo en tu chat con la IA (o deja que tu agente de consola, como Claude Code, Codex CLI o Antigravity CLI, las consulte directamente mediante la herramienta MCP `mmcelt_get_human_feedback`).
5. La IA leerá las órdenes de veto obligatorio y reajustará su código de inmediato.

### 🟣 Qué ha hecho la IA, de un vistazo
- Los nodos que creas tú nacen **`⚪ Sin marcar`**: no llevan icono de revisión.
- Un nodo que la IA **acaba de crear** se dibuja con **otro color de fondo y de borde** hasta que lo seleccionas. Después recupera su aspecto normal y conserva el icono **`🤖 Generado por IA`**.
- Si la IA **cambia un nodo que ya existía**, pasa a **`⏳ Pendiente de Revisión`** y el reloj se pinta en **color de aviso**.

Abrir el mapa o recargarlo cuando la IA lo cambia no quita el resalte: solo lo quita seleccionar el nodo. Quitarlo no es un cambio del mapa, así que no se deshace. Eso sí, solo queda en el archivo al guardar: si cierras MMCelt sin haber guardado, te pregunta si quieres guardar.

### ✅ Aprobar un nodo, y qué pasa después
Cuando das por bueno un nodo, ponle **`🛡️ Aprobado por Usuario`** en el inspector. Es tu firma sobre ese contenido. Tanto los controles de supervisión humana como los de prioridad y estado muestran iconos homogéneos en el menú y en el propio nodo en el lienzo.

**Esa firma caduca sola.** Si más tarde la IA cambia ese nodo —sus notas, su estado, su prioridad o su ruta de archivo—, el nodo vuelve automáticamente a **`⏳ Pendiente de Revisión`**. Lo mismo pasa con un nodo **`⚪ Sin marcar`** o **`⚠️ Requiere Corrección`** que la IA modifique.

El motivo es simple: aprobaste un texto concreto, no el nodo para siempre. Sin esta caducidad verías tu propio visto bueno sobre algo que no has leído, que es justo lo contrario de para lo que sirve este programa.

Repetir el mismo valor no cuenta como cambio, así que una sincronización rutinaria de la IA que no toca nada **no** te obliga a revisar de nuevo lo que ya diste por bueno.

Lo que escribiste en el campo de corrección **nunca se borra**, aunque la IA acate la orden: así puedes comprobar si de verdad hizo lo que le pediste.

### 🤖 Quién descartó cada camino
MMCelt distingue tus decisiones de las de la IA. Un nodo **`⛔ Descartado`** se presenta a la IA como descartado por la IA y pendiente de tu revisión, no como una orden tuya, solo si la última mano sobre él es de la IA: su control humano es **`🤖 Generado por IA`** o **`⏳ Pendiente de Revisión`** y no lo has tocado desde que lo cambió un agente. En cuanto lo tocas tú, ya sea descartándolo en el inspector o en el menú contextual, editando cualquiera de sus campos o eligiendo su control humano, el descarte cuenta como tuyo sin que tengas que cambiar nada más. Si un agente vuelve a cambiar el nodo después, la última mano vuelve a ser suya. Si la IA descartó un camino y estás de acuerdo, ponle **`🛡️ Aprobado por Usuario`**, o **`⚠️ Requiere Corrección`** si quieres explicar qué hay que hacer. Igualmente, una corrección que la IA ya atendió, con el nodo en **`⏳ Pendiente de Revisión`** y sin que lo hayas vuelto a tocar, le llega como atendida y pendiente de tu revisión; si no te convence, vuelve a marcarla como **`⚠️ Requiere Corrección`**.
