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
    (load.uniform != [0.0; 3]).then_some(load)
}
