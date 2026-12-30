pub(crate) const INTERVALS: usize = 10;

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

impl FrameForceComponent {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::P => "Axial force",
            Self::V2 | Self::V3 => "Shear force",
            Self::T => "Torsional moment",
            Self::M2 | Self::M3 => "Bending moment",
        }
    }

    pub(crate) fn unit(self) -> &'static str {
        match self {
            Self::P | Self::V2 | Self::V3 => "kN",
            Self::T | Self::M2 | Self::M3 => "kN·m",
        }
    }
}

impl std::fmt::Display for FrameForceComponent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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

#[derive(Clone, Copy, Debug)]
pub(crate) struct FrameForceExtremum {
    /// Distance along the frame from its first node.
    pub(crate) distance_m: f64,
    pub(crate) value: f64,
}

#[derive(Debug)]
pub(crate) struct FrameForceSample {
    /// Global position on the undeformed frame, in metres.
    pub(crate) position: [f64; 3],
    pub(crate) value: f64,
}
