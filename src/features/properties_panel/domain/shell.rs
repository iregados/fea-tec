use crate::models::assignments::ShellAssignment;
use crate::models::definitions::material::MaterialId;
use crate::models::definitions::shell_section::{ShellSectionId, ShellSectionLibrary};
use crate::models::geometry::{Shell, ShellId};
use crate::models::load::LoadCase;
use crate::models::utils::EntityStore;

use super::{LoadSummary, SelectionValue};

/// Finds the material shared by selected shells.
pub(in crate::features::properties_panel) fn material(
    shells: &[ShellId],
    props: &EntityStore<ShellId, ShellAssignment>,
) -> SelectionValue<MaterialId> {
    super::common_property(shells, |id| props.get(id)?.material)
}

/// Finds the section shared by selected shells.
pub(in crate::features::properties_panel) fn section(
    shells: &[ShellId],
    props: &EntityStore<ShellId, ShellAssignment>,
) -> SelectionValue<ShellSectionId> {
    super::common_property(shells, |id| props.get(id)?.section)
}

/// Finds the thickness shared by selected shells.
pub(in crate::features::properties_panel) fn thickness(
    ids: &[ShellId],
    properties: &EntityStore<ShellId, ShellAssignment>,
    sections: &ShellSectionLibrary,
) -> SelectionValue<f64> {
    super::common_property(ids, |id| {
        let section = properties.get(id)?.section?;
        Some(sections.get(section)?.thickness)
    })
}

/// Finds matching load fields on selected shells.
pub(in crate::features::properties_panel) fn load_fields(
    shells: &[ShellId],
    case: Option<&LoadCase>,
) -> LoadSummary<3> {
    super::common_load_fields(shells, |id| {
        let l = case.and_then(|c| c.shell_loads.get(id)).copied().unwrap_or_default();
        (l.coord, l.uniform)
    })
}

/// Finds the rotation angle shared by selected shells.
pub(in crate::features::properties_panel) fn angle(
    ids: &[ShellId],
    shells: &EntityStore<ShellId, Shell>,
) -> Option<f64> {
    let (&first, rest) = ids.split_first()?;
    let angle = shells.get(first)?.angle_deg;
    rest.iter().all(|&id| shells.get(id).is_some_and(|s| s.angle_deg == angle)).then_some(angle)
}
