#[derive(Clone, Copy)]
pub(crate) enum Action {
    Drag,
    Minimize,
    ToggleMaximize,
    Close,
}
