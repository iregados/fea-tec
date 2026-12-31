/// Restrained translations and rotations at a node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Restraint {
    pub(crate) u1: bool,
    pub(crate) u2: bool,
    pub(crate) u3: bool,
    pub(crate) r1: bool,
    pub(crate) r2: bool,
    pub(crate) r3: bool,
}

impl Restraint {
    /// Restrains all six degrees of freedom.
    pub(crate) const FIXED: Self = Self {
        u1: true,
        u2: true,
        u3: true,
        r1: true,
        r2: true,
        r3: true,
    };
    /// Restrains translations only.
    pub(crate) const PINNED: Self = Self {
        u1: true,
        u2: true,
        u3: true,
        r1: false,
        r2: false,
        r3: false,
    };
    /// Leaves every degree of freedom free.
    pub(crate) const FREE: Self = Self {
        u1: false,
        u2: false,
        u3: false,
        r1: false,
        r2: false,
        r3: false,
    };

    pub(crate) fn get(self, index: usize) -> bool {
        match index {
            0 => self.u1,
            1 => self.u2,
            2 => self.u3,
            3 => self.r1,
            4 => self.r2,
            5 => self.r3,
            _ => false,
        }
    }
}
