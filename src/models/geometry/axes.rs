pub(crate) type Axes = [[f64; 3]; 3];

pub(crate) const GLOBAL_AXES: Axes = [
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, 0.0, 1.0],
];

pub(crate) fn parse_angle(field: &str) -> Result<f64, &'static str> {
    let trimmed = field.trim();
    if trimmed.is_empty() {
        return Ok(0.0);
    }
    let value: f64 = trimmed.parse().map_err(|_| "Enter finite numeric angles.")?;
    if !value.is_finite() {
        return Err("Enter finite numeric angles.");
    }
    Ok(if value == 0.0 { 0.0 } else { value })
}
