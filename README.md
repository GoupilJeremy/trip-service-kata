# Trip Service Kata in Rust

## Énoncé du Kata

### Contexte
Un service de gestion de voyages est implémenté de manière peu maintenable. Votre objectif est de le refactorer en suivant les bonnes pratiques.

### Structure initiale
- `Trip` : Une structure représentant un voyage avec un ID, un ID client, une destination et un coût.
- `TripService` : Une classe qui gère à la fois la logique métier et le stockage des voyages.

### Problèmes
- Violation du SRP (Single Responsibility Principle).
- Pas de séparation entre la logique métier et le stockage.
- Pas de gestion des erreurs.
- Pas de tests unitaires.
- Pas de validation des données.

### Étapes de refactoring
1. Séparer la logique de stockage de la logique métier.
2. Ajouter une gestion des erreurs.
3. Écrire des tests unitaires.
4. Utiliser des traits pour une implémentation flexible du dépôt.
5. Refactoriser les erreurs en un enum personnalisé.
6. Utiliser des builders pour créer des `Trip` valides.

---

## Prochaines étapes
Une fois la structure initiale en place, nous allons procéder au refactoring étape par étape.
