mod draft;
mod shape_draft;

pub(super) use draft::{Draft, EvalJob};
pub(super) use crate::edit::model_ops::FrameSectionInput as ShapeDraft;
pub(super) use shape_draft::FrameSectionKind;

use crate::edit::model_ops::SectionDraftIds;
use crate::models::definitions::frame_section::{FrameSection, FrameSectionId};

pub(super) struct Session {
    pub ids: SectionDraftIds,
    pub id: u64,
    next_draft_id: u64,
    pub items: Vec<Draft>,
    pub selected: Option<usize>,
    pub error: Option<String>,
}

impl Session {
    /// Find the draft only if the preview still matches its latest edit.
    pub fn current_draft(&mut self, job: &EvalJob) -> Option<&mut Draft> {
        if self.id != job.session_id {
            return None;
        }
        self.items.iter_mut().find(|d| d.id == job.draft_id && d.eval_seq == job.seq)
    }

    /// Open local drafts with the requested section or the last row selected.
    pub fn new(id: u64, items: Vec<FrameSection>, selected_id: Option<FrameSectionId>) -> Self {
        let ids = SectionDraftIds::new(&items);
        let next_draft_id = items.len() as u64;
        let selected = selected_id
            .and_then(|id| items.iter().position(|item| item.id == id))
            .or_else(|| items.len().checked_sub(1));
        let drafts = items.into_iter().enumerate()
            .map(|(index, item)| Draft::from_frame_section(index as u64, item))
            .collect();
        Self {
            ids,
            id,
            next_draft_id,
            items: drafts,
            selected,
            error: None,
        }
    }

    /// Append a blank draft and select it.
    pub fn add_section(&mut self, id: FrameSectionId, name: String) {
        self.selected = Some(self.items.len());
        self.items.push(Draft::new(self.next_draft_id, id, name));
        self.next_draft_id += 1;
        self.error = None;
    }

    /// Keep the nearest row selected after removing a draft.
    pub fn delete_section(&mut self, index: usize) {
        self.items.remove(index);
        if let Some(selected) = self.selected {
            if selected == index {
                self.selected = (!self.items.is_empty()).then(|| index.min(self.items.len() - 1));
            } else if selected > index {
                self.selected = Some(selected - 1);
            }
        }
        self.error = None;
    }
}
