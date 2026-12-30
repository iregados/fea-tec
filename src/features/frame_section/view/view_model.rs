use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;

use futures_signals::signal::{Mutable, Signal};

use super::super::domain::{Draft, EvalJob, FrameSectionKind, Session, ShapeDraft};
use crate::models::frame_section::{EvaluatedFrameSection, FrameSection, FrameSectionId};

pub(super) type PreviewKey = (u64, u64, u64, u8, bool);

pub(crate) struct ViewModel {
    notifications: crate::core::notification::Notifications,
    session: Mutable<Option<Session>>,
    next_session_id: AtomicU64,
    worker: Mutex<Option<mpsc::Sender<EvalJob>>>,
    preview_cache: Mutex<Option<(PreviewKey, iced::widget::svg::Handle)>>,
}

impl ViewModel {
    pub(crate) fn new(notifications: crate::core::notification::Notifications) -> Self {
        Self {
            notifications,
            session: Default::default(),
            next_session_id: Default::default(),
            worker: Default::default(),
            preview_cache: Default::default(),
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.session.lock_ref().is_some()
    }

    pub(crate) fn changes(&self) -> impl Signal<Item = ()> + use<> {
        self.session.signal_ref(|_| ())
    }

    pub(crate) fn open(&self, items: Vec<FrameSection>) {
        let id = self.next_session_id.fetch_add(1, Ordering::Relaxed) + 1;
        self.session.set(Some(Session::new(id, items)));
    }

    pub(crate) fn open_id(&self, items: Vec<FrameSection>, id: FrameSectionId) {
        let id_num = self.next_session_id.fetch_add(1, Ordering::Relaxed) + 1;
        let mut session = Session::new(id_num, items);
        if let Some(index) = session.items.iter().position(|item| item.frame_section_id == id) {
            session.selected = Some(index);
        }
        self.session.set(Some(session));
    }

    pub(crate) fn open_new(&self, items: Vec<FrameSection>) {
        let id = self.next_session_id.fetch_add(1, Ordering::Relaxed) + 1;
        let mut session = Session::new(id, items);
        session.add();
        self.session.set(Some(session));
    }

    pub(crate) fn cancel(&self) {
        self.session.set(None);
    }

    pub(super) fn session(&self) -> impl std::ops::Deref<Target = Option<Session>> + '_ {
        self.session.lock_ref()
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

    pub(super) fn edit_name(&self, value: String) {
        self.update_selected(|draft| draft.name = value);
    }

    pub(super) fn set_kind(&self, kind: FrameSectionKind) {
        let mut state = self.session.lock_mut();
        let Some(session) = state.as_mut() else { return };
        let Some(index) = session.selected else { return };
        if session.items[index].set_kind(kind) {
            session.error = None;
        }
    }

    pub(super) fn edit_width(&self, value: String) {
        self.edit_dimension(|draft| match draft.shape.as_mut() {
            Some(ShapeDraft::Rectangular { width, .. })
            | Some(ShapeDraft::HollowRectangular { width, .. }) => *width = value,
            _ => {}
        });
    }

    pub(super) fn edit_height(&self, value: String) {
        self.edit_dimension(|draft| match draft.shape.as_mut() {
            Some(ShapeDraft::Rectangular { height, .. })
            | Some(ShapeDraft::TSection { height, .. })
            | Some(ShapeDraft::ISection { height, .. })
            | Some(ShapeDraft::HollowRectangular { height, .. }) => *height = value,
            _ => {}
        });
    }

    pub(super) fn edit_diameter(&self, value: String) {
        self.edit_dimension(|draft| {
            if let Some(ShapeDraft::Circular { diameter }) = draft.shape.as_mut() {
                *diameter = value;
            }
        });
    }

    pub(super) fn edit_flange_width(&self, value: String) {
        self.edit_dimension(|draft| {
            if let Some(ShapeDraft::TSection { flange_width, .. }) = draft.shape.as_mut() {
                *flange_width = value;
            }
        });
    }

    pub(super) fn edit_flange_thickness(&self, value: String) {
        self.edit_dimension(|draft| match draft.shape.as_mut() {
            Some(ShapeDraft::TSection { flange_thickness, .. })
            | Some(ShapeDraft::HollowRectangular { flange_thickness, .. }) => {
                *flange_thickness = value;
            }
            _ => {}
        });
    }

    pub(super) fn edit_top_flange_width(&self, value: String) {
        self.edit_dimension(|draft| {
            if let Some(ShapeDraft::ISection { top_flange_width, .. }) = draft.shape.as_mut() {
                *top_flange_width = value;
            }
        });
    }

    pub(super) fn edit_bottom_flange_width(&self, value: String) {
        self.edit_dimension(|draft| {
            if let Some(ShapeDraft::ISection { bottom_flange_width, .. }) = draft.shape.as_mut() {
                *bottom_flange_width = value;
            }
        });
    }

    pub(super) fn edit_top_flange_thickness(&self, value: String) {
        self.edit_dimension(|draft| {
            if let Some(ShapeDraft::ISection { top_flange_thickness, .. }) = draft.shape.as_mut() {
                *top_flange_thickness = value;
            }
        });
    }

    pub(super) fn edit_bottom_flange_thickness(&self, value: String) {
        self.edit_dimension(|draft| {
            if let Some(ShapeDraft::ISection { bottom_flange_thickness, .. }) =
                draft.shape.as_mut()
            {
                *bottom_flange_thickness = value;
            }
        });
    }

    pub(super) fn edit_web_thickness(&self, value: String) {
        self.edit_dimension(|draft| match draft.shape.as_mut() {
            Some(ShapeDraft::TSection { web_thickness, .. })
            | Some(ShapeDraft::ISection { web_thickness, .. })
            | Some(ShapeDraft::HollowRectangular { web_thickness, .. }) => *web_thickness = value,
            _ => {}
        });
    }

    pub(super) fn edit_outer_diameter(&self, value: String) {
        self.edit_dimension(|draft| {
            if let Some(ShapeDraft::HollowCircular { outer_diameter, .. }) = draft.shape.as_mut() {
                *outer_diameter = value;
            }
        });
    }

    pub(super) fn edit_wall_thickness(&self, value: String) {
        self.edit_dimension(|draft| {
            if let Some(ShapeDraft::HollowCircular { wall_thickness, .. }) = draft.shape.as_mut() {
                *wall_thickness = value;
            }
        });
    }

    pub(super) fn add(&self) {
        if let Some(session) = self.session.lock_mut().as_mut() {
            session.add();
        }
    }

    pub(super) fn select(&self, index: usize) {
        if let Some(session) = self.session.lock_mut().as_mut() {
            session.selected = Some(index);
            session.error = None;
        }
    }

    pub(super) fn delete(&self, index: usize) {
        if let Some(session) = self.session.lock_mut().as_mut() {
            session.delete(index);
        }
    }

    pub(super) fn save(&self, commit: impl FnOnce(Vec<FrameSection>)) {
        let mut state = self.session.lock_mut();
        let Some(session) = state.as_mut() else { return };
        let items = match session.frame_sections() {
            Ok(items) => items,
            Err((index, error)) => {
                session.selected = Some(index);
                session.error = Some(error);
                return;
            }
        };
        *state = None;
        drop(state);
        commit(items);
    }

    fn update_selected(&self, edit: impl FnOnce(&mut Draft)) {
        let mut state = self.session.lock_mut();
        let Some(session) = state.as_mut() else { return };
        let Some(index) = session.selected else { return };
        edit(&mut session.items[index]);
        session.error = None;
    }

    fn edit_dimension(&self, edit: impl FnOnce(&mut Draft)) {
        let job = {
            let mut state = self.session.lock_mut();
            let Some(session) = state.as_mut() else { return };
            let Some(index) = session.selected else { return };
            let session_id = session.id;
            edit(&mut session.items[index]);
            session.error = None;
            session.items[index].prepare_evaluation(session_id)
        };
        if let Some(job) = job
            && let Err(job) = self.enqueue(job)
            && let Some(session) = self.session.lock_mut().as_mut()
            && let Some(draft) = session.current_draft(&job)
        {
            draft.evaluation_failed(job.shape.polygon());
        }
    }

    fn enqueue(&self, job: EvalJob) -> Result<(), EvalJob> {
        let mut guard = self.worker.lock().unwrap_or_else(|error| error.into_inner());
        let job = if let Some(tx) = guard.as_ref() {
            match tx.send(job) {
                Ok(()) => return Ok(()),
                Err(err) => err.0,
            }
        } else {
            job
        };

        let (tx, rx) = mpsc::channel::<EvalJob>();
        let session = self.session.clone();
        if let Err(error) = std::thread::Builder::new().spawn(move || worker_loop(rx, session)) {
            self.notifications.error(format!("Cannot start section evaluation. {error}"));
            return Err(job);
        }
        tx.send(job).map_err(|error| error.0)?;
        *guard = Some(tx);
        Ok(())
    }
}

fn worker_loop(rx: mpsc::Receiver<EvalJob>, session: Mutable<Option<Session>>) {
    let mut pending = HashMap::new();
    while let Ok(first) = rx.recv() {
        pending.insert((first.session_id, first.draft_id), first);
        while let Ok(next) = rx.try_recv() {
            pending.insert((next.session_id, next.draft_id), next);
        }

        for (_, job) in pending.drain() {
            let still_current = {
                let state = session.lock_ref();
                state.as_ref().is_some_and(|s| {
                    s.id == job.session_id
                        && s.items
                            .iter()
                            .any(|d| d.id == job.draft_id && d.eval_seq == job.seq)
                })
            };
            if !still_current {
                continue;
            }

            let result = std::panic::catch_unwind(|| EvaluatedFrameSection::evaluate(job.shape));
            let mut state = session.lock_mut();
            if let Some(draft) = state.as_mut().and_then(|s| s.current_draft(&job)) {
                match result {
                    Ok(result) => draft.apply_eval_result(job.shape, result),
                    Err(_) => draft.evaluation_failed(job.shape.polygon()),
                }
            }
        }
    }
}
