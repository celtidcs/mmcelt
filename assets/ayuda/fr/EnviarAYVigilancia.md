# 📤 « Envoyer à... », console de l'agent et surveillance

« Envoyer à... » prépare une session supervisée avec un agent de programmation et referme la boucle. Si la destination dispose d'une console officielle, la conversation s'y déroule ; si elle ne parle que MCP, MMCelt laisse tout préparé et l'agent le récupère depuis sa propre interface. Dans les deux cas, le travail revient à la carte par le serveur MCP de MMCelt.

### 👁️ Choisir un agent n'envoie encore rien
Cliquer sur un agent ouvre un **aperçu** du prompt complet, réparti en quatre blocs :

1. **Contrat MMCelt** (lecture seule) : les règles minimales d'intégrité. Découvrir l'espace autorisé, lire les décisions humaines avant d'écrire, ne jamais modifier le fichier `.mmcelt` à la main et renvoyer l'avancement par MCP. Il est affiché protégé pour ne pas être effacé par mégarde.
2. **Règles communes du projet** (lecture seule) : votre profil neutre, le même pour tous les agents.
3. **Contexte de la carte** (lecture seule) : produit par l'exportation pour l'IA. Il se change dans la carte, qui en est la source.
4. **Tâche de cette session** (lecture seule) : ce que vous voulez obtenir maintenant. Elle est conservée d'une session à l'autre jusqu'à ce que vous la changiez.

Aucun bloc n'est modifiable dans l'aperçu. Les règles et la tâche s'écrivent dans `✏️ Édition` → `🧭 Projet et instructions pour l’IA`, onglets **Instructions** et **Modèles de mission**. Cette fenêtre les enregistre dans le projet quand vous la fermez, et `Enregistrer comme règles communes` enregistre les règles dans `.mmcelt/instrucciones-agente.md` sans la fermer. Si la tâche est vide, l'aperçu le signale, ne permet pas de confirmer et propose `Configurer la mission...`, qui ouvre cette fenêtre sur l'onglet de la tâche ; quand vous la fermez, que vous enregistriez ou annuliez, l'aperçu revient pour le même agent avec la tâche que vous venez d'écrire. `Annuler` n'enregistre rien, n'exporte rien, ne surveille rien et ne crée aucun dossier d'envoi.

### ⚖️ Précédence déclarée dans le prompt lui-même
Corrections humaines de la carte **>** contrat MMCelt **>** règles du projet **>** tâche de la session.

### 📚 Les instructions natives ne sont incluses que si vous les acceptez
Si la racine du projet contient `AGENTS.md`, `CLAUDE.md` ou `GEMINI.md`, l'aperçu les énumère avec leur état, mais **ne les incorpore pas automatiquement**. Chaque fichier s'accepte séparément dans l'onglet **Instructions** de cette même fenêtre, avec `Accepter cette version`, et son contenu s'ajoute dès lors aux règles communes du prompt. Si le fichier change ensuite, l'acceptation ne vaut plus : il apparaît comme `Source modifiée ; une nouvelle vérification est requise` et n'est plus incorporé tant que vous ne l'acceptez pas de nouveau.

### 🚀 Ce qui se passe à la confirmation
Le bouton annonce ce qui va réellement arriver : `Démarrer dans la console` quand MMCelt a localisé la console de l'agent, et `Préparer pour MCP` quand il n'y en a pas. Dans ce second cas, l'aperçu le signale à l'avance, par un avertissement mis en évidence au-dessus du nom de l'agent. Si la destination est Claude Code, il prévient aussi que Claude Code demandera une fois si vous faites confiance au dossier : répondez oui.

**Avec console**, l'ordre est fixe et chaque étape doit réussir avant la suivante :

1. **Enregistre la carte** dans son fichier `.mmcelt`.
2. **Exporte le document pour l'IA** à côté de la carte, avec le suffixe `_AI.md`.
3. **Écrit le dossier de l'envoi**.
4. **Ouvre la console** de l'agent dans le dossier du projet.
5. **Active la surveillance** de la carte.

Si la console ne s'ouvre pas, MMCelt **ne dit pas « envoyé »**, ne commence pas à surveiller et marque l'envoi comme échoué dans son dossier.

**Sans console** —un agent dont le serveur MCP est enregistré mais dont l'exécutable n'est pas localisé par MMCelt— tout le reste a bien lieu : la carte est enregistrée, le `_AI.md` exporté, le dossier de l'envoi écrit et la surveillance activée. Seule la quatrième étape est omise, et l'envoi reste à l'état **préparé** au lieu de démarré, parce que MMCelt n'a rien lancé. L'agent récupère le travail depuis sa propre interface et le renvoie par MCP comme n'importe quel autre.

### 🗄️ Un projet d'une version antérieure n'est pas modifié quand on le regarde
Un dossier utilisé avec une version antérieure ne possède pas encore `.mmcelt/configuracion.json`. Ouvrir l'aperçu **ne le crée pas** : le prompt est composé en mémoire et rien n'est écrit sur le disque. L'identité du projet s'écrit à la confirmation, qui est le geste explicite. Si vous annulez, le dossier reste exactement dans son état initial.

