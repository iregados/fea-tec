use std::sync::Arc;

use crate::edit::model_ops::{FrameSectionDraft, SectionPreview};
use crate::eng::section::{Polygon, SectionMesh, SectionProperties};
use crate::models::definitions::frame_section::{EvaluatedFrameSection, FrameSection, FrameSectionId, FrameSectionShape};

use super::{FrameSectionKind, ShapeDraft};

enum EvalState {
    Incomplete(&'static str),
    Loading {
        polygon: Polygon,
    },
    Ready(Arc<EvaluatedFrameSection>),
    Failed {
        polygon: Polygon,
        error: &'static str,
    },
}

#[derive(Clone)]
pub(crate) struct EvalJob {
    pub session_id: u64,
    pub draft_id: u64,
    pub seq: u64,
}

pub(in crate::features::frame_section) struct Draft {
    pub id: u64,
    pub frame_section_id: FrameSectionId,
    pub name: String,
    pub shape: Option<ShapeDraft>,
    pub existing: bool,
    pub eval_seq: u64,
    eval: EvalState,
}

impl Draft {
    /// Start a blank section without a selected shape.
    pub(super) fn new(id: u64, frame_section_id: FrameSectionId, name: String) -> Self {
        Self {
            id,
            frame_section_id,
            name,
            shape: None,
            existing: false,
            eval_seq: 0,
            eval: EvalState::Incomplete("Select a section type."),
        }
    }

    /// Initialize the editor from an existing evaluated section.
    pub fn from_frame_section(id: u64, item: FrameSection) -> Self {
        Self {
            id,
            frame_section_id: item.id,
            name: item.name,
            shape: Some(item.geometry.shape().into()),
            existing: true,
            eval_seq: 0,
            eval: EvalState::Ready(item.geometry),
        }
    }

    /// Identify the selected shape for the type field.
    pub fn kind(&self) -> Option<FrameSectionKind> {
        self.shape.as_ref().map(FrameSectionKind::from_input)
    }

    /// Initialize the dimension fields once for a new section.
    pub fn set_kind(&mut self, kind: FrameSectionKind) {
        if self.shape.is_some() {
            return;
        }
        self.shape = Some(kind.empty_input());
        self.eval = EvalState::Incomplete("Fill in all section dimensions.");
    }

    /// Borrow the latest preview for saving without re-parsing the dimensions.
    pub fn save_input(&self) -> FrameSectionDraft<'_> {
        let geometry = match &self.eval {
            EvalState::Ready(section) => Ok(section),
            EvalState::Loading { .. } => Err("Wait for section properties to finish computing."),
            EvalState::Incomplete(error) | EvalState::Failed { error, .. } => Err(*error),
        };
        FrameSectionDraft { id: self.frame_section_id, name: &self.name, geometry }
    }

    /// Return the shape whose properties can be reused.
    pub fn ready_shape(&self) -> Option<FrameSectionShape> {
        match &self.eval {
            EvalState::Ready(section) => Some(section.shape()),
            _ => None,
        }
    }

    /// Record invalid text or start a preview for changed dimensions.
    pub fn start_preview(&mut self, preview: SectionPreview) -> Option<FrameSectionShape> {
        match preview {
            SectionPreview::Evaluate(shape, polygon) => {
                self.eval_seq += 1;
                self.eval = EvalState::Loading { polygon };
                Some(shape)
            }
            SectionPreview::Unchanged => None,
            SectionPreview::Incomplete(error) => {
                self.eval_seq += 1;
                self.eval = EvalState::Incomplete(error);
                None
            }
        }
    }

    /// Keep the outline visible if the evaluation fails.
    pub fn finish_preview(&mut self, result: Result<Arc<EvaluatedFrameSection>, &'static str>) {
        match result {
            Ok(section) => self.eval = EvalState::Ready(section),
            Err(error) => {
                let previous = std::mem::replace(&mut self.eval, EvalState::Incomplete(error));
                if let EvalState::Loading { polygon } = previous {
                    self.eval = EvalState::Failed { polygon, error };
                }
            }
        }
    }

    /// Distinguish loading and completed drawings for the same dimensions.
    pub fn eval_tag(&self) -> u8 {
        match self.eval {
            EvalState::Incomplete(_) => 0,
            EvalState::Loading { .. } => 1,
            EvalState::Ready(_) => 2,
            EvalState::Failed { .. } => 3,
        }
    }

    /// Borrow the outline while loading or showing a result.
    pub fn polygon(&self) -> Option<&Polygon> {
        match &self.eval {
            EvalState::Incomplete(_) => None,
            EvalState::Ready(frame_section) => Some(frame_section.polygon()),
            EvalState::Loading { polygon, .. }
            | EvalState::Failed { polygon, .. } => Some(polygon),
        }
    }

    /// Borrow the mesh of a completed preview.
    pub fn mesh(&self) -> Option<&SectionMesh> {
        match &self.eval {
            EvalState::Ready(frame_section) => Some(frame_section.mesh()),
            _ => None,
        }
    }

    /// Borrow the computed properties for the readout.
    pub fn properties(&self) -> Option<&SectionProperties> {
        match &self.eval {
            EvalState::Ready(frame_section) => Some(frame_section.properties()),
            _ => None,
        }
    }

    /// Report whether a preview is pending.
    pub fn is_loading(&self) -> bool {
        matches!(self.eval, EvalState::Loading { .. })
    }

    /// Return the latest evaluation failure for display.
    pub fn eval_error(&self) -> Option<&'static str> {
        match &self.eval {
            EvalState::Failed { error, .. } => Some(error),
            _ => None,
        }
    }
}
