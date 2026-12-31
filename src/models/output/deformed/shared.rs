use super::frame_deformed::DeformedFrame;
use super::shell_deformed::DeformedShell;

/// One displacement field, indexed in the original snapshot's frame and shell order.
#[derive(Debug)]
pub(crate) struct DeformedShape {
    pub(crate) frames: Vec<DeformedFrame>,
    pub(crate) shells: Vec<DeformedShell>,
}

/// Display parameters and data for a deformed shape.
#[derive(Debug)]
pub(crate) struct DeformedView {
    pub(crate) shape: DeformedShape,
    /// Global translations (m) and rotations (rad) in snapshot node order.
    pub(crate) displacements: Vec<[f64; 6]>,
    pub(crate) scale: f64,
    pub(crate) caption: String,
}
