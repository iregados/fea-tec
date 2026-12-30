mod shell;

use std::collections::BTreeMap;
use std::fmt;

use futures_signals::signal::{Mutable, ReadOnlyMutable, Signal};

use super::super::domain::{
    PropertySection, coordinate_patch, coordinates, parse_frame_load_patch, parse_nodal_load_patch,
    parse_shell_load_patch,
};
use crate::models::geometry::{Draft, parse_angle, parse_node_axes_patch};
use crate::models::load::{CoordSystem, FrameLoadPatch, LoadCase, LoadCaseId, LoadState, NodalLoadPatch, ShellLoadPatch};
use crate::models::material::MaterialId;
use crate::models::restraint::Restraint;
use crate::models::frame_section::FrameSectionId;
use crate::models::shell_section::{ShellSectionId, ShellSectionLibrary};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RestraintEdit {
    Set([Option<bool>; 6]),
    Clear,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum LoadEdit<P> {
    Set(P),
    Clear,
}

#[derive(Default)]
pub(crate) struct PropertyPatch {
    pub(crate) position: [Option<f64>; 3],
    pub(crate) label: Option<String>,
    pub(crate) restraint: Option<RestraintEdit>,
    pub(crate) node_axes: [Option<f64>; 3],
    pub(crate) frame_material: Option<MaterialId>,
    pub(crate) frame_section: Option<FrameSectionId>,
    // Outer None preserves each selected shell's value. Some(None) clears it.
    pub(crate) shell_material: Option<Option<MaterialId>>,
    pub(crate) shell_section: Option<Option<ShellSectionId>>,
    pub(crate) shell_angle: Option<f64>,
    pub(crate) frame_axes: Option<(bool, Option<f64>)>,
    pub(crate) nodal_loads: Vec<(LoadCaseId, LoadEdit<NodalLoadPatch>)>,
    pub(crate) frame_loads: Vec<(LoadCaseId, LoadEdit<FrameLoadPatch>)>,
    pub(crate) shell_loads: Vec<(LoadCaseId, LoadEdit<ShellLoadPatch>)>,
}

pub(super) struct LoadEdits<const N: usize> {
    pub(super) coord: Option<CoordSystem>,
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
    pub(super) dofs: [Option<bool>; 6],
    pub(super) nodal: BTreeMap<LoadCaseId, LoadEdits<6>>,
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
            || self.dofs.iter().any(Option::is_some)
            || !self.nodal.is_empty()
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
        loads: &LoadState,
    ) -> Result<PropertyPatch, String> {
        // Validate every case before the first model write, including inactive sections.
        let case_name = |id: LoadCaseId| {
            loads.case(id).map_or("Load", |c| c.name.as_str())
        };
        let mut nodal_loads = Vec::new();
        for (&case, edit) in &self.nodal {
            let patch = parse_nodal_load_patch(edit.coord, &edit.fields)
                .map_err(|error| format!("Nodal load ({}) — {error}", case_name(case)))?;
            let action = if patch.values == [Some(0.0); 6] {
                LoadEdit::Clear
            } else {
                LoadEdit::Set(patch)
            };
            nodal_loads.push((case, action));
        }
        let mut frame_loads = Vec::new();
        for (&case, edit) in &self.frame {
            let patch = parse_frame_load_patch(edit.coord, &edit.fields)
                .map_err(|error| format!("Frame load ({}) — {error}", case_name(case)))?;
            let action = if patch.values == [Some(0.0); 3] {
                LoadEdit::Clear
            } else {
                LoadEdit::Set(patch)
            };
            frame_loads.push((case, action));
        }
        let mut shell_loads = Vec::new();
        for (&case, edit) in &self.shell {
            let patch = parse_shell_load_patch(edit.coord, &edit.fields)
                .map_err(|error| format!("Shell load ({}) — {error}", case_name(case)))?;
            let action = if patch.values == [Some(0.0); 3] {
                LoadEdit::Clear
            } else {
                LoadEdit::Set(patch)
            };
            shell_loads.push((case, action));
        }
        let node_axes = parse_node_axes_patch(&self.node_axes)
            .map_err(|error| format!("Node axes — {error}"))?;
        let shell_angle = self.shell_angle.as_deref().map(parse_angle).transpose()
            .map_err(|error| format!("Shell axes — {error}"))?;
        let frame_roll = self.frame_roll.as_deref()
            .map(parse_angle)
            .transpose()
            .map_err(|error| format!("Frame axes — {error}"))?;
        let position = coordinate_patch(&self.coordinates)?;
        let restraint = if self.dofs == [Some(false); 6] {
            Some(RestraintEdit::Clear)
        } else if self.dofs.iter().any(Option::is_some) {
            Some(RestraintEdit::Set(self.dofs))
        } else {
            None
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
            nodal_loads,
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

#[derive(Default)]
pub(crate) struct ViewModel {
    active_section: Mutable<PropertySection>,
    default_frame_material: Mutable<Option<MaterialId>>,
    default_shell_material: Mutable<Option<MaterialId>>,
    default_shell_section: Mutable<Option<ShellSectionId>>,
    default_frame_section: Mutable<Option<FrameSectionId>>,
    properties: Mutable<PropertiesDraft>,
}

impl ViewModel {
    pub(crate) fn changes(&self) -> impl Signal<Item = ()> + use<> {
        futures_signals::map_ref! {
            let _properties = self.properties.signal_ref(|_| ()),
            let _active_section = self.active_section.signal(),
            let _default_mat = self.default_frame_material.signal_ref(|_| ()),
            let _shell_mat = self.default_shell_material.signal(),
            let _shell_section = self.default_shell_section.signal(),
            let _default_sec = self.default_frame_section.signal_ref(|_| ()) => ()
        }
    }

    pub(super) fn active_section(&self, available: &[PropertySection]) -> PropertySection {
        let current = self.active_section.get();
        if available.contains(&current) {
            current
        } else {
            available.first().copied().unwrap_or(current)
        }
    }

    pub(super) fn select_section(&self, section: PropertySection) {
        self.active_section.set_neq(section);
    }

    pub(super) fn set_default_shell_section(&self, id: Option<ShellSectionId>) {
        self.default_shell_section.set_neq(id);
    }

    pub(crate) fn retain_shell_sections(&self, sections: &ShellSectionLibrary) {
        if self.default_shell_section.get().is_some_and(|id| !sections.iter().any(|s| s.id == id)) {
            self.default_shell_section.set_neq(None);
        }
        let mut draft = self.properties.lock_mut();
        if let Some(Some(id)) = draft.edits.shell_section
            && !sections.iter().any(|s| s.id == id)
        {
            draft.edits.shell_section = None;
            draft.edits.error = None;
        }
    }

    pub(super) fn set_default_shell_material(&self, id: MaterialId) {
        self.default_shell_material.set_neq(Some(id));
    }

    pub(crate) fn shell_defaults(&self) -> (Option<MaterialId>, Option<ShellSectionId>) {
        (self.default_shell_material.get(), self.default_shell_section.get())
    }

    pub(crate) fn frame_defaults(&self) -> (Option<MaterialId>, Option<FrameSectionId>) {
        (self.default_frame_material.get(), self.default_frame_section.get())
    }

    pub(super) fn set_default_frame_material(&self, id: Option<MaterialId>) {
        self.default_frame_material.set_neq(id);
    }

    pub(super) fn set_default_frame_section(&self, id: Option<FrameSectionId>) {
        self.default_frame_section.set_neq(id);
    }

    pub(super) fn submit(
        &self,
        draft: &ReadOnlyMutable<Draft>,
        add: impl Fn(Result<[f64; 3], &'static str>),
    ) {
        let point = coordinates(&draft.lock_ref().fields);
        add(point);
    }

    pub(super) fn properties_draft(&self) -> impl std::ops::Deref<Target = PropertiesDraft> + '_ {
        self.properties.lock_ref()
    }

    pub(crate) fn selection_changed(&self) {
        self.properties.lock_mut().edits = Edits::default();
    }

    pub(crate) fn reset_for_model(&self) {
        self.active_section.set_neq(PropertySection::default());
        self.default_frame_material.set_neq(None);
        self.default_shell_material.set_neq(None);
        self.default_shell_section.set_neq(None);
        self.default_frame_section.set_neq(None);
        *self.properties.lock_mut() = PropertiesDraft::default();
    }

    pub(crate) fn retain_load_cases(&self, ids: &[LoadCaseId]) {
        let mut draft = self.properties.lock_mut();
        if let Some(id) = draft.load_case && !ids.contains(&id) {
            draft.load_case = None;
        }
        draft.edits.nodal.retain(|id, _| ids.contains(id));
        draft.edits.frame.retain(|id, _| ids.contains(id));
        draft.edits.shell.retain(|id, _| ids.contains(id));
        draft.edits.error = None;
    }

    pub(crate) fn retain_materials(&self, ids: &[MaterialId]) {
        if self.default_shell_material.get().is_some_and(|id| !ids.contains(&id)) {
            self.default_shell_material.set_neq(None);
        }
        let mut default_mat = self.default_frame_material.lock_mut();
        if let Some(id) = *default_mat && !ids.contains(&id) {
            *default_mat = None;
        }
        let mut draft = self.properties.lock_mut();
        if let Some(id) = draft.edits.frame_material && !ids.contains(&id) {
            draft.edits.frame_material = None;
        }
        if let Some(Some(id)) = draft.edits.shell_material && !ids.contains(&id) {
            draft.edits.shell_material = None;
            draft.edits.error = None;
        }
    }

    pub(crate) fn retain_frame_sections(&self, ids: &[FrameSectionId]) {
        let mut default_sec = self.default_frame_section.lock_mut();
        if let Some(id) = *default_sec && !ids.contains(&id) {
            *default_sec = None;
        }
        let mut draft = self.properties.lock_mut();
        if let Some(id) = draft.edits.frame_section && !ids.contains(&id) {
            draft.edits.frame_section = None;
        }
    }

    pub(super) fn save(
        &self,
        loads: &LoadState,
        on_property: &impl Fn(PropertyPatch) -> Result<(), &'static str>,
    ) {
        let patch = self.properties.lock_ref().edits.patch(loads);
        let result = patch.and_then(|patch| on_property(patch).map_err(String::from));
        let mut draft = self.properties.lock_mut();
        match result {
            Ok(()) => draft.edits = Edits::default(),
            Err(error) => draft.edits.error = Some(error),
        }
    }

    pub(super) fn edit_label(&self, value: String) {
        let mut draft = self.properties.lock_mut();
        draft.edits.label = Some(value);
        draft.edits.error = None;
    }

    pub(super) fn edit_coordinate(&self, axis: usize, value: String) {
        let mut draft = self.properties.lock_mut();
        draft.edits.coordinates[axis] = Some(value);
        draft.edits.error = None;
    }

    pub(super) fn toggle_restraint_dof(&self, index: usize, checked: bool) {
        self.properties.lock_mut().edits.dofs[index] = Some(checked);
    }

    pub(super) fn set_restraint_preset(&self, restraint: Restraint) {
        self.properties.lock_mut().edits.dofs = std::array::from_fn(|i| Some(restraint.get(i)));
    }

    pub(super) fn edit_frame_material(&self, id: MaterialId) {
        self.properties.lock_mut().edits.frame_material = Some(id);
    }

    pub(super) fn edit_frame_section(&self, id: FrameSectionId) {
        self.properties.lock_mut().edits.frame_section = Some(id);
    }

    pub(crate) fn active_case<'a>(&self, loads: &'a LoadState) -> &'a LoadCase {
        self.properties.lock_ref().load_case
            .and_then(|id| loads.case(id))
            .unwrap_or(&loads.cases[0]) // DEAD is always present.
    }

    pub(super) fn set_load_case(&self, id: LoadCaseId) {
        self.properties.lock_mut().load_case = Some(id);
    }

    pub(super) fn set_nodal_coord(&self, case: LoadCaseId, coord: CoordSystem) {
        self.properties.lock_mut().edits.nodal.entry(case).or_default().coord = Some(coord);
    }

    pub(super) fn edit_nodal_load(&self, case: LoadCaseId, index: usize, value: String) {
        let mut draft = self.properties.lock_mut();
        draft.edits.nodal.entry(case).or_default().fields[index] = Some(value);
        draft.edits.error = None;
    }

    pub(super) fn set_frame_coord(&self, case: LoadCaseId, coord: CoordSystem) {
        self.properties.lock_mut().edits.frame.entry(case).or_default().coord = Some(coord);
    }

    pub(super) fn edit_frame_load(&self, case: LoadCaseId, index: usize, value: String) {
        let mut draft = self.properties.lock_mut();
        draft.edits.frame.entry(case).or_default().fields[index] = Some(value);
        draft.edits.error = None;
    }

    pub(super) fn set_shell_coord(&self, case: LoadCaseId, coord: CoordSystem) {
        self.properties.lock_mut().edits.shell.entry(case).or_default().coord = Some(coord);
    }

    pub(super) fn edit_shell_load(&self, case: LoadCaseId, index: usize, value: String) {
        let mut draft = self.properties.lock_mut();
        draft.edits.shell.entry(case).or_default().fields[index] = Some(value);
        draft.edits.error = None;
    }

    pub(super) fn edit_node_angle(&self, axis: usize, value: String) {
        let mut draft = self.properties.lock_mut();
        draft.edits.node_axes[axis] = Some(value);
        draft.edits.error = None;
    }

    pub(super) fn reset_node_axes(&self) {
        let mut draft = self.properties.lock_mut();
        draft.edits.node_axes = std::array::from_fn(|_| Some(String::new()));
        draft.edits.error = None;
    }

    pub(super) fn set_frame_invert(&self, invert: bool) {
        self.properties.lock_mut().edits.frame_invert = invert;
    }

    pub(super) fn edit_frame_roll(&self, value: String) {
        let mut draft = self.properties.lock_mut();
        draft.edits.frame_roll = Some(value);
        draft.edits.error = None;
    }
}
