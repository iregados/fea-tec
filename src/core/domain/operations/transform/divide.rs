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

impl std::fmt::Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Distance => "Distance",
            Self::Percent => "Percent",
            Self::Parts => "Parts",
        })
    }
}

impl Method {
    /// Returns the default input string for this division method.
    pub(crate) fn default_input(self) -> &'static str {
        match self {
            Self::Distance => "",
            Self::Percent => "50",
            Self::Parts => "2",
        }
    }
}

/// Summary of the selected frames for division UI and preview.
#[derive(Clone, Debug)]
pub(crate) enum DivideSelection {
    Empty,
    Single {
        frame_label: String,
        start_label: String,
        end_label: String,
        length: f64,
    },
    Multiple {
        count: usize,
        min_length: f64,
        max_length: f64,
    },
}

/// Summarizes the selected frames' labels and lengths.
pub(crate) fn summarize_selection(
    nodes: &EntityStore<NodeId, Node>,
    frames: &EntityStore<FrameId, Frame>,
    selected: &[FrameId],
) -> DivideSelection {
    match selected {
        [] => DivideSelection::Empty,
        [id] => frames
            .get(*id)
            .and_then(|frame| {
                let a = nodes.get(frame.nodes[0])?;
                let b = nodes.get(frame.nodes[1])?;
                Some(DivideSelection::Single {
                    frame_label: frame.label.clone(),
                    start_label: a.label.clone(),
                    end_label: b.label.clone(),
                    length: length(a.position, b.position),
                })
            })
            .unwrap_or(DivideSelection::Empty),
        ids => {
            let (mut min_length, mut max_length) = (f64::INFINITY, 0.0_f64);
            for &id in ids {
                if let Some(frame) = frames.get(id)
                    && let (Some(a), Some(b)) =
                        (nodes.get(frame.nodes[0]), nodes.get(frame.nodes[1]))
                {
                    let len = length(a.position, b.position);
                    min_length = min_length.min(len);
                    max_length = max_length.max(len);
                }
            }
            if !min_length.is_finite() {
                DivideSelection::Empty
            } else {
                DivideSelection::Multiple {
                    count: ids.len(),
                    min_length,
                    max_length,
                }
            }
        }
    }
}

/// Formats a preview summary for the current division input and selection.
pub(crate) fn preview_division(
    method: Method,
    input: &str,
    selection: &DivideSelection,
) -> Option<String> {
    let division = crate::core::domain::form_validate::transform::parse_division(method, input).ok()?;
    match selection {
        DivideSelection::Empty => None,
        DivideSelection::Single {
            length,
            start_label,
            ..
        } => match division {
            Division::Parts(n) => Some(format!(
                "{n} segments of {:.3} m ({} new {})",
                length / f64::from(n),
                n - 1,
                if n == 2 { "node" } else { "nodes" },
            )),
            Division::Fraction(t) => {
                divide::validate_fraction(t).ok()?;
                let d = length * t;
                Some(format!("{d:.3} m + {:.3} m from {start_label}", length - d))
            }
            Division::Distance(d) => {
                divide::validate_fraction(d / length).ok()?;
                Some(format!("{d:.3} m + {:.3} m from {start_label}", length - d))
            }
        },
        DivideSelection::Multiple { min_length, .. } => match division {
            Division::Parts(n) => Some(format!(
                "{n} segments per frame ({} new {} each)",
                n - 1,
                if n == 2 { "node" } else { "nodes" },
            )),
            Division::Fraction(t) => {
                divide::validate_fraction(t).ok()?;
                Some(format!("Splits at {:.1}% from each frame start", t * 100.0))
            }
            Division::Distance(d) => {
                divide::validate_fraction(d / min_length).ok()?;
                Some(format!("Splits at {d:.3} m from each frame start"))
            }
        },
    }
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
