use crate::core::domain::{
    form_validate::transform,
    transform::{DivideMethod, DivideSelection, Division, between, preview_division as domain_preview},
};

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

/// Parse the division input for the chosen method.
pub(crate) fn parse_division(method: DivideMethod, input: &str) -> Result<Division, &'static str> {
    transform::parse_division(method, input)
}

/// Format a division preview summary for the current input and selection.
pub(crate) fn preview_division(
    method: DivideMethod,
    input: &str,
    selection: &DivideSelection,
) -> Option<String> {
    domain_preview(method, input, selection)
}
