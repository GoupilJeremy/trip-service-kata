# Trip Service Kata in Rust

Un exercice de refactoring pour pratiquer la séparation des responsabilités, la gestion des erreurs et les tests en Rust.

## Structure du Projet

```
trip-service-kata/
├── src/
│   ├── trip.rs          # Définition de la structure `Trip`
│   ├── trip_builder.rs  # Constructeur pour `Trip`
│   ├── traits.rs        # Trait pour le dépôt flexible
│   ├── repository.rs    # Implémentation du dépôt
│   ├── error.rs         # Enum pour la gestion des erreurs
│   ├── service.rs       # Logique métier
│   └── lib.rs           # Déclaration des modules
├── Cargo.toml           # Configuration du projet Rust
└── README.md            # Documentation
```

## Étapes du Refactoring

### Étape 1 : Séparation des responsabilités
- Création de `TripRepository` pour gérer le stockage.
- `TripService` ne gère que la logique métier.

### Étape 2 : Ajout de tests unitaires
- Tests pour valider la logique métier et la gestion des erreurs.

### Étape 3 : Utilisation de traits
- `TripRepositoryTrait` permet une implémentation flexible du dépôt.

### Étape 4 : Gestion des erreurs avec `TripError`
- Utilisation d’un enum pour une gestion explicite des erreurs.

### Étape 5 : Utilisation de builders
- `TripBuilder` assure la création de `Trip` toujours valides.

## Exemple d'Utilisation

```rust
use trip_service_kata::trip_builder::build_trip;
use trip_service_kata::service::TripService;

fn main() {
    let mut service = TripService::new();
    
    // Ajouter un voyage avec le builder
    let result = service.add_trip_from_builder(
        build_trip()
            .id(1)
            .client_id(1)
            .destination("Paris".to_string())
            .cost(100.0),
    );
    
    match result {
        Ok(_) => println!("Voyage ajouté avec succès !"),
        Err(e) => println!("Erreur : {}", e),
    }
    
    // Récupérer un voyage
    match service.get_trip_by_id(1) {
        Ok(trip) => println!("Voyage trouvé : {:?}", trip),
        Err(e) => println!("Erreur : {}", e),
    }
}
```

## Compilation et Tests

Pour compiler et tester le projet :

```bash
cargo build
cargo test
```

## Prochaines Étapes

- **Intégration continue** : Ajout de GitHub Actions pour les tests automatiques.
- **Version asynchrone** : Utilisation de `async`/`await` pour une version asynchrone.
- **Mock du dépôt** : Remplacement de `TripRepository` par un mock pour les tests.

---
*Inspiré par les exercices de refactoring de Martin Fowler et les Coding Dojos.*
