/// Window-level layout and modal state for the current view.
#[derive(Debug, Clone, Copy)]
pub(crate) struct WindowState {
    pub(crate) height: f32,
    pub(crate) tree_open: bool,
    pub(crate) tree_width: f32,
    pub(crate) properties_width: f32,
    pub(crate) modal_open: bool,
}
