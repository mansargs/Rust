mod args;

use args::Args;
use clap::Parser;
use std::collections::HashMap;
use std::{fs};

fn get_all_words(file : &str) -> std::io::Result<Vec<String>> {
    Ok(
        fs::read_to_string(file)?
            .split_whitespace()
            .map(|word| word.to_lowercase())
            .collect()
    )
}

fn main() {
    let args = Args::parse();
    let words = get_all_words(args.path());
    if let Ok(words) = words {
        let mut map: HashMap<&str, i32> = HashMap::new();
        for word in words.iter() {
            let count = map.entry(word).or_insert(0);
            *count += 1;
        }
        for entry in map.iter() {
            use colored::Colorize;
            println!(
                "{} {} | {} {}",
                "World ->".blue(),
                entry.0.red(),
                "count ->".blue(),
                entry.1.to_string().red()
            );
        }
    } else {
        eprintln!("Error at file loading")
    }
}
