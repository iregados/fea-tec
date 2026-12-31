use super::LoadCoordSystem;

/// Uniform force per unit shell area.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ShellLoad {
    pub(crate) coord: LoadCoordSystem,
    /// Uniform force per unit shell area, expressed in global X/Y/Z or local 1/2/3 order.
    pub(crate) uniform: [f64; 3],
}

impl ShellLoad {
    /// Labels shell loads by coordinate system.
    pub(crate) fn labels(coord: LoadCoordSystem) -> [&'static str; 3] {
        match coord {
            LoadCoordSystem::Global => ["Px", "Py", "Pz"],
            LoadCoordSystem::Local => ["P1", "P2", "P3"],
        }
    }
}

/// Partial changes to a shell load.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ShellLoadPatch {
    pub(crate) coord: Option<LoadCoordSystem>,
    pub(crate) values: [Option<f64>; 3],
}
