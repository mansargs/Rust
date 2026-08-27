mod encoder;
mod decoder;
mod models;

use std::io::{self};
use clap::{Parser};
use crate::encoder::encoder;
use crate::decoder::decoder;
use models::{Args, Mode};

const SHIFT : u8 = 3;

fn take_input() -> io::Result<String> {
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input)
}

fn main() {
    let args = Args::parse();
    let input = take_input();
    if let Ok(value) = input {
         match args.mode {
             Mode::Encode => println!("Encoded version =  {}", encoder(&value, SHIFT)),
             _ => println!("Decoded version =  {}", decoder(&value, SHIFT))
         }
    } else  {
        eprintln!("Something went wrong in I/O");
    }
}
