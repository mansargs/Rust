use crate::tokenizer::Token;
use crate::errors::CalcError;

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, position: 0 }
    }

    fn current(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    fn advance(&mut self) {
        self.position += 1;
    }

    fn parse_factor(&mut self) -> Result<f64, CalcError> {
        match self.current() {
            Some(Token::Number(value)) => {
                let v = *value;
                self.advance();
                Ok(v)
            }
            Some(Token::LeftParen) => {
                self.advance();
                let value = self.parse_expression()?;
                match self.current() {
                    Some(Token::RightParen) => {
                        self.advance();
                        Ok(value)
                    }
                    _ => Err(CalcError::InvalidExpression),
                }
            }
            _ => Err(CalcError::UnexpectedToken),
        }
    }

    fn parse_term(&mut self) -> Result<f64, CalcError> {
        let mut value = self.parse_factor()?;
        loop {
            match self.current() {
                Some(Token::Multiply) => {
                    self.advance();
                    let right = self.parse_factor()?;
                    value = crate::eval::multiply(value, right);
                }
                Some(Token::Divide) => {
                    self.advance();
                    let right = self.parse_factor()?;
                    value = crate::eval::division(value, right)?;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    pub fn parse_expression(&mut self) -> Result<f64, CalcError> {
        let mut value = self.parse_term()?;
        loop {
            match self.current() {
                Some(Token::Plus) => {
                    self.advance();
                    let right = self.parse_term()?;
                    value = crate::eval::add(value, right);
                }
                Some(Token::Minus) => {
                    self.advance();
                    let right = self.parse_term()?;
                    value = crate::eval::sub(value, right);
                }
                _ => break,
            }
        }
        Ok(value)
    }
}
