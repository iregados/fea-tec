use super::CoordSystem;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FrameLoad {
    pub(crate) coord: CoordSystem,
    /// Components follow coord in global X/Y/Z or local 1/2/3 order.
    pub(crate) uniform_kn_m: [f64; 3],
}

impl FrameLoad {
    pub(crate) fn is_zero(self) -> bool {
        self.uniform_kn_m == [0.0; 3]
    }

    pub(crate) fn get(self, index: usize) -> f64 {
        self.uniform_kn_m.get(index).copied().unwrap_or_default()
    }

    pub(crate) fn set(&mut self, index: usize, value: f64) {
        if let Some(component) = self.uniform_kn_m.get_mut(index) {
            *component = value;
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FrameLoadPatch {
    pub(crate) coord: Option<CoordSystem>,
    pub(crate) values: [Option<f64>; 3],
}
