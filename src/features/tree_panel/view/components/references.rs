use super::super::super::domain::summary;
use std::ops::Range;

use crate::models::load::{LoadCase, LoadCaseId};
use crate::models::utils::EntityStore;

use super::{
    Branch, NodeId, Object, Objects, Restraint, Row, ViewModel, format_frame_load,
    format_node_load, format_shell_load, reference,
};

pub(super) fn fill(
    groups: &mut [Row<'_>],
    visible: Range<usize>,
    model: &ViewModel,
    objects: &Objects<'_>,
    restraints: &EntityStore<NodeId, Restraint>,
    loads: &EntityStore<LoadCaseId, LoadCase>,
    revision: u64,
) {
    let Objects { nodes, frames, shells } = objects;
    visit(groups, &mut 0, &visible, &|id, rows| match id {
        Branch::Restraints => model.restraints.entries(restraints, revision, rows)
            .map(|(i, r)| {
                let label = nodes.get(i).map_or("?", |n| n.label.as_str());
                reference(Object::Node(i), format!("Node {label} · {}", summary(*r)))
            })
            .collect(),
        Branch::NodeLoads(id) => {
            let Some(case) = loads.get(*id) else { return Vec::new() };
            model.node_loads.entries(&case.node_loads, revision, rows)
                .map(|(i, load)| {
                    let node_label = nodes.get(i).map_or("?", |n| n.label.as_str());
                    let label = format!("Node {node_label} · {}", format_node_load(*load));
                    reference(Object::Node(i), label)
                })
                .collect()
        }
        Branch::FrameLoads(id) => {
            let Some(case) = loads.get(*id) else { return Vec::new() };
            model.frame_loads.entries(&case.frame_loads, revision, rows)
                .map(|(i, load)| {
                    let frame_label = frames.get(i).map_or("?", |f| f.label.as_str());
                    let label = format!("Frame {frame_label} · {}", format_frame_load(*load));
                    reference(Object::Frame(i), label)
                })
                .collect()
        }
        Branch::ShellLoads(id) => {
            let Some(case) = loads.get(*id) else { return Vec::new() };
            model.shell_loads.entries(&case.shell_loads, revision, rows)
                .map(|(i, load)| {
                    let shell_label = shells.get(i).map_or("?", |s| s.label.as_str());
                    let label = format!("Shell {shell_label} · {}", format_shell_load(*load));
                    reference(Object::Shell(i), label)
                })
                .collect()
        }
        _ => Vec::new(),
    });
}

// Walk the existing tree in display order, including spacers for geometry.
// Each assignment occupies exactly one row and has no children.
fn visit<'a>(
    rows: &mut [Row<'a>],
    offset: &mut usize,
    visible: &Range<usize>,
    build: &impl Fn(&Branch, Range<usize>) -> Vec<Row<'a>>,
) {
    for row in rows {
        *offset += 1;
        if row.expanded != Some(true) {
            continue;
        }
        if let Some(id @ (Branch::Restraints | Branch::NodeLoads(_)
            | Branch::FrameLoads(_) | Branch::ShellLoads(_))) = &row.id
        {
            let count = row.count.unwrap_or_default();
            let start = visible.start.saturating_sub(*offset).min(count);
            let end = visible.end.saturating_sub(*offset).min(count);
            row.skipped = (start, count - end);
            if start < end {
                row.children = build(id, start..end);
            }
            *offset += count;
        } else {
            *offset += row.skipped.0;
            visit(&mut row.children, offset, visible, build);
            *offset += row.skipped.1;
        }
    }
}
