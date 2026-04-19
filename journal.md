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