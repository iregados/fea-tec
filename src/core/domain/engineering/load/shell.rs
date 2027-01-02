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
    normalize(load)
}

/// Keeps a shell load only when at least one component is nonzero.
pub(crate) fn normalize(load: ShellLoad) -> Option<ShellLoad> {
    (load.uniform != [0.0; 3]).then_some(load)
}
