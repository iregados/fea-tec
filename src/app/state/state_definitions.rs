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

impl DefinitionsState {
    /// Copy materials in ID order for an independent editing session.
    pub(in crate::app) fn materials_for_editor(&self) -> Vec<Material> {
        self.materials.iter_sorted().into_iter()
            .map(|(_, material)| material.clone())
            .collect()
    }

    /// Copy shell sections in ID order for an independent editing session.
    pub(in crate::app) fn shell_sections_for_editor(&self) -> Vec<ShellSection> {
        self.shell_sections.iter_sorted().into_iter()
            .map(|(_, section)| section.clone())
            .collect()
    }

    /// Copy sections in ID order for an independent editing session.
    pub(in crate::app) fn frame_sections_for_editor(&self) -> Vec<FrameSection> {
        self.frame_sections.iter_sorted().into_iter()
            .map(|(_, section)| section.clone())
            .collect()
    }
}
