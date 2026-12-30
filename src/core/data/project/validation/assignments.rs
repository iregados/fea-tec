use std::collections::{BTreeMap, HashSet};

use crate::core::data::project::{FramePropertyJson, RestraintJson, ShellPropertyJson};
use crate::models::{
    frame_property::FrameProperty,
    frame_section::FrameSectionId,
    material::MaterialId,
    restraint::{Restraint, RestraintMap},
    shell_property::ShellProperty,
    shell_section::ShellSectionId,
};

pub(super) fn restraints(
    raw: BTreeMap<usize, RestraintJson>,
    node_count: usize,
) -> Result<RestraintMap, String> {
    for &i in raw.keys() {
        if i >= node_count {
            return Err(format!("Restraint references missing node {i}."));
        }
    }
    let restraints = raw.into_iter().map(|(i, r)| (i, Restraint {
        u1: r.u1, u2: r.u2, u3: r.u3, r1: r.r1, r2: r.r2, r3: r.r3,
    })).filter(|(_, r)| !r.is_free()).collect();
    Ok(restraints)
}

pub(super) fn frame_properties(
    raw: BTreeMap<usize, FramePropertyJson>,
    frame_count: usize,
    material_ids: &HashSet<u64>,
    section_ids: &HashSet<u64>,
) -> Result<BTreeMap<usize, FrameProperty>, String> {
    for (&i, prop) in &raw {
        if i >= frame_count {
            return Err(format!("Property assignment references missing frame {i}."));
        }
        if let Some(id) = prop.material && !material_ids.contains(&id) {
            return Err(format!("Frame {i} references missing material {id}."));
        }
        if let Some(id) = prop.section && !section_ids.contains(&id) {
            return Err(format!("Frame {i} references missing section {id}."));
        }
    }
    let properties = raw.into_iter()
        .filter(|(_, p)| p.material.is_some() || p.section.is_some())
        .map(|(i, p)| (i, FrameProperty {
            material: p.material.map(MaterialId), section: p.section.map(FrameSectionId),
        })).collect();
    Ok(properties)
}

pub(super) fn shell_properties(
    raw: BTreeMap<usize, ShellPropertyJson>,
    shell_count: usize,
    material_ids: &HashSet<u64>,
    section_ids: &HashSet<u64>,
) -> Result<BTreeMap<usize, ShellProperty>, String> {
    for (&i, prop) in &raw {
        if i >= shell_count {
            return Err(format!("Shell property assignment references missing shell {i}."));
        }
        if let Some(id) = prop.material && !material_ids.contains(&id) {
            return Err(format!("Shell {i} references missing material {id}."));
        }
        if let Some(id) = prop.section && !section_ids.contains(&id) {
            return Err(format!("Shell {i} references missing section {id}."));
        }
    }
    let properties = raw.into_iter()
        .filter(|(_, p)| p.material.is_some() || p.section.is_some())
        .map(|(i, p)| (i, ShellProperty {
            material: p.material.map(MaterialId), section: p.section.map(ShellSectionId),
        })).collect();
    Ok(properties)
}
