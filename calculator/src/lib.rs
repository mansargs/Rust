pub mod errors;
pub mod tokenizer;
pub mod parser;
pub mod eval;

pub fn evaluate(input: &str) -> Result<f64, errors::CalcError> {
    let tokens = tokenizer::tokenize(input).map_err(|_| errors::CalcError::InvalidExpression)?;
    let mut parser = parser::Parser::new(tokens);
    parser.parse_expression()
}
