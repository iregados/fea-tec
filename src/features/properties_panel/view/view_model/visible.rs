use super::{
    FrameSectionId, LoadCaseId, LoadEdits, MaterialId, PropertySection, ShellSectionId, ViewModel,
};
use crate::app::state::SelectionState;

pub(crate) enum PendingProperty<'a> {
    Geometry(Option<&'a str>, &'a [Option<String>; 3]),
    Restraint([Option<bool>; 6]),
    NodeLoad(LoadCaseId, &'a LoadEdits<6>),
    FrameLoad(LoadCaseId, &'a LoadEdits<3>),
    ShellLoad(LoadCaseId, &'a LoadEdits<3>),
    NodeLocalAxes(&'a [Option<String>; 3]),
    FrameLocalAxes(bool, Option<&'a str>),
    ShellLocalAxes(&'a str),
    FrameAssignment(Option<&'a str>, Option<MaterialId>, Option<FrameSectionId>),
    ShellAssignment {
        label: Option<&'a str>,
        material: Option<Option<MaterialId>>,
        section: Option<Option<ShellSectionId>>,
    },
}

impl ViewModel {
    pub(crate) fn pending_property(&self, selection: &SelectionState) -> Option<PendingProperty<'_>> {
        let available = PropertySection::available(
            !selection.nodes.is_empty(),
            !selection.frames.is_empty(),
            !selection.shells.is_empty(),
        );
        self.pending(self.active_section(&available))
    }

    pub(in crate::features::properties_panel::view) fn pending(
        &self,
        section: PropertySection,
    ) -> Option<PendingProperty<'_>> {
        let draft = &self.properties;
        let edits = &draft.edits;
        let label = edits.label.as_deref();
        use PendingProperty as Input;
        match section {
            PropertySection::Geometry => {
                (label.is_some() || edits.coordinates.iter().any(Option::is_some))
                    .then_some(Input::Geometry(label, &edits.coordinates))
            }
            PropertySection::Restraint => edits.dofs.map(Input::Restraint),
            PropertySection::NodeLoad => Some(Input::NodeLoad(draft.load_case?, edits.node.as_ref()?)),
            PropertySection::FrameLoad => Some(Input::FrameLoad(draft.load_case?, edits.frame.as_ref()?)),
            PropertySection::ShellLoad => Some(Input::ShellLoad(draft.load_case?, edits.shell.as_ref()?)),
            PropertySection::NodeLocalAxes => edits.node_axes.iter().any(Option::is_some)
                .then_some(Input::NodeLocalAxes(&edits.node_axes)),
            PropertySection::FrameLocalAxes => (edits.frame_invert || edits.frame_roll.is_some())
                .then_some(Input::FrameLocalAxes(edits.frame_invert, edits.frame_roll.as_deref())),
            PropertySection::ShellLocalAxes => edits.shell_angle.as_deref().map(Input::ShellLocalAxes),
            PropertySection::FrameAssignment => {
                (label.is_some() || edits.frame_material.is_some() || edits.frame_section.is_some())
                    .then_some(Input::FrameAssignment(label, edits.frame_material, edits.frame_section))
            }
            PropertySection::ShellAssignment => {
                let label = label.filter(|_| !draft.shell_geometry_collapsed);
                let material = edits.shell_material.filter(|_| !draft.shell_assignment_collapsed);
                let section = edits.shell_section.filter(|_| !draft.shell_assignment_collapsed);
                (label.is_some() || material.is_some() || section.is_some())
                    .then_some(Input::ShellAssignment { label, material, section })
            }
        }
    }
}
