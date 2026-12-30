pub(crate) mod deformed;
pub(crate) mod frame_property;
pub(crate) mod frame_section;
pub(crate) mod geometry;
pub(crate) mod frame_force;
pub(crate) mod load;
pub(crate) mod material;
pub(crate) mod restraint;
pub(crate) mod shell_force;
pub(crate) mod shell_property;
pub(crate) mod shell_section;
pub(crate) mod selection;
pub(crate) mod viewport_info;
pub(crate) mod visibility;

pub(crate) struct ProjectSnapshot {
    pub(crate) nodes: Vec<geometry::Node>,
    pub(crate) frames: Vec<geometry::Frame>,
    pub(crate) shells: Vec<geometry::Shell>,
    pub(crate) materials: Vec<material::Material>,
    pub(crate) frame_sections: Vec<frame_section::FrameSection>,
    pub(crate) shell_sections: shell_section::ShellSectionLibrary,
    pub(crate) restraints: restraint::RestraintMap,
    pub(crate) frame_properties: std::collections::BTreeMap<usize, frame_property::FrameProperty>,
    pub(crate) shell_properties: std::collections::BTreeMap<usize, shell_property::ShellProperty>,
    pub(crate) loads: load::LoadState,
}

impl ProjectSnapshot {
    pub(crate) fn shell_corner_count(&self) -> usize {
        self.shells.iter().map(|s| s.nodes.indices().len()).sum()
    }
}

/// Reserve the original IDs even after a draft is deleted. Reusing one before
/// Save would transfer the deleted definition's assignments to the new draft.
pub(crate) struct DefinitionIds {
    original: std::collections::HashSet<u64>,
    candidates: std::ops::RangeInclusive<u64>,
}

impl DefinitionIds {
    pub(crate) fn new(ids: impl Iterator<Item = u64>) -> Self {
        Self { original: ids.collect(), candidates: 1..=u64::MAX }
    }

    pub(crate) fn allocate(&mut self) -> Option<u64> {
        self.candidates.find(|id| !self.original.contains(id))
    }
}

pub(crate) fn next_name<'a>(prefix: &str, names: impl Iterator<Item = &'a str>) -> String {
    let next = names
        .filter_map(|name| {
            let (label, number) = name.trim().rsplit_once(' ')?;
            if !label.eq_ignore_ascii_case(prefix) {
                return None;
            }
            number.parse::<u64>().ok()?.checked_add(1)
        })
        .max()
        .unwrap_or(1);
    format!("{prefix} {next}")
}
