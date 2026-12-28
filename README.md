# ECO-EVO — Écosystème de salamandres

Simulation évolutive temps réel construite avec **Macroquad 0.4**, **Rapier2D 0.22**, rand 0.8 et serde/serde_json. Le rendu est en 3D, tandis que la physique des déplacements est calculée dans un plan 2D X/Z (simulation 2,5D).

## Lancer

Depuis le dossier du projet :

```powershell
cargo run
```

Build optimisé : cargo run --release.

Compilation Windows GNU :

```powershell
rustup target add x86_64-pc-windows-gnu
cargo build --target x86_64-pc-windows-gnu --release
```

Le linker MinGW-w64 doit être installé et accessible dans le PATH, notamment x86_64-w64-mingw32-gcc.

## Contrôles

### Outils

- **Caméra — V** : clic gauche + glisser pour orbiter, molette pour zoomer, R ou clic droit pour recentrer.
- **Saisir — G** : cliquer une salamandre pour la sélectionner ; cliquer sur le sol lui donne une destination. ZQSD la dirige au clavier. Les flèches dirigent aussi la salamandre dans ce mode.
- **Infos — I** : cliquer une salamandre pour sélectionner sa fiche, sans lui donner d'ordre de déplacement.
- **Flèches en mode Caméra** : déplacement latéral et avant/arrière de la vue.

### Vues et simulation

- 1 Peau, 2 Squelette, 3 Sang, 4 Respiratoire, 5 Digestif, 6 Système nerveux.
- N bascule jour/nuit.
- M mute la génération sélectionnée ; C crée un croisement avec l'individu le plus proche.
- F1, F2, F3 règlent la vitesse sur ×1, ×2 et ×5.
- Home réinitialise le cycle environnemental.

Le panneau latéral présente les 18 allèles, l'énergie, la faim, l'hydratation, l'âge, le rythme cardiaque, l'activité, la génération maximale, les naissances et les décès.

## Écosystème simulé

- **Population** : 20 salamandres autonomes au départ. Chaque individu possède un rig Rapier2D avec tronc, tête, deux segments caudaux et quatre membres, articulés par des joints motorisés.
- **Déplacement** : marche rampante par générateur central de pattern (CPG) ; en zone humide, l'ondulation caudale devient dominante et les membres se regroupent.
- **Nutrition** : vers et petits insectes générés procéduralement. Une proie ne peut être consommée que par un seul individu au cours d'une étape de résolution.
- **Hydratation** : la peau se dessèche plus ou moins vite selon sa perméabilité, l'humidité et la température ; les individus cherchent les mares quand leur hydratation baisse.
- **Métabolisme** : taille, force musculaire, activité et capacité pulmonaire modifient la dépense énergétique.
- **Survie** : faim, épuisement, déshydratation et vieillissement peuvent entraîner la mort. Les individus morts sont remplacés pour maintenir l'effectif.
- **Reproduction** : des adultes suffisamment énergétiques peuvent produire un œuf par croisement et mutation ; l'éclosion remplace un individu faible afin de conserver 20 agents.
- **Prédation** : un prédateur aérien abstrait effectue des passages diurnes. La peur augmente la distance de détection et déclenche la fuite ; le venin réduit le risque selon un modèle dissuasif simplifié.
- **Milieu** : alternance jour/nuit, température, humidité, grand lac, flaques et proies.

## Anatomie et proportions

Les proportions et limites d'articulations sont chargées depuis species/amphibien_basal.json. Les longueurs des segments des membres utilisent un jeu de mesures comparatives de Pleurodeles waltl (référence Pleurobot) : 143/100 mm pour les segments avant et 118/100 mm pour les segments arrière. Ce sont des valeurs de référence, pas des proportions universelles de toutes les salamandres.

Le visualiseur propose six calques : peau, squelette, système sanguin, respiratoire, digestif et nerveux. La vue respiratoire comprend une pompe buccale, la trachée, deux bronches, des sacs pulmonaires cloisonnés, un réseau capillaire schématique et une composante cutanée. Le pli cutané caudal se déploie visuellement en nage ; il ne s'agit pas d'une nageoire de poisson.

## Architecture

- src/genome.rs : allèles, expression, mutation et croisement.
- src/blueprint.rs : lecture du blueprint d'espèce JSON.
- src/anatomy.rs : os, organes descriptifs et rigs articulés Rapier2D.
- src/ecosystem.rs : population, physique, comportements, proies, œufs, prédation et climat.
- src/organs.rs et src/nervous.rs : calques viscéraux et nerveux.
- src/scenery.rs : décor et maillages du biotope construits au démarrage.
- src/render.rs : rendu de la population, des marqueurs et des systèmes anatomiques.
- src/camera.rs, src/menu.rs et src/ui.rs : caméra, interactions et interface.
- src/main.rs : boucle principale.

## Vérification

La CI exécute :

```sh
RUSTFLAGS=-D warnings cargo build --all-targets
RUSTFLAGS=-D warnings cargo test --all-targets
cargo build --target x86_64-pc-windows-gnu
```

## Limites scientifiques et visuelles

ECO-EVO est un prototype pédagogique et exploratoire, pas un modèle physiologique validé. Les muscles sont pilotés par un CPG simplifié ; les capteurs, la prise alimentaire, le risque de prédation, la ventilation, les échanges gazeux, le sang, le venin et le vieillissement sont des abstractions. Le rig comporte des corps articulés principaux, mais ne reproduit pas toute la chaîne osseuse et musculaire anatomique. Les mesures de Pleurodeles waltl ne doivent pas être généralisées à toutes les espèces.

Le pipeline graphique ne fait pas de simulation PBR. Le jeu doit être lancé sur un poste avec affichage pour contrôler l'apparence, les mouvements, les collisions et les interactions à l'œil nu ; la compilation CI ne remplace pas ce test visuel.
