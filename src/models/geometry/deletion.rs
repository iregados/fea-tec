use std::collections::{BTreeMap, HashSet};

use super::{Frame, Model, Node, Shell, remaining};

pub(crate) struct DeletedGeometry {
    pub(crate) node_indices: Vec<usize>,
    nodes: Vec<Node>,
    pub(crate) frame_indices: Vec<usize>,
    frames: Vec<Frame>,
    pub(crate) shell_indices: Vec<usize>,
    shells: Vec<Shell>,
}

impl DeletedGeometry {
    pub(crate) fn is_empty(&self) -> bool {
        self.node_indices.is_empty() && self.frame_indices.is_empty() && self.shell_indices.is_empty()
    }
}

// Each gap starts at its original index minus the number of earlier removals.
pub(crate) struct RestoredIndices(Vec<usize>);

impl RestoredIndices {
    pub(super) fn new(indices: &[usize]) -> Self {
        Self(indices.iter().enumerate().map(|(offset, i)| i - offset).collect())
    }

    pub(super) fn original(&self, i: usize) -> usize {
        i + self.0.partition_point(|&gap| gap <= i)
    }

    pub(in crate::models) fn restore<T: Clone>(
        &self,
        items: &mut BTreeMap<usize, T>,
        deleted: &BTreeMap<usize, T>,
    ) {
        if self.0.is_empty() {
            return;
        }
        *items = std::mem::take(items).into_iter()
            .map(|(i, value)| (self.original(i), value))
            .chain(deleted.iter().map(|(&i, value)| (i, value.clone())))
            .collect();
    }
}

pub(super) fn merge<T: Clone>(items: &mut Vec<T>, indices: &[usize], deleted: &[T]) {
    if indices.is_empty() {
        return;
    }
    let len = items.len() + indices.len();
    let mut kept = std::mem::take(items).into_iter();
    let mut removed = indices.iter().copied().zip(deleted).peekable();
    *items = (0..len).map(|i| {
        if let Some((_, value)) = removed.next_if(|&(index, _)| index == i) {
            value.clone()
        } else {
            kept.next().expect("original geometry order")
        }
    }).collect();
}

impl Model {
    pub(crate) fn delete(&self, nodes: &[usize], frames: &[usize], shells: &[usize]) -> DeletedGeometry {
        let node_indices = if nodes.is_empty() {
            Vec::new()
        } else {
            let mut blocked = vec![false; nodes.len()];
            for (i, frame) in self.frames.lock_ref().iter().enumerate() {
                if frames.binary_search(&i).is_err() {
                    for n in frame.nodes {
                        if let Ok(pos) = nodes.binary_search(&n) {
                            blocked[pos] = true;
                        }
                    }
                }
            }
            for (i, shell) in self.shells.lock_ref().iter().enumerate() {
                if shells.binary_search(&i).is_err() {
                    for n in shell.nodes.indices() {
                        if let Ok(pos) = nodes.binary_search(n) {
                            blocked[pos] = true;
                        }
                    }
                }
            }
            nodes.iter().enumerate()
                .filter_map(|(pos, &n)| (!blocked[pos]).then_some(n))
                .collect()
        };
        if node_indices.is_empty() && frames.is_empty() && shells.is_empty() {
            return DeletedGeometry {
                node_indices,
                nodes: Vec::new(),
                frame_indices: Vec::new(),
                frames: Vec::new(),
                shell_indices: Vec::new(),
                shells: Vec::new(),
            };
        }
        let deleted_nodes = if let Some(&first) = node_indices.first() {
            let mut selected = node_indices.iter().copied().peekable();
            let mut index = first;
            self.nodes.lock_mut().extract_if(first.., |_| {
                let remove = selected.next_if_eq(&index).is_some();
                index += 1;
                remove
            }).collect()
        } else {
            Vec::new()
        };
        let mut frame_indices = Vec::new();
        let mut selected = frames.iter().copied().peekable();
        let mut index = 0;
        let deleted_frames = self.frames.lock_mut().extract_if(.., |frame| {
            let i = index;
            index += 1;
            if selected.next_if_eq(&i).is_some() {
                frame_indices.push(i);
                return true;
            }
            frame.nodes = frame.nodes.map(|n| {
                remaining(n, &node_indices).expect("unselected frame references kept node")
            });
            false
        }).collect();
        let mut shell_indices = Vec::new();
        let mut selected = shells.iter().copied().peekable();
        let mut index = 0;
        let deleted_shells = self.shells.lock_mut().extract_if(.., |shell| {
            let i = index;
            index += 1;
            if selected.next_if_eq(&i).is_some() {
                shell_indices.push(i);
                return true;
            }
            shell.nodes = shell.nodes.map(|j| {
                remaining(j, &node_indices).expect("unselected shell references kept node")
            });
            false
        }).collect();
        let mut draft = self.draft.lock_mut();
        draft.cursor = None;
        draft.frame_start = draft.frame_start.and_then(|i| remaining(i, &node_indices));
        draft.frame_error = None;
        draft.shell_corners.clear();
        draft.shell_error = None;
        self.mark_reindexed(&node_indices, &frame_indices, &shell_indices);
        DeletedGeometry {
            node_indices,
            nodes: deleted_nodes,
            frame_indices,
            frames: deleted_frames,
            shell_indices,
            shells: deleted_shells,
        }
    }

    pub(crate) fn restore_deleted(
        &self,
        deleted: &DeletedGeometry,
    ) -> Result<(RestoredIndices, RestoredIndices, RestoredIndices), &'static str> {
        let mut nodes = self.nodes.lock_mut();
        let mut frames = self.frames.lock_mut();
        let labels: HashSet<_> = deleted.nodes.iter().map(|n| &n.label).collect();
        if nodes.iter().any(|n| labels.contains(&n.label)) {
            return Err("Cannot undo deletion because a node label is already in use.");
        }
        let labels: HashSet<_> = deleted.frames.iter().map(|f| &f.label).collect();
        if frames.iter().any(|f| labels.contains(&f.label)) {
            return Err("Cannot undo deletion because a frame label is already in use.");
        }
        let mut shells = self.shells.lock_mut();
        let labels: HashSet<_> = deleted.shells.iter().map(|s| &s.label).collect();
        if shells.iter().any(|s| labels.contains(&s.label)) {
            return Err("Cannot undo deletion because a shell label is already in use.");
        }
        let node_indices = RestoredIndices::new(&deleted.node_indices);
        merge(&mut nodes, &deleted.node_indices, &deleted.nodes);
        for frame in frames.iter_mut() {
            frame.nodes = frame.nodes.map(|i| node_indices.original(i));
        }
        merge(&mut frames, &deleted.frame_indices, &deleted.frames);
        for shell in shells.iter_mut() {
            shell.nodes = shell.nodes.map(|i| node_indices.original(i));
        }
        merge(&mut shells, &deleted.shell_indices, &deleted.shells);
        self.track(None);
        self.mark_reindexed(&deleted.node_indices, &deleted.frame_indices, &deleted.shell_indices);
        Ok((
            node_indices,
            RestoredIndices::new(&deleted.frame_indices),
            RestoredIndices::new(&deleted.shell_indices),
        ))
    }

    fn mark_reindexed(&self, nodes: &[usize], frames: &[usize], shells: &[usize]) {
        // Node reindexing can change surviving faces before the first deleted shell.
        let first_shell = if nodes.is_empty() { shells.first().copied() } else { Some(0) };
        self.bump_compaction(nodes.first().copied(), frames.first().copied(), first_shell);
    }
}
