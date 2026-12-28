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

## Contrôles

- Clic gauche + glisser : orbite 360° autour du spécimen.
- Molette : zoom avant/arrière.
- Clic droit ou R : recentrer la caméra.
- 1 à 4 : peau, squelette, sang, organes.
- N : jour/nuit.
- M : mutation du génome.
- C : croisement avec le génome basal.
- Home : réinitialiser le biotope.

## Architecture

`main.rs` orchestre la boucle ; les modules `camera`, `genome`, `blueprint`, `anatomy`, `render`, `ui` et `ecosystem` séparent les responsabilités. Les proportions, limites articulaires et liens hiérarchiques sont chargés depuis `species/amphibien_basal.json`.

## Notes techniques

Le spécimen est construit à partir de maillages procéduraux Macroquad (ellipsoïdes et tubes). Macroquad fournit ici un rendu 3D léger : l'éclairage directionnel et les reflets humides sont simulés par les couleurs, pas par un pipeline PBR complet. Les mouvements et paramètres physiologiques sont des animations illustratives, pas un solveur biomécanique validé ni une simulation quantitative du débit sanguin ou respiratoire.
