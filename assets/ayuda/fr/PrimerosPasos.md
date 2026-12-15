# 🏁 Premiers pas dans MMCelt

Bienvenue dans **MMCelt** ! Cette application est votre espace de travail visuel pour structurer des idées complexes, concevoir des projets logiciels et collaborer main dans la main avec des modèles d'intelligence artificielle grâce à des cartes heuristiques interactives.

MMCelt part d'une carte mentale — une idée centrale et des branches qui en partent — et y ajoute deux
choses de plus : des connexions nommées entre branches distinctes, pour indiquer qu'une chose dépend d'une
autre ou la bloque, ainsi qu'un état et une priorité sur chaque branche. C'est précisément ce dernier point
qui permet à un agent d'intelligence artificielle de lire la carte, d'y travailler et de vous la restituer.

Une carte mentale est une représentation graphique de vos idées : vous débutez avec un **nœud central** (le cœur de votre projet) et déployez des branches vers l'extérieur (des nœuds enfants pour approfondir des thèmes, des nœuds frères pour des alternatives et des connexions croisées pour des dépendances).

### 🎮 Comment naviguer sur le canevas et découvrir l'aide :
- **Déplacement (Pan) :** Maintenez enfoncé le **bouton central de la souris** (molette) ou le **bouton droit** et glissez dans n'importe quelle direction pour déplacer la vue.
- **Zoom :** Tournez la **molette de la souris** vers l'avant ou vers l'arrière. Le zoom se centre sur la position de votre curseur.
- **Sélectionner un nœud :** Faites **un clic gauche** sur la boîte d'un nœud.
- **Rechercher un nœud :** Appuyez sur `Ctrl + F` et tapez une partie de son titre ou d'une étiquette.
- **Centrer la vue :** Appuyez sur `Origine` à tout moment (ou allez dans `🎨 Affichage et disposition` → `🎯 Centrer la vue sur le nœud central`).
- **Vue pas à pas :** Cochez `🎨 Affichage et disposition` → `Vue pas à pas` et cliquez sur une carte : elle, son parent, ses frères, ses enfants et les cartes reliées à elle par une connexion transversale restent nets, et le reste est atténué. Cliquez sur un enfant pour avancer dans la branche, sur un frère pour aller de côté ou sur le parent pour revenir ; la vue se centre à chaque pas et une branche repliée s'ouvre pendant que vous la traversez. Dans ce mode, le clic sert seulement à parcourir : la carte choisie est sélectionnée et porte un anneau, mais elle ne se déplace pas et son titre ne s'ouvre pas ; le clic droit met aussi le focus sans ouvrir le menu, et le clavier ne crée ni ne supprime de cartes. Choisir une carte dans la recherche du panneau lui donne aussi le focus. `Échap` ou un clic sur le fond retire le focus. Le mode ne modifie jamais le contenu de la carte et ne laisse aucune étape à annuler ; il démarre désactivé. Toutefois, comme lorsque vous la sélectionnez, la carte qui reçoit le focus perd sa mise en évidence de nouveauté de l'IA, et si vous fermez MMCelt sans enregistrer, il vous demande si vous voulez enregistrer.
- **🍪 Bulles d'aide pour débutants :** MMCelt comprend des notes contextuelles flottantes qui vous guident discrètement avec des conseils et astuces. Si vous les fermez et souhaitez les revoir, réactivez-les à tout moment via `❓ Aide` → `🍪 Bulles d'aide pour débutants`.

### 🧭 Par où poursuivre :
1. Cliquez sur le nœud central et appuyez sur `Espace` (ou double-cliquez) pour renommer votre projet.
2. Appuyez sur `Tab` pour créer vos premiers piliers stratégiques (nœuds enfants) et sur `Entrée` pour ajouter des alternatives (nœuds frères).
3. Ouvrez `✏️ Édition` → `🧭 Projet et instructions pour l’IA` afin d'exposer l'objectif de votre projet à l'IA dans l'onglet **Projet**.
