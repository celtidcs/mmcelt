# 🏁 Erste Schritte in MMCelt

Herzlich willkommen bei **MMCelt**! Diese Anwendung ist Ihre visuelle Arbeitsumgebung, um komplexe Ideen zu ordnen, Softwareprojekte zu entwerfen und Hand in Hand mit Modellen der künstlichen Intelligenz über interaktive Mindmaps zusammenzuarbeiten.

MMCelt geht von einer Mindmap aus — einer zentralen Idee und davon ausgehenden Zweigen — und fügt zwei
weitere Dinge hinzu: benannte Verbindungen zwischen verschiedenen Zweigen, um auszudrücken, dass eine Sache
von einer anderen abhängt oder sie blockiert, sowie einen Status und eine Priorität an jedem Zweig. Genau
dieser letzte Punkt ermöglicht es einem KI-Agenten, die Map zu lesen, daran zu arbeiten und sie Ihnen zurückzugeben.

Eine Mindmap ist eine grafische Darstellung Ihrer Gedanken: Sie beginnen mit einem **zentralen Knoten** (dem Kern Ihres Projekts) und lassen Äste zu den Seiten wachsen (Kindknoten zur Vertiefung von Themen, Geschwisterknoten für Alternativen und Querverbindungen für Abhängigkeiten).

### 🎮 Navigation auf der Arbeitsfläche und Hilfefunktionen:
- **Verschieben (Pan):** Halten Sie die **mittlere Maustaste** (Mausrad) oder die **rechte Maustaste** gedrückt und ziehen Sie in eine beliebige Richtung, um die Ansicht zu verschieben.
- **Zoom:** Drehen Sie das **Mausrad** vor oder zurück. Der Zoom zentriert sich auf die Cursorposition.
- **Einen Knoten auswählen:** Klicken Sie mit der **linken Maustaste** einmal auf ein Knotenfeld.
- **Knoten suchen:** Drücken Sie `Strg + F` und tippen Sie einen Teil seines Titels oder eines Schlagworts.
- **Ansicht zentrieren:** Drücken Sie jederzeit `Pos1` (oder wählen Sie `🎨 Ansicht und Layout` → `🎯 Ansicht auf den zentralen Knoten zentrieren`).
- **Schritt-für-Schritt-Ansicht:** Aktivieren Sie `🎨 Ansicht und Layout` → `Schritt-für-Schritt-Ansicht` und klicken Sie auf eine Karte: Sie selbst, ihr Elternknoten, ihre Geschwister, ihre Kinder und die per Querverbindung verbundenen Karten bleiben scharf, der Rest wird abgeblendet. Klicken Sie auf ein Kind, um im Zweig voranzugehen, auf ein Geschwister, um seitwärts zu gehen, oder auf den Elternknoten, um zurückzugehen; die Ansicht zentriert sich bei jedem Schritt, und ein eingeklappter Zweig öffnet sich, solange Sie ihn durchlaufen. In diesem Modus dient der Klick nur zum Durchlaufen: Die gewählte Karte wird ausgewählt und erhält einen Ring, wird aber nicht verschoben, und ihr Titel öffnet sich nicht; ein Rechtsklick setzt ebenfalls den Fokus, ohne das Menü zu öffnen, und die Tastatur legt keine Karten an und löscht keine. Eine Karte in der Suche des Seitenbereichs zu wählen, setzt ebenfalls den Fokus auf sie. `Esc` oder ein Klick auf den Hintergrund hebt den Fokus auf. Der Modus ändert nie den Inhalt der Mindmap und hinterlässt keine Schritte zum Rückgängigmachen; er startet ausgeschaltet. Wie beim Auswählen verliert die Karte, auf die Sie den Fokus setzen, jedoch ihre Hervorhebung als neu von der KI, und wenn Sie MMCelt ohne Speichern schließen, fragt es, ob Sie speichern möchten.
- **🍪 Einsteiger-Hinweise:** MMCelt bietet dezente schwebende Notizen mit nützlichen Tipps und Tastenkürzeln. Wenn Sie diese ausgeblendet haben und wieder einblenden möchten, reaktivieren Sie sie jederzeit über `❓ Hilfe` → `🍪 Einsteiger-Hinweise`.

### 🧭 So geht es weiter:
1. Klicken Sie auf den zentralen Knoten und drücken Sie `Leertaste` (oder Doppelkick), um Ihr Projekt zu benennen.
2. Drücken Sie `Tab`, um Ihre ersten strategischen Säulen (Kindknoten) anzulegen, und `Eingabe`, um Alternativen (Geschwisterknoten) hinzuzufügen.
3. Öffnen Sie `✏️ Bearbeiten` → `🧭 Projekt und Anweisungen für die KI`, um der KI im Reiter **Projekt** Ihr Vorhaben zu beschreiben.
