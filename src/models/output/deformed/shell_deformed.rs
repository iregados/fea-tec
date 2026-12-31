/// Original position and solved motion at one shell corner.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DeformedCorner {
    /// Undeformed global node position in metres.
    pub(crate) position: [f64; 3],
    /// Global translations (m) and rotations (rad).
    pub(crate) displacement: [f64; 6],
}

/// Ordered corners of a deformed triangle or quadrilateral.
#[derive(Clone, Copy, Debug)]
pub(crate) enum DeformedShellCorners {
    Triangle([DeformedCorner; 3]),
    Quad([DeformedCorner; 4]),
}

/// Corner motions and reference dimensions for one shell.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DeformedShell {
    pub(crate) corners: DeformedShellCorners,
    /// Longest undeformed perimeter edge in metres.
    pub(crate) max_edge_m: f64,
    /// Peak corner translation magnitude |u| in metres.
    pub(crate) peak_displacement_m: f64,
}
