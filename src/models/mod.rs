pub(crate) mod assignments;
pub(crate) mod definitions;
pub(crate) mod edits;
pub(crate) mod geometry;
pub(crate) mod load;
pub(crate) mod output;
pub(crate) mod properties;
pub(crate) mod selection;
pub(crate) mod state;
pub(crate) mod utils;
pub(crate) use utils::{FrameId, NodeId, ShellId};
pub(crate) mod viewport;

use assignments::{FrameAssignment, Restraint, ShellAssignment};
use definitions::{frame_section, material, shell_section};

/// Groups the engineering inputs for one project without UI state or analysis results.
pub(crate) struct ProjectSnapshot {
    pub(crate) nodes: utils::EntityStore<utils::NodeId, geometry::Node>,
    pub(crate) frames: utils::EntityStore<utils::FrameId, geometry::Frame>,
    pub(crate) shells: utils::EntityStore<utils::ShellId, geometry::Shell>,
    pub(crate) materials: utils::EntityStore<material::MaterialId, material::Material>,
    pub(crate) frame_sections: utils::EntityStore<frame_section::FrameSectionId, frame_section::FrameSection>,
    pub(crate) shell_sections: utils::EntityStore<shell_section::ShellSectionId, shell_section::ShellSection>,
    pub(crate) restraints: utils::EntityStore<utils::NodeId, Restraint>,
    pub(crate) frame_properties: utils::EntityStore<utils::FrameId, FrameAssignment>,
    pub(crate) shell_properties: utils::EntityStore<utils::ShellId, ShellAssignment>,
    pub(crate) loads: utils::EntityStore<load::LoadCaseId, load::LoadCase>,
}
