use super::App;
use crate::core::domain::transform::{Division, Translation};
use crate::edit::{History, Target, model_ops};
use crate::features::transform::delete_selected;
use crate::models::state::SelectionState;

impl App {
    /// Report which history actions are available.
    pub(crate) fn history_availability(&self) -> (bool, bool) {
        self.history.availability()
    }

    /// Return the current model revision.
    pub(crate) fn model_revision(&self) -> u64 {
        self.history.revision()
    }

    /// Undo one edit and invalidate affected geometry and results.
    pub(crate) fn undo(&mut self) {
        if self.history.availability().0 {
            let before = self.geometry_counts();
            self.edit(|model, history| history.undo(model));
            self.after_replay(before);
        }
    }

    /// Reapply one edit and refresh affected UI state.
    pub(crate) fn redo(&mut self) {
        if self.history.availability().1 {
            let before = self.geometry_counts();
            self.edit(|model, history| history.redo(model));
            self.after_replay(before);
        }
    }

    /// Track additions and removals independently of Arc ownership.
    fn geometry_counts(&self) -> (usize, usize, usize) {
        (self.geometry.nodes.len(), self.geometry.frames.len(), self.geometry.shells.len())
    }

    /// Clear stale picks after structural changes and reset placement.
    fn after_replay(&mut self, before: (usize, usize, usize)) {
        if before != self.geometry_counts() {
            self.geometry_reindexed();
        }
        self.cancel_creation();
    }

    /// Invalidate results only when an edit or replay advances history.
    pub(super) fn edit<R>(&mut self, apply: impl FnOnce(&mut Target<'_>, &mut History) -> R) -> R {
        let before = self.history.revision();
        let mut target = Target {
            geometry: &mut self.geometry,
            definitions: &mut self.definitions,
            assignments: &mut self.assignments,
        };
        let result = apply(&mut target, &mut self.history);
        if self.history.revision() != before {
            self.clear_results();
        }
        result
    }

    /// Clear picks and refresh the selection after an actual deletion.
    pub(super) fn delete_selection(&mut self) {
        delete_selected(&self.selection.model(), |nodes, frames, shells| {
            let removed = self.edit(|model, history| {
                model_ops::delete_selection(model, history, nodes, frames, shells)
            });
            if let Some(nodes) = removed {
                self.clear_deleted_picks(&nodes);
                self.geometry_reindexed();
            }
        });
    }

    /// Read the current selection after checking the edit lock.
    fn prepare_transform(&self) -> Result<SelectionState, &'static str> {
        if self.locker.locked() {
            return Err("Unlock the model before editing.");
        }
        Ok(self.selection.model())
    }

    /// Finish the active tool and refresh picks affected by a merge.
    pub(super) fn apply_transform(
        &mut self,
        action: Translation,
        delta: [f64; 3],
    ) -> Result<(), &'static str> {
        let selection = self.prepare_transform()?;
        let merged = self.edit(|model, history| {
            model_ops::apply_transform(model, history, &selection, action, delta)
        })?;
        if let Some(nodes) = merged {
            self.clear_deleted_picks(&nodes);
            self.geometry_reindexed();
        } else {
            self.properties.selection_changed();
            self.transform.reset();
            self.tools.cancel();
        }
        Ok(())
    }

    /// Clear the frame selection after a successful division.
    pub(super) fn divide_frames(&mut self, division: Division) -> Result<(), &'static str> {
        let selection = self.prepare_transform()?;
        self.edit(|model, history| {
            model_ops::divide_frames(model, history, &selection.frames, division)
        })?;
        self.tools.cancel();
        self.selection.clear();
        self.properties.selection_changed();
        Ok(())
    }
}
