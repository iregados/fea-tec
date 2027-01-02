use std::sync::{Arc, Mutex};

use super::super::domain::{Draft, EvalJob, FrameSectionKind, Session, ShapeDraft};
use crate::edit::model_ops::{FrameSectionDraft, SectionDraftIds, SectionPreview};
use crate::models::definitions::frame_section::{
    EvaluatedFrameSection, FrameSection, FrameSectionId, FrameSectionShape,
};

pub(super) type PreviewKey = (u64, u64, u64, u8, bool);

#[derive(Clone, Copy)]
pub(crate) enum DimField {
    Width,
    Height,
    Diameter,
    FlangeWidth,
    FlangeThickness,
    TopFlangeWidth,
    BottomFlangeWidth,
    TopFlangeThickness,
    BottomFlangeThickness,
    WebThickness,
    OuterDiameter,
    WallThickness,
}

#[derive(Clone)]
pub(crate) enum Message {
    Add,
    Select(usize),
    Delete(usize, FrameSectionId),
    Save,
    Cancel,
    EditName(String),
    SelectKind(FrameSectionKind),
    EditDim(DimField, String),
    Evaluated {
        job: EvalJob,
        result: Result<Arc<EvaluatedFrameSection>, &'static str>,
    },
}

#[derive(Default)]
pub(crate) struct ViewModel {
    session: Option<Session>,
    next_session_id: u64,
    preview_cache: Mutex<Option<(PreviewKey, iced::widget::svg::Handle)>>,
}

impl ViewModel {
    /// Create a closed section editor.
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Report whether the section dialog is visible.
    pub(crate) fn is_open(&self) -> bool {
        self.session.is_some()
    }

    /// Start an independent editing session for the supplied sections.
    pub(crate) fn open(&mut self, items: Vec<FrameSection>, selected: Option<FrameSectionId>) {
        self.next_session_id += 1;
        self.session = Some(Session::new(self.next_session_id, items, selected));
    }

    /// Discard the current session and its preview.
    pub(crate) fn cancel(&mut self) {
        self.session = None;
        self.preview_cache = Mutex::default();
    }

    /// Borrow the current drafts for rendering.
    pub(super) fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    /// Reuse the drawing until the draft, evaluation or theme changes.
    pub(super) fn preview_svg(
        &self,
        key: PreviewKey,
        build: impl FnOnce() -> String,
    ) -> iced::widget::svg::Handle {
        if let Some((cached_key, handle)) = self.preview_cache.lock()
            .unwrap_or_else(|error| error.into_inner()).as_ref()
            && *cached_key == key
        {
            return handle.clone();
        }
        let handle = iced::widget::svg::Handle::from_memory(build().into_bytes());
        *self.preview_cache.lock().unwrap_or_else(|error| error.into_inner()) =
            Some((key, handle.clone()));
        handle
    }

    /// Borrow the session allocator and names for adding a section.
    pub(crate) fn new_section_inputs(
        &mut self,
    ) -> Option<(&mut SectionDraftIds, impl Iterator<Item = &str>)> {
        let session = self.session.as_mut()?;
        Some((&mut session.ids, session.items.iter().map(|item| item.name.as_str())))
    }

    /// Select the new draft or display the allocation error.
    pub(crate) fn add_section(&mut self, result: Result<(FrameSectionId, String), &'static str>) {
        let Some(session) = &mut self.session else { return };
        match result {
            Ok((id, name)) => session.add_section(id, name),
            Err(error) => session.error = Some(error.into()),
        }
    }

    /// Select a section from the library.
    pub(crate) fn select_section(&mut self, index: usize) {
        if let Some(session) = &mut self.session {
            session.selected = Some(index);
            session.error = None;
        }
    }

    /// Remove the draft or show why it is still in use.
    pub(crate) fn delete_section(&mut self, index: usize, validation: Result<(), String>) {
        let Some(session) = &mut self.session else { return };
        match validation {
            Ok(()) => session.delete_section(index),
            Err(error) => self.show_section_error(Some(index), error),
        }
    }

