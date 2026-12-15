# 🟣 Serveur MCP et agents IA

Une passerelle directe et sécurisée permettant aux intelligences artificielles de lire et de créer des cartes mentales sur votre ordinateur.

### ⚡ Connexion simple en un clic

Vous n'avez pas besoin de modifier des fichiers de configuration complexes. Connectez vos agents directement depuis l'application :

1. Rendez-vous dans le menu `🤖 Intelligence artificielle` → `🔌 Connecter MMCelt à mes IA...`.
2. MMCelt détectera automatiquement les assistants de terminal installés sur votre machine (Claude Code, Codex CLI et Antigravity CLI).
3. Cliquez sur le bouton **Connecter** en face de l'assistant de votre choix. Et voilà !
4. Si l'assistant est installé dans un autre dossier, cliquez sur **📂 Changer le chemin...** dans sa fiche et choisissez son programme. MMCelt s'en souviendra ; **Utiliser la détection** revient à la recherche automatique.

5. Si vous utilisez plusieurs comptes d'un même agent, chacun apparaît dans sa propre fiche avec le nom de son dossier (par exemple, compte « .claude2 »). MMCelt les trouve tout seul : il regarde les dossiers de votre dossier personnel nommés comme celui de l'agent suivi d'autre chose, et ceux qu'indiquent CLAUDE_CONFIG_DIR ou CODEX_HOME. **Connecter** enregistre MMCelt dans ce compte, et à l'envoi d'une carte la console s'ouvre avec lui. Si un compte se trouve ailleurs, cliquez sur **Ajouter un compte** et choisissez l'agent et son dossier ; **Retirer le compte** cesse de l'afficher sans rien supprimer. Antigravity CLI (agy) n'utilise que son compte par défaut : il n'offre aucun moyen documenté de choisir un autre dossier de configuration, donc un compte ajouté à la main ne serait pas utilisé.

Si vous installez un nouvel assistant plus tard, rouvrez simplement cette fenêtre : la détection s'exécute à chaque ouverture. L'état « Connecté » garantit que l'assistant sait où trouver MMCelt et comment communiquer avec lui via `--mcp-server`.

Par défaut, l'agent vous demande la permission chaque fois qu'il veut utiliser un outil de MMCelt. La case **Permettre à l'agent d'utiliser les outils de MMCelt sans demander** est un seul réglage pour tous les agents. Quand elle est cochée, MMCelt approuve les outils pour vous à la connexion : dans Codex CLI, il écrit dans son `config.toml` l'approbation des outils de MMCelt et la confiance dans le dossier de travail, et dans Claude Code il ajoute la règle `mcp__mmcelt__*` au fichier `.claude/settings.local.json` du dossier de travail. Dans Antigravity CLI, elle ne change rien. La case est décochée au départ. Quand vous la cochez ou la décochez, MMCelt reconnecte aussitôt, avec la nouvelle permission, les agents déjà connectés au dossier de travail, et l'indique dans la barre d'état. Quand vous la décochez, MMCelt retire la règle `mcp__mmcelt__*` de Claude Code et la ligne `default_tools_approval_mode = "approve"` de Codex CLI ; si vous aviez écrit à la main une autre valeur dans cette clé, il la garde. Seule reste la confiance de Codex CLI dans le dossier : pour la retirer, ouvrez le `config.toml` de Codex, dans le dossier `.codex` de votre dossier personnel (ou dans celui qu'indique `CODEX_HOME`), et supprimez la section `projects` du dossier de travail ou sa ligne `trust_level`. Claude Code demandera tout de même une fois si vous faites confiance au dossier : répondez oui. Reconnecter Codex CLI conserve les approbations de chaque outil et les autres réglages de sa section MMCelt.

### ⚙️ Configuration manuelle et serveur intégré

Pour configurer manuellement votre client MCP, ajoutez cette entrée dans sa configuration JSON :
```json
{
  "mcpServers": {
    "mmcelt": {
      "command": "C:/chemin/vers/mmcelt.exe",
      "args": ["--mcp-server"],
      "env": { "MMCELT_WORKSPACE": "C:/chemin/vers/votre/projet" }
    }
  }
}
```

Le serveur MCP est **directement intégré dans l'exécutable de MMCelt** : aucun environnement d'exécution externe ni dépendance supplémentaire n'est requis.

### 🛡️ Sécurité totale : dossier de travail et sauvegardes

