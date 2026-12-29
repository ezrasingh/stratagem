#![no_std]

use stratagem::*;

/// Lighting controller state.
#[derive(Default, Commander)]
struct SmartLight {
    enabled: bool,
    brightness: u8,
    color_temperature: u16,
}

impl SmartLight {
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn brightness(&self) -> u8 {
        self.brightness
    }

    pub fn color_temperature(&self) -> u16 {
        self.color_temperature
    }
}

/// A value that preserves its previous state when applied.
struct Control<T> {
    value: T,
    previous: Option<T>,
}

impl<T: Copy> Control<T> {
    fn new(value: T) -> Self {
        Self {
            value,
            previous: None,
        }
    }

    fn apply(&mut self, current: &mut T) {
        let prev = core::mem::replace(current, self.value);
        self.previous = Some(prev);
    }

    fn undo(&mut self, current: &mut T) {
        if let Some(previous) = self.previous.take() {
            *current = previous;
        }
    }
}

/// Turns the light on.
struct TurnOn(Control<bool>);

impl TurnOn {
    fn new() -> Self {
        Self(Control::new(true))
    }
}

impl Command<SmartLight> for TurnOn {
    fn execute(&mut self, light: &mut SmartLight) {
        self.0.apply(&mut light.enabled);
    }

    fn undo(&mut self, light: &mut SmartLight) {
        self.0.undo(&mut light.enabled);
    }
}

/// Turns the light off.
struct TurnOff(Control<bool>);

impl TurnOff {
    fn new() -> Self {
        Self(Control::new(false))
    }
}

impl Command<SmartLight> for TurnOff {
    fn execute(&mut self, light: &mut SmartLight) {
        self.0.apply(&mut light.enabled);
    }

    fn undo(&mut self, light: &mut SmartLight) {
        self.0.undo(&mut light.enabled);
    }
}

/// Sets the brightness level.
struct SetBrightness(Control<u8>);

impl SetBrightness {
    fn new(value: u8) -> Self {
        Self(Control::new(value))
    }
}

impl Command<SmartLight> for SetBrightness {
    fn execute(&mut self, light: &mut SmartLight) {
        self.0.apply(&mut light.brightness);
    }

    fn undo(&mut self, light: &mut SmartLight) {
        self.0.undo(&mut light.brightness);
    }
}

/// Sets the light's color temperature in Kelvin.
struct SetColorTemperature(Control<u16>);

impl SetColorTemperature {
    fn new(value: u16) -> Self {
        Self(Control::new(value))
    }
}

impl Command<SmartLight> for SetColorTemperature {
    fn execute(&mut self, light: &mut SmartLight) {
        self.0.apply(&mut light.color_temperature);
    }

    fn undo(&mut self, light: &mut SmartLight) {
        self.0.undo(&mut light.color_temperature);
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn demonstration() {
        let mut light = SmartLight::default();

        let mut turn_on = TurnOn::new();
        let mut brightness = SetBrightness::new(75);
        let mut temperature = SetColorTemperature::new(4000);

        // Execute commands
        turn_on.execute(&mut light);
        brightness.execute(&mut light);
        temperature.execute(&mut light);

        // Verify updated state
        assert!(light.is_enabled());
        assert_eq!(light.brightness(), 75);
        assert_eq!(light.color_temperature(), 4000);

        // Undo commands in reverse order
        temperature.undo(&mut light);
        brightness.undo(&mut light);
        turn_on.undo(&mut light);

        // Verify original state was restored
        assert!(!light.is_enabled());
        assert_eq!(light.brightness(), 0);
        assert_eq!(light.color_temperature(), 0);

        // Verify commands restore non-default previous values
        turn_on.execute(&mut light);
        let mut turn_off = TurnOff::new();
        turn_off.execute(&mut light);

        assert!(!light.is_enabled());

        turn_off.undo(&mut light);
        assert!(light.is_enabled());

        turn_on.undo(&mut light);
        assert!(!light.is_enabled());
    }
}
