use clap::{Parser};

#[derive(Parser, Debug)]
pub struct Args {
    #[arg(short, long)]
    path : String,
}

impl Args {
    pub fn path(&self) -> &str {
        &self.path
    }
}