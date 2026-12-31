use std::fmt;

/// Number of intervals between sampled frame stations.
pub(crate) const INTERVALS: usize = 10;

/// Local force or moment shown in the frame diagram.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum FrameForceComponent {
    P,
    V2,
    V3,
    T,
    #[default]
    M2,
    M3,
}

impl fmt::Display for FrameForceComponent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::P => "P",
            Self::V2 => "V2",
            Self::V3 => "V3",
            Self::T => "T",
            Self::M2 => "M2",
            Self::M3 => "M3",
        })
    }
}

/// One signed result component for one case, independent of model nodes.
#[derive(Debug)]
pub(crate) struct FrameForceView {
    pub(crate) frames: Vec<FrameDiagram>,
    /// Metres of diagram offset per result unit (e.g. m / (kN·m)).
    pub(crate) scale: f64,
    pub(crate) caption: String,
    pub(crate) component: FrameForceComponent,
}

/// Diagram samples and orientation for one frame.
#[derive(Debug)]
pub(crate) struct FrameDiagram {
    pub(crate) length_m: f64,
    /// Global unit vector perpendicular to the frame for positive values.
    pub(crate) direction: [f64; 3],
    /// In frame order, including ends. Repeat a position to show a jump.
    pub(crate) samples: Vec<FrameForceSample>,
    pub(crate) min: FrameForceExtremum,
    pub(crate) max: FrameForceExtremum,
}

/// Location and value of a frame force extremum.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FrameForceExtremum {
    /// Distance along the frame from its first node.
    pub(crate) distance_m: f64,
    pub(crate) value: f64,
}

/// One station in a frame force diagram.
#[derive(Debug)]
pub(crate) struct FrameForceSample {
    /// Global position on the undeformed frame, in metres.
    pub(crate) position: [f64; 3],
    pub(crate) value: f64,
}
