use super::super::App;
use super::{Edit, Removed, Size};
use crate::models::geometry::MergedMove;

pub(in super::super) struct MoveMerge {
    before: Size,
    after: Size,
    geometry: MergedMove,
    removed: Option<Removed>,
}

impl App {
    pub(in super::super) fn commit_move_merge(&self, before: Size, geometry: MergedMove) {
        let removed = self.remove_assignments(self.model.apply_merged_move(&geometry));
        self.record_edit(Edit::MoveMerge(Box::new(MoveMerge {
            before,
            after: self.geometry_size(),
            geometry,
            removed: Some(removed),
        })));
        self.geometry_reindexed();
    }

    pub(super) fn reverse_move_merge(&self, edit: &mut MoveMerge) -> Result<(), &'static str> {
        if let Some(removed) = &mut edit.removed {
            if self.geometry_size() != edit.after {
                return Err("Cannot undo the move because the geometry has changed.");
            }
            self.restore_removed(removed)?;
            self.model.undo_merged_move(&edit.geometry);
            edit.removed = None;
        } else {
            if self.geometry_size() != edit.before {
                return Err("Cannot redo the move because the geometry has changed.");
            }
            let deleted = self.model.apply_merged_move(&edit.geometry);
            edit.removed = Some(self.remove_assignments(deleted));
        }
        self.geometry_reindexed();
        Ok(())
    }
}
