use std::collections::BTreeMap;
use std::fmt;

use crate::models::frame_property::FrameProperty;
use crate::models::geometry::Node;
use crate::models::load::{
    CoordSystem, FrameLoadPatch, LoadCase, NodalLoadPatch, ShellLoadPatch,
};
use crate::models::material::MaterialId;
use crate::models::restraint::Restraint;
use crate::models::frame_section::FrameSectionId;
use crate::models::shell_property::ShellProperty;
use crate::models::shell_section::ShellSectionId;

fn coordinate(field: &str) -> Result<f64, &'static str> {
    match field.trim() {
        "" => Ok(0.0),
        value => value.parse().map_err(|_| "Enter numeric coordinates."),
    }
}

pub(super) fn coordinates(fields: &[String; 3]) -> Result<[f64; 3], &'static str> {
    let mut point = [0.0; 3];
    for (value, field) in point.iter_mut().zip(fields) {
        *value = coordinate(field)?;
    }
    Ok(point)
}

pub(super) fn coordinate_patch(fields: &[Option<String>; 3]) -> Result<[Option<f64>; 3], &'static str> {
    let mut patch = [None; 3];
    for (value, field) in patch.iter_mut().zip(fields) {
        *value = field.as_deref().map(coordinate).transpose()?;
    }
    Ok(patch)
}

pub(super) fn common_coordinates(ids: &[usize], nodes: &[Node]) -> [Option<f64>; 3] {
    std::array::from_fn(|axis| {
        let (&first, rest) = ids.split_first()?;
        let value = nodes[first].position[axis];
        rest.iter().all(|&id| nodes[id].position[axis] == value).then_some(value)
    })
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum SelectionValue<T> {
    None,
    Same(T),
    Mixed,
}

pub(super) fn common_property<T: PartialEq>(
    ids: &[usize],
    get: impl Fn(usize) -> Option<T>,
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

pub(super) fn common_frame_material(
    frames: &[usize],
    props: &BTreeMap<usize, FrameProperty>,
) -> SelectionValue<MaterialId> {
    common_property(frames, |id| props.get(&id)?.material)
}

pub(super) fn common_frame_section(
    frames: &[usize],
    props: &BTreeMap<usize, FrameProperty>,
) -> SelectionValue<FrameSectionId> {
    common_property(frames, |id| props.get(&id)?.section)
}

pub(super) fn common_shell_material(
    shells: &[usize],
    props: &BTreeMap<usize, ShellProperty>,
) -> SelectionValue<MaterialId> {
    common_property(shells, |id| props.get(&id)?.material)
}

pub(super) fn common_shell_section(
    shells: &[usize],
    props: &BTreeMap<usize, ShellProperty>,
) -> SelectionValue<ShellSectionId> {
    common_property(shells, |id| props.get(&id)?.section)
}

pub(super) fn common_restraint_dofs(
    nodes: &[usize],
    restraints: &BTreeMap<usize, Restraint>,
) -> [Option<bool>; 6] {
    let Some((&first_id, rest)) = nodes.split_first() else {
        return [Some(false); 6];
    };
    let first = restraints.get(&first_id).copied().unwrap_or(Restraint::FREE);
    let mut dofs = [const { None }; 6];
    for (i, slot) in dofs.iter_mut().enumerate() {
        let value = first.get(i);
        if rest
            .iter()
            .all(|id| restraints.get(id).copied().unwrap_or(Restraint::FREE).get(i) == value)
        {
            *slot = Some(value);
        }
    }
    dofs
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct LoadSummary<const N: usize> {
    pub(super) coord: Option<CoordSystem>,
    pub(super) values: [Option<f64>; N],
}

fn common_load_fields<const N: usize>(
    ids: &[usize],
    get: impl Fn(usize) -> (CoordSystem, [f64; N]),
) -> LoadSummary<N> {
    let Some((&first_id, rest)) = ids.split_first() else {
        return LoadSummary { coord: Some(CoordSystem::default()), values: [Some(0.0); N] };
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

pub(super) fn common_nodal_load_fields(
    nodes: &[usize],
    case: Option<&LoadCase>,
) -> LoadSummary<6> {
    common_load_fields(nodes, |id| {
        let l = case.and_then(|c| c.nodal_loads.get(&id)).copied().unwrap_or_default();
        (l.coord, std::array::from_fn(|i| l.get(i)))
    })
}

pub(super) fn common_frame_load_fields(
    frames: &[usize],
    case: Option<&LoadCase>,
) -> LoadSummary<3> {
    common_load_fields(frames, |id| {
        let l = case.and_then(|c| c.frame_loads.get(&id)).copied().unwrap_or_default();
        (l.coord, std::array::from_fn(|i| l.get(i)))
    })
}

pub(super) fn common_shell_load_fields(
    shells: &[usize],
    case: Option<&LoadCase>,
) -> LoadSummary<3> {
    common_load_fields(shells, |id| {
        let l = case.and_then(|c| c.shell_loads.get(&id)).copied().unwrap_or_default();
        (l.coord, l.uniform_kn_m2)
    })
}

pub(super) fn format_field_value(value: f64) -> String {
    if value == 0.0 {
        String::new()
    } else {
        value.to_string()
    }
}

fn parse_field(field: &str) -> Result<f64, &'static str> {
    let trimmed = field.trim();
    if trimmed.is_empty() {
        return Ok(0.0);
    }
    let value: f64 = trimmed.parse().map_err(|_| "Enter finite numeric loads.")?;
    if !value.is_finite() {
        return Err("Enter finite numeric loads.");
    }
    Ok(value)
}

fn parse_load_values<const N: usize>(
    edits: &[Option<String>; N],
) -> Result<[Option<f64>; N], &'static str> {
    let mut values = [None; N];
    for (slot, edit) in values.iter_mut().zip(edits) {
        if let Some(text) = edit {
            *slot = Some(parse_field(text)?);
        }
    }
    Ok(values)
}

pub(super) fn parse_nodal_load_patch(
    coord: Option<CoordSystem>,
    edits: &[Option<String>; 6],
) -> Result<NodalLoadPatch, &'static str> {
    Ok(NodalLoadPatch { coord, values: parse_load_values(edits)? })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum PropertySection {
    #[default]
    Geometry,
    Restraint,
    NodalLoad,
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
            Self::NodalLoad => "Nodal load",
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
                Self::NodalLoad,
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

pub(super) fn parse_frame_load_patch(
    coord: Option<CoordSystem>,
    edits: &[Option<String>; 3],
) -> Result<FrameLoadPatch, &'static str> {
    Ok(FrameLoadPatch { coord, values: parse_load_values(edits)? })
}

pub(super) fn parse_shell_load_patch(
    coord: Option<CoordSystem>,
    edits: &[Option<String>; 3],
) -> Result<ShellLoadPatch, &'static str> {
    Ok(ShellLoadPatch { coord, values: parse_load_values(edits)? })
}
