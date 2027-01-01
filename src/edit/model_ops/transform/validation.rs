use crate::core::domain::{form_validate::transform, transform::between};

/// Validate the repetition count before copying the selection.
pub(crate) fn copy_count(count: &str) -> Result<u32, &'static str> {
    transform::parse_count(count)
}

/// Read the displacement in metres from the three draft fields.
pub(crate) fn displacement(fields: &[String; 3]) -> Result<[f64; 3], &'static str> {
    transform::displacement(fields)
}

/// Resolve the displacement in metres between two viewport picks.
pub(crate) fn point_displacement(base: [f64; 3], point: [f64; 3]) -> [f64; 3] {
    between(base, point)
}
