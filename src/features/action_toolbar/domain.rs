#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tool {
    Node,
    Frame,
    Shell,
    Copy,
    Move,
    Divide,
}
