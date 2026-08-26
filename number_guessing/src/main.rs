use rand::{random, random_range};
use std::io;
use std::error::Error;

fn gen_range() -> (u8, u8) {
    let a : u8 = random();
    let b: u8 = random();
    if a > b {
        (b, a)
    }
    else {
        (b, a)
    }
}

fn read_input() -> Result<u8, Box<dyn Error>> {
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let num = input.trim().parse()?;
    return Ok(num);
}

fn main() {
    let rng = gen_range();
    println!("Guess the number in this rang [{}, {}]", rng.0, rng.1 - 1);
    let number = random_range(rng.0..rng.1 - 1);
    loop {
        let user_input = match read_input() {
            Ok(n) => n,
            Err(e) => {
                println!("Error: {e}");
                continue;
            }
        };
        if user_input < rng.0 || user_input > rng.1 {
            println!("Please enter a number within the range.");
            continue;
        }
        if user_input == number {
            println!("Correct! You guessed the number!");
            return;
        } else if user_input > number {
            println!("Too high! Try a smaller number.");
        } else {
            println!("Too low! Try a larger number.");
        }
    }
}
