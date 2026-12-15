# 🟣 MCP-Server und KI-Agenten

Eine sichere und direkte Brücke, über die Modelle künstlicher Intelligenz Mindmaps auf Ihrem Rechner lesen und erstellen können.

### ⚡ Einfache Ein-Klick-Verbindung

Sie müssen keine komplizierten Konfigurationsdateien bearbeiten. Verbinden Sie Ihre Agenten direkt aus der Anwendung heraus:

1. Öffnen Sie das Menü `🤖 Künstliche Intelligenz` → `🔌 MMCelt mit meinen KIs verbinden...`.
2. MMCelt sucht automatisch nach installierten Terminal-Assistenten auf Ihrem Rechner (Claude Code, Codex CLI und Antigravity CLI).
3. Klicken Sie neben dem gewünschten Assistenten auf die Schaltfläche **Verbinden**. Fertig!
4. Wenn der Assistent in einem anderen Ordner installiert ist, klicken Sie in seiner Karte auf **📂 Pfad ändern...** und wählen Sie sein Programm. MMCelt merkt es sich; **Erkennung verwenden** kehrt zur automatischen Suche zurück.

5. Wenn Sie mehrere Konten desselben Agenten verwenden, erscheint jedes auf einer eigenen Karte mit dem Namen seines Ordners (zum Beispiel Konto „.claude2“). MMCelt findet sie selbst: Es sieht sich die Ordner in Ihrem persönlichen Ordner an, die wie der Ordner des Agenten heißen und noch etwas dahinter haben, und die, auf die CLAUDE_CONFIG_DIR oder CODEX_HOME zeigen. **Verbinden** trägt MMCelt in diesem Konto ein, und beim Senden einer Karte öffnet sich die Konsole mit ihm. Liegt ein Konto woanders, klicken Sie auf **Konto hinzufügen** und wählen den Agenten und seinen Ordner; **Konto entfernen** blendet es aus, ohne etwas zu löschen. Antigravity CLI (agy) verwendet nur sein Standardkonto: Es gibt keine dokumentierte Möglichkeit, einen anderen Konfigurationsordner zu wählen, daher würde ein von Hand hinzugefügtes Konto nicht verwendet.

Wenn Sie später einen weiteren Assistenten installieren, öffnen Sie dieses Fenster einfach erneut: Die Erkennung erfolgt bei jedem Aufruf dynamisch. Der Status „Verbunden“ stellt sicher, dass der Assistent weiß, wo MMCelt zu finden ist und wie er über `--mcp-server` mit ihm kommuniziert.

Standardmäßig bittet der Agent jedes Mal um Erlaubnis, bevor er ein Werkzeug von MMCelt verwendet. Das Kästchen **Dem Agenten erlauben, die Werkzeuge von MMCelt ohne Nachfrage zu verwenden** ist eine einzige Einstellung für alle Agenten. Ist es angekreuzt, erteilt MMCelt beim Verbinden die Freigabe für Sie: In Codex CLI schreibt es in dessen `config.toml` die Freigabe der Werkzeuge von MMCelt und das Vertrauen in den Arbeitsordner, und in Claude Code fügt es die Regel `mcp__mmcelt__*` in die Datei `.claude/settings.local.json` des Arbeitsordners ein. In Antigravity CLI ändert es nichts. Das Kästchen ist anfangs nicht angekreuzt. Wenn Sie es ankreuzen oder abwählen, verbindet MMCelt die bereits mit dem Arbeitsordner verbundenen Agenten sofort mit der neuen Erlaubnis neu und meldet es in der Statusleiste. Beim Abwählen entfernt MMCelt die Regel `mcp__mmcelt__*` aus Claude Code und die Zeile `default_tools_approval_mode = "approve"` aus Codex CLI; einen anderen Wert, den Sie von Hand in diesen Schlüssel geschrieben haben, behält es. Nur das Vertrauen von Codex CLI in den Ordner bleibt: Um es zu entfernen, öffnen Sie die `config.toml` von Codex im Ordner `.codex` Ihres persönlichen Ordners (oder in dem, auf den `CODEX_HOME` zeigt) und löschen den Abschnitt `projects` des Arbeitsordners oder seine Zeile `trust_level`. Claude Code fragt trotzdem einmal, ob Sie dem Ordner vertrauen: Antworten Sie mit Ja. Beim erneuten Verbinden von Codex CLI bleiben die Freigaben der einzelnen Werkzeuge und die übrigen Einstellungen seines MMCelt-Abschnitts erhalten.

### ⚙️ Manuelle Konfiguration und eingebetteter Server

Um Ihren MCP-Client manuell einzurichten, fügen Sie diesen Eintrag in dessen JSON-Konfiguration ein:
```json
{
  "mcpServers": {
    "mmcelt": {
      "command": "C:/pfad/zu/mmcelt.exe",
      "args": ["--mcp-server"],
      "env": { "MMCELT_WORKSPACE": "C:/pfad/zu/ihrem/projekt" }
    }
  }
}
```

Der MCP-Server ist **direkt in die ausführbare Datei von MMCelt eingebettet**: Er benötigt weder eine externe Laufzeitumgebung noch zusätzliche Abhängigkeiten.

### 🛡️ Höchste Sicherheit: Arbeitsordner und Backups

