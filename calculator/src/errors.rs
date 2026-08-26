use std::error::Error;

#[derive(Debug)]
pub enum CalcError {
    InvalidExpression,
    UnexpectedToken,
    DivisionByZero,
}

impl std::fmt::Display for CalcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CalcError::InvalidExpression => write!(f, "Invalid expression"),
            CalcError::UnexpectedToken => write!(f, "Unexpected token"),
            CalcError::DivisionByZero => write!(f, "Division by zero"),
        }
    }
}

impl Error for CalcError {}

impl From<std::io::Error> for CalcError {
    fn from(_: std::io::Error) -> Self {
        CalcError::InvalidExpression
    }
}
