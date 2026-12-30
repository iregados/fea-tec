use super::CoordSystem;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ShellLoad {
    pub(crate) coord: CoordSystem,
    /// Uniform force per unit shell area, expressed in global X/Y/Z or local 1/2/3 order.
    pub(crate) uniform_kn_m2: [f64; 3],
}

impl ShellLoad {
    pub(crate) fn is_zero(self) -> bool {
        self.uniform_kn_m2 == [0.0; 3]
    }

    pub(crate) fn set(&mut self, index: usize, value: f64) {
        if let Some(component) = self.uniform_kn_m2.get_mut(index) {
            *component = value;
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ShellLoadPatch {
    pub(crate) coord: Option<CoordSystem>,
    pub(crate) values: [Option<f64>; 3],
}
