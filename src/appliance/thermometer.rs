pub struct Thermometer {
    temperature: f64,
}

impl Thermometer {
    pub fn new(temperature: f64) -> Self {
        Self { temperature }
    }

    pub fn get_temperature(&self) -> f64 {
        self.temperature
    }
}

#[cfg(test)]
mod tests {
    use crate::appliance::Thermometer;

    #[test]
    fn should_create_thermometer() {
        let temperature: f64 = 22.3;
        let thermometer = Thermometer::new(temperature);
        assert_eq!(thermometer.get_temperature(), temperature);
    }
}
