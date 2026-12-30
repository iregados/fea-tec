use super::{Model, Node, labels};
use std::collections::BTreeMap;
use crate::models::material::Material;
use crate::models::shell_property::ShellProperty;
use crate::models::shell_section::ShellSectionLibrary;

pub(crate) struct ShellContext<'a> {
    pub(crate) properties: &'a BTreeMap<usize, ShellProperty>,
    pub(crate) materials: &'a [Material],
    pub(crate) sections: &'a ShellSectionLibrary,
}

/// Perimeter winding follows the shell normal. Only duplicate detection sorts corners.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ShellNodes {
    Triangle([usize; 3]),
    Quad([usize; 4]),
}

impl ShellNodes {
    pub(crate) fn indices(&self) -> &[usize] {
        match self {
            Self::Triangle(ids) => ids,
            Self::Quad(ids) => ids,
        }
    }

    pub(crate) fn map(self, f: impl FnMut(usize) -> usize) -> Self {
        match self {
            Self::Triangle(ids) => Self::Triangle(ids.map(f)),
            Self::Quad(ids) => Self::Quad(ids.map(f)),
        }
    }

    pub(crate) fn sorted(mut self) -> Self {
        match &mut self {
            Self::Triangle(ids) => ids.sort_unstable(),
            Self::Quad(ids) => ids.sort_unstable(),
        }
        self
    }

    pub(crate) fn has_duplicates(self) -> bool {
        match self {
            Self::Triangle([a, b, c]) => a == b || a == c || b == c,
            Self::Quad([a, b, c, d]) => a == b || a == c || a == d || b == c || b == d || c == d,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Shell {
    pub(crate) label: String,
    pub(crate) nodes: ShellNodes,
    pub(crate) local_axes: super::Axes,
    pub(crate) angle_deg: f64,
}

impl Shell {
    pub(crate) fn corner_average(&self, nodes: &[Node]) -> [f64; 3] {
        let ids = self.nodes.indices();
        std::array::from_fn(|i| {
            ids.iter().map(|&j| nodes[j].position[i]).sum::<f64>() / ids.len() as f64
        })
    }

    pub(crate) fn new(
        label: String,
        nodes: ShellNodes,
        angle_deg: f64,
        property: Option<&ShellProperty>,
        points: &[Node],
        materials: &[Material],
        sections: &ShellSectionLibrary,
    ) -> Result<Self, &'static str> {
        if label.trim().is_empty() {
            return Err("Enter a shell label.");
        }
        let changes = super::Positions::new();
        let (nodes, local_axes) = nodes.oriented_axes(points, &changes, angle_deg)?;
        let shell = Self { label, nodes, angle_deg, local_axes };
        shell.validate(property, points, materials, sections, &changes)?;
        Ok(shell)
    }

    pub(crate) fn validate(
        &self,
        property: Option<&ShellProperty>,
        nodes: &[Node],
        materials: &[Material],
        sections: &ShellSectionLibrary,
        changes: &super::Positions,
    ) -> Result<(), &'static str> {
        crate::eng::fem_solver::api::validate::shell(self, property, nodes, materials, sections, changes)
    }
}

impl Model {
    pub(crate) fn shell_label(&self, index: usize, value: &str) -> Result<String, &'static str> {
        let shells = self.shells.lock_ref();
        labels::validate(index, value, shells.iter().map(|s| s.label.as_str()))
    }

    pub(crate) fn apply_shell_properties(&self, changes: &BTreeMap<usize, Shell>) {
        if changes.is_empty() {
            return;
        }
        let mut shells = self.shells.lock_mut();
        for (&i, shell) in changes {
            shells[i].clone_from(shell);
        }
        self.bump_compaction(None, None, changes.keys().next().copied());
    }

    pub(crate) fn pick_shell(&self, commit: impl FnOnce(ShellNodes) -> Result<(), &'static str>) {
        let mut draft = self.draft.lock_mut();
        let Some(id) = draft.cursor.and_then(|pick| pick.node) else {
            draft.shell_error = Some("Snap to an existing node.");
            return;
        };
        draft.shell_error = None;
        let face = match draft.shell_corners.as_slice() {
            &[a, b, c] if id == a => ShellNodes::Triangle([a, b, c]),
            corners if corners.contains(&id) => {
                draft.shell_error = Some("Choose a different corner.");
                return;
            }
            &[a, b, c] => ShellNodes::Quad([a, b, c, id]),
            _ => {
                draft.shell_corners.push(id);
                return;
            }
        };
        drop(draft);
        match commit(face) {
            Ok(()) => self.cancel_creation(),
            Err(error) => self.draft.lock_mut().shell_error = Some(error),
        }
    }

    pub(crate) fn place_shell(
        &self,
        corners: ShellNodes,
        property: Option<&ShellProperty>,
        materials: &[Material],
        sections: &ShellSectionLibrary,
    ) -> Result<(), &'static str> {
        let nodes = self.nodes.lock_ref();
        let mut shells = self.shells.lock_mut();
        let key = corners.sorted();
        if shells.iter().any(|s| s.nodes.sorted() == key) {
            return Err("A shell already connects these nodes.");
        }
        let label = labels::default_label(shells.iter().map(|s| s.label.as_str()));
        shells.push(Shell::new(label, corners, 0.0, property, &nodes, materials, sections)?);
        Ok(())
    }
}
