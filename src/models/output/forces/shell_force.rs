use std::fmt;

/// Shell resultant selected for the contour plot.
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

impl fmt::Display for ShellForceComponent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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

/// Resultant value at an undeformed shell corner.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShellForceCorner {
    /// Global position on the undeformed shell, in metres.
    pub(crate) position: [f64; 3],
    pub(crate) value: f64,
}

/// Ordered contour samples for a triangle or quadrilateral.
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

/// Corner results and extrema for a single shell.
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
