#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ShellForceComponent {
    F11,
    F22,
    F12,
    #[default]
    M11,
    M22,
    M12,
    V13,
    V23,
}

impl ShellForceComponent {
    /// Column index in `[F11, F22, F12, M11, M22, M12, V13, V23]`.
    pub(crate) const fn index(self) -> usize {
        match self {
            Self::F11 => 0,
            Self::F22 => 1,
            Self::F12 => 2,
            Self::M11 => 3,
            Self::M22 => 4,
            Self::M12 => 5,
            Self::V13 => 6,
            Self::V23 => 7,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::F11 | Self::F22 | Self::F12 => "Membrane force",
            Self::M11 | Self::M22 => "Bending moment",
            Self::M12 => "Twisting moment",
            Self::V13 | Self::V23 => "Transverse shear",
        }
    }

    pub(crate) fn unit(self) -> &'static str {
        match self {
            Self::F11 | Self::F22 | Self::F12 | Self::V13 | Self::V23 => "kN/m",
            Self::M11 | Self::M22 | Self::M12 => "kN·m/m",
        }
    }
}

impl std::fmt::Display for ShellForceComponent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::F11 => "F11",
            Self::F22 => "F22",
            Self::F12 => "F12",
            Self::M11 => "M11",
            Self::M22 => "M22",
            Self::M12 => "M12",
            Self::V13 => "V13",
            Self::V23 => "V23",
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ShellForceCorner {
    /// Global position on the undeformed shell, in metres.
    pub(crate) position: [f64; 3],
    pub(crate) value: f64,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum ShellForceCorners {
    Triangle([ShellForceCorner; 3]),
    Quad([ShellForceCorner; 4]),
}

impl ShellForceCorners {
    pub(crate) fn as_slice(&self) -> &[ShellForceCorner] {
        match self {
            Self::Triangle(corners) => corners,
            Self::Quad(corners) => corners,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ShellContour {
    pub(crate) corners: ShellForceCorners,
    pub(crate) min: f64,
    pub(crate) max: f64,
}

/// One signed shell resultant component for one case, independent of model nodes.
#[derive(Debug)]
pub(crate) struct ShellForceView {
    pub(crate) shells: Vec<ShellContour>,
    pub(crate) min: f64,
    pub(crate) max: f64,
    pub(crate) caption: String,
    pub(crate) component: ShellForceComponent,
}

impl ShellForceView {
    pub(crate) fn scale_range(&self) -> (f64, f64) {
        if (self.max - self.min).abs() <= f64::EPSILON {
            (self.min - 0.5, self.min + 0.5)
        } else {
            (self.min, self.max)
        }
    }
}
