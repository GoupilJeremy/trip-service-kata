#[derive(Debug)]
pub struct Trip {
    pub id: u32,
    pub client_id: u32,
    pub destination: String,
    pub cost: f64,
}