    /// Supply the current names and preview results for saving.
    pub(crate) fn section_drafts(&self) -> Option<impl ExactSizeIterator<Item = FrameSectionDraft<'_>>> {
        Some(self.session.as_ref()?.items.iter().map(Draft::save_input))
    }

    /// Display a save or deletion error beside the affected section.
    pub(crate) fn show_section_error(&mut self, index: Option<usize>, error: String) {
        if let Some(session) = &mut self.session {
            session.selected = index.or(session.selected);
            session.error = Some(error);
        }
    }

    /// Clear previous feedback when editing the selected draft.
    fn selected_draft_mut(&mut self) -> Option<&mut Draft> {
        let session = self.session.as_mut()?;
        session.error = None;
        Some(&mut session.items[session.selected?])
    }

    /// Keep the name as typed until Save.
    pub(crate) fn edit_name(&mut self, value: String) {
        if let Some(draft) = self.selected_draft_mut() {
            draft.name = value;
        }
    }

    /// Initialize the selected section's dimension fields.
    pub(crate) fn set_kind(&mut self, kind: FrameSectionKind) {
        if let Some(draft) = self.selected_draft_mut() {
            draft.set_kind(kind);
        }
    }

    /// Update the dimension field emitted by the active shape form.
    pub(crate) fn update_section_dimension(&mut self, field: DimField, value: String) {
        use DimField as F;
        use ShapeDraft as S;
        let Some(shape) = self.selected_draft_mut().and_then(|draft| draft.shape.as_mut()) else {
            return;
        };
        let target = match (field, shape) {
            (F::Width, S::Rectangular { width, .. } | S::HollowRectangular { width, .. }) => width,
            (F::Height, S::Rectangular { height, .. } | S::HollowRectangular { height, .. }
                | S::TSection { height, .. } | S::ISection { height, .. }) => height,
            (F::Diameter, S::Circular { diameter }) => diameter,
            (F::FlangeWidth, S::TSection { flange_width, .. }) => flange_width,
            (F::FlangeThickness, S::TSection { flange_thickness, .. }
                | S::HollowRectangular { flange_thickness, .. }) => flange_thickness,
            (F::WebThickness, S::TSection { web_thickness, .. } | S::ISection { web_thickness, .. }
                | S::HollowRectangular { web_thickness, .. }) => web_thickness,
            (F::TopFlangeWidth, S::ISection { top_flange_width, .. }) => top_flange_width,
            (F::BottomFlangeWidth, S::ISection { bottom_flange_width, .. }) => bottom_flange_width,
            (F::TopFlangeThickness, S::ISection { top_flange_thickness, .. }) => top_flange_thickness,
            (F::BottomFlangeThickness, S::ISection { bottom_flange_thickness, .. }) => bottom_flange_thickness,
            (F::OuterDiameter, S::HollowCircular { outer_diameter, .. }) => outer_diameter,
            (F::WallThickness, S::HollowCircular { wall_thickness, .. }) => wall_thickness,
            _ => return,
        };
        *target = value;
    }

    /// Borrow the selected dimensions and any reusable geometry.
    pub(crate) fn preview_input(&self) -> Option<(&ShapeDraft, Option<FrameSectionShape>)> {
        let session = self.session.as_ref()?;
        let draft = &session.items[session.selected?];
        Some((draft.shape.as_ref()?, draft.ready_shape()))
    }

    /// Tag the new request so late completions cannot overwrite a newer edit.
    pub(crate) fn start_preview(
        &mut self,
        preview: SectionPreview,
    ) -> Option<(EvalJob, FrameSectionShape)> {
        let session = self.session.as_mut()?;
        let draft = &mut session.items[session.selected?];
        let shape = draft.start_preview(preview)?;
        let job = EvalJob { session_id: session.id, draft_id: draft.id, seq: draft.eval_seq };
        Some((job, shape))
    }

    /// Apply a result only to the draft and revision that requested it.
    pub(crate) fn finish_preview(
        &mut self,
        job: EvalJob,
        result: Result<Arc<EvaluatedFrameSection>, &'static str>,
    ) {
        if let Some(draft) = self.session.as_mut().and_then(|s| s.current_draft(&job)) {
            draft.finish_preview(result);
        }
    }
}
