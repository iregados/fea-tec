use crate::models::load::{FrameLoad, FrameLoadPatch};

/// Updates the specified frame load fields.
pub(crate) fn apply_patch(mut load: FrameLoad, patch: FrameLoadPatch) -> Option<FrameLoad> {
    if let Some(coord) = patch.coord {
        load.coord = coord;
    }
    let components = load.uniform.iter_mut();
    for (component, value) in components.zip(patch.values) {
        if let Some(value) = value {
            *component = value;
        }
    }
    normalize(load)
}

/// Keeps a frame load only when at least one component is nonzero.
pub(crate) fn normalize(load: FrameLoad) -> Option<FrameLoad> {
    (load.uniform != [0.0; 3]).then_some(load)
}
