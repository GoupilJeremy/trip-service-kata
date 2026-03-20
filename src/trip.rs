#[derive(Debug)]
pub struct Trip {
    pub id: u32,
    pub client_id: u32,
    pub destination: String,
    pub cost: f64,
}

pub mod builder {
    use super::Trip;
    use super::super::trip_builder::TripBuilder;

    pub fn build_trip() -> TripBuilder {
        TripBuilder::new()
    }
}
