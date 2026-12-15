# 🟣 Servidor MCP y agentes de IA

Un puente directo y seguro para que las inteligencias artificiales lean y creen mapas mentales en tu equipo.

### ⚡ Conexión sencilla en un clic

No necesitas editar archivos de configuración complicados. Puedes conectar tus agentes desde la propia aplicación:

1. Ve al menú `🤖 Inteligencia Artificial` → `🔌 Conectar MMCelt con mis IAs...`.
2. MMCelt buscará automáticamente qué asistentes de terminal tienes instalados en tu equipo (Claude Code, Codex CLI y Antigravity CLI).
3. Pulsa el botón **Conectar** junto al asistente que quieras usar. ¡Y listo!
4. Si el asistente está instalado en otra carpeta, pulsa **📂 Cambiar ruta...** en su ficha y elige su programa. MMCelt lo recordará; **Usar la detección** vuelve a la búsqueda automática.

5. Si usas varias cuentas de un mismo agente, cada una sale en su propia ficha, con el nombre de su carpeta (por ejemplo, cuenta «.claude2»). MMCelt las encuentra solo: mira las carpetas de tu carpeta personal que se llaman como la del agente seguida de algo más, y las que señalan CLAUDE_CONFIG_DIR o CODEX_HOME. **Conectar** registra MMCelt en esa cuenta, y al enviar un mapa la consola se abre con ella. Si una cuenta está en otro sitio, pulsa **Añadir cuenta**, elige el agente y su carpeta; **Quitar cuenta** la deja de mostrar sin borrar nada. Antigravity CLI (agy) solo usa su cuenta por defecto: no tiene una forma documentada de elegir otra carpeta de configuración, así que una cuenta añadida a mano no se usaría.

Si instalas un asistente nuevo más adelante, abre de nuevo esa ventana: la búsqueda se realiza cada vez que entras. El estado «Conectado» te garantiza que el asistente sabe dónde encontrar a MMCelt y cómo comunicarse con él mediante `--mcp-server`.

Por omisión, el agente te pide permiso cada vez que va a usar una herramienta de MMCelt. La casilla **Permitir que el agente use las herramientas de MMCelt sin preguntar** es un solo ajuste para todos los agentes. Con ella marcada, MMCelt lo deja aprobado al conectar: en Codex CLI escribe en su `config.toml` la aprobación de las herramientas de MMCelt y la confianza en la carpeta de trabajo, y en Claude Code añade la regla `mcp__mmcelt__*` al archivo `.claude/settings.local.json` de la carpeta de trabajo. En Antigravity CLI no cambia nada. La casilla viene desmarcada. Al marcarla o desmarcarla, MMCelt vuelve a conectar enseguida, con el permiso nuevo, los agentes que ya están conectados a la carpeta de trabajo, y te lo cuenta en la barra de estado. Al desmarcarla, MMCelt quita la regla `mcp__mmcelt__*` de Claude Code y la línea `default_tools_approval_mode = "approve"` de Codex CLI; si en esa clave habías puesto otro valor a mano, lo deja. Solo se queda la confianza de Codex CLI en la carpeta: para quitarla, abre el `config.toml` de Codex, en la carpeta `.codex` de tu carpeta personal (o en la que indique `CODEX_HOME`), y borra la sección `projects` de la carpeta de trabajo o su línea `trust_level`. Claude Code preguntará aun así una vez si confías en la carpeta: responde que sí. Al volver a conectar Codex CLI se conservan las aprobaciones de cada herramienta y los demás ajustes de su sección de MMCelt.

### ⚙️ Configuración manual y servidor embebido

Para configurar manualmente tu cliente MCP, añade esta entrada en su configuración JSON:
```json
{
  "mcpServers": {
    "mmcelt": {
      "command": "C:/ruta/a/mmcelt.exe",
      "args": ["--mcp-server"],
      "env": { "MMCELT_WORKSPACE": "C:/ruta/a/tu/proyecto" }
    }
  }
}
```

El servidor MCP está **embebido dentro del propio ejecutable de MMCelt**: no requiere ningún entorno de ejecución externo ni dependencias adicionales.

