## Journal de suivi du projet SymphoStreamProject

### 09 Avril 2026
Initialisation de l’architecture du projet avec Cargo.
Création de deux crates distinctes : audio-lib pour la logique métier (bibliothèque audio) et audio-bin pour l’interface utilisateur . Mise en place d’un workspace Cargo afin de structurer et gérer efficacement l’ensemble du projet.

Tâches réalisées :
- Initialisation de la structure du projet avec Cargo
- Séparation des responsabilités en deux crates audio-lib, audio-bin
- Configuration d’un workspace pour une gestion centralisée

### 15 Avril 2026
Ajout du module volume dans audio-lib, permettant de manipuler le volume des buffers audio. Création d’une structure VolumeNode implémentant le trait AudioNode pour appliquer un gain aux échantillons audio.

Diagramme de classe globale pour voir les relations entre les différentes parties du projet.

### 16 Avril 2026

Ajouter du module de filtrage dans audio-lib, avec une structure FilterNode implémentant AudioNode pour appliquer un filtre passe-bas aux échantillons audio. Mise à jour du pipeline audio pour intégrer les nouveaux nœuds de traitement.

le pipeline n'est pas encore tester sur des données réelles, mais la structure de base est en place pour permettre l’ajout de fonctionnalités supplémentaires.

### 18 Avril 2026
J'ai modifié les classe dérivées de l'AudioNode pour qu'elles puissent envoyer les données en temps réel ce que la classe AudioBuffer ne pouvait pas réaliser car il stockait les données en mémoire. J'ai aussi ajouté une classe DelayNode qui implémente un effet de delay en utilisant un buffer circulaire pour stocker les échantillons audio précédents.


### 19 Avril 2026

Afin de permettre l’utilisation des nodes en parallèle et de garantir un traitement audio en temps réel, j’ai introduit des structures de partage de données thread-safe basées sur `Arc` et des types atomiques (`AtomicU32`, `AtomicI64`).

L’architecture du projet repose désormais sur une chaîne de traitement (pipeline) où chaque node audio est connecté de manière séquentielle via un système de `Box<dyn AudioNode>`. Le pipeline est piloté par un nœud racine (`root`) qui produit les samples audio de manière continue via la méthode `next_sample()`.

Chaque node exposant des paramètres dynamiques (comme le volume, la vitesse,...) fournit un handle accessible depuis l’extérieur. Ces handles permettent de modifier les paramètres en temps réel sans interrompre le flux audio.

Pour valider le comportement dynamique du système, un thread secondaire a été ajouté. Celui-ci modifie progressivement certains paramètres du pipeline (comme la vitesse de lecture et le volume) après un délai d’exécution. Cela permet de vérifier que les changements sont immédiatement pris en compte par le moteur audio en cours dexécution.

Cette approche confirme la bonne synchronisation entre le thread audio principal (callback CPAL) et les threads de contrôle externes, tout en assurant une architecture modulaire et extensible.

### 20 Avril 2026
J'ai ajouter un AtomicBool isplaying pour permettre de faire du play/pause en temps réel, car le type AtomicBool permet de partager l'état de lecture entre le thread audio et les threads de contrôle externes de manière thread-safe. 

J'ai modifié le diagramme de classe parce que j'avait changer d'architecture qui reposait sur une classe AudioBuffer qui stockait les données en mémoire, à une architecture basée sur des nodes audio qui produisent les échantillons en temps réel grâce à un buffer circulaire reposé sur la classe `SourceNode`.

### 23 Avril 2026
Toutes les fonctionnalités ont été implémentées et testées. Il ne manquait la partie `UI` qui a été implémenté dans la crate `audio-bin` en utilisant `egui` pour créer une interface graphique simple permettant de contrôler les paramètres du pipeline audio en temps réel (play/pause, volume, vitesse,...).

J'ai utlisé l'IA pour m'aider à faire la partie `UI` en lui fournissant une description de l'interface souhaitée et des fonctionnalités à implémenter. Mais toutefois, j'ai dû faire des ajustements manuels pour intégrer correctement les éléments de l'interface avec la logique métier de la crate `audio-lib`, notamment pour assurer une communication fluide entre les deux crates via des handles partagés (comme les `Arc<AtomicU32>` pour le volume et la vitesse).