use std::fmt;

/// Object category whose loads are displayed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoadKind {
    Node,
    Frame,
    Shell,
}

impl fmt::Display for LoadKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Node => "Node",
            Self::Frame => "Frame",
            Self::Shell => "Shell",
        })
    }
}

/// Global or local component to display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoadAxis {
    GlobalX,
    GlobalY,
    GlobalZ,
    Local1,
    Local2,
    Local3,
}

impl fmt::Display for LoadAxis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::GlobalX => "X",
            Self::GlobalY => "Y",
            Self::GlobalZ => "Z",
            Self::Local1 => "1",
            Self::Local2 => "2",
            Self::Local3 => "3",
        })
    }
}

/// Viewport display settings for geometry and loads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Visibility {
    pub grid: bool,
    pub axes: bool,
    pub nodes: bool,
    pub node_labels: bool,
    pub node_local_axes: bool,
    pub restraints: bool,
    pub frames: bool,
    pub extruded: bool,
    pub frame_labels: bool,
    pub frame_local_axes: bool,
    pub shells: bool,
    pub shell_labels: bool,
    pub shell_local_axes: bool,
    pub shell_materials: bool,
    pub shell_sections: bool,
    pub frame_materials: bool,
    pub frame_sections: bool,
    pub loads: bool,
    pub load_kind: LoadKind,
    pub load_axis: Option<LoadAxis>,
    pub values: bool,
}
