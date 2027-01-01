use std::collections::HashSet;

use super::util::spatial;
use crate::core::domain::geometry::{self, rounded_position};
use crate::core::domain::operation_validate::divide;
use crate::core::domain::validation::frame::ordered;
use crate::core::domain::validation::node::validate_position;
use crate::models::edits::ActionDelta;
use crate::models::geometry::{Frame, FrameId, Node, NodeId};
use crate::models::utils::EntityStore;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Method {
    Distance,
    Percent,
    Parts,
}

#[derive(Clone, Copy)]
pub(crate) enum Division {
    Distance(f64),
    Fraction(f64),
    Parts(u32),
}

/// Computes the distance between two points.
pub(crate) fn length(a: [f64; 3], b: [f64; 3]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1]).hypot(b[2] - a[2])
}

/// Plans the nodes and segments needed to split selected frames.
pub(crate) fn plan_division(
    nodes: &EntityStore<NodeId, Node>,
    frames: &EntityStore<FrameId, Frame>,
    selected: &[FrameId],
    division: Division,
    copies: &mut Vec<(FrameId, FrameId)>,
) -> Result<ActionDelta, &'static str> {
    divide::validate_selection(selected)?;
    let mut index = spatial::from_nodes(nodes.iter());
    let mut edges: HashSet<_> = frames.values().map(|f| ordered(f.nodes)).collect();
    let mut node_labels = geometry::node::unused_labels(nodes);
    let mut frame_labels = geometry::frame::unused_labels(frames);
    let mut next_nodes = nodes.clone();
    let mut next_frames = frames.clone();
    let mut plan = ActionDelta::default();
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
        for part in 1..=parts {
            let next = if part == parts {
                end
            } else {
                let t = match division {
                    Division::Distance(m) => m / length(a, b),
                    Division::Fraction(t) => t,
                    Division::Parts(n) => f64::from(part) / f64::from(n),
                };
                divide::validate_fraction(t)?;
                let split = std::array::from_fn(|k| (b[k] - a[k]).mul_add(t, a[k]));
                let point = rounded_position(split);
                validate_position(point)?;
                // Prefer an existing node at the original split before rounding a new one.
                let existing = spatial::find(&index, split).or_else(|| spatial::find(&index, point));
                if let Some(id) = existing {
                    divide::validate_split_node(id, frame.nodes)?;
                    id
                } else {
                    let label = node_labels.next().expect("infinite label sequence");
                    let node = geometry::node(label, point, [0.0; 3])?;
                    let id = next_nodes.insert(node.clone());
                    plan.nodes.push((id, Some(node)));
                    spatial::insert(&mut index, id, point);
                    id
                }
            };
            let pair = [previous, next];
            divide::validate_segment(pair, &mut edges)?;
            let label = if part == 1 {
                frame.label.clone()
            } else {
                frame_labels.next().expect("infinite label sequence")
            };
            let segment = geometry::frame(label, pair, frame.roll_deg, |id| {
                next_nodes.get(id).map(|node| node.position)
            })
            .map_err(|_| "Division points are too close together.")?;
            if part == 1 {
                plan.frames.push((i, Some(segment)));
            } else {
                let id = next_frames.insert(segment.clone());
                copies.push((i, id));
                plan.frames.push((id, Some(segment)));
            }
            previous = next;
        }
    }
    Ok(plan)
}
