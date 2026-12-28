# ECO-EVO — Salamandre 3D

Visualiseur anatomique et mini-simulateur évolutif temps réel construit avec Macroquad 0.4.

## Lancer

Depuis le dossier du projet :

```powershell
cargo run
```

Build optimisé : `cargo run --release`.

Pour compiler explicitement Windows GNU :

```powershell
rustup target add x86_64-pc-windows-gnu
cargo build --target x86_64-pc-windows-gnu --release
```

Le linker MinGW-w64 doit être installé et accessible dans le PATH (généralement `x86_64-w64-mingw32-gcc`).

## Explorer le spécimen

L'interface sépare la scène 3D encadrée de son inspecteur latéral. Trois outils sont disponibles dans le panneau de droite :

- **Caméra** (`Q`) : clic gauche + glisser pour orbiter autour de l'animal, molette pour zoomer, `R` ou clic droit pour recentrer.
- **Saisir** (`G`) : cliquer sur la salamandre puis glisser pour la déplacer sur le sol.
- **Infos** (`I`) : cliquer sur le spécimen pour le sélectionner, puis choisir un système anatomique dans l'inspecteur.

Vues anatomiques : `1` peau, `2` squelette, `3` sang, `4` respiratoire, `5` digestif.

`N` bascule jour/nuit, `M` mute le génome, `C` croise avec le génome basal et `Home` réinitialise le biotope.

## Architecture

`main.rs` orchestre la boucle ; les modules `camera`, `genome`, `blueprint`, `anatomy`, `render`, `ui` et `ecosystem` séparent les responsabilités. Les proportions, limites articulaires et liens hiérarchiques sont chargés depuis `species/amphibien_basal.json`.

## Notes techniques

Le spécimen est construit à partir de maillages procéduraux Macroquad (ellipsoïdes et tubes). Macroquad fournit ici un rendu 3D léger : l'éclairage directionnel et les reflets humides sont simulés par les couleurs, pas par un pipeline PBR complet. Les mouvements et paramètres physiologiques sont des animations illustratives, pas un solveur biomécanique validé ni une simulation quantitative du débit sanguin ou respiratoire.
