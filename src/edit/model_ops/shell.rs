use std::sync::Arc;

use crate::core::domain::{assignments, form_validate};
use crate::edit::{History, Target, history::Entry};
use crate::models::definitions::material::MaterialId;
use crate::models::definitions::shell_section::ShellSectionId;
use crate::models::geometry::ShellNodes;

pub(crate) use form_validate::shell::next_face as next_shell_face;

/// Validate and insert a shell as one undoable edit.
pub(crate) fn create_shell(
    model: &mut Target<'_>,
    history: &mut History,
    face: ShellNodes,
    (material, section): (Option<MaterialId>, Option<ShellSectionId>),
) -> Result<(), &'static str> {
    let shell = form_validate::shell::validate_create(face, &model.geometry.nodes, &model.geometry.shells)?;
    let id = Arc::make_mut(&mut model.geometry.shells).insert(shell.clone());

    let assignment = assignments::property(material, section);
    Arc::make_mut(&mut model.assignments.shell_assignments).set(id, assignment.clone());
    history.record(Entry::from_pair(
        (id, None, None),
        (id, Some(shell), assignment),
        |model, (id, shell, assignment)| {
            Arc::make_mut(&mut model.geometry.shells).set(*id, shell.clone());
            Arc::make_mut(&mut model.assignments.shell_assignments).set(*id, assignment.clone());
        },
    ));
    Ok(())
}
