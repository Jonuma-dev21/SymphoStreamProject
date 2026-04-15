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
