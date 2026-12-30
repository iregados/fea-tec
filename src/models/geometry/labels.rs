use std::collections::HashSet;

use super::{Model, Positions, ShellContext};

// Deletion compacts indices, but existing labels stay with their objects.
pub(super) fn default_label<'a>(labels: impl ExactSizeIterator<Item = &'a str> + Clone) -> String {
    let id = labels.len() + 1;
    let mut label = id.to_string();
    if labels.clone().any(|other| other == label) {
        let used: HashSet<_> = labels.collect();
        let mut next = id;
        while used.contains(label.as_str()) {
            next += 1;
            label = next.to_string();
        }
    }
    label
}

pub(super) fn validate<'a>(
    index: usize,
    value: &str,
    labels: impl Iterator<Item = &'a str>,
) -> Result<String, &'static str> {
    let value = value.trim();
    if value.is_empty() {
        return Err("Enter a label.");
    }
    if labels.enumerate().any(|(i, other)| i != index && other == value) {
        return Err("This label is already in use.");
    }
    Ok(value.to_owned())
}

impl Model {
    pub(crate) fn edit_nodes(
        &self,
        selected: &[usize],
        position: [Option<f64>; 3],
        label: Option<&str>,
        shells_ctx: &ShellContext<'_>,
    ) -> Result<(), &'static str> {
        let nodes = self.nodes.lock_ref();
        let label = label.map(|value| {
            let &[index] = selected else {
                return Err("Select one node to edit its label.");
            };
            nodes.get(index).ok_or("Select an existing node.")?;
            validate(index, value, nodes.iter().map(|n| n.label.as_str()))
        }).transpose()?;
        let mut after = Positions::new();
        for &index in selected {
            let old = nodes.get(index).ok_or("Select an existing node.")?.position;
            let new = std::array::from_fn(|axis| position[axis].unwrap_or(old[axis]));
            if old != new {
                after.insert(index, new);
            }
        }
        drop(nodes);
        // A rejected move must leave the label unchanged too.
        if !after.is_empty() {
            self.move_nodes(&after, shells_ctx)?;
        }
        if let Some(label) = label {
            self.nodes.lock_mut()[selected[0]].label = label;
        }
        Ok(())
    }

    pub(crate) fn rename_frame(&self, index: usize, value: &str) -> Result<(), &'static str> {
        let mut frames = self.frames.lock_mut();
        let label = validate(index, value, frames.iter().map(|f| f.label.as_str()))?;
        frames.get_mut(index).ok_or("Select an existing frame.")?.label = label;
        Ok(())
    }

    pub(crate) fn restore_node_label(&self, index: usize, label: String) {
        if let Some(node) = self.nodes.lock_mut().get_mut(index) {
            node.label = label;
        }
    }

    pub(crate) fn restore_frame_label(&self, index: usize, label: String) {
        if let Some(frame) = self.frames.lock_mut().get_mut(index) {
            frame.label = label;
        }
    }
}
