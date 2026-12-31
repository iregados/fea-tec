use std::collections::HashMap;

use crate::core::domain::validation::node::position_key;
use crate::models::geometry::{Node, NodeId};

// Merge within 1 µm in model metres. Beyond the grid, match exact coordinates only.
const MERGE_TOL: f64 = 1e-6;
const GRID_LIMIT: f64 = 1e12;

#[derive(Default)]
pub struct Index {
    cells: HashMap<[i64; 3], Vec<(NodeId, [f64; 3])>>,
    exact: HashMap<[u64; 3], NodeId>,
}

/// Indexes the nodes a transform can reuse. Move supplies only stationary nodes.
pub fn from_nodes<'a>(nodes: impl Iterator<Item = (NodeId, &'a Node)>) -> Index {
    let mut index = Index::default();
    for (id, node) in nodes {
        insert(&mut index, id, node.position);
    }
    index
}

/// Maps a point to a cell one merge tolerance wide, or returns `None` outside the grid.
fn cell(point: [f64; 3]) -> Option<[i64; 3]> {
    point.iter().all(|v| v.abs() < GRID_LIMIT)
        .then(|| point.map(|v| (v / MERGE_TOL).floor() as i64))
}

/// Stores a node in its grid cell or, outside the grid, by its exact coordinates.
pub fn insert(index: &mut Index, id: NodeId, point: [f64; 3]) {
    if let Some(key) = cell(point) {
        index.cells.entry(key).or_default().push((id, point));
    } else {
        index.exact.entry(position_key(point)).or_insert(id);
    }
}

/// Visits the cell and its 26 neighbors because nodes within tolerance can lie
/// across a cell face, edge, or corner.
fn neighbors([x, y, z]: [i64; 3]) -> impl Iterator<Item = [i64; 3]> {
    (x - 1..=x + 1).flat_map(move |i| {
        (y - 1..=y + 1).flat_map(move |j| (z - 1..=z + 1).map(move |k| [i, j, k]))
    })
}

/// Finds the nearest node within tolerance, preferring the lowest ID on ties.
/// Outside the grid, only an exact coordinate match qualifies.
pub fn find(index: &Index, point: [f64; 3]) -> Option<NodeId> {
    let Some(base) = cell(point) else {
        return index.exact.get(&position_key(point)).copied();
    };
    let mut best = None;
    for key in neighbors(base) {
        let Some(entries) = index.cells.get(&key) else { continue };
        for &(id, p) in entries {
            let distance_sq = (p[0] - point[0]).powi(2)
                + (p[1] - point[1]).powi(2)
                + (p[2] - point[2]).powi(2);
            let candidate = (distance_sq, id);
            if distance_sq <= MERGE_TOL * MERGE_TOL && best.is_none_or(|b| candidate < b) {
                best = Some(candidate);
            }
        }
    }
    best.map(|(_, id)| id)
}
