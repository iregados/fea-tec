mod loads;
mod shell;
mod visible;

use std::fmt;

pub(crate) use loads::LoadEdits;
pub(crate) use visible::PendingProperty;

use super::super::domain::PropertySection;
use crate::core::DefinitionAction;
use crate::app::state::{
    FrameSectionId, LoadCaseId, LoadCoordSystem, MaterialId,
    Restraint, ShellSectionId, ShellSectionLibrary,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct NamedOption<Id> {
    pub(super) id: Id,
    pub(super) name: String,
}

impl<Id> fmt::Display for NamedOption<Id> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

#[derive(Default)]
pub(super) struct Edits {
    pub(super) label: Option<String>,
    pub(super) coordinates: [Option<String>; 3],
    pub(super) dofs: Option<[Option<bool>; 6]>,
    pub(super) node: Option<LoadEdits<6>>,
    pub(super) frame: Option<LoadEdits<3>>,
    pub(super) shell: Option<LoadEdits<3>>,
    pub(super) node_axes: [Option<String>; 3],
    pub(super) shell_angle: Option<String>,
    pub(super) frame_invert: bool,
    pub(super) frame_roll: Option<String>,
    pub(super) frame_material: Option<MaterialId>,
    pub(super) frame_section: Option<FrameSectionId>,
    pub(super) shell_material: Option<Option<MaterialId>>,
    pub(super) shell_section: Option<Option<ShellSectionId>>,
    pub(super) error: Option<String>,
}

#[derive(Default)]
pub(super) struct PropertiesDraft {
    pub(super) shell_geometry_collapsed: bool,
    pub(super) shell_assignment_collapsed: bool,
    pub(super) load_case: Option<LoadCaseId>,
    pub(super) edits: Edits,
}

#[derive(Clone)]
pub(crate) enum Message {
    SelectSection(PropertySection),
    SetDefaultFrameMaterial(Option<MaterialId>),
    SetDefaultFrameSection(Option<FrameSectionId>),
    SetDefaultShellMaterial(MaterialId),
    SetDefaultShellSection(Option<ShellSectionId>),
    EditNodeCoord(usize, String),
    SubmitNode,
    OpenDefinition(DefinitionAction),
    EditLabel(String),
    EditCoord(usize, String),
    EditRestraint([Option<bool>; 6]),
    SetRestraintPreset(Restraint),
    EditFrameMaterial(MaterialId),
    EditFrameSection(FrameSectionId),
    SetLoadCase(LoadCaseId),
    SetNodeCoord(LoadCaseId, LoadCoordSystem),
    EditNodeLoad(LoadCaseId, usize, String),
    SetFrameCoord(LoadCaseId, LoadCoordSystem),
    EditFrameLoad(LoadCaseId, usize, String),
    SetShellCoord(LoadCaseId, LoadCoordSystem),
    EditShellLoad(LoadCaseId, usize, String),
    EditNodeAngle(usize, String),
    ResetNodeAxes,
    SetFrameInvert(bool),
    EditFrameRoll(String),
    EditShellAngle(String),
    ToggleShellGeometry,
    ToggleShellAssignment,
    EditShellMaterial(Option<MaterialId>),
    EditShellSection(Option<ShellSectionId>),
    ApplyProperty,
}

#[derive(Default)]
pub(crate) struct ViewModel {
    active_section: PropertySection,
    default_frame_material: Option<MaterialId>,
    default_shell_material: Option<MaterialId>,
    default_shell_section: Option<ShellSectionId>,
    default_frame_section: Option<FrameSectionId>,
    properties: PropertiesDraft,
}

impl ViewModel {
    pub(super) fn active_section(&self, available: &[PropertySection]) -> PropertySection {
        let current = self.active_section;
        if available.contains(&current) {
            current
        } else {
            available.first().copied().unwrap_or(current)
        }
    }

    pub(super) fn select_section(&mut self, section: PropertySection) {
        if self.active_section != section {
            self.active_section = section;
            self.properties.edits = Edits::default();
        }
    }

    pub(super) fn set_default_shell_section(&mut self, id: Option<ShellSectionId>) {
        self.default_shell_section = id;
    }

    pub(crate) fn retain_shell_sections(&mut self, sections: &ShellSectionLibrary) {
        if self.default_shell_section.is_some_and(|id| !sections.contains(id)) {
            self.default_shell_section = None;
        }
        if let Some(Some(id)) = self.properties.edits.shell_section
            && !sections.contains(id)
        {
            self.properties.edits.shell_section = None;
            self.properties.edits.error = None;
        }
    }

    pub(super) fn set_default_shell_material(&mut self, id: MaterialId) {
        self.default_shell_material = Some(id);
    }

    pub(crate) fn shell_defaults(&self) -> (Option<MaterialId>, Option<ShellSectionId>) {
        (self.default_shell_material, self.default_shell_section)
    }

    pub(crate) fn frame_defaults(&self) -> (Option<MaterialId>, Option<FrameSectionId>) {
        (self.default_frame_material, self.default_frame_section)
    }

    pub(super) fn set_default_frame_material(&mut self, id: Option<MaterialId>) {
        self.default_frame_material = id;
    }

    pub(super) fn set_default_frame_section(&mut self, id: Option<FrameSectionId>) {
        self.default_frame_section = id;
    }

    pub(super) fn properties_draft(&self) -> &PropertiesDraft {
        &self.properties
    }

    pub(crate) fn selection_changed(&mut self) {
        self.properties.edits = Edits::default();
    }

    pub(crate) fn reset_for_model(&mut self) {
        self.active_section = PropertySection::default();
        self.default_frame_material = None;
        self.default_shell_material = None;
        self.default_shell_section = None;
        self.default_frame_section = None;
        self.properties = PropertiesDraft::default();
    }

    pub(crate) fn retain_materials(&mut self, ids: &[MaterialId]) {
        if self.default_shell_material.is_some_and(|id| !ids.contains(&id)) {
            self.default_shell_material = None;
        }
        if let Some(id) = self.default_frame_material && !ids.contains(&id) {
            self.default_frame_material = None;
        }
        if let Some(id) = self.properties.edits.frame_material && !ids.contains(&id) {
            self.properties.edits.frame_material = None;
        }
        if let Some(Some(id)) = self.properties.edits.shell_material && !ids.contains(&id) {
            self.properties.edits.shell_material = None;
            self.properties.edits.error = None;
        }
    }

    pub(crate) fn retain_frame_sections(&mut self, ids: &[FrameSectionId]) {
        if let Some(id) = self.default_frame_section && !ids.contains(&id) {
            self.default_frame_section = None;
        }
        if let Some(id) = self.properties.edits.frame_section && !ids.contains(&id) {
            self.properties.edits.frame_section = None;
        }
    }

    pub(crate) fn applied(&mut self, result: Result<(), &'static str>) {
        match result {
            Ok(()) => self.properties.edits = Edits::default(),
            Err(error) => self.properties.edits.error = Some(error.into()),
        }
    }

    pub(super) fn edit_label(&mut self, value: String) {
        self.properties.edits.label = Some(value);
        self.properties.edits.error = None;
    }

    pub(super) fn edit_coordinate(&mut self, axis: usize, value: String) {
        self.properties.edits.coordinates[axis] = Some(value);
        self.properties.edits.error = None;
    }

    pub(super) fn edit_restraint(&mut self, dofs: [Option<bool>; 6]) {
        self.properties.edits.dofs = Some(dofs);
        self.properties.edits.error = None;
    }

    pub(super) fn set_restraint_preset(&mut self, restraint: Restraint) {
        self.edit_restraint(std::array::from_fn(|i| Some(restraint.get(i))));
    }

    pub(super) fn edit_frame_material(&mut self, id: MaterialId) {
        self.properties.edits.frame_material = Some(id);
    }

    pub(super) fn edit_frame_section(&mut self, id: FrameSectionId) {
        self.properties.edits.frame_section = Some(id);
    }

    pub(super) fn edit_node_angle(&mut self, axis: usize, value: String) {
        self.properties.edits.node_axes[axis] = Some(value);
        self.properties.edits.error = None;
    }

    pub(super) fn reset_node_axes(&mut self) {
        self.properties.edits.node_axes = std::array::from_fn(|_| Some(String::new()));
        self.properties.edits.error = None;
    }

    pub(super) fn set_frame_invert(&mut self, invert: bool) {
        self.properties.edits.frame_invert = invert;
    }

    pub(super) fn edit_frame_roll(&mut self, value: String) {
        self.properties.edits.frame_roll = Some(value);
        self.properties.edits.error = None;
    }

    pub(crate) fn update(&mut self, message: Message) {
        match message {
            Message::SelectSection(s) => self.select_section(s),
            Message::SetDefaultFrameMaterial(id) => self.set_default_frame_material(id),
            Message::SetDefaultFrameSection(id) => self.set_default_frame_section(id),
            Message::SetDefaultShellMaterial(id) => self.set_default_shell_material(id),
            Message::SetDefaultShellSection(id) => self.set_default_shell_section(id),
            Message::EditLabel(v) => self.edit_label(v),
            Message::EditCoord(axis, v) => self.edit_coordinate(axis, v),
            Message::EditRestraint(dofs) => self.edit_restraint(dofs),
            Message::SetRestraintPreset(r) => self.set_restraint_preset(r),
            Message::EditFrameMaterial(id) => self.edit_frame_material(id),
            Message::EditFrameSection(id) => self.edit_frame_section(id),
            Message::SetLoadCase(id) => self.set_load_case(id),
            Message::SetNodeCoord(c, sys) => self.set_node_coord(c, sys),
            Message::EditNodeLoad(c, i, v) => self.edit_node_load(c, i, v),
            Message::SetFrameCoord(c, sys) => self.set_frame_coord(c, sys),
            Message::EditFrameLoad(c, i, v) => self.edit_frame_load(c, i, v),
            Message::SetShellCoord(c, sys) => self.set_shell_coord(c, sys),
            Message::EditShellLoad(c, i, v) => self.edit_shell_load(c, i, v),
            Message::EditNodeAngle(axis, v) => self.edit_node_angle(axis, v),
            Message::ResetNodeAxes => self.reset_node_axes(),
            Message::SetFrameInvert(inv) => self.set_frame_invert(inv),
            Message::EditFrameRoll(v) => self.edit_frame_roll(v),
            Message::EditShellAngle(v) => self.edit_shell_angle(v),
            Message::ToggleShellGeometry => self.toggle_shell_geometry(),
            Message::ToggleShellAssignment => self.toggle_shell_assignment(),
            Message::EditShellMaterial(id) => self.edit_shell_material(id),
            Message::EditShellSection(id) => self.edit_shell_section(id),
            Message::EditNodeCoord(_, _)
            | Message::SubmitNode
            | Message::OpenDefinition(_)
            | Message::ApplyProperty => {}
        }
    }
}
