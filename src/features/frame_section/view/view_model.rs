use crate::core::domain::definitions::frame_section::{evaluate, polygon};
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use iced::Task;

use super::super::domain::{Draft, EvalJob, FrameSectionKind, Session, ShapeDraft};
use crate::models::definitions::frame_section::{EvaluatedFrameSection, FrameSection, FrameSectionId};
use crate::models::utils::EntityStore;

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
        result: Option<Arc<EvaluatedFrameSection>>,
    },
}

pub(crate) struct ViewModel {
    session: Option<Session>,
    next_session_id: AtomicU64,
    preview_cache: Mutex<Option<(PreviewKey, iced::widget::svg::Handle)>>,
}

impl Default for ViewModel {
    fn default() -> Self {
        Self::new()
    }
}

impl ViewModel {
    pub(crate) fn new() -> Self {
        Self {
            session: None,
            next_session_id: Default::default(),
            preview_cache: Default::default(),
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.session.is_some()
    }

    pub(crate) fn open(&mut self, items: &EntityStore<FrameSectionId, FrameSection>) {
        let id = self.next_session_id.fetch_add(1, Ordering::Relaxed) + 1;
        let sorted = items.iter_sorted().into_iter().map(|(_, s)| s.clone()).collect();
        self.session = Some(Session::new(id, sorted));
    }

    pub(crate) fn open_id(&mut self, items: &EntityStore<FrameSectionId, FrameSection>, id: FrameSectionId) {
        let id_num = self.next_session_id.fetch_add(1, Ordering::Relaxed) + 1;
        let sorted = items.iter_sorted().into_iter().map(|(_, s)| s.clone()).collect();
        let mut session = Session::new(id_num, sorted);
        if let Some(index) = session.items.iter().position(|item| item.frame_section_id == id) {
            session.selected = Some(index);
        }
        self.session = Some(session);
    }

    pub(crate) fn open_new(&mut self, items: &EntityStore<FrameSectionId, FrameSection>) {
        let id = self.next_session_id.fetch_add(1, Ordering::Relaxed) + 1;
        let sorted = items.iter_sorted().into_iter().map(|(_, s)| s.clone()).collect();
        let mut session = Session::new(id, sorted);
        session.add();
        self.session = Some(session);
    }

    pub(crate) fn cancel(&mut self) {
        self.session = None;
    }

    pub(super) fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    pub(super) fn preview_svg(
        &self,
        key: PreviewKey,
        build: impl FnOnce() -> String,
    ) -> iced::widget::svg::Handle {
        let mut cache = self.preview_cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((cached_key, handle)) = cache.as_ref()
            && *cached_key == key
        {
            return handle.clone();
        }
        let handle = iced::widget::svg::Handle::from_memory(build().into_bytes());
        *cache = Some((key, handle.clone()));
        handle
    }

    pub(crate) fn edit_name(&mut self, value: String) {
        self.update_selected(|draft| draft.name = value);
    }

    pub(crate) fn set_kind(&mut self, kind: FrameSectionKind) {
        let Some(session) = self.session.as_mut() else { return };
        let Some(index) = session.selected else { return };
        if session.items[index].set_kind(kind) {
            session.error = None;
        }
    }

    pub(crate) fn apply_dim(&mut self, field: DimField, value: String) -> Task<Message> {
        match field {
            DimField::Width => self.edit_width(value),
            DimField::Height => self.edit_height(value),
            DimField::Diameter => self.edit_diameter(value),
            DimField::FlangeWidth => self.edit_flange_width(value),
            DimField::FlangeThickness => self.edit_flange_thickness(value),
            DimField::TopFlangeWidth => self.edit_top_flange_width(value),
            DimField::BottomFlangeWidth => self.edit_bottom_flange_width(value),
            DimField::TopFlangeThickness => self.edit_top_flange_thickness(value),
            DimField::BottomFlangeThickness => self.edit_bottom_flange_thickness(value),
            DimField::WebThickness => self.edit_web_thickness(value),
            DimField::OuterDiameter => self.edit_outer_diameter(value),
            DimField::WallThickness => self.edit_wall_thickness(value),
        }
    }

    fn edit_width(&mut self, value: String) -> Task<Message> {
        self.edit_dimension(|draft| match draft.shape.as_mut() {
            Some(ShapeDraft::Rectangular { width, .. })
            | Some(ShapeDraft::HollowRectangular { width, .. }) => *width = value,
            _ => {}
        })
    }

    fn edit_height(&mut self, value: String) -> Task<Message> {
        self.edit_dimension(|draft| match draft.shape.as_mut() {
            Some(ShapeDraft::Rectangular { height, .. })
            | Some(ShapeDraft::TSection { height, .. })
            | Some(ShapeDraft::ISection { height, .. })
            | Some(ShapeDraft::HollowRectangular { height, .. }) => *height = value,
            _ => {}
        })
    }

    fn edit_diameter(&mut self, value: String) -> Task<Message> {
        self.edit_dimension(|draft| {
            if let Some(ShapeDraft::Circular { diameter }) = draft.shape.as_mut() {
                *diameter = value;
            }
        })
    }

    fn edit_flange_width(&mut self, value: String) -> Task<Message> {
        self.edit_dimension(|draft| {
            if let Some(ShapeDraft::TSection { flange_width, .. }) = draft.shape.as_mut() {
                *flange_width = value;
            }
        })
    }

    fn edit_flange_thickness(&mut self, value: String) -> Task<Message> {
        self.edit_dimension(|draft| match draft.shape.as_mut() {
            Some(ShapeDraft::TSection { flange_thickness, .. })
            | Some(ShapeDraft::HollowRectangular { flange_thickness, .. }) => {
                *flange_thickness = value;
            }
            _ => {}
        })
    }

    fn edit_top_flange_width(&mut self, value: String) -> Task<Message> {
        self.edit_dimension(|draft| {
            if let Some(ShapeDraft::ISection { top_flange_width, .. }) = draft.shape.as_mut() {
                *top_flange_width = value;
            }
        })
    }

    fn edit_bottom_flange_width(&mut self, value: String) -> Task<Message> {
        self.edit_dimension(|draft| {
            if let Some(ShapeDraft::ISection { bottom_flange_width, .. }) = draft.shape.as_mut() {
                *bottom_flange_width = value;
            }
        })
    }

    fn edit_top_flange_thickness(&mut self, value: String) -> Task<Message> {
        self.edit_dimension(|draft| {
            if let Some(ShapeDraft::ISection { top_flange_thickness, .. }) = draft.shape.as_mut() {
                *top_flange_thickness = value;
            }
        })
    }

    fn edit_bottom_flange_thickness(&mut self, value: String) -> Task<Message> {
        self.edit_dimension(|draft| {
            if let Some(ShapeDraft::ISection { bottom_flange_thickness, .. }) =
                draft.shape.as_mut()
            {
                *bottom_flange_thickness = value;
            }
        })
    }

    fn edit_web_thickness(&mut self, value: String) -> Task<Message> {
        self.edit_dimension(|draft| match draft.shape.as_mut() {
            Some(ShapeDraft::TSection { web_thickness, .. })
            | Some(ShapeDraft::ISection { web_thickness, .. })
            | Some(ShapeDraft::HollowRectangular { web_thickness, .. }) => *web_thickness = value,
            _ => {}
        })
    }

    fn edit_outer_diameter(&mut self, value: String) -> Task<Message> {
        self.edit_dimension(|draft| {
            if let Some(ShapeDraft::HollowCircular { outer_diameter, .. }) = draft.shape.as_mut() {
                *outer_diameter = value;
            }
        })
    }

    fn edit_wall_thickness(&mut self, value: String) -> Task<Message> {
        self.edit_dimension(|draft| {
            if let Some(ShapeDraft::HollowCircular { wall_thickness, .. }) = draft.shape.as_mut() {
                *wall_thickness = value;
            }
        })
    }

    pub(crate) fn add(&mut self) {
        if let Some(session) = self.session.as_mut() {
            session.add();
        }
    }

    pub(crate) fn select(&mut self, index: usize) {
        if let Some(session) = self.session.as_mut() {
            session.selected = Some(index);
            session.error = None;
        }
    }

    pub(crate) fn delete(&mut self, index: usize, validation: Result<(), String>) {
        if let Some(session) = self.session.as_mut() {
            match validation {
                Ok(()) => session.delete(index),
                Err(error) => {
                    session.selected = Some(index);
                    session.error = Some(error);
                }
            }
        }
    }

    pub(crate) fn save(
        &mut self,
        commit: impl FnOnce(EntityStore<FrameSectionId, FrameSection>) -> Result<(), String>,
    ) {
        let Some(session) = self.session.as_mut() else { return };
        let items = match session.frame_sections() {
            Ok(items) => items,
            Err((index, error)) => {
                session.selected = Some(index);
                session.error = Some(error.into());
                return;
            }
        };
        match commit(EntityStore::from_entries(items.into_iter().map(|s| (s.id, s)))) {
            Ok(()) => self.cancel(),
            Err(error) => {
                if let Some(session) = self.session.as_mut() {
                    session.error = Some(error);
                }
            }
        }
    }

    fn update_selected(&mut self, edit: impl FnOnce(&mut Draft)) {
        let Some(session) = self.session.as_mut() else { return };
        let Some(index) = session.selected else { return };
        edit(&mut session.items[index]);
        session.error = None;
    }

    fn edit_dimension(&mut self, edit: impl FnOnce(&mut Draft)) -> Task<Message> {
        let Some(session) = self.session.as_mut() else { return Task::none() };
        let Some(index) = session.selected else { return Task::none() };
        let session_id = session.id;
        edit(&mut session.items[index]);
        session.error = None;
        let Some(job) = session.items[index].prepare_evaluation(session_id) else {
            return Task::none();
        };
        let shape = job.shape;
        Task::perform(
            async move { std::panic::catch_unwind(|| evaluate(shape)).ok().and_then(|r| r.ok()) },
            move |result| Message::Evaluated { job, result },
        )
    }

    pub(crate) fn apply_evaluated(&mut self, job: EvalJob, result: Option<Arc<EvaluatedFrameSection>>) {
        if let Some(draft) = self.session.as_mut().and_then(|s| s.current_draft(&job)) {
            match result {
                Some(result) => draft.apply_eval_result(job.shape, Ok(result)),
                None => draft.evaluation_failed(polygon(job.shape)),
            }
        }
    }
}
