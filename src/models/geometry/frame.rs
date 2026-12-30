use super::{Axes, Model, frame_local_axes, labels};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Frame {
    pub(crate) label: String,
    pub(crate) nodes: [usize; 2],
    pub(crate) local_axes: Axes,
    pub(crate) roll_deg: f64,
}

impl Model {
    pub(crate) fn place_frame(&self) {
        let mut draft = self.draft.lock_mut();
        let Some(picked) = draft.cursor.and_then(|pick| pick.node) else {
            draft.frame_error = Some("Snap to an existing node.");
            return;
        };
        draft.frame_error = None;
        let Some(start) = draft.frame_start else {
            draft.frame_start = Some(picked);
            return;
        };
        let nodes = self.nodes.lock_ref();
        let Some(local_axes) = (picked != start)
            .then(|| frame_local_axes(nodes[start].position, nodes[picked].position, 0.0))
            .flatten()
        else {
            draft.frame_error = Some("Choose a different end position.");
            return;
        };
        let mut frames = self.frames.lock_mut();
        if frames.iter().any(|f| f.nodes == [start, picked] || f.nodes == [picked, start]) {
            draft.frame_error = Some("These nodes are already connected.");
            return;
        }
        let label = labels::default_label(frames.iter().map(|f| f.label.as_str()));
        frames.push(Frame { label, nodes: [start, picked], local_axes, roll_deg: 0.0 });
        draft.frame_start = Some(picked);
    }
}
