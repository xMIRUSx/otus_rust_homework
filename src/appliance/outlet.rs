use rand::Rng;

pub struct Outlet {
    state: bool,
    power: u16,
}

impl Outlet {
    pub fn new(state: bool, power: u16) -> Self {
        let power = if state { power } else { 0 };
        Self { state, power }
    }

    pub fn set_state(&mut self, state: bool) {
        self.state = state;
        self.power = if state { rand::rng().random() } else { 0 };
    }

    pub fn get_state(&self) -> bool {
        self.state
    }

    pub fn get_power(&self) -> u16 {
        self.power
    }
}

#[cfg(test)]
mod tests {
    use crate::appliance::Outlet;

    #[test]
    fn state_change_should_change_power() {
        let initial_power = 88;
        let mut outlet = Outlet::new(true, initial_power);
        assert_eq!(outlet.get_power(), initial_power);
        outlet.set_state(false);
        assert_eq!(outlet.get_power(), 0);
    }
}
