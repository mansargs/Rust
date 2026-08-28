mod models;
mod game_logic;

use crate::game_logic::*;
use crate::models::{GameResult};


fn main() {
    loop {
        let user = user_move();
        match user {
            Ok(value) => {
                match determine_winner(value, random_move()) {
                    GameResult::Win => println!("You are win"),
                    GameResult::Lose => println!("You are lose"),
                    GameResult::Draw => println!("Draw")
                }
            }
            Err(error) => eprintln!("Error: {error}")
        }
    }
}

