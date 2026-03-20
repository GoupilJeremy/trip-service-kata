use crate::repository::TripRepository;
use crate::traits::TripRepositoryTrait;
use crate::trip::Trip;
use crate::error::TripError;
use crate::trip_builder::TripBuilder;

pub struct TripService {
    repository: TripRepository,
}

impl TripService {
    pub fn new() -> Self {
        TripService {
            repository: TripRepository::new(),
        }
    }

    pub fn add_trip_from_builder(&mut self, builder: TripBuilder) -> Result<(), TripError> {
        let trip = builder.build()?;
        self.repository.add(trip)?;
        Ok(())
    }

    pub fn get_trip_by_id(&self, id: u32) -> Result<&Trip, TripError> {
        self.repository
            .find_by_id(id)
            .ok_or(TripError::TripNotFound(id))
    }

    pub fn get_trips_by_client(&self, client_id: u32) -> Vec<&Trip> {
        self.repository.find_by_client(client_id)
    }
}
