mod args;
mod temprature;

use clap::Parser;
use crate::temprature::Temperature;
use crate::args::Args;
use std::io::{self};
use std::error;

fn take_input() -> Result<f32, Box<dyn error::Error>> {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf)?;
    let value = buf.trim().parse()?;
    Ok(value)
}

fn main() {
    let args = Args::parse();

    let value = match take_input() {
        Ok(value) => value,
        Err(error) => {
            eprintln!("Error: {error}");
            return;
        }
    };

    let temperature = match Temperature::new(value, args.from) {
        Ok(temperature) => temperature,
        Err(error) => {
            eprintln!("Error: {error}");
            return;
        }
    };

    let result = temperature.convert_to(args.to);

    println!("Result = {:.2}", result);
}
