use std::collections::{BTreeMap, HashSet};

use super::super::domain::spatial::{SpatialIndex, labels, ordered};
use crate::models::geometry::{Copies, Frame, Model, Node, frame_local_axes};

#[derive(Clone, Copy)]
pub(crate) enum Division {
    Distance(f64),
    Fraction(f64),
    Parts(u32),
}

pub(crate) struct DivisionPlan {
    pub(crate) before: BTreeMap<usize, ([usize; 2], f64)>,
    pub(crate) after: BTreeMap<usize, ([usize; 2], f64)>,
    pub(crate) nodes: Vec<Node>,
    pub(crate) frames: Vec<Frame>,
    pub(crate) copies: Copies,
}

pub(super) fn length(a: [f64; 3], b: [f64; 3]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1]).hypot(b[2] - a[2])
}

pub(crate) fn plan_division(
    nodes: &[Node],
    frames: &[Frame],
    selected: &[usize],
    division: Division,
) -> Result<DivisionPlan, &'static str> {
    if selected.is_empty() {
        return Err("Select at least one frame to divide.");
    }
    let mut spatial = SpatialIndex::new();
    for (i, node) in nodes.iter().enumerate() {
        spatial.insert(i, node.position);
    }
    let mut edges: HashSet<_> = frames.iter().map(|f| ordered(f.nodes)).collect();
    let mut node_labels = labels(nodes.iter().map(|n| n.label.as_str()));
    let mut frame_labels = labels(frames.iter().map(|f| f.label.as_str()));
    let mut plan = DivisionPlan {
        before: BTreeMap::new(),
        after: BTreeMap::new(),
        nodes: Vec::new(),
        frames: Vec::new(),
        copies: Copies::default(),
    };
    for &i in selected {
        let frame = frames.get(i).ok_or("Select an existing frame.")?;
        let [start, end] = frame.nodes;
        let a = nodes.get(start).ok_or("Missing frame start node.")?.position;
        let b = nodes.get(end).ok_or("Missing frame end node.")?.position;
        let parts = match division {
            Division::Parts(n) => n,
            Division::Distance(_) | Division::Fraction(_) => 2,
        };
        let mut previous = start;
        let mut from = a;
        for part in 1..=parts {
            let (next, to) = if part == parts {
                (end, b)
            } else {
                let t = match division {
                    Division::Distance(m) => m / length(a, b),
                    Division::Fraction(t) => t,
                    Division::Parts(n) => f64::from(part) / f64::from(n),
                };
                if !(t > 0.0 && t < 1.0) {
                    return Err("Choose a position strictly inside every selected frame.");
                }
                let split = std::array::from_fn(|k| (b[k] - a[k]).mul_add(t, a[k]));
                let point = Node::rounded_position(split);
                Model::validate_position(point)?;
                // Prefer an existing node at the original split before rounding a new one.
                if let Some(id) = spatial.find(split).or_else(|| spatial.find(point)) {
                    if id == start || id == end {
                        return Err("A division point is too close to a frame end.");
                    }
                    let node = if id < nodes.len() {
                        &nodes[id]
                    } else {
                        &plan.nodes[id - nodes.len()]
                    };
                    (id, node.position)
                } else {
                    let id = nodes.len() + plan.nodes.len();
                    let label = node_labels.next().expect("infinite label sequence");
                    plan.nodes.push(Node::new(point, label));
                    spatial.insert(id, point);
                    (id, point)
                }
            };
            let pair = [previous, next];
            let local_axes = frame_local_axes(from, to, frame.roll_deg)
                .ok_or("Division points are too close together.")?;
            if !edges.insert(ordered(pair)) {
                return Err("A frame already connects two division nodes.");
            }
            // The first segment keeps the original frame ID, label and assignments.
            if part == 1 {
                plan.before.insert(i, (frame.nodes, frame.roll_deg));
                plan.after.insert(i, (pair, frame.roll_deg));
            } else {
                plan.copies.frames.push((i, frames.len() + plan.frames.len()));
                plan.frames.push(Frame {
                    label: frame_labels.next().expect("infinite label sequence"),
                    nodes: pair,
                    local_axes,
                    roll_deg: frame.roll_deg,
                });
            }
            previous = next;
            from = to;
        }
    }
    Ok(plan)
}
