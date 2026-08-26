use crate::errors::CalcError;
use std::error::Error;

#[derive(Debug, Clone)]
pub enum Token {
    Number(f64),
    Plus,
    Minus,
    Multiply,
    Divide,
    LeftParen,
    RightParen,
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, Box<dyn Error>> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&ch) = chars.peek() {
        match ch {
            ' ' | '\t' | '\n' => {
                chars.next();
            }

            '+' => {
                tokens.push(Token::Plus);
                chars.next();
            }

            '-' => {
                tokens.push(Token::Minus);
                chars.next();
            }

            '/' => {
                tokens.push(Token::Divide);
                chars.next();
            }

            '*' => {
                tokens.push(Token::Multiply);
                chars.next();
            }

            '(' => {
                tokens.push(Token::LeftParen);
                chars.next();
            }

            ')' => {
                tokens.push(Token::RightParen);
                chars.next();
            }

            '0'..='9' | '.' => {
                let mut number = String::new();
                while let Some(&ch) = chars.peek() {
                    if ch.is_ascii_digit() || ch == '.' {
                        number.push(ch);
                        chars.next();
                    } else {
                        break;
                    }
                }
                let number: f64 = number
                    .parse()
                    .map_err(|_| Box::new(CalcError::InvalidExpression) as Box<dyn Error>)?;
                tokens.push(Token::Number(number));
            }

            _ => {
                return Err(Box::new(CalcError::UnexpectedToken));
            }
        }
    }
    Ok(tokens)
}
