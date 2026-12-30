mod assignments;
mod definitions;
mod geometry;
mod loads;

use super::ProjectJson;
use crate::models::ProjectSnapshot;

pub(super) fn build_snapshot(raw: ProjectJson) -> Result<ProjectSnapshot, String> {
    let nodes = geometry::nodes(raw.nodes)?;
    let frames = geometry::frames(raw.frames, &nodes)?;
    let (materials, material_ids) = definitions::materials(raw.materials)?;
    let (shell_sections, shell_section_ids) = definitions::shell_sections(raw.shell_sections)?;
    let shell_properties = assignments::shell_properties(
        raw.shell_properties,
        raw.shells.len(),
        &material_ids,
        &shell_section_ids,
    )?;
    let shells = geometry::shells(
        raw.shells,
        &shell_properties,
        &nodes,
        &materials,
        &shell_sections,
    )?;
    let (frame_sections, frame_section_ids) = definitions::frame_sections(raw.frame_sections)?;
    let restraints = assignments::restraints(raw.restraints, nodes.len())?;
    let frame_properties = assignments::frame_properties(
        raw.frame_properties,
        frames.len(),
        &material_ids,
        &frame_section_ids,
    )?;
    let loads = loads::validate(raw.load_cases, nodes.len(), frames.len(), shells.len())?;

    Ok(ProjectSnapshot {
        nodes,
        frames,
        shells,
        shell_sections,
        materials,
        frame_sections,
        restraints,
        frame_properties,
        shell_properties,
        loads,
    })
}
