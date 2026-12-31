use std::fmt;

pub(super) const GENERAL: usize = 0;
pub(super) const NODES: usize = 1;
pub(super) const FRAMES: usize = 2;
pub(super) const SHELLS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Popover {
    Display,
    Loads,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct NamedOption<Id> {
    pub(super) id: Id,
    pub(super) name: String,
}

impl<Id> fmt::Display for NamedOption<Id> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}
