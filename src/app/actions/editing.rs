use crate::app::{App, state::SelectionState};
use crate::core::domain::transform::Division;
use crate::edit::{History, Target, model_ops};
use crate::features::action_toolbar::Tool;

impl App {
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

    /// Undo one edit and invalidate affected geometry and results.
    pub(in crate::app) fn undo(&mut self) {
        if self.history.availability().0 {
            let before = self.geometry_counts();
            self.edit(|model, history| history.undo(model));
            self.after_replay(before);
        }
    }

    /// Reapply one edit and refresh affected UI state.
    pub(in crate::app) fn redo(&mut self) {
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

    /// Commit the selected elements' property changes together.
    pub(in crate::app) fn save_properties(&mut self) {
        let selected = self.selection.model();
        let selection = (selected.nodes.len(), selected.frames.len(), selected.shells.len());
        let loads = self.assignments.loads.clone();
        let mut props = std::mem::take(&mut self.properties);
        props.save(selection, &loads, |edits| {
            if self.locker.locked() {
                return Err("Unlock the model before editing.");
            }
            self.edit(|model, history| {
                model_ops::save_element_properties(
                    model, history, &selected.nodes, &selected.frames, &selected.shells, edits,
                )
            })
        });
        self.properties = props;
    }

    /// Resolve the current pick or typed displacement without changing history.
    pub(in crate::app) fn preview_displacement(&self, point: Option<[f64; 3]>) -> Option<[f64; 3]> {
        let form = self.transform.form();
        if self.transform.is_picking() {
            Some(model_ops::point_displacement(form.base?, point?))
        } else {
            model_ops::displacement(&form.fields).ok()
        }
    }

    /// Submit the displacement entered in the transform form.
    pub(in crate::app) fn submit_transform_fields(&mut self) {
        self.submit_transform(model_ops::displacement(&self.transform.form().fields));
    }

    /// Submit the active division settings.
    pub(in crate::app) fn submit_division(&mut self) {
        let mut tr = std::mem::take(&mut self.transform);
        tr.submit_divide(|d| self.divide_frames(d));
        self.transform = tr;
    }

    /// Clear stale picks and selection after a successful deletion.
    pub(in crate::app) fn delete_selection(&mut self) {
        let selected = self.selection.model();
        if selected.is_empty() {
            return;
        }
        let removed = self.edit(|model, history| {
            model_ops::delete_selection(
                model, history, &selected.nodes, &selected.frames, &selected.shells,
            )
        });
        if let Some(nodes) = removed {
            self.clear_deleted_picks(&nodes);
            self.geometry_reindexed();
        }
    }

    /// Read the current selection after checking the edit lock.
    fn prepare_transform(&self) -> Result<SelectionState, &'static str> {
        if self.locker.locked() {
            return Err("Unlock the model before editing.");
        }
        Ok(self.selection.model())
    }

    /// Store the first snap or submit the displacement on the second snap.
    pub(in crate::app) fn pick_transform_point(&mut self) {
        let Some(point) = self.cad.cursor().and_then(|cursor| cursor.world) else {
            self.transform.set_error("Snap to a node, orbit the view or enter a displacement.");
            return;
        };
        if let Some(base) = self.transform.form().base {
            self.submit_transform(Ok(model_ops::point_displacement(base, point)));
        } else {
            self.transform.set_base(point);
        }
    }

    /// Show validation or edit failures without discarding the draft.
    fn submit_transform(&mut self, delta: Result<[f64; 3], &'static str>) {
        if let Err(error) = delta.and_then(|delta| self.apply_transform(delta)) {
            self.transform.set_error(error);
        }
    }

    /// Commit the active tool and refresh picks affected by a merge.
    fn apply_transform(&mut self, delta: [f64; 3]) -> Result<(), &'static str> {
        let selection = self.prepare_transform()?;
        let merged = match self.tools.selection() {
            Some(Tool::Move) => self.edit(|model, history| {
                model_ops::move_selection(model, history, &selection, delta)
            })?,
            Some(Tool::Copy) => {
                let count = model_ops::copy_count(&self.transform.form().count)?;
                self.edit(|model, history| {
                    model_ops::copy_selection(model, history, &selection, delta, count)
                })?;
                None
            }
            Some(Tool::Node | Tool::Frame | Tool::Shell | Tool::Divide) | None => return Ok(()),
        };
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
    fn divide_frames(&mut self, division: Division) -> Result<(), &'static str> {
        let selection = self.prepare_transform()?;
        self.edit(|model, history| {
            model_ops::divide_frames(model, history, &selection.frames, division)
        })?;
        self.tools.cancel();
        self.selection.clear();
        self.properties.selection_changed();
        Ok(())
    }

    /// Report which history actions are available.
    pub(crate) fn history_availability(&self) -> (bool, bool) {
        self.history.availability()
    }

    /// Refresh tools and selection after structural edits.
    fn geometry_reindexed(&mut self) {
        self.cancel_transform();
        self.tree.geometry_removed();
        self.selection.clear();
        self.properties.selection_changed();
    }

    /// Expose only nonzero displacements that can be drawn in the viewport.
    pub(crate) fn transform_preview(&self, point: Option<[f64; 3]>) -> Option<[f64; 3]> {
        let delta = self.preview_displacement(point)?;
        (delta != [0.0; 3] && delta.iter().all(|&v| (v as f32).is_finite())).then_some(delta)
    }
}
