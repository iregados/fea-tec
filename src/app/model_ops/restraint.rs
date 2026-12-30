use std::collections::BTreeMap;

use super::super::App;
use crate::features::properties_panel::RestraintEdit;
use crate::models::restraint::Restraint;

impl App {
    pub(super) fn apply_restraint_edit(&self, nodes: &[usize], edit: Option<RestraintEdit>) {
        if let Some(restraint) = edit {
            match restraint {
                RestraintEdit::Set(dofs) => self.restraints.assign(nodes, dofs),
                RestraintEdit::Clear => self.restraints.clear(nodes),
            }
        }
    }

    pub(super) fn snapshot_restraints(
        &self,
        nodes: &[usize],
        include: bool,
    ) -> BTreeMap<usize, Option<Restraint>> {
        if !include {
            return BTreeMap::new();
        }
        self.restraints.snapshot(nodes)
    }
}
