use std::fmt;

/// Converts degrees Celsius to degrees Fahrenheit.
pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    todo!("convert {celsius} °C to °F")
}

/// Converts degrees Fahrenheit to degrees Celsius.
pub fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    todo!("convert {fahrenheit} °F to °C")
}

/// Rounds `value` to `decimals` decimal places, halfway cases away from zero.
pub fn round_to(value: f64, decimals: u32) -> f64 {
    todo!("round {value} to {decimals} decimals")
}

/// A temperature together with its unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Temperature {
    Celsius(f64),
    Fahrenheit(f64),
    Kelvin(f64),
}

impl Temperature {
    /// The temperature in degrees Celsius.
    pub fn to_celsius(self) -> f64 {
        todo!("convert {self:?} to Celsius")
    }

    /// The temperature in degrees Fahrenheit.
    pub fn to_fahrenheit(self) -> f64 {
        todo!("convert {self:?} to Fahrenheit")
    }

    /// The temperature in kelvin.
    pub fn to_kelvin(self) -> f64 {
        todo!("convert {self:?} to kelvin")
    }

    /// Whether the temperature is at or above absolute zero.
    pub fn is_physical(self) -> bool {
        todo!("check {self:?} against absolute zero")
    }
}

impl fmt::Display for Temperature {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("format {self:?}")
    }
}
