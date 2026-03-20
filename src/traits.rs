pub trait TripRepositoryTrait {
    fn add(&mut self, trip: crate::trip::Trip) -> Result<(), String>;
    fn find_by_id(&self, id: u32) -> Option<&crate::trip::Trip>;
    fn find_by_client(&self, client_id: u32) -> Vec<&crate::trip::Trip>;
}
