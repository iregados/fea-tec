use std::fmt;

use crate::app::state::LoadCaseId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DisplaySection {
    General,
    Nodes,
    Frames,
    Shells,
}

impl DisplaySection {
    /// Return the array index for this display section.
    pub(super) const fn index(self) -> usize {
        match self {
            Self::General => 0,
            Self::Nodes => 1,
            Self::Frames => 2,
            Self::Shells => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Popover {
    Display,
    Loads,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LoadCaseOption {
    pub(super) id: LoadCaseId,
    pub(super) name: String,
}

impl fmt::Display for LoadCaseOption {
    /// Format the load case name for dropdown display.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}
