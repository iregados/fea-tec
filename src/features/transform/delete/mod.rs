use crate::models::selection::SelectionModel;

pub(crate) fn delete_selected(
    selection: &SelectionModel,
    apply: impl FnOnce(&[usize], &[usize], &[usize]),
) {
    // Snapshot the Arc handles so the commit can clear selection without holding read locks.
    let nodes = selection.nodes.get_cloned();
    let frames = selection.frames.get_cloned();
    let shells = selection.shells.get_cloned();
    if !nodes.is_empty() || !frames.is_empty() || !shells.is_empty() {
        apply(&nodes, &frames, &shells);
    }
}
