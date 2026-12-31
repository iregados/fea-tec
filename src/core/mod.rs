pub(crate) mod components;
pub(crate) mod data;
pub(crate) mod domain;
pub(crate) mod theme;
pub(crate) mod util;

use crate::models::{load::LoadCaseId, definitions::material::MaterialId, definitions::frame_section::FrameSectionId};

pub(crate) const APP_NAME: &str = "FEA Tec";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DefinitionAction {
    AddMaterial,
    EditMaterial(MaterialId),
    AddFrameSection,
    EditFrameSection(FrameSectionId),
    AddShellSection,
    EditShellSection(crate::models::definitions::shell_section::ShellSectionId),
    AddLoad,
    EditLoad(LoadCaseId),
}
