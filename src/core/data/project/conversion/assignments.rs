use crate::core::domain::assignments::{is_empty, restraint};
use crate::core::domain::file::validate;
use std::collections::BTreeMap;

use super::super::schema::{FramePropertyJson, RestraintJson, ShellPropertyJson};
use crate::models::{
    FrameId, NodeId, ShellId,
    assignments::{FrameAssignment, Restraint, ShellAssignment},
    definitions::frame_section::{FrameSection, FrameSectionId},
    geometry::{Frame, Node, Shell},
    definitions::material::{Material, MaterialId},

    definitions::shell_section::{ShellSectionId, ShellSectionLibrary},
    utils::EntityStore,
};

pub(super) fn restraints(
    raw: BTreeMap<u64, RestraintJson>,
    nodes: &EntityStore<NodeId, Node>,
) -> Result<EntityStore<NodeId, Restraint>, String> {
    for &id in raw.keys() {
        validate::validate_restraint_node_on_read(NodeId(id), nodes)?;
    }
    let restraints = raw.into_iter().filter_map(|(id, r)| {
        let value = restraint::normalize(Restraint {
            u1: r.u1, u2: r.u2, u3: r.u3, r1: r.r1, r2: r.r2, r3: r.r3,
        })?;
        Some((NodeId(id), value))
    }).collect();
    Ok(restraints)
}

pub(super) fn frame_properties(
    raw: BTreeMap<u64, FramePropertyJson>,
    frames: &EntityStore<FrameId, Frame>,
    materials: &EntityStore<MaterialId, Material>,
    sections: &EntityStore<FrameSectionId, FrameSection>,
) -> Result<EntityStore<FrameId, FrameAssignment>, String> {
    let mut properties = EntityStore::new();
    for (id, prop) in raw {
        let id = FrameId(id);
        let assignment = FrameAssignment {
            material: prop.material.map(MaterialId),
            section: prop.section.map(FrameSectionId),
        };
        validate::validate_frame_references_on_read(id, &assignment, frames, materials, sections)?;
        if !is_empty(&assignment) {
            properties.set(id, Some(assignment));
        }
    }
    Ok(properties)
}

pub(super) fn shell_properties(
    raw: BTreeMap<u64, ShellPropertyJson>,
    shells: &EntityStore<ShellId, Shell>,
    materials: &EntityStore<MaterialId, Material>,
    sections: &ShellSectionLibrary,
) -> Result<EntityStore<ShellId, ShellAssignment>, String> {
    let mut properties = EntityStore::new();
    for (id, prop) in raw {
        let id = ShellId(id);
        let assignment = ShellAssignment {
            material: prop.material.map(MaterialId),
            section: prop.section.map(ShellSectionId),
        };
        validate::validate_shell_references_on_read(id, &assignment, shells, materials, sections)?;
        if !is_empty(&assignment) {
            properties.set(id, Some(assignment));
        }
    }
    Ok(properties)
}
