use crate::models::load::{NodeLoad, NodeLoadPatch};

/// Updates the specified node load fields.
pub(crate) fn apply_patch(mut load: NodeLoad, patch: NodeLoadPatch) -> Option<NodeLoad> {
    if let Some(coord) = patch.coord {
        load.coord = coord;
    }
    let components = load.force.iter_mut().chain(&mut load.moment);
    for (component, value) in components.zip(patch.values) {
        if let Some(value) = value {
            *component = value;
        }
    }
    normalize(load)
}

/// Keeps a node load only when at least one component is nonzero.
pub(crate) fn normalize(load: NodeLoad) -> Option<NodeLoad> {
    (load.force != [0.0; 3] || load.moment != [0.0; 3]).then_some(load)
}
