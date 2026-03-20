#[derive(Debug)]
pub enum TripError {
    NegativeCost,
    TripNotFound(u32),
    // Ajouter d'autres erreurs si nécessaire
}

impl std::fmt::Display for TripError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            TripError::NegativeCost => write!(f, "Le coût doit être positif"),
            TripError::TripNotFound(id) => write!(f, "Aucun voyage trouvé avec l'ID {}", id),
        }
    }
}

impl std::error::Error for TripError {}
