use crate::attractions::TicketSeller;

#[derive(Debug, Clone)]
pub struct VenueManagement<T: TicketSeller> {
    venue: T,
    manager: Option<String>,
}

impl<T: TicketSeller> VenueManagement<T> {
    pub fn new(venue: T) -> Self {
        VenueManagement { venue, manager: None }
    }

    pub fn hire_manager(&mut self, name: &str) {
        self.manager = Some(name.to_string());
    }

    pub fn make_money(&mut self) {
        self.venue.sell_ticket();
    }
    
    pub fn get_manager(&self) -> Option<&String> {
        self.manager.as_ref()
    }
    
    pub fn get_venue(&self) -> &T {
        &self.venue
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attractions::MovieTheater;
    use pretty_assertions::assert_eq;

    struct DummyVenue;

    impl TicketSeller for DummyVenue {
        fn sell_ticket(&mut self) {
            // Dummy implementation
        }
    }
    #[test]
    fn test_venue_management() {
        let mut management = VenueManagement::new(MovieTheater::new());
        management.hire_manager("Alice");
        assert_eq!(management.manager, Some("Alice".to_string()));
    }
    #[test]
    fn test_dummy_venue_management() {
        let mut management = VenueManagement::new(DummyVenue);
        management.hire_manager("Alice");
        assert_eq!(management.manager, Some("Alice".to_string()));
    }
}