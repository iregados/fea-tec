mod shell;

use std::collections::BTreeMap;
use std::fmt;

use super::super::domain::PropertySection;
use crate::core::DefinitionAction;
use crate::models::properties::PropertyPatch;
use crate::core::domain::form_validate;
use crate::core::util::input::{
    parse_finite_array, parse_optional_finite_array, parse_optional_finite_or_zero,
};
use crate::models::geometry::PendingNode;
use crate::models::load::{LoadCoordSystem, LoadCase, LoadCaseId};
use crate::models::utils::EntityStore;
use crate::models::definitions::material::MaterialId;
use crate::models::assignments::Restraint;
use crate::models::definitions::frame_section::FrameSectionId;
use crate::models::definitions::shell_section::{ShellSectionId, ShellSectionLibrary};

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

pub(super) struct LoadEdits<const N: usize> {
    pub(super) coord: Option<LoadCoordSystem>,
    pub(super) fields: [Option<String>; N],
}

impl<const N: usize> Default for LoadEdits<N> {
    fn default() -> Self {
        Self { coord: None, fields: std::array::from_fn(|_| None) }
    }
}

#[derive(Default)]
pub(super) struct Edits {
    pub(super) label: Option<String>,
    pub(super) coordinates: [Option<String>; 3],
    pub(super) dofs: Option<[Option<bool>; 6]>,
    pub(super) node: BTreeMap<LoadCaseId, LoadEdits<6>>,
    pub(super) frame: BTreeMap<LoadCaseId, LoadEdits<3>>,
    pub(super) shell: BTreeMap<LoadCaseId, LoadEdits<3>>,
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

impl Edits {
    pub(super) fn pending(&self) -> bool {
        self.label.is_some()
            || self.coordinates.iter().any(Option::is_some)
            || self.dofs.is_some()
            || !self.node.is_empty()
            || !self.frame.is_empty()
            || !self.shell.is_empty()
            || self.node_axes.iter().any(Option::is_some)
            || self.shell_angle.is_some()
            || self.frame_invert
            || self.frame_roll.is_some()
            || self.frame_material.is_some()
            || self.frame_section.is_some()
            || self.shell_material.is_some()
            || self.shell_section.is_some()
    }

    fn patch(
        &self,
        selection: (usize, usize, usize),
        loads: &EntityStore<LoadCaseId, LoadCase>,
    ) -> Result<PropertyPatch, String> {
        let (nodes, frames, shells) = selection;
        if self.label.is_some() && nodes + frames + shells != 1 {
            return Err("Select one object to edit its label.".into());
        }
        if nodes == 0 && self.coordinates.iter().any(Option::is_some) {
            return Err("Select a node to edit its position.".into());
        }
        // Validate every case before the first model write, including inactive sections.
        let case_name = |id: LoadCaseId| {
            loads.get(id).map_or("Load", |c| c.name.as_str())
        };
        let mut node_loads = Vec::new();
        for (&case, edit) in &self.node {
            let action = form_validate::node::parse_patch(edit.coord, &edit.fields)
                .map_err(|error| format!("Node load ({}) — {error}", case_name(case)))?;
            node_loads.push((case, action));
        }
        let mut frame_loads = Vec::new();
        for (&case, edit) in &self.frame {
            let action = form_validate::frame::parse_patch(edit.coord, &edit.fields)
                .map_err(|error| format!("Frame load ({}) — {error}", case_name(case)))?;
            frame_loads.push((case, action));
        }
        let mut shell_loads = Vec::new();
        for (&case, edit) in &self.shell {
            let action = form_validate::shell::parse_patch(edit.coord, &edit.fields)
                .map_err(|error| format!("Shell load ({}) — {error}", case_name(case)))?;
            shell_loads.push((case, action));
        }
        let node_axes = parse_optional_finite_array(&self.node_axes, "Enter finite numeric angles.")
            .map_err(|error| format!("Node axes — {error}"))?;
        let shell_angle = parse_optional_finite_or_zero(
            self.shell_angle.as_deref(),
            "Enter finite numeric angles.",
        )
        .map_err(|error| format!("Shell axes — {error}"))?;
        let frame_roll = parse_optional_finite_or_zero(
            self.frame_roll.as_deref(),
            "Enter finite numeric angles.",
        )
        .map_err(|error| format!("Frame axes — {error}"))?;
        let position = parse_optional_finite_array(&self.coordinates, "Enter numeric coordinates.")?;
        let restraint = match self.dofs {
            None => None,
            Some([Some(u1), Some(u2), Some(u3), Some(r1), Some(r2), Some(r3)]) => {
                Some(Restraint { u1, u2, u3, r1, r2, r3 })
            }
            Some(_) => return Err("Set each mixed restraint or choose a preset.".into()),
        };
        let frame_axes = (self.frame_invert || frame_roll.is_some())
            .then_some((self.frame_invert, frame_roll));

        Ok(PropertyPatch {
            position,
            label: self.label.clone(),
            restraint,
            node_axes,
            frame_material: self.frame_material,
            frame_section: self.frame_section,
            shell_material: self.shell_material,
            shell_section: self.shell_section,
            shell_angle,
            frame_axes,
            node_loads,
            frame_loads,
            shell_loads,
        })
    }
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
    SaveProperties,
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
        self.active_section = section;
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