Votre tranquillité d'esprit passe avant tout. Lorsqu'un assistant IA collabore avec MMCelt, **il n'est autorisé à lire et écrire qu'à l'intérieur du dossier de votre projet**. Ce périmètre est délimité par la variable `MMCELT_WORKSPACE`.

Toute tentative de l'IA d'accéder à d'autres répertoires sera rejetée immédiatement. De plus, par sécurité :
- **Sauvegardes automatiques :** Avant qu'un agent n'écrase une carte sur laquelle vous avez travaillé, ou son document pour l'IA, MMCelt conserve une copie dans `Travail avec les agents/Copies de sauvegarde`, dans un dossier par carte et avec la date et l'heure dans le nom (par exemple `plan 2026-12-15 16.11.05.mmcelt`), qui s'ouvre directement avec MMCelt. Les 10 copies les plus récentes de chaque fichier sont conservées ; ce nombre se modifie dans `preferencias.json`, avec `copias_de_seguridad_por_archivo`. Si les modifications ne vous conviennent pas, votre travail précédent reste intact.
- **Respect de votre création :** L'IA peut proposer de nouvelles branches et liaisons, mais ne **supprimera ni ne déplacera jamais** les nœuds que vous avez créés : elle ne peut supprimer que des feuilles qu'elle a créées elle-même et que personne n'a touchées, et ce qu'elle veut retirer d'autre, elle le marque comme Écarté pour que vous décidiez. Tout ce que l'IA propose est marqué visuellement « Généré par l'IA » afin que vous gardiez toujours la main pour approuver ou corriger.

### 🔨 Les 6 outils officiels du serveur MCP

L'assistant dispose de six outils officiels conçus spécialement pour collaborer avec vous :

- `mmcelt_workspace_info` : Consulte le dossier autorisé et les cartes `.mmcelt` présentes. C'est le premier outil appelé pour éviter d'inventer des chemins.
- `mmcelt_create_mindmap` : Crée de nouvelles cartes mentales au format `.mmcelt`.
- `mmcelt_read_mindmap` : Lit la structure de votre carte, vos notes et les questions en suspens.
- `mmcelt_sync_ai_progress` : Développe la carte en ajoutant des nœuds avec leurs rôles, priorités et relations. Il renomme aussi des nœuds, retire des étiquettes et supprime ses propres brouillons intacts. Lors de sa dernière livraison, il indique `work_finished: true`, ce qui permet à MMCelt de lever le verrou de la carte.
- `mmcelt_get_human_feedback` : Lit vos corrections et directives avant d'effectuer des modifications sensibles. Les voies que l'IA a elle-même écartées et les corrections qu'elle a déjà traitées lui arrivent à part, en attente de votre révision, et non comme vos ordres.
- `mmcelt_export_ai_markdown` : Convertit la carte en un résumé structuré en Markdown.

### 🌱 Si vous avez créé la carte vous-même : respect absolu de votre travail

L'agent peut enrichir votre carte, mais jamais la remplacer. Il ajoute des nœuds avec leurs rôles et étiquettes, et crée des connexions entre branches distinctes.
Tout ajout est marqué comme généré par l'IA, ne peut être validé sans votre approbation, et ne réactivera pas un chemin que vous avez marqué comme écarté.

### 🏷️ Nœuds portant le même nom

Sur une carte de décision, il est normal de répéter des mots courants (comme « Oui », « Non » ou « En cours ») dans différentes branches. Si l'IA demande la modification d'un nœud en fournissant uniquement un nom ambigu, MMCelt rejette l'instruction et renvoie les identifiants uniques de chaque correspondance afin que l'IA précise quel nœud cibler. Tout risque de confusion est ainsi écarté.

### 🧭 Et si vous n'avez pas d'assistants installés dans la console ?

Ne vous inquiétez pas : MMCelt est pleinement fonctionnel même sans aucun agent dans le terminal. Vous pouvez interagir avec des services web comme ChatGPT, Claude.ai ou Gemini dans votre navigateur à l'aide des options `🤖 Intelligence artificielle` → `📋 Copier le prompt principal pour l'IA...` ou `💾 Exporter le fichier .md pour l'IA...`. Il vous suffit ensuite de coller la réponse dans `🤖 Intelligence artificielle` → `📥 Importer depuis l'IA (ChatGPT, Claude, Gemini)...` pour convertir instantanément le texte en nœuds visuels.
