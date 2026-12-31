use crate::core::util::input::parse_optional_finite_array;
use crate::models::load::{LoadCoordSystem, NodeLoadPatch};

/// Converts node load edits into a load patch.
pub(crate) fn parse_patch(
    coord: Option<LoadCoordSystem>,
    edits: &[Option<String>; 6],
) -> Result<NodeLoadPatch, &'static str> {
    let values = parse_optional_finite_array(edits, "Enter finite numeric loads.")?;
    Ok(NodeLoadPatch { coord, values })
}
