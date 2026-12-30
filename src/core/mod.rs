pub(crate) mod components;
pub(crate) mod notification;
pub(crate) mod data;
pub(crate) mod result_session;
pub(crate) mod theme;

use crate::models::{load::LoadCaseId, material::MaterialId, frame_section::FrameSectionId};

pub(crate) const APP_NAME: &str = "FEA Tec";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DefinitionAction {
    AddMaterial,
    EditMaterial(MaterialId),
    AddFrameSection,
    EditFrameSection(FrameSectionId),
    AddShellSection,
    EditShellSection(crate::models::shell_section::ShellSectionId),
    AddLoad,
    EditLoad(LoadCaseId),
}
