use crate::models::load::{ShellLoad, ShellLoadPatch};

/// Updates the specified shell load fields.
pub(crate) fn apply_patch(mut load: ShellLoad, patch: ShellLoadPatch) -> Option<ShellLoad> {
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