### 🗂️ Le dossier de l'envoi, dans `Travail avec les agents`
Chaque confirmation crée, dans `Travail avec les agents/Demandes envoyées` à l'intérieur du dossier de travail, un dossier nommé d'après la date et l'heure, l'agent et la carte, par exemple `2026-12-15 16.11 Codex CLI - plan`. Il contient trois fichiers :

- `Demande.txt` : la tâche telle que vous l'avez écrite.
- `Instructions complètes pour l'agent.md` : le prompt exact que vous avez approuvé, caractère par caractère.
- `Détails de l'envoi.json` : version du format, identifiant, date UTC, agent, chemin de la carte, sources détectées et incorporées, taille du prompt, tâche et état (préparé, démarré, échoué ou terminé, quand l'agent livre son travail final).

`Travail avec les agents` contient aussi `Historique des demandes.txt`, avec tous les envois dans l'ordre et en texte brut, datés à l'heure locale de votre ordinateur, le dossier `Copies de sauvegarde` et un `LISEZ-MOI.txt` qui explique chaque élément. Les noms suivent la langue de l'interface. Aucun mot de passe, aucune clé, aucune adresse électronique et aucun identifiant de compte n'y sont écrits. C'est votre matériel local.

### 🔁 Rejouer une session
Ouvrez la console de l'agent dans le dossier du projet et demandez-lui de lire le fichier `Instructions complètes pour l'agent.md` du dossier de cet envoi. Il reçoit exactement ce qu'il avait reçu la première fois, sans presse-papiers et sans devoir vous souvenir de ce que vous aviez écrit. Utile pour reproduire une panne et pour comparer deux agents sur la même tâche.

### 🔑 Les comptes viennent du CLI, pas de MMCelt
MMCelt ne demande, ne conserve et ne transforme aucun identifiant. Il s'appuie sur la session déjà authentifiée dans `claude`, `codex` ou `agy`. Il n'utilise aucune API payante, ne choisit pas de modèle et ne décide d'aucune facturation. L'authentification reste entièrement du côté de l'outil officiel.

### 🔗 MCP et console sont deux capacités distinctes
Le menu « Envoyer à... » marque chaque agent d'une icône :

- ✨ **Console et MCP** : il peut dialoguer et renvoyer le travail à la carte.
- 🖥 **Console seule** : MMCelt trouve son exécutable, mais MCP n'est pas enregistré.
- 🔗 **MCP seul** : il peut renvoyer le travail, mais MMCelt ne peut pas lui ouvrir de console.
- 🔌 **Aucune des deux**.

Qu'un agent apparaisse connecté par MCP **ne veut pas dire** qu'on puisse lui ouvrir une console.

### 🌌 Agents officiels en console (CLI)
MMCelt conserve exclusivement les trois clients officiels de terminal : **Claude Code**, **Codex CLI** et **Antigravity CLI (agy)**. Les clients graphiques ont été retirés afin de ne proposer que des options vérifiées et simples d'utilisation.

### 💻 Où c'est vérifié et où ce n'est qu'implémenté
- **Windows** : c'est la plateforme au parcours vérifié. MMCelt ouvre une nouvelle fenêtre de console directement sur l'exécutable de l'agent. Pour le localiser, `PATHEXT` prime : si une installation npm a laissé un script Unix sans extension à côté du lanceur `.cmd`, c'est le lanceur qui est retenu, seul exécutable pour Windows.
- **Linux** : implémenté, mais **sans parcours réel vérifié à ce jour**. Il utilise le premier terminal connu qu'il trouve parmi `x-terminal-emulator`, `gnome-terminal`, `konsole` et `xfce4-terminal`. S'il n'y en a aucun, il le signale et ne lance rien.

### 🔒 La carte est verrouillée pendant que l'agent travaille
Dès que vous confirmez l'envoi, la carte ne peut plus être modifiée : si vous et l'agent changez le même fichier en même temps, l'un des deux perd son travail. Vous pouvez la consulter, la parcourir, sélectionner des nœuds, chercher et exporter, et la barre du bas indique qu'un agent travaille. Le verrou est levé quand l'agent annonce qu'il a terminé : il le marque dans sa dernière livraison (`work_finished: true`) et MMCelt charge cette carte finale. Si l'agent échoue ou ne prévient pas, le bouton **Reprendre la main** de la barre lève le verrou. Si l'envoi échoue avant le lancement de l'agent, le verrou est levé automatiquement.

### 🔄 Rechargement automatique en boucle fermée
Quand un agent met à jour la carte sur le disque via `mmcelt_sync_ai_progress`, MMCelt détecte le changement aussitôt et le canevas se recharge tout seul, avec les nouveaux nœuds, états et priorités.

### 🛡️ Protection des modifications locales non enregistrées
Si vous modifiez la carte et avez des changements en attente, le rechargement automatique se met en pause pour ne pas écraser votre travail. Il reprend dès que vous enregistrez avec `Ctrl + S`.

### 🛑 Comment arrêter la surveillance et la console
La surveillance s'arrête proprement avec `Arrêter le suivi` dans le menu d'intelligence artificielle, en créant une carte avec `Ctrl + N`, en ouvrant un autre fichier depuis le menu `Fichier` ou en fermant l'application.

La console de l'agent est un **processus distinct** : elle se ferme dans sa propre fenêtre. Arrêter la surveillance ne ferme pas la console, et fermer la console n'efface pas le dossier de l'envoi.
