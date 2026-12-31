use super::LoadCoordSystem;

/// Uniform force per unit frame length.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FrameLoad {
    pub(crate) coord: LoadCoordSystem,
    /// Components follow coord in global X/Y/Z or local 1/2/3 order.
    pub(crate) uniform: [f64; 3],
}

impl FrameLoad {
    /// Returns the component at the given index, defaulting to zero.
    pub(crate) fn get(self, index: usize) -> f64 {
        self.uniform.get(index).copied().unwrap_or_default()
    }

    /// Labels frame loads by coordinate system.
    pub(crate) fn labels(coord: LoadCoordSystem) -> [&'static str; 3] {
        match coord {
            LoadCoordSystem::Global => ["Wx", "Wy", "Wz"],
            LoadCoordSystem::Local => ["W1", "W2", "W3"],
        }
    }
}

/// Partial changes to a frame load.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FrameLoadPatch {
    pub(crate) coord: Option<LoadCoordSystem>,
    pub(crate) values: [Option<f64>; 3],
}
