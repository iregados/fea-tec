mod draft;
mod shape_draft;

pub(super) use draft::{Draft, EvalJob};
pub(super) use crate::core::domain::form_validate::frame_section::FrameSectionInput as ShapeDraft;
pub(super) use shape_draft::FrameSectionKind;

use std::collections::HashSet;

use crate::core::domain::definitions::frame_section::next_name;
use crate::core::domain::form_validate::validate_name;
use crate::core::util::ids::DefinitionIds;
use crate::models::definitions::frame_section::{FrameSection, FrameSectionId};

pub(super) struct Session {
    ids: DefinitionIds,
    pub id: u64,
    next_draft_id: u64,
    pub items: Vec<Draft>,
    pub selected: Option<usize>,
    pub error: Option<String>,
}

impl Session {
    pub fn current_draft(&mut self, job: &EvalJob) -> Option<&mut Draft> {
        if self.id != job.session_id {
            return None;
        }
        self.items.iter_mut().find(|d| d.id == job.draft_id && d.eval_seq == job.seq)
    }

    pub fn new(id: u64, items: Vec<FrameSection>) -> Self {
        let ids = DefinitionIds::new(items.iter().map(|item| item.id.0));
        let mut drafts = Vec::with_capacity(items.len());
        let mut next_draft_id = 0;
        for item in items {
            drafts.push(Draft::from_frame_section(next_draft_id, item));
            next_draft_id += 1;
        }
        let selected = drafts.len().checked_sub(1);
        Self {
            ids,
            id,
            next_draft_id,
            items: drafts,
            selected,
            error: None,
        }
    }

    pub fn add(&mut self) {
        let Some(id) = self.ids.allocate() else {
            self.error = Some("No section IDs are available.".into());
            return;
        };
        let index = self.items.len();
        let draft_id = self.next_draft_id;
        self.next_draft_id += 1;
        let name = next_name(self.items.iter().map(|item| item.name.as_str()));
        self.items.push(Draft::new(draft_id, FrameSectionId(id), name));
        self.selected = Some(index);
        self.error = None;
    }

    pub fn delete(&mut self, index: usize) {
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

    pub fn frame_sections(&self) -> Result<Vec<FrameSection>, (usize, &'static str)> {
        let mut names = HashSet::with_capacity(self.items.len());
        let mut frame_sections = Vec::with_capacity(self.items.len());
        for (index, draft) in self.items.iter().enumerate() {
            let frame_section = draft.frame_section().map_err(|error| (index, error))?;
            if !validate_name(&mut names, &frame_section.name) {
                return Err((index, "A section with this name already exists."));
            }
            frame_sections.push(frame_section);
        }
        Ok(frame_sections)
    }
}
