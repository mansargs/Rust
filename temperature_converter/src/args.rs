use clap::{Parser, ValueEnum};

#[derive(Parser)]
pub struct Args {
    #[arg(short, long, value_enum)]
    pub from : TemperatureUnit,
    #[arg(short, long, value_enum)]
    pub to : TemperatureUnit,
}

#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum TemperatureUnit {
    Celsius,
    Kelvin,
    Fahrenheit,
}
