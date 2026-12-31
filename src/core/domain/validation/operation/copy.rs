use std::collections::HashSet;

use crate::core::domain::validation::{frame, shell};
use crate::models::geometry::{NodeId, ShellNodes};

pub(in crate::core::domain) fn validate_additions(
    nodes: usize,
    frames: usize,
    shells: usize,
) -> Result<(), &'static str> {
    if nodes == 0 && frames == 0 && shells == 0 {
        return Err("Objects already exist at all destinations.");
    }
    Ok(())
}

pub(in crate::core::domain) fn validate_frame(
    endpoints: [NodeId; 2],
    edges: &mut HashSet<[NodeId; 2]>,
) -> Result<(), &'static str> {
    if endpoints[0] == endpoints[1] {
        return Err("The copy would create a zero-length frame.");
    }
    frame::validate_create(endpoints, |key| !edges.insert(key))
        .map_err(|_| "A frame already connects these nodes.")
}

pub(in crate::core::domain) fn validate_shell(
    corners: ShellNodes,
    faces: &mut HashSet<ShellNodes>,
) -> Result<(), &'static str> {
    shell::validate_create(corners, |key| !faces.insert(key)).map_err(|error| {
        if shell::has_duplicates(corners) {
            "The copy would create a degenerate shell."
        } else {
            error
        }
    })
}
