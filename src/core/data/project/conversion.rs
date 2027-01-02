mod assignments;
mod definitions;
mod geometry;
mod loads;

use super::schema::ProjectJson;
use crate::models::ProjectSnapshot;

pub(super) fn build_snapshot(raw: ProjectJson) -> Result<ProjectSnapshot, String> {
    let nodes = geometry::nodes(raw.nodes)?;
    let frames = geometry::frames(raw.frames, &nodes)?;
    let shells = geometry::shells(raw.shells, &nodes)?;
    let materials = definitions::materials(raw.materials)?;
    let shell_sections = definitions::shell_sections(raw.shell_sections)?;
    let shell_properties = assignments::shell_properties(
        raw.shell_properties,
        &shells,
        &materials,
        &shell_sections,
    )?;
    let frame_sections = definitions::frame_sections(raw.frame_sections)?;
    let restraints = assignments::restraints(raw.restraints, &nodes)?;
    let frame_properties = assignments::frame_properties(
        raw.frame_properties,
        &frames,
        &materials,
        &frame_sections,
    )?;
    let loads = loads::load_cases(raw.load_cases, &nodes, &frames, &shells)?;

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
