use clap::{Parser, ValueEnum};

#[derive(Parser)]
pub struct Args {
    #[arg(short, long, value_enum)]
    pub mode: Mode,
}

#[derive(ValueEnum, Clone)]
pub enum Mode {
    Encode,
    Decode,
}