use super::load::CoordSystem;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoadKind {
    Node,
    Frame,
    Shell,
}

impl std::fmt::Display for LoadKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Node => "Node",
            Self::Frame => "Frame",
            Self::Shell => "Shell",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoadAxis {
    GlobalX,
    GlobalY,
    GlobalZ,
    Local1,
    Local2,
    Local3,
}

impl LoadAxis {
    pub(crate) const ALL: [Self; 6] = [
        Self::GlobalX,
        Self::GlobalY,
        Self::GlobalZ,
        Self::Local1,
        Self::Local2,
        Self::Local3,
    ];

    pub(crate) fn matches(self, coord: CoordSystem, axis: usize) -> bool {
        matches!(
            (self, coord, axis),
            (Self::GlobalX, CoordSystem::Global, 0)
                | (Self::GlobalY, CoordSystem::Global, 1)
                | (Self::GlobalZ, CoordSystem::Global, 2)
                | (Self::Local1, CoordSystem::Local, 0)
                | (Self::Local2, CoordSystem::Local, 1)
                | (Self::Local3, CoordSystem::Local, 2)
        )
    }
}

impl std::fmt::Display for LoadAxis {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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

impl Visibility {
    pub(crate) fn shows_load_axis(self, coord: CoordSystem, axis: usize) -> bool {
        self.load_axis.is_some_and(|a| a.matches(coord, axis))
    }
}

impl Default for Visibility {
    fn default() -> Self {
        Self {
            grid: true,
            axes: true,
            nodes: true,
            node_labels: false,
            node_local_axes: false,
            restraints: true,
            frames: true,
            extruded: false,
            frame_labels: false,
            frame_local_axes: false,
            shells: true,
            shell_labels: false,
            shell_local_axes: false,
            shell_materials: false,
            shell_sections: false,
            frame_materials: false,
            frame_sections: false,
            loads: false,
            load_kind: LoadKind::Node,
            load_axis: None,
            values: false,
        }
    }
}
