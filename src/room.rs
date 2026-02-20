use crate::appliance::SmartAppliance;

pub struct Room {
    appliances: Vec<SmartAppliance>,
}

impl Room {
    pub fn new(appliances: Vec<SmartAppliance>) -> Self {
        Self { appliances }
    }

    pub fn get_appliance(&self, idx: usize) -> &SmartAppliance {
        &self.appliances[idx]
    }

    pub fn get_mut_appliance(&mut self, idx: usize) -> &mut SmartAppliance {
        &mut self.appliances[idx]
    }

    pub fn print_report(&self) {
        let len = self.appliances.len();
        for i in 0..len {
            print!("Appliance {}: ", i);
            self.appliances[i].print_status();
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::appliance::{Outlet, SmartAppliance, Thermometer};
    use crate::room::Room;

    fn create_test_vector() -> Vec<SmartAppliance> {
        vec![
            SmartAppliance::Thermometer(Thermometer::new(23.5)),
            SmartAppliance::Outlet(Outlet::new(false, 0)),
            SmartAppliance::Outlet(Outlet::new(true, 220)),
        ]
    }

    #[test]
    fn should_print_reports() {
        let room = Room::new(create_test_vector());
        room.print_report();
    }

    #[test]
    fn should_get_appliance_ref() {
        let room = Room::new(create_test_vector());
        let outlet = Outlet::new(false, 0);
        let idx = 1;
        
        let appliance = match room.get_appliance(idx) {
            SmartAppliance::Outlet(o) => o,
            _ => panic!("appliance from room isn't an Outlet!"),
        };

        assert_eq!(outlet.get_power(), appliance.get_power());
        assert_eq!(outlet.get_state(), appliance.get_state());
    }

    #[test]
    #[should_panic]
    fn should_panic_oob() {
        let room = Room::new(create_test_vector());
        let idx = 10;
        room.get_appliance(idx);
    }
}
