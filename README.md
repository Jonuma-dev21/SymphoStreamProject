# SymphoStream

SymphoStream est un lecteur audio expérimental développé en Rust. Le projet met l'accent sur la conception d'un moteur audio modulaire organisé autour d'un pipeline de traitement en temps réel, piloté par une interface graphique.

## Fonctionnalités

- Lecture d'échantillons audio à partir d'une source partagée.
- Pipeline composable de nœuds audio (`AudioNode`).
- Contrôle du volume, de la vitesse de lecture et d'un filtre passe-bas.
- Effet de delay avec buffer circulaire et feedback.
- Chargement et décodage de fichiers audio MP3 avec Symphonia.
- Interface graphique avec egui/eframe, sortie audio via CPAL et visualisation de la forme d'onde.
- Paramètres modifiables pendant la lecture grâce à des handles partagés (`Arc` et types atomiques).

## Architecture

Le dépôt contient un workspace Cargo situé dans le dossier `project/` :

| Crate | Rôle |
| --- | --- |
| `audio-lib` | Bibliothèque du moteur audio : buffers, source, pipeline et effets de traitement. |
| `audio-bin` | Application graphique : contrôles de lecture, visualisation et sortie audio. |

Les nœuds implémentent le trait `AudioNode` et peuvent être assemblés pour composer une chaîne de traitement. Les diagrammes de conception sont disponibles dans [diagramme/](diagramme/).

## Technologies

- **Rust** et **Cargo** — langage et gestion du workspace.
- **Symphonia** — décodage audio.
- **CPAL** — sortie audio.
- **egui / eframe** — interface graphique et visualisation.
- **hound** — prise en charge de l'écriture WAV.

## Tests et intégration continue

Les tests automatisés sont principalement dans `project/audio-lib/tests/`. Ils couvrent notamment les buffers audio, la lecture de la source, le volume, la vitesse, le filtre et le delay.

Depuis la racine du dépôt, lance les vérifications avec :

```bash
cd project
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```

Le workflow **Rust CI** exécute automatiquement ces contrôles sur les pushes et les pull requests ciblant les branches principales.

## Journal de bord

Le suivi de la conception, des étapes de développement et des décisions techniques est disponible dans le [journal de bord du projet](journal.md).

## Diagrammes

- [Diagramme de classes](diagramme/diagramme.md)
- [Diagramme de séquence](diagramme/diagramme_de_sequence.md)

## Démarrer l'application

Depuis la racine du dépôt :

```bash
cd project
cargo run -p audio-bin
```

L'application utilise un périphérique de sortie audio disponible sur la machine. Le fichier audio de démonstration est placé dans `project/ressources/`.

## Auteur

**Jonas Numa**
