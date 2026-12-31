use super::LoadCoordSystem;

/// Applied force and moment at a node.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct NodeLoad {
    pub(crate) coord: LoadCoordSystem,
    /// Components follow coord in global X/Y/Z or local 1/2/3 order.
    pub(crate) force: [f64; 3],
    pub(crate) moment: [f64; 3],
}

impl NodeLoad {
    /// Returns the component at the given index, defaulting to zero.
    pub(crate) fn get(self, index: usize) -> f64 {
        match index {
            0..=2 => self.force[index],
            3..=5 => self.moment[index - 3],
            _ => 0.0,
        }
    }

    /// Labels node forces and moments by coordinate system.
    pub(crate) fn labels(coord: LoadCoordSystem) -> [&'static str; 6] {
        match coord {
            LoadCoordSystem::Global => ["Fx", "Fy", "Fz", "Mx", "My", "Mz"],
            LoadCoordSystem::Local => ["F1", "F2", "F3", "M1", "M2", "M3"],
        }
    }
}

/// Partial changes to a node load.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct NodeLoadPatch {
    pub(crate) coord: Option<LoadCoordSystem>,
    pub(crate) values: [Option<f64>; 6],
}
