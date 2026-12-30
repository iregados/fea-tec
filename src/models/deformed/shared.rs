use super::frame::DeformedFrame;
use super::shell::DeformedShell;

/// One displacement field, indexed in the original snapshot's frame and shell order.
#[derive(Debug)]
pub(crate) struct DeformedShape {
    pub(crate) frames: Vec<DeformedFrame>,
    pub(crate) shells: Vec<DeformedShell>,
}

#[derive(Debug)]
pub(crate) struct DeformedView {
    pub(crate) shape: DeformedShape,
    /// Global translations (m) and rotations (rad) in snapshot node order.
    pub(crate) displacements: Vec<[f64; 6]>,
    pub(crate) scale: f64,
    pub(crate) caption: String,
}
