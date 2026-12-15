# 🛑 Benutzerkontrolle und Korrekturanweisungen (Human-in-the-Loop)

Macht MMCelt zu Ihrer **Überwachungs- und Veto-Konsole** gegenüber KI-Vorschlägen.

### 🛡️ Der Korrektur-Workflow:
1. Die KI liefert eine Mindmap oder einen Entwicklungsplan.
2. Falls Sie Architekturfehler oder unerwünschte Bibliotheken entdecken:
   - Setzen Sie den Knoten auf **`⛔ Verworfen`** oder **`⚠️ Korrektur erforderlich`**.
   - Schreiben Sie in das Feld **„🛑 Korrektur / Geforderte KI-Anweisung“** Ihre verbindliche Anweisung (z. B. *„Keine externen Bibliotheken nutzen; mit Rust-Standardbibliothek implementieren“*).
3. Öffnen Sie das Menü **`🤖 Künstliche Intelligenz` > `🛑 Korrekturen und Anweisungen an die KI senden...`**.
4. Klicken Sie auf **`📋 Korrekturanweisungen kopieren`** und fügen Sie diese in den KI-Chat ein (oder lassen Sie Claude Code `mmcelt_get_human_feedback` aufrufen).
5. Die KI liest die Veto-Vorgaben und passt ihren Code umgehend an.

### 🟣 Was die KI getan hat, auf einen Blick
- Knoten, die Sie selbst anlegen, beginnen als **`⚪ Nicht markiert`**: Sie tragen kein Prüfsymbol.
- Ein Knoten, den die KI **gerade erstellt hat**, wird mit **einer anderen Hintergrund- und Randfarbe** gezeichnet, bis Sie ihn auswählen. Danach erhält er sein normales Aussehen zurück und behält das Symbol **`🤖 KI-generiert`**.
- Ändert die KI **einen bereits vorhandenen Knoten**, wechselt er zu **`⏳ Ausstehende Prüfung`** und die Uhr wird in der **Warnfarbe** gezeichnet.

Das Öffnen der Karte oder ihr Neuladen nach einer Änderung durch die KI entfernt die Hervorhebung nicht: Das geschieht nur, wenn Sie den Knoten auswählen. Das Entfernen ist keine Änderung der Karte und lässt sich daher nicht rückgängig machen. In der Datei bleibt es jedoch erst nach dem Speichern erhalten: Wenn Sie MMCelt ohne Speichern schließen, fragt das Programm, ob Sie speichern möchten.

### ✅ Knoten freigeben und automatische Gültigkeit
Wenn Sie einen Knoten für gut befinden, weisen Sie ihm im Inspektor **`🛡️ Menschlich freigegeben`** zu. Dies gilt als Ihre formale Signatur. Die Kontrollen für menschliche Prüfung, Priorität und Status zeigen einheitliche Symbole im Menü und direkt auf dem Knoten der Leinwand.

**Diese Freigabe erlischt automatisch bei Änderungen.** Ändert die KI später diesen Knoten — seine Notizen, seinen Status, die Priorität oder den Dateipfad —, wechselt der Status automatisch zu **`⏳ Ausstehende Prüfung`**. Dasselbe gilt für einen Knoten mit **`⚪ Nicht markiert`** oder **`⚠️ Korrektur erforderlich`**, den die KI ändert.

Der Grund ist einleuchtend: Sie haben einen spezifischen Stand freigegeben, nicht den Knoten auf Dauer. Ohne dieses Erlöschen stünde Ihre Freigabe auf Inhalten, die Sie nie geprüft haben.

Wird derselbe Wert unverändert erneut übertragen, gilt dies nicht als Änderung; routinemäßige KI-Synchronisationen ohne inhaltliche Anpassung erfordern **keine** erneute Prüfung bereits genehmigter Knoten.

Der Text im Korrekturfeld **wird niemals automatisch gelöscht**, selbst wenn die KI die Anweisung befolgt hat: So können Sie jederzeit nachvollziehen, ob Ihre Vorgabe korrekt umgesetzt wurde.

### 🤖 Wer welchen Weg verworfen hat
MMCelt unterscheidet Ihre Entscheidungen von denen der KI. Ein Knoten **`⛔ Verworfen`** wird der KI nur dann als von der KI verworfen und noch von Ihnen zu prüfen dargestellt, nicht als Ihre Anweisung, wenn die letzte Hand an ihm die der KI ist: Seine menschliche Prüfung steht auf **`🤖 KI-generiert`** oder **`⏳ Ausstehende Prüfung`**, und Sie haben ihn nicht mehr berührt, seit ein Agent ihn geändert hat. Sobald Sie ihn berühren, sei es, indem Sie ihn im Inspektor oder im Kontextmenü verwerfen, eines seiner Felder bearbeiten oder seine menschliche Prüfung wählen, zählt das Verwerfen als Ihres, ohne dass Sie sonst etwas ändern müssen. Ändert ein Agent den Knoten danach erneut, ist die letzte Hand wieder seine. Hat die KI einen Weg verworfen und sind Sie einverstanden, setzen Sie ihn auf **`🛡️ Menschlich freigegeben`**, oder auf **`⚠️ Korrektur erforderlich`**, wenn Sie erklären möchten, was zu tun ist. Ebenso erreicht eine Korrektur, die die KI bereits erledigt hat, mit dem Knoten auf **`⏳ Ausstehende Prüfung`** und ohne dass Sie ihn seitdem berührt haben, die KI als erledigt und noch von Ihnen zu prüfen; überzeugt sie Sie nicht, setzen Sie sie wieder auf **`⚠️ Korrektur erforderlich`**.
