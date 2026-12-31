use std::sync::Arc;

use crate::core::domain::definitions::frame_section::polygon;
use crate::core::domain::form_validate::frame_section::{parse_frame_section, parse_frame_section_name};
use crate::eng::section::{Polygon, SectionError, SectionMesh, SectionProperties};
use crate::models::definitions::frame_section::{EvaluatedFrameSection, FrameSection, FrameSectionId, FrameSectionShape};

use super::{FrameSectionKind, ShapeDraft};

#[derive(Default)]
pub(in crate::features::frame_section) enum EvalState {
    #[default]
    Idle,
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
    pub shape: FrameSectionShape,
}

pub(in crate::features::frame_section) struct Draft {
    pub id: u64,
    pub frame_section_id: FrameSectionId,
    pub name: String,
    pub shape: Option<ShapeDraft>,
    pub existing: bool,
    pub eval_seq: u64,
    pub eval: EvalState,
}

impl Draft {
    pub fn evaluation_failed(&mut self, polygon: Polygon) {
        self.eval = EvalState::Failed {
            polygon,
            error: "Section evaluation stopped. Edit a dimension to retry.",
        };
    }

    pub(super) fn new(id: u64, frame_section_id: FrameSectionId, name: String) -> Self {
        Self {
            id,
            frame_section_id,
            name,
            shape: None,
            existing: false,
            eval_seq: 0,
            eval: EvalState::Idle,
        }
    }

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

    pub fn kind(&self) -> Option<FrameSectionKind> {
        self.shape.as_ref().map(FrameSectionKind::from_input)
    }

    pub fn set_kind(&mut self, kind: FrameSectionKind) -> bool {
        if self.shape.is_some() {
            return false;
        }
        self.shape = Some(kind.empty_input());
        true
    }

    pub fn parse_shape(&self) -> Result<FrameSectionShape, &'static str> {
        let Some(shape) = &self.shape else {
            return Err("Select a section type.");
        };
        parse_frame_section(shape)
    }

    pub fn prepare_evaluation(&mut self, session_id: u64) -> Option<EvalJob> {
        self.eval_seq += 1;
        let Ok(shape) = self.parse_shape() else {
            self.eval = EvalState::Idle;
            return None;
        };
        if matches!(&self.eval, EvalState::Ready(frame_section) if frame_section.shape() == shape) {
            return None;
        }
        self.eval = EvalState::Loading { polygon: polygon(shape) };
        Some(EvalJob {
            session_id,
            draft_id: self.id,
            seq: self.eval_seq,
            shape,
        })
    }

    pub fn apply_eval_result(
        &mut self,
        shape: FrameSectionShape,
        result: Result<Arc<EvaluatedFrameSection>, SectionError>,
    ) {
        self.eval = match result {
            Ok(frame_section) => EvalState::Ready(frame_section),
            Err(error) => EvalState::Failed {
                polygon: polygon(shape),
                error: frame_section_error_message(error),
            },
        };
    }

    pub fn eval_tag(&self) -> u8 {
        match self.eval {
            EvalState::Idle => 0,
            EvalState::Loading { .. } => 1,
            EvalState::Ready(_) => 2,
            EvalState::Failed { .. } => 3,
        }
    }

    pub fn polygon(&self) -> Option<&Polygon> {
        match &self.eval {
            EvalState::Idle => None,
            EvalState::Ready(frame_section) => Some(frame_section.polygon()),
            EvalState::Loading { polygon, .. }
            | EvalState::Failed { polygon, .. } => Some(polygon),
        }
    }

    pub fn mesh(&self) -> Option<&SectionMesh> {
        match &self.eval {
            EvalState::Ready(frame_section) => Some(frame_section.mesh()),
            _ => None,
        }
    }

    pub fn properties(&self) -> Option<&SectionProperties> {
        match &self.eval {
            EvalState::Ready(frame_section) => Some(frame_section.properties()),
            _ => None,
        }
    }

    pub fn is_loading(&self) -> bool {
        matches!(self.eval, EvalState::Loading { .. })
    }

    pub fn eval_error(&self) -> Option<&'static str> {
        match &self.eval {
            EvalState::Failed { error, .. } => Some(error),
            _ => None,
        }
    }

    pub(super) fn frame_section(&self) -> Result<FrameSection, &'static str> {
        let name = parse_frame_section_name(&self.name)?;
        let shape = self.parse_shape()?;
        match &self.eval {
            EvalState::Ready(frame_section) if frame_section.shape() == shape => Ok(FrameSection {
                id: self.frame_section_id,
                name,
                geometry: frame_section.clone(),
            }),
            EvalState::Loading { .. } => {
                Err("Wait for section properties to finish computing.")
            }
            EvalState::Failed { error, .. } => Err(error),
            _ => Err("Enter valid section dimensions."),
        }
    }
}

fn frame_section_error_message(error: SectionError) -> &'static str {
    match error {
        SectionError::TooFewVertices => "Section polygon has too few vertices.",
        SectionError::NonFiniteCoordinate => "Section dimensions produce non-finite coordinates.",
        SectionError::InvalidGeometry => "Section geometry is invalid.",
        SectionError::DegenerateArea => "Section area is zero or degenerate.",
        SectionError::SolverFailed => "Section property solver failed.",
    }
}
