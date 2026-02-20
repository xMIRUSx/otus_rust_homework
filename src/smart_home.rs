use crate::room::Room;

pub struct SmartHome {
    rooms: Vec<Room>,
}

impl SmartHome {
    pub fn new(rooms: Vec<Room>) -> Self {
        Self { rooms }
    }

    pub fn get_room(&self, idx: usize) -> &Room {
        &self.rooms[idx]
    }

    pub fn get_mut_room(&mut self, idx: usize) -> &mut Room {
        &mut self.rooms[idx]
    }

    pub fn print_report(&self) {
        let len = self.rooms.len();
        for i in 0..len {
            println!("Room {}:", i);
            self.rooms[i].print_report();
            println!("--------");
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::appliance::{Outlet, SmartAppliance, Thermometer};
    use crate::room::Room;
    use crate::smart_home::SmartHome;

    fn create_test_vector() -> Vec<Room> {
        let mut room_vector: Vec<Room> = Vec::new();

        let v = vec![
            SmartAppliance::Thermometer(Thermometer::new(23.5)),
            SmartAppliance::Outlet(Outlet::new(false, 0)),
            SmartAppliance::Outlet(Outlet::new(true, 220)),
        ];
        let room = Room::new(v);
        room_vector.push(room);

        let v = vec![
            SmartAppliance::Thermometer(Thermometer::new(23.5)),
            SmartAppliance::Outlet(Outlet::new(true, 190)),
            SmartAppliance::Outlet(Outlet::new(true, 300)),
            SmartAppliance::Thermometer(Thermometer::new(18.3)),
            SmartAppliance::Outlet(Outlet::new(false, 300)),
        ];
        let room = Room::new(v);
        room_vector.push(room);
        room_vector
    }

    #[test]
    fn should_print_reports() {
        let home = SmartHome::new(create_test_vector());
        home.print_report();
    }

    #[test]
    #[should_panic]
    fn should_panic_oob() {
        let home = SmartHome::new(create_test_vector());
        let idx = 10;
        home.get_room(idx);
    }
}
