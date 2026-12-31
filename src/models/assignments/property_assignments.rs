use crate::models::definitions::{
    frame_section::FrameSectionId, material::MaterialId, shell_section::ShellSectionId,
};

/// Optional material and section references for one object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PropertyAssignment<S> {
    pub(crate) material: Option<MaterialId>,
    pub(crate) section: Option<S>,
}

impl<S> Default for PropertyAssignment<S> {
    fn default() -> Self {
        Self { material: None, section: None }
    }
}

/// Material and cross-section assigned to a frame.
pub(crate) type FrameAssignment = PropertyAssignment<FrameSectionId>;
/// Material and thickness section assigned to a shell.
pub(crate) type ShellAssignment = PropertyAssignment<ShellSectionId>;
