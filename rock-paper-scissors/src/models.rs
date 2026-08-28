use std::{str::FromStr};
use strum_macros::{EnumIter};

#[derive(Debug, EnumIter, Clone, Copy)]
pub enum Move {
    Rock,
    Paper,
    Scissor
}

#[derive(Debug)]
pub enum GameResult {
    Win,
    Lose,
    Draw,
}

impl FromStr for Move {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match  value.to_lowercase().as_str() {
            "rock" => Ok(Move::Rock),
            "paper" => Ok(Move::Paper),
            "scissor" => Ok(Move::Scissor),
            _ => Err(format!("Unknown move: {value}")),
        }   
    }
}

