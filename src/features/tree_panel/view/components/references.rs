use std::ops::Range;

use super::super::view_model::{Branch, ViewModel};
use super::panel::{Row, reference_row};
use crate::app::state::{ModelState, Object};

/// Populate visible restraint and load assignment reference rows in the tree.
pub(super) fn fill_reference_branches(
    groups: &mut [Row<'_>],
    visible: Range<usize>,
    model: &ViewModel,
    state: &ModelState,
) {
    let nodes = &state.geometry.nodes;
    let frames = &state.geometry.frames;
    let shells = &state.geometry.shells;
    let restraints = &state.assignments.restraints;
    let loads = &state.assignments.loads;
    let revision = state.revision;
    populate_reference_rows(groups, &mut 0, &visible, &|id, rows| match id {
        Branch::Restraints => model
            .restraints
            .visible_entries(restraints, revision, rows)
            .map(|(i, r)| {
                let label = nodes.get(i).expect("valid restraint node").label.as_str();
                reference_row(Object::Node(i), format!("Node {label} · {}", state.restraint_summary(*r)))
            })
            .collect(),
        Branch::NodeLoads(id) => {
            let case = loads.get(*id).expect("valid load case");
            model
                .node_loads
                .visible_entries(&case.node_loads, revision, rows)
                .map(|(i, load)| {
                    let node_label = nodes.get(i).expect("valid load node").label.as_str();
                    let label = format!("Node {node_label} · {}", state.node_load_summary(*load));
                    reference_row(Object::Node(i), label)
                })
                .collect()
        }
        Branch::FrameLoads(id) => {
            let case = loads.get(*id).expect("valid load case");
            model
                .frame_loads
                .visible_entries(&case.frame_loads, revision, rows)
                .map(|(i, load)| {
                    let frame_label = frames.get(i).expect("valid load frame").label.as_str();
                    let label = format!("Frame {frame_label} · {}", state.frame_load_summary(*load));
                    reference_row(Object::Frame(i), label)
                })
                .collect()
        }
        Branch::ShellLoads(id) => {
            let case = loads.get(*id).expect("valid load case");
            model
                .shell_loads
                .visible_entries(&case.shell_loads, revision, rows)
                .map(|(i, load)| {
                    let shell_label = shells.get(i).expect("valid load shell").label.as_str();
                    let label = format!("Shell {shell_label} · {}", state.shell_load_summary(*load));
                    reference_row(Object::Shell(i), label)
                })
                .collect()
        }
        _ => Vec::new(),
    });
}

// Walk the existing tree in display order, including spacers for geometry.
// Each assignment occupies exactly one row and has no children.
/// Walk expanded tree rows and populate visible slices of reference branches.
fn populate_reference_rows<'a>(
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
        if let Some(
            id @ (Branch::Restraints
            | Branch::NodeLoads(_)
            | Branch::FrameLoads(_)
            | Branch::ShellLoads(_)),
        ) = &row.id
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
            populate_reference_rows(&mut row.children, offset, visible, build);
            *offset += row.skipped.1;
        }
    }
}
