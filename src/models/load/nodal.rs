use super::CoordSystem;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct NodalLoad {
    pub(crate) coord: CoordSystem,
    /// Components follow coord in global X/Y/Z or local 1/2/3 order.
    pub(crate) force_kn: [f64; 3],
    pub(crate) moment_kn_m: [f64; 3],
}

impl NodalLoad {
    pub(crate) fn is_zero(self) -> bool {
        self.force_kn == [0.0; 3] && self.moment_kn_m == [0.0; 3]
    }

    pub(crate) fn get(self, index: usize) -> f64 {
        match index {
            0..=2 => self.force_kn[index],
            3..=5 => self.moment_kn_m[index - 3],
            _ => 0.0,
        }
    }

    pub(crate) fn set(&mut self, index: usize, value: f64) {
        match index {
            0..=2 => self.force_kn[index] = value,
            3..=5 => self.moment_kn_m[index - 3] = value,
            _ => {}
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct NodalLoadPatch {
    pub(crate) coord: Option<CoordSystem>,
    pub(crate) values: [Option<f64>; 6],
}
