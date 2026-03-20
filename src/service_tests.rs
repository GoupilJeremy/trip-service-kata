#[cfg(test)]
mod tests {
    use super::*;
    use crate::trip_builder::build_trip;

    #[test]
    fn test_add_trip_with_builder() {
        let mut service = TripService::new();
        let result = service.add_trip_from_builder(
            build_trip()
                .id(1)
                .client_id(1)
                .destination("Paris".to_string())
                .cost(100.0),
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_add_trip_with_missing_fields() {
        let mut service = TripService::new();
        assert!(build_trip().build().is_err());
    }

    #[test]
    fn test_get_trip_by_id() {
        let mut service = TripService::new();
        service
            .add_trip_from_builder(
                build_trip()
                    .id(3)
                    .client_id(1)
                    .destination("Berlin".to_string())
                    .cost(200.0),
            )
            .unwrap();
        assert!(service.get_trip_by_id(3).is_ok());
        assert!(matches!(service.get_trip_by_id(99), Err(TripError::TripNotFound(99))));
    }

    #[test]
    fn test_get_trips_by_client() {
        let mut service = TripService::new();
        service
            .add_trip_from_builder(
                build_trip()
                    .id(4)
                    .client_id(2)
                    .destination("Tokyo".to_string())
                    .cost(300.0),
            )
            .unwrap();
        service
            .add_trip_from_builder(
                build_trip()
                    .id(5)
                    .client_id(2)
                    .destination("Osaka".to_string())
                    .cost(150.0),
            )
            .unwrap();
        let trips = service.get_trips_by_client(2);
        assert_eq!(trips.len(), 2);
    }
}
