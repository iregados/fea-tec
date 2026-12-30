use std::ops::Range;
use std::sync::Arc;

use super::{
    Branch, LoadState, Object, Objects, RestraintMap, Row, ViewModel, format_frame_load,
    format_nodal_load, format_shell_load, reference,
};

pub(super) fn fill(
    groups: &mut [Row<'_>],
    visible: Range<usize>,
    model: &ViewModel,
    objects: &Objects<'_>,
    restraints: &Arc<RestraintMap>,
    loads: &LoadState,
) {
    let Objects { nodes, frames, shells } = objects;
    visit(groups, &mut 0, &visible, &|id, rows| match id {
        Branch::Restraints => model.restraints.entries(restraints, rows)
            .map(|(&i, r)| {
                reference(Object::Node(i), format!("Node {} · {}", nodes[i].label, r.summary()))
            })
            .collect(),
        Branch::NodalLoads(id) => {
            let Some(case) = loads.case(*id) else { return Vec::new() };
            model.nodal_loads.entries(&case.nodal_loads, rows)
                .map(|(&i, load)| {
                    let label = format!("Node {} · {}", nodes[i].label, format_nodal_load(*load));
                    reference(Object::Node(i), label)
                })
                .collect()
        }
        Branch::FrameLoads(id) => {
            let Some(case) = loads.case(*id) else { return Vec::new() };
            model.frame_loads.entries(&case.frame_loads, rows)
                .map(|(&i, load)| {
                    let label = format!("Frame {} · {}", frames[i].label, format_frame_load(*load));
                    reference(Object::Frame(i), label)
                })
                .collect()
        }
        Branch::ShellLoads(id) => {
            let Some(case) = loads.case(*id) else { return Vec::new() };
            model.shell_loads.entries(&case.shell_loads, rows)
                .map(|(&i, load)| {
                    let label = format!("Shell {} · {}", shells[i].label, format_shell_load(*load));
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
        if let Some(id @ (Branch::Restraints | Branch::NodalLoads(_)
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
