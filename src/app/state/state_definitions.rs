use std::sync::Arc;

use crate::models::definitions::frame_section::{FrameSection, FrameSectionId};
use crate::models::definitions::material::{Material, MaterialId};
use crate::models::definitions::shell_section::{ShellSection, ShellSectionId};
use crate::models::utils::EntityStore;

/// Read-only collection of material definitions keyed by material ID.
pub(crate) type MaterialState = Arc<EntityStore<MaterialId, Material>>;

/// Read-only collection of frame section definitions keyed by section ID.
pub(crate) type FrameSectionState = Arc<EntityStore<FrameSectionId, FrameSection>>;

/// Read-only collection of shell section definitions keyed by section ID.
pub(crate) type ShellSectionState = Arc<EntityStore<ShellSectionId, ShellSection>>;

/// Provides read-only access to live material and section definitions.
#[derive(Debug, Clone)]
pub(crate) struct DefinitionsState {
    pub(crate) materials: MaterialState,
    pub(crate) frame_sections: FrameSectionState,
    pub(crate) shell_sections: ShellSectionState,
}
