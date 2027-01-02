use std::collections::HashSet;
use std::sync::Arc;

use super::{FrameSectionInput, util::diff_stores};
use crate::core::domain::definitions::{DefinitionIds, frame_section};
use crate::core::domain::form_validate::{
    frame_section::{parse_frame_section, parse_frame_section_name}, validate_name,
};
use crate::core::domain::operation_validate::delete;
use crate::edit::{History, Target, history::Entry};
use crate::eng::section::{Polygon, SectionError};
use crate::models::definitions::frame_section::{
    EvaluatedFrameSection, FrameSection, FrameSectionId, FrameSectionShape,
};
use crate::models::assignments::FrameAssignment;
use crate::models::geometry::FrameId;
use crate::models::utils::EntityStore;

pub(crate) struct SectionDraftIds(DefinitionIds);

impl SectionDraftIds {
    /// Reserve the original section IDs for the lifetime of this edit.
    pub(crate) fn new(items: &[FrameSection]) -> Self {
        Self(DefinitionIds::new(items.iter().map(|section| section.id.0)))
    }

    /// Allocate a section ID and suggest a name from the current drafts.
    pub(crate) fn next_section<'a>(
        &mut self,
        names: impl Iterator<Item = &'a str>,
    ) -> Result<(FrameSectionId, String), &'static str> {
        let id = self.0.allocate().ok_or("No section IDs are available.")?;
        Ok((FrameSectionId(id), frame_section::next_name(names)))
    }
}

pub(crate) struct FrameSectionDraft<'a> {
    pub id: FrameSectionId,
    pub name: &'a str,
    pub geometry: Result<&'a Arc<EvaluatedFrameSection>, &'static str>,
}

/// Build the replacement store from current previews and validated names.
pub(crate) fn prepare_frame_sections<'a>(
    drafts: impl ExactSizeIterator<Item = FrameSectionDraft<'a>>,
) -> Result<EntityStore<FrameSectionId, FrameSection>, (usize, &'static str)> {
    let mut names = HashSet::with_capacity(drafts.len());
    let mut entries = Vec::with_capacity(drafts.len());
    for (index, draft) in drafts.enumerate() {
        let name = parse_frame_section_name(draft.name).map_err(|error| (index, error))?;
        let geometry = draft.geometry.map_err(|error| (index, error))?;
        if !validate_name(&mut names, &name) {
            return Err((index, "A section with this name already exists."));
        }
        let id = draft.id;
        entries.push((id, FrameSection { id, name, geometry: Arc::clone(geometry) }));
    }
    Ok(EntityStore::from_entries(entries))
}

pub(crate) enum SectionPreview {
    Incomplete(&'static str),
    Unchanged,
    Evaluate(FrameSectionShape, Polygon),
}

/// Validate edited dimensions and skip meshing when the geometry is unchanged.
pub(crate) fn prepare_section_preview(
    input: &FrameSectionInput,
    ready: Option<FrameSectionShape>,
) -> SectionPreview {
    match parse_frame_section(input) {
        Err(error) => SectionPreview::Incomplete(error),
        Ok(shape) if Some(shape) == ready => SectionPreview::Unchanged,
        Ok(shape) => SectionPreview::Evaluate(shape, frame_section::polygon(shape)),
    }
}

/// Evaluate the validated shape without changing definitions or history.
pub(crate) fn evaluate_frame_section(
    shape: FrameSectionShape,
) -> Result<Arc<EvaluatedFrameSection>, &'static str> {
    frame_section::evaluate(shape).map_err(frame_section_error_message)
}

/// Explain why the section solver could not evaluate this shape.
fn frame_section_error_message(error: SectionError) -> &'static str {
    match error {
        SectionError::TooFewVertices => "Section polygon has too few vertices.",
        SectionError::NonFiniteCoordinate => "Section dimensions produce non-finite coordinates.",
        SectionError::InvalidGeometry => "Section geometry is invalid.",
        SectionError::DegenerateArea => "Section area is zero or degenerate.",
        SectionError::SolverFailed => "Section property solver failed.",
    }
}

/// Check references before deleting a frame section.
pub(crate) fn validate_frame_section_delete(
    assignments: &EntityStore<FrameId, FrameAssignment>,
    id: FrameSectionId,
) -> Result<(), String> {
    delete::validate_frame_section_delete(assignments, id)
}

/// Replace changed definitions and record their previous values.
pub(crate) fn commit_frame_sections(
    model: &mut Target<'_>,
    history: &mut History,
    items: EntityStore<FrameSectionId, FrameSection>,
) -> Result<(), String> {
    let (prev, next) = diff_stores(&model.definitions.frame_sections, &items);
    if next.is_empty() {
        return Ok(());
    }
    delete::validate_frame_section_changes(&model.assignments.frame_assignments, &items, &next)?;
    model.definitions.frame_sections = Arc::new(items);
    history.record(Entry::from_pair(prev, next, |model, changes| {
        Arc::make_mut(&mut model.definitions.frame_sections).apply_changes(changes);
    }));
    Ok(())
}
