use crate::core::domain::transform::{Division, Translation, divide::Method};
use crate::core::util::parse_positive;

/// Parses a copy count from 1 to 1000.
pub(crate) fn parse_count(count: &str) -> Result<Translation, &'static str> {
    count.trim().parse::<u32>().ok()
        .filter(|n| (1..=1000).contains(n))
        .map(Translation::Copy)
        .ok_or("Enter a copy count from 1 to 1000.")
}

/// Parses the displacement along each axis.
pub(crate) fn displacement(fields: &[String; 3]) -> Result<[f64; 3], &'static str> {
    let mut delta = [0.0; 3];
    for (axis, field) in fields.iter().enumerate() {
        if !field.trim().is_empty() {
            delta[axis] = field.trim().parse::<f64>().ok().filter(|v| v.is_finite())
                .ok_or("Enter a finite number for each displacement.")?;
        }
    }
    Ok(delta)
}

/// Parses the division value for the chosen method.
pub(crate) fn parse_division(method: Method, input: &str) -> Result<Division, &'static str> {
    let input = input.trim();
    match method {
        Method::Parts => input.parse::<u32>().ok()
            .filter(|n| (2..=1000).contains(n))
            .map(Division::Parts)
            .ok_or("Enter a whole number of parts from 2 to 1000."),
        Method::Distance => parse_positive(input, "Enter a positive distance in metres.")
            .map(Division::Distance),
        Method::Percent => input.strip_suffix('%').unwrap_or(input).trim().parse::<f64>().ok()
            .filter(|v| *v > 0.0 && *v < 100.0)
            .map(|v| Division::Fraction(v / 100.0))
            .ok_or("Enter a percentage greater than 0 and less than 100."),
    }
}
