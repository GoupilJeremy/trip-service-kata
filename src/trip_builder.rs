use crate::trip::Trip;

#[derive(Debug)]
pub struct TripBuilder {
    id: Option<u32>,
    client_id: Option<u32>,
    destination: Option<String>,
    cost: Option<f64>,
}

impl TripBuilder {
    pub fn new() -> Self {
        TripBuilder {
            id: None,
            client_id: None,
            destination: None,
            cost: None,
        }
    }

    pub fn id(mut self, id: u32) -> Self {
        self.id = Some(id);
        self
    }

    pub fn client_id(mut self, client_id: u32) -> Self {
        self.client_id = Some(client_id);
        self
    }

    pub fn destination(mut self, destination: String) -> Self {
        self.destination = Some(destination);
        self
    }

    pub fn cost(mut self, cost: f64) -> Self {
        self.cost = Some(cost);
        self
    }

    pub fn build(self) -> Result<Trip, String> {
        Ok(Trip {
            id: self.id.ok_or("ID manquant")??,
            client_id: self.client_id.ok_or("Client ID manquant")??,
            destination: self.destination.ok_or("Destination manquante")??,
            cost: self.cost.ok_or("Coût manquant")??,
        })
    }
}
