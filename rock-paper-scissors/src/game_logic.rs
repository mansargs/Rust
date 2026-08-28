use crate::models::{Move, GameResult};

use rand::prelude::IndexedRandom;
use strum::IntoEnumIterator;

pub fn random_move() -> Move {
    *Move::iter()
        .collect::<Vec<_>>()
        .choose(&mut rand::rng())
        .unwrap()
}

pub fn user_move() -> Result<Move, Box<dyn std::error::Error>> {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    let mv = input.trim().parse::<Move>()?;
    Ok(mv)
}

pub fn determine_winner(user: Move, computer: Move) -> GameResult {
    match (user, computer) {
        (Move::Rock, Move::Scissor) => GameResult::Win,
        (Move::Paper, Move::Rock) => GameResult::Win,
        (Move::Scissor, Move::Paper) => GameResult::Win,

        (Move::Rock, Move::Rock) => GameResult::Draw,
        (Move::Paper, Move::Paper) => GameResult::Draw,
        (Move::Scissor, Move::Scissor) => GameResult::Draw,

        _ => GameResult::Lose,
    }
}