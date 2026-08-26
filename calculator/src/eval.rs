use crate::errors::CalcError;

pub fn add(n1: f64, n2: f64) -> f64 { n1 + n2 }
pub fn sub(n1: f64, n2: f64) -> f64 { n1 - n2 }
pub fn multiply(n1: f64, n2: f64) -> f64 { n1 * n2 }

pub fn division(n1: f64, n2: f64) -> Result<f64, CalcError> {
    if n2.abs() < std::f64::EPSILON {
        return Err(CalcError::DivisionByZero);
    }
    Ok(n1 / n2)
}
