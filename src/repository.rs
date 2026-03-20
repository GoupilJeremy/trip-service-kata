use crate::trip::Trip;
use crate::traits::TripRepositoryTrait;

pub struct TripRepository {
    trips: Vec<Trip>,
}

impl TripRepository {
    pub fn new() -> Self {
        TripRepository { trips: Vec::new() }
    }
}

impl TripRepositoryTrait for TripRepository {
    fn add(&mut self, trip: Trip) -> Result<(), String> {
        if trip.cost <= 0.0 {
            return Err("Le coût doit être positif".to_string());
        }
        self.trips.push(trip);
        Ok(())
    }

    fn find_by_id(&self, id: u32) -> Option<&Trip> {
        self.trips.iter().find(|trip| trip.id == id)
    }

    fn find_by_client(&self, client_id: u32) -> Vec<&Trip> {
        self.trips
            .iter()
            .filter(|trip| trip.client_id == client_id)
            .collect()
    }
}
