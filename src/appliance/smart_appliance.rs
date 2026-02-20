use crate::appliance::{Outlet, Thermometer};
pub enum SmartAppliance {
    Thermometer(Thermometer),
    Outlet(Outlet),
}

impl SmartAppliance {
    pub fn print_status(&self) {
        let message = match self {
            SmartAppliance::Thermometer(t) => {
                format!("Temperature = {}", t.get_temperature())
            }
            SmartAppliance::Outlet(o) => {
                let status = if o.get_state() { "ON" } else { "OFF" };
                format!("Outlet is {}, power = {}", status, o.get_power())
            }
        };
        println!("{message}");
    }
}
