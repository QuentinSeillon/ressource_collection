# Resource Collection

Simulation en terminal d'une equipe de robots qui explore une carte, detecte des ressources, collecte des materiaux et les rapporte a une base centrale.

## En bref

Le projet affiche une carte generative en mode texte avec :

- des obstacles places via bruit de Perlin,
- une base au centre de la carte,
- des ressources de deux types, energie et cristal,
- des scouts qui explorent et partagent leurs decouvertes,
- des collecteurs qui vont chercher les ressources connues puis les deposent a la base.

L'interface affiche aussi un HUD avec l'energie, les cristaux accumules, le nombre de ticks et la position de la base.

## Fonctionnement

Au demarrage, l'application cree une carte de 60 x 30, lance plusieurs threads de robots et ouvre une interface terminale en mode plein ecran. La carte est mise a jour en continu a mesure que les scouts decouvrent des obstacles et des ressources, puis que les collecteurs les ramassent et les ramenent a la base.

Les robots communiquent avec la base via des messages. La simulation partage son etat sous mutex afin que le rendu et les threads puissent lire la meme carte sans dupliquer la logique.

### Cycle de jeu

```mermaid
flowchart LR
    A[Scout] -->|decouvre| B[Base]
    B -->|partage les infos| C[Collecteur]
    C -->|reserve et rejoint| D[Ressource]
    D -->|collecte 1 unite| C
    C -->|depose a la base| B
    B -->|met a jour le score| E[HUD]
```

En pratique, les scouts remplissent la connaissance globale de la base, puis les collecteurs exploitent cette connaissance pour aller chercher les ressources les plus proches.

## Controle

- Toute touche : quitter l'application

## Legende visuelle

Voici les symboles affiches dans la carte et dans l'interface :

- `x` : scout
- `o` : collecteur
- `#` : base
- `O` : obstacle
- `E` : ressource d'energie
- `C` : ressource de cristal

Couleurs associees dans le terminal :

- scout en rouge
- collecteur en magenta
- base en vert clair
- obstacle en cyan
- energie en vert
- cristal en magenta clair

## Installation et lancement

Prerequis : Rust installe via `rustup`.

Lancer le projet en mode dev :

```bash
cargo run
```

Verifier que le code compile sans lancer l'interface :

```bash
cargo check
```

Lancer les tests :

```bash
cargo test
```

Verifier le formatage et les warnings Clippy :

```bash
cargo fmt --check
cargo clippy -- -D warnings
```

## Architecture

Le point d'entree se trouve dans [src/main.rs](src/main.rs). Il cree l'application puis lance la boucle TUI.

### Flux principal

- [src/app.rs](src/app.rs) configure le terminal, lance la simulation et gere la boucle de rendu.
- [src/simulation.rs](src/simulation.rs) cree l'etat partage, demarre les threads des robots et les arrete proprement.
- [src/base.rs](src/base.rs) conserve la connaissance globale et les stocks collectes.
- [src/map/generator.rs](src/map/generator.rs) genere la carte, la base et les ressources.
- [src/ui/renderer.rs](src/ui/renderer.rs) dessine la carte et le HUD.

### Robots

- Les scouts explorent la carte, inspectent leur voisinage immediat et envoient des messages quand ils decouvrent une ressource ou un obstacle.
- Les collecteurs utilisent les informations connues pour reserver une ressource, aller vers elle, recolter une unite, puis revenir a la base.
- Le pathfinding repose sur une recherche en largeur (BFS) limitee a la connaissance locale du robot. Les cases inconnues sont supposees traversables jusqu'a observation directe, puis la connaissance locale est mise a jour si un obstacle est detecte.
- Les robots evitent les obstacles connus et les cases deja occupees hors de la base.

## Messages et etat partage

La communication entre threads passe par les messages definis dans [src/messages.rs](src/messages.rs). La simulation maintient un etat partage sous mutex afin que l'UI et les robots puissent consulter la meme carte, les memes compteurs et les reservations de ressources.

## Arborescence

```text
src/
    app.rs          Interface terminal et boucle principale
    base.rs         Etat global et stockage des ressources
    main.rs         Point d'entree
    messages.rs     Messages entre robots et base
    simulation.rs   Initialisation, threads et etat partage
    map/            Generation et representation de la carte
    robots/         Scouts, collecteurs et pathfinding
    ui/             Rendu terminal
```

## Dependances

- `ratatui` pour le rendu terminal,
- `crossterm` pour la gestion du terminal et des entrees clavier,
- `noise` pour la generation de la carte,
- `rand` pour les placements aleatoires,
- `anyhow` pour la gestion des erreurs.

## Pistes d'evolution

- ajouter un systeme de fin de partie avec score final,
- afficher une mini legende ou un panneau de stats plus riche,
- ameliorer les strategies de deplacement des collecteurs,
- mesurer la couverture avec un outil dedie comme `cargo-tarpaulin` ou `grcov`.
