use crate::args::TemperatureUnit;

#[derive(Debug, Clone, Copy)]
pub struct Temperature {
    value: f32,
    unit : TemperatureUnit,
}

impl Temperature {

    pub fn new(value: f32, unit: TemperatureUnit) -> Result<Self, String> {
        if matches!(unit, TemperatureUnit::Kelvin) && value < 0.0 {
            return Err("Kelvin temperature cannot be negative".to_string());
        }
        Ok(Self {value, unit })
    }

    #[allow(dead_code)]
    pub fn value(&self) -> f32 {
        self.value
    } 

    #[allow(dead_code)]
    pub fn unit(&self) -> TemperatureUnit {
        self.unit
    }

    fn to_ceslius(&self) -> f32 {
        match self.unit {
            TemperatureUnit::Celsius =>  self.value,
            TemperatureUnit::Kelvin => self.value - 273.15,
            TemperatureUnit::Fahrenheit => (self.value - 32.0) * 5.0 / 9.0
        }
    }

    pub fn convert_to(&self, target : TemperatureUnit) -> f32 {
        let celsius = self.to_ceslius();
        match target {
            TemperatureUnit::Celsius => celsius,
            TemperatureUnit::Kelvin => celsius + 273.15,
            TemperatureUnit::Fahrenheit =>  celsius * 9.0 / 5.0 + 32.0
        }
    }

}