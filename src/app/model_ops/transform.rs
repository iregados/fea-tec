use super::App;
use crate::features::transform::{self, TransformPlan, Translation};
use crate::models::geometry::ShellContext;

impl App {
    pub(in crate::app) fn delete_selection(&self) {
        let selection = self.selection.model(self.model.draft());
        transform::delete_selected(&selection, |nodes, frames, shells| {
            if let Some(edit) = self.remove_geometry(nodes, frames, shells) {
                self.record_edit(edit);
            }
        });
    }

    pub(crate) fn divide_frames(&self, division: transform::Division) -> Result<(), &'static str> {
        if self.locker.locked() {
            return Err("Unlock the model before editing.");
        }
        let geometry = self.model.geometry();
        let selection = self.selection.model(self.model.draft());
        let plan = transform::plan_division(
            &geometry.nodes.lock_ref(),
            &geometry.frames.lock_ref(),
            &selection.frames.lock_ref(),
            division,
        )?;
        let before = self.geometry_size();
        self.model.apply_copy(plan.nodes, plan.frames, Vec::new());
        self.model.restore_frame_axes(&plan.after);
        self.frame_properties.copy_frames(&plan.copies);
        self.loads.copy_geometry(&plan.copies);
        self.record_division(before, plan.before, plan.after);
        self.tools.cancel();
        self.selection.clear();
        self.properties.selection_changed();
        Ok(())
    }

    pub(crate) fn apply_transform(
        &self,
        action: Translation,
        delta: [f64; 3],
    ) -> Result<(), &'static str> {
        if self.locker.locked() {
            return Err("Unlock the model before editing.");
        }
        let selection = self.selection.model(self.model.draft());
        let original = self.geometry_size();

        let plan = {
            let shell_props_ref = self.shell_properties.items();
            let shell_props = shell_props_ref.lock_ref();
            let materials_ref = self.materials.items();
            let materials = materials_ref.lock_ref();
            let shell_sections = self.shell_sections.lock_ref();
            let shells_ctx = ShellContext {
                properties: &shell_props,
                materials: &materials,
                sections: &shell_sections,
            };

            let plan = transform::plan(
                &self.model.geometry(),
                &selection,
                action,
                delta,
                &shells_ctx,
            )?;
            if let TransformPlan::Move { after, .. } = &plan {
                self.model.move_nodes(after, &shells_ctx)?;
            }
            plan
        };

        match plan {
            TransformPlan::Move { before, after } => {
                self.record_positions(before, after);
                self.properties.selection_changed();
                self.transform.reset();
                self.tools.cancel();
            }
            TransformPlan::MoveMerge(merged) => self.commit_move_merge(original, merged),
            TransformPlan::Copy { nodes, frames, shells, copies } => {
                self.model.apply_copy(nodes, frames, shells);
                self.frame_properties.copy_frames(&copies);
                self.shell_properties.copy_shells(&copies);
                self.restraints.copy_nodes(&copies);
                self.loads.copy_geometry(&copies);
                self.record_added(original);
                self.properties.selection_changed();
                self.transform.reset();
                self.tools.cancel();
            }
        }
        Ok(())
    }
}