    pub(crate) fn submit(
        &self,
        node: &PendingNode,
        add: impl FnOnce(Result<[f64; 3], &'static str>),
    ) {
        let point = parse_finite_array(&node.fields, "Enter numeric coordinates.");
        add(point);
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

    pub(crate) fn retain_load_cases(&mut self, ids: &[LoadCaseId]) {
        if let Some(id) = self.properties.load_case && !ids.contains(&id) {
            self.properties.load_case = None;
        }
        self.properties.edits.node.retain(|id, _| ids.contains(id));
        self.properties.edits.frame.retain(|id, _| ids.contains(id));
        self.properties.edits.shell.retain(|id, _| ids.contains(id));
        self.properties.edits.error = None;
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

    pub(crate) fn save(
        &mut self,
        selection: (usize, usize, usize),
        loads: &EntityStore<LoadCaseId, LoadCase>,
        on_property: impl FnOnce(PropertyPatch) -> Result<(), &'static str>,
    ) {
        let patch = self.properties.edits.patch(selection, loads);
        let result = patch.and_then(|patch| on_property(patch).map_err(String::from));
        match result {
            Ok(()) => self.properties.edits = Edits::default(),
            Err(error) => self.properties.edits.error = Some(error),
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

    pub(crate) fn active_case<'a>(&self, loads: &'a EntityStore<LoadCaseId, LoadCase>) -> &'a LoadCase {
        self.properties.load_case
            .and_then(|id| loads.get(id))
            .unwrap_or_else(|| loads.values().next().expect("DEAD load case is always present"))
    }

    pub(super) fn set_load_case(&mut self, id: LoadCaseId) {
        self.properties.load_case = Some(id);
    }

    pub(super) fn set_node_coord(&mut self, case: LoadCaseId, coord: LoadCoordSystem) {
        self.properties.edits.node.entry(case).or_default().coord = Some(coord);
    }

    pub(super) fn edit_node_load(&mut self, case: LoadCaseId, index: usize, value: String) {
        self.properties.edits.node.entry(case).or_default().fields[index] = Some(value);
        self.properties.edits.error = None;
    }

    pub(super) fn set_frame_coord(&mut self, case: LoadCaseId, coord: LoadCoordSystem) {
        self.properties.edits.frame.entry(case).or_default().coord = Some(coord);
    }

    pub(super) fn edit_frame_load(&mut self, case: LoadCaseId, index: usize, value: String) {
        self.properties.edits.frame.entry(case).or_default().fields[index] = Some(value);
        self.properties.edits.error = None;
    }

    pub(super) fn set_shell_coord(&mut self, case: LoadCaseId, coord: LoadCoordSystem) {
        self.properties.edits.shell.entry(case).or_default().coord = Some(coord);
    }

    pub(super) fn edit_shell_load(&mut self, case: LoadCaseId, index: usize, value: String) {
        self.properties.edits.shell.entry(case).or_default().fields[index] = Some(value);
        self.properties.edits.error = None;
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
            | Message::SaveProperties => {}
        }
    }
}
