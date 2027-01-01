/// Logical pixels relative to the viewport center, positive right and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SelectionBox {
    pub(crate) start: [f32; 2],
    pub(crate) end: [f32; 2],
}