### 🛡️ Seguridad total: tu carpeta de trabajo y copias de seguridad

Tu tranquilidad es lo primero. Cuando un asistente de IA trabaja con MMCelt, **solo tiene permiso para leer y escribir dentro de la carpeta de tu proyecto**. Esta zona delimitada se configura mediante la variable `MMCELT_WORKSPACE`.

Cualquier intento de la IA de acceder a carpetas ajenas de tu disco será rechazado al instante. Y por seguridad adicional:
- **Copias de seguridad automáticas:** Antes de que un agente sobrescriba un mapa en el que has trabajado, o su documento para la IA, MMCelt guarda una copia en `Trabajo con agentes/Copias de seguridad`, en una carpeta por mapa y con la fecha y la hora en el nombre (por ejemplo `plan 2026-12-15 16.11.05.mmcelt`), que se abre directamente con MMCelt. De cada archivo se conservan las 10 más recientes; la cifra se cambia en `preferencias.json`, con `copias_de_seguridad_por_archivo`. Si algo no te gusta, tu trabajo anterior sigue intacto.
- **Respeto a tus ideas:** La IA puede sugerir nuevas ramas y conexiones, pero **nunca borrará ni moverá** nodos que hayas creado tú: solo puede borrar hojas que creó ella misma y que nadie ha tocado, y lo demás que quiera quitar lo marca como Descartado para que decidas tú. Todo lo que la IA proponga quedará marcado visualmente como «Generado por IA» para que seas siempre tú quien decida si lo apruebas o lo corriges.

### 🔨 Las 6 herramientas oficiales del servidor MCP

El asistente dispone de seis herramientas oficiales diseñadas específicamente para colaborar contigo:

- `mmcelt_workspace_info`: Consulta qué carpeta tiene autorizada y qué mapas existen en ella. Es lo primero que revisa para no inventar rutas.
- `mmcelt_create_mindmap`: Crea mapas mentales nuevos en formato `.mmcelt`.
- `mmcelt_read_mindmap`: Lee la estructura de tu mapa, tus notas y las dudas pendientes.
- `mmcelt_sync_ai_progress`: Desarrolla el mapa añadiendo nodos con sus roles, prioridades y relaciones. También renombra nodos, quita etiquetas y borra sus propios borradores intactos. En su última entrega pone `work_finished: true`, y así MMCelt levanta el bloqueo del mapa.
- `mmcelt_get_human_feedback`: Lee tus correcciones y directivas antes de tocar partes sensibles. Los descartes que hizo la propia IA y las correcciones que ya atendió le llegan aparte, como pendientes de tu revisión, y no como órdenes tuyas.
- `mmcelt_export_ai_markdown`: Convierte el mapa en un resumen estructurado en Markdown.

### 🌱 Si creaste el mapa tú mismo: respeto total a tu autoría

El agente puede ampliar tu mapa, pero nunca reemplazarlo. Añade nodos con sus roles y etiquetas, y traza conexiones entre ramas separadas.
Todo lo que añade nace marcado como generado por IA, no puede firmar nada como aprobado por ti, y no reconectará un camino que hayas marcado como descartado.

### 🏷️ Nodos con el mismo nombre

En un mapa de decisiones es natural repetir palabras comunes (como «Sí», «No» o «Pendiente») en varias ramas distintas. Si la IA solicita modificar un nodo indicando solo un nombre repetido, MMCelt rechaza la orden ambigua y le devuelve los identificadores únicos de cada coincidencia para que aclare exactamente cuál desea modificar. Así se evitan confusiones indeseadas.

### 🧭 ¿Y si no tienes asistentes instalados en la consola?

No te preocupes: MMCelt es totalmente útil aunque no tengas instalado ningún agente en la terminal. Puedes trabajar con servicios web como ChatGPT, Claude.ai o Gemini en tu navegador usando las opciones `🤖 Inteligencia Artificial` → `📋 Copiar Prompt Maestro para IA...` o `💾 Exportar Archivo .md para IA...`. Luego solo tienes que pegar la respuesta en `🤖 Inteligencia Artificial` → `📥 Importar desde IA (ChatGPT, Claude, Gemini)...` para transformar el texto en nodos visuales al instante.
