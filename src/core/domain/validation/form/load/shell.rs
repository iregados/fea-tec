use crate::core::util::input::parse_optional_finite_array;
use crate::models::load::{LoadCoordSystem, ShellLoadPatch};

/// Converts shell load edits into a load patch.
pub(crate) fn parse_patch(
    coord: Option<LoadCoordSystem>,
    edits: &[Option<String>; 3],
) -> Result<ShellLoadPatch, &'static str> {
    let values = parse_optional_finite_array(edits, "Enter finite numeric loads.")?;
    Ok(ShellLoadPatch { coord, values })
}
