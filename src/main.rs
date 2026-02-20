use smart_home::{
    appliance::{Outlet, SmartAppliance, Thermometer},
    room::Room,
    smart_home::SmartHome,
};

fn main() {
    let mut home = create_home();
    home.print_report();
    let room = home.get_mut_room(1);
    let outlet = match room.get_mut_appliance(0) {
        SmartAppliance::Outlet(o) => o,
        _ => panic!("appliance from room isn't an Outlet!"),
    };
    outlet.set_state(false);

    println!("\nSwitching off an outlet...\n");
    home.print_report();
}

fn create_home() -> SmartHome {
    let mut room_vector: Vec<Room> = Vec::new();

    let v = vec![
        SmartAppliance::Thermometer(Thermometer::new(23.5)),
        SmartAppliance::Outlet(Outlet::new(false, 0)),
    ];
    let room = Room::new(v);
    room_vector.push(room);

    let v = vec![
        SmartAppliance::Outlet(Outlet::new(true, 190)),
        SmartAppliance::Outlet(Outlet::new(true, 300)),
    ];
    let room = Room::new(v);
    room_vector.push(room);
    
    SmartHome::new(room_vector)
}
