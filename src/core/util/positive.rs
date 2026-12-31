/// Accepts only finite values strictly greater than zero.
pub(crate) fn is_positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

pub(crate) fn positive(value: f64, message: &'static str) -> Result<(), &'static str> {
    if is_positive(value) {
        Ok(())
    } else {
        Err(message)
    }
}

pub(crate) fn parse_positive(field: &str, message: &'static str) -> Result<f64, &'static str> {
    let value = field.trim().parse().map_err(|_| message)?;
    positive(value, message)?;
    Ok(value)
}
