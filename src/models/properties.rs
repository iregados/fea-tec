use crate::models::assignments::Restraint;
use crate::models::definitions::frame_section::FrameSectionId;
use crate::models::definitions::material::MaterialId;
use crate::models::definitions::shell_section::ShellSectionId;
use crate::models::load::{
    FrameLoadPatch, LoadCaseId, LoadCoordSystem, NodeLoadPatch, ShellLoadPatch,
};

/// Changes submitted together for the selected geometry.
#[derive(Default)]
pub(crate) struct PropertyPatch {
    pub(crate) position: [Option<f64>; 3],
    pub(crate) label: Option<String>,
    pub(crate) restraint: Option<Restraint>,
    pub(crate) node_axes: [Option<f64>; 3],
    pub(crate) frame_material: Option<MaterialId>,
    pub(crate) frame_section: Option<FrameSectionId>,
    // Outer None preserves each selected shell's value. Some(None) clears it.
    pub(crate) shell_material: Option<Option<MaterialId>>,
    pub(crate) shell_section: Option<Option<ShellSectionId>>,
    pub(crate) shell_angle: Option<f64>,
    pub(crate) frame_axes: Option<(bool, Option<f64>)>,
    pub(crate) node_loads: Vec<(LoadCaseId, NodeLoadPatch)>,
    pub(crate) frame_loads: Vec<(LoadCaseId, FrameLoadPatch)>,
    pub(crate) shell_loads: Vec<(LoadCaseId, ShellLoadPatch)>,
}

/// A property shared by all selected objects, mixed or absent.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum SelectionValue<T> {
    None,
    Same(T),
    Mixed,
}

/// Common load components and coordinate system across selected objects.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LoadSummary<const N: usize> {
    pub(crate) coord: Option<LoadCoordSystem>,
    pub(crate) values: [Option<f64>; N],
}
