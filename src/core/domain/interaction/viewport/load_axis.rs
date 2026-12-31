use crate::models::load::{LoadCoordSystem, ShellLoad};
use crate::models::viewport::LoadAxis;

/// Checks whether a load component matches the selected axis.
fn matches_load_axis(selected: LoadAxis, coord: LoadCoordSystem, axis: usize) -> bool {
    matches!(
        (selected, coord, axis),
        (LoadAxis::GlobalX, LoadCoordSystem::Global, 0)
            | (LoadAxis::GlobalY, LoadCoordSystem::Global, 1)
            | (LoadAxis::GlobalZ, LoadCoordSystem::Global, 2)
            | (LoadAxis::Local1, LoadCoordSystem::Local, 0)
            | (LoadAxis::Local2, LoadCoordSystem::Local, 1)
            | (LoadAxis::Local3, LoadCoordSystem::Local, 2)
    )
}

/// Checks only the direction filter, independent of overlay visibility.
pub(crate) fn is_load_axis_selected(
    selected: Option<LoadAxis>,
    coord: LoadCoordSystem,
    axis: usize,
) -> bool {
    selected.is_some_and(|a| matches_load_axis(a, coord, axis))
}

/// Finds the nonzero shell load on the selected axis.
pub(crate) fn selected_shell_load_component(
    load: &ShellLoad,
    axis: Option<LoadAxis>,
) -> Option<(usize, f64)> {
    let axis = axis?;
    load.uniform
        .into_iter()
        .enumerate()
        .find(|&(i, value)| value != 0.0 && matches_load_axis(axis, load.coord, i))
}
