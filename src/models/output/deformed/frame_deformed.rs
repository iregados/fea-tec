/// Number of intervals between displacement samples.
pub(crate) const INTERVALS: usize = 10;

/// Position and magnitude of a displacement extremum.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DeformedExtremum {
    /// Distance along the frame from its first node, in metres.
    pub(crate) distance_m: f64,
    /// Displacement magnitude |u| in metres.
    pub(crate) value_m: f64,
}

/// Undeformed endpoints and cubic displacement controls for a frame.
#[derive(Debug)]
pub(crate) struct DeformedFrame {
    pub(crate) ends: [[f64; 3]; 2],
    /// Cubic Bézier controls for global displacement in metres.
    pub(crate) displacement: [[f64; 3]; 4],
    pub(crate) length_m: f64,
    pub(crate) min: DeformedExtremum,
    pub(crate) max: DeformedExtremum,
}
