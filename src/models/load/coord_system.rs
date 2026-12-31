use std::fmt;

/// Reference axes for load components.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum LoadCoordSystem {
    #[default]
    Global,
    Local,
}

impl fmt::Display for LoadCoordSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Global => "Global",
            Self::Local => "Local",
        })
    }
}