Ihre Sicherheit steht an erster Stelle. Wenn ein KI-Assistent mit MMCelt arbeitet, **hat er ausschließlich die Berechtigung, innerhalb Ihres Projektordners zu lesen und zu schreiben**. Dieser Bereich wird über die Umgebungsvariable `MMCELT_WORKSPACE` festgelegt.

Jeder Versuch der KI, auf Ordner außerhalb dieses Bereichs zuzugreifen, wird sofort abgewiesen. Zudem sorgen weitere Sicherheitsmechanismen für Schutz:
- **Automatische Sicherungskopien:** Bevor ein Agent eine Mindmap überschreibt, an der Sie gearbeitet haben, oder ihr Dokument für die KI, speichert MMCelt eine Kopie in `Arbeit mit Agenten/Sicherungskopien`, in einem Ordner pro Mindmap und mit Datum und Uhrzeit im Namen (z. B. `plan 2026-12-15 16.11.05.mmcelt`), die sich direkt mit MMCelt öffnen lässt. Von jeder Datei bleiben die 10 neuesten Kopien erhalten; die Zahl ändern Sie in `preferencias.json` mit `copias_de_seguridad_por_archivo`. Sollte Ihnen etwas nicht zusagen, bleibt Ihr vorheriger Stand vollständig erhalten.
- **Respekt vor Ihren Ideen:** Die KI kann neue Zweige und Verbindungen vorschlagen, wird jedoch **niemals von Ihnen erstellte Knoten löschen oder verschieben**: Löschen kann sie nur Blätter, die sie selbst erstellt hat und die niemand angerührt hat, und alles andere, was sie entfernen möchte, markiert sie als Verworfen, damit Sie entscheiden. Alle KI-Vorschläge werden optisch als „KI-generiert“ markiert, sodass immer Sie entscheiden, ob Sie sie genehmigen oder korrigieren.

### 🔨 Die 6 offiziellen Werkzeuge des MCP-Servers

Der Assistent verfügt über sechs offizielle Werkzeuge, die speziell für die Zusammenarbeit mit Ihnen entwickelt wurden:

- `mmcelt_workspace_info`: Fragt ab, welcher Ordner freigegeben ist und welche `.mmcelt`-Maps darin liegen. Dies wird zuerst geprüft, um keine Pfade zu erfinden.
- `mmcelt_create_mindmap`: Erstellt neue Mindmaps im `.mmcelt`-Format.
- `mmcelt_read_mindmap`: Liest die Struktur Ihrer Map, Notizen und offenen Fragen.
- `mmcelt_sync_ai_progress`: Baut die Map aus, indem Knoten mit Rollen, Prioritäten und Beziehungen hinzugefügt werden. Außerdem benennt es Knoten um, entfernt Schlagwörter und löscht eigene, unberührte Entwürfe. In seiner letzten Lieferung setzt es `work_finished: true`, damit MMCelt die Sperre der Mindmap aufhebt.
- `mmcelt_get_human_feedback`: Liest Ihre Korrekturen und Anweisungen, bevor sensible Bereiche bearbeitet werden. Wege, die die KI selbst verworfen hat, und Korrekturen, die sie bereits erledigt hat, erhält sie getrennt, als noch von Ihnen zu prüfen, und nicht als Ihre Anweisungen.
- `mmcelt_export_ai_markdown`: Wandelt die Mindmap in eine strukturierte Markdown-Zusammenfassung um.

### 🌱 Wenn Sie die Mindmap selbst erstellt haben: Wahrung Ihrer Urheberschaft

Der Agent kann Ihre Mindmap erweitern, sie jedoch niemals ersetzen. Er fügt Knoten mit Rollen und Schlagwörtern hinzu und zieht Verbindungen zwischen getrennten Zweigen.
Alles Hinzugefügte wird als KI-generiert gekennzeichnet, kann nicht als von Ihnen freigegeben signiert werden und wird niemals einen Pfad reaktivieren, den Sie als verworfen markiert haben.

### 🏷️ Knoten mit identischem Namen

In einem Entscheidungsdiagramm ist es völlig normal, dass sich Begriffe (wie „Ja“, „Nein“ oder „Offen“) in verschiedenen Zweigen wiederholen. Wenn die KI eine Änderung anfordert und dabei nur einen mehrdeutigen Namen nennt, lehnt MMCelt den Befehl ab und liefert die eindeutigen Bezeichner aller Treffer zurück, damit die KI präzisiert, welcher Knoten gemeint war. So werden Verwechslungen zuverlässig verhindert.

### 🧭 Und wenn keine Assistenten im Terminal installiert sind?

Keine Sorge: MMCelt ist auch ohne installierte Terminal-Agenten uneingeschränkt nutzbar. Sie können Webdienste wie ChatGPT, Claude.ai oder Gemini im Browser nutzen, indem Sie die Optionen `🤖 Künstliche Intelligenz` → `📋 Master-Prompt für KI kopieren...` oder `💾 .md-Datei für KI exportieren...` verwenden. Fügen Sie die Antwort anschließend einfach in `🤖 Künstliche Intelligenz` → `📥 Aus KI importieren (ChatGPT, Claude, Gemini)...` ein, um den Text sofort in visuelle Knoten zu verwandeln.
