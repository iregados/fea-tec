/// Parses a finite number from a text field, treating blanks as zero.
pub(crate) fn parse_finite_or_zero(field: &str, message: &'static str) -> Result<f64, &'static str> {
    let trimmed = field.trim();
    if trimmed.is_empty() {
        return Ok(0.0);
    }
    let value: f64 = trimmed.parse().map_err(|_| message)?;
    if !value.is_finite() {
        return Err(message);
    }
    Ok(if value == 0.0 { 0.0 } else { value })
}

/// Parses an optional text field as a finite number, treating blanks as zero.
pub(crate) fn parse_optional_finite_or_zero(
    field: Option<&str>,
    message: &'static str,
) -> Result<Option<f64>, &'static str> {
    field.map(|text| parse_finite_or_zero(text, message)).transpose()
}

/// Parses a fixed-size array of text fields as finite numbers, treating blanks as zero.
pub(crate) fn parse_finite_array<const N: usize>(
    fields: &[String; N],
    message: &'static str,
) -> Result<[f64; N], &'static str> {
    let mut values = [0.0; N];
    for (value, field) in values.iter_mut().zip(fields) {
        *value = parse_finite_or_zero(field, message)?;
    }
    Ok(values)
}

/// Parses only the edited entries of a fixed-size array as finite numbers, treating blanks as zero.
pub(crate) fn parse_optional_finite_array<const N: usize>(
    fields: &[Option<String>; N],
    message: &'static str,
) -> Result<[Option<f64>; N], &'static str> {
    let mut values = [None; N];
    for (value, field) in values.iter_mut().zip(fields) {
        *value = parse_optional_finite_or_zero(field.as_deref(), message)?;
    }
    Ok(values)
}
