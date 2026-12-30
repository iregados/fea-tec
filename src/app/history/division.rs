use super::{App, BTreeMap, Edit, Removed, Size};

type Connections = BTreeMap<usize, ([usize; 2], f64)>;

pub(in crate::app) struct FrameDivision {
    before: Size,
    after: Size,
    original: Connections,
    divided: Connections,
    removed: Option<Removed>,
}

impl App {
    pub(in crate::app) fn record_division(
        &self,
        before: Size,
        original: Connections,
        divided: Connections,
    ) {
        self.record_edit(Edit::Division(Box::new(FrameDivision {
            before,
            after: self.geometry_size(),
            original,
            divided,
            removed: None,
        })));
    }

    pub(super) fn reverse_division(&self, edit: &mut FrameDivision) -> Result<(), &'static str> {
        let (size, expected) = if edit.removed.is_some() {
            (edit.before, &edit.original)
        } else {
            (edit.after, &edit.divided)
        };
        if self.geometry_size() != size {
            return Err("Cannot reverse division because the geometry has changed.");
        }
        let geometry = self.model.geometry();
        let frames = geometry.frames.lock_ref();
        if expected.iter().any(|(&i, &connection)| {
            frames.get(i).map(|f| (f.nodes, f.roll_deg)) != Some(connection)
        }) {
            return Err("Cannot reverse division because the frames have changed.");
        }
        drop(frames);
        if let Some(removed) = &mut edit.removed {
            self.restore_removed(removed)?;
            self.model.restore_frame_axes(&edit.divided);
            edit.removed = None;
        } else {
            // Disconnect the retained segments before deleting the appended nodes.
            let nodes: Vec<_> = (edit.before.nodes..edit.after.nodes).collect();
            let frames: Vec<_> = (edit.before.frames..edit.after.frames).collect();
            self.model.restore_frame_axes(&edit.original);
            let deleted = self.model.delete(&nodes, &frames, &[]);
            edit.removed = Some(self.remove_assignments(deleted));
        }
        self.geometry_reindexed();
        Ok(())
    }
}
