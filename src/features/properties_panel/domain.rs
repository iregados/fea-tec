pub(super) mod frame;
pub(super) mod node;
pub(super) mod shell;

use std::fmt;

use crate::models::load::LoadCoordSystem;
pub(super) use crate::models::properties::{LoadSummary, SelectionValue};

/// Classifies a property as shared, mixed or unset.
fn common_property<Id: Copy, T: PartialEq>(
    ids: &[Id],
    get: impl Fn(Id) -> Option<T>,
) -> SelectionValue<T> {
    let Some((&first_id, rest)) = ids.split_first() else {
        return SelectionValue::None;
    };
    let first = get(first_id);
    for &id in rest {
        if get(id) != first {
            return SelectionValue::Mixed;
        }
    }
    match first {
        Some(value) => SelectionValue::Same(value),
        None => SelectionValue::None,
    }
}

/// Compares load fields across the selection.
fn common_load_fields<Id: Copy, const N: usize>(
    ids: &[Id],
    get: impl Fn(Id) -> (LoadCoordSystem, [f64; N]),
) -> LoadSummary<N> {
    let Some((&first_id, rest)) = ids.split_first() else {
        return LoadSummary { coord: Some(LoadCoordSystem::default()), values: [Some(0.0); N] };
    };
    let (first_coord, first_vals) = get(first_id);
    let coord = rest.iter().all(|&id| get(id).0 == first_coord).then_some(first_coord);
    let mut values = [None; N];
    for (i, slot) in values.iter_mut().enumerate() {
        let v = first_vals[i];
        if rest.iter().all(|&id| get(id).1[i] == v) {
            *slot = Some(v);
        }
    }
    LoadSummary { coord, values }
}

pub(super) fn format_field_value(value: f64) -> String {
    if value == 0.0 {
        String::new()
    } else {
        value.to_string()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum PropertySection {
    #[default]
    Geometry,
    Restraint,
    NodeLoad,
    NodeLocalAxes,
    FrameAssignment,
    FrameLoad,
    ShellLoad,
    FrameLocalAxes,
    ShellAssignment,
    ShellLocalAxes,
}

impl PropertySection {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Geometry => "Node geometry",
            Self::Restraint => "Nodal restraint",
            Self::NodeLoad => "Node load",
            Self::NodeLocalAxes => "Node local axes",
            Self::FrameAssignment => "Frame assignment",
            Self::FrameLoad => "Frame load",
            Self::ShellLoad => "Shell load",
            Self::FrameLocalAxes => "Frame local axes",
            Self::ShellLocalAxes => "Shell local axes",
            Self::ShellAssignment => "Shell assignment",
        }
    }

    pub(super) fn available(has_nodes: bool, has_frames: bool, has_shells: bool) -> Vec<Self> {
        let mut sections = Vec::new();
        if has_nodes {
            sections.extend([
                Self::Geometry,
                Self::Restraint,
                Self::NodeLoad,
                Self::NodeLocalAxes,
            ]);
        }
        if has_frames {
            sections.extend([
                Self::FrameAssignment,
                Self::FrameLoad,
                Self::FrameLocalAxes,
            ]);
        }
        if has_shells {
            sections.extend([Self::ShellAssignment, Self::ShellLoad, Self::ShellLocalAxes]);
        }
        sections
    }
}

impl fmt::Display for PropertySection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}
