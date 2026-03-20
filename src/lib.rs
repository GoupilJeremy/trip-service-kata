pub struct Trip {
    pub id: u32,
    pub client_id: u32,
    pub destination: String,
    pub cost: f64,
}

pub struct TripService {
    trips: Vec<Trip>,
}

impl TripService {
    pub fn new() -> Self {
        TripService { trips: Vec::new() }
    }

    pub fn find_trip_by_id(&self, id: u32) -> Option<&Trip> {
        self.trips.iter().find(|trip| trip.id == id)
    }

    pub fn add_trip(&mut self, trip: Trip) {
        self.trips.push(trip);
    }

    pub fn get_trips_by_client(&self, client_id: u32) -> Vec<&Trip> {
        self.trips
            .iter()
            .filter(|trip| trip.client_id == client_id)
            .collect()
    }
}
