use std::ops::Range;

use super::super::view_model::{Branch, ViewModel};
use super::panel::{Row, branch_row, detail_row, group_row};
use crate::app::state::{ModelState, Object};

// The range starts in flattened row coordinates. Each expanded object
// converts part of it to object indices, retaining partially visible details.
struct RowWindow {
    indices: Range<usize>,
    before: usize,
    after: usize,
    total: usize,
}

impl RowWindow {
    /// Initialize a row window for a geometry group at `offset` with `count` items.
    fn new(visible: &Range<usize>, offset: usize, count: usize) -> Self {
        Self {
            indices: visible.start.saturating_sub(offset)..visible.end.saturating_sub(offset),
            before: 0,
            after: 0,
            total: count,
        }
    }

    /// Adjust the visible index range for an expanded row with `details` child rows.
    // Called in ascending object order, so earlier details are already accounted for.
    fn account_for_expanded_row(&mut self, index: usize, details: usize) {
        self.total += details;
        if self.indices.start > index {
            self.indices.start = self.indices.start.saturating_sub(details).max(index);
            if self.indices.start > index {
                self.before += details;
            }
        }
        if self.indices.end > index {
            self.indices.end = self.indices.end.saturating_sub(details).max(index + 1);
        } else {
            self.after += details;
        }
    }

    /// Populate only the visible slice of children and record skipped spacer counts.
    fn populate_visible_rows<'a>(
        self,
        row: &mut Row<'a>,
        count: usize,
        build: impl Fn(usize) -> Row<'a>,
    ) {
        if row.expanded == Some(true) {
            let start = self.indices.start.min(count);
            let end = self.indices.end.min(count);
            row.skipped = (start + self.before, count - end + self.after);
            row.children = (start..end).map(build).collect();
        }
    }
}

/// Build the Nodes, Frames, and Shells tree groups for the visible row window.
pub(super) fn geometry_groups<'a>(
    model: &ViewModel,
    state: &ModelState,
    visible: &Range<usize>,
) -> [Row<'a>; 3] {
    let nodes = &state.geometry.nodes;
    let frames = &state.geometry.frames;
    let shells = &state.geometry.shells;
    let restraints = &state.assignments.restraints;
    let mut node_group = group_row(model, Branch::Nodes, "Nodes", nodes.len(), Vec::new);
    let mut frame_group = group_row(model, Branch::Frames, "Frames", frames.len(), Vec::new);
    let mut shell_group = group_row(model, Branch::Shells, "Shells", shells.len(), Vec::new);
    let show_nodes = node_group.expanded == Some(true);
    let show_frames = frame_group.expanded == Some(true);
    let show_shells = shell_group.expanded == Some(true);
    if !show_nodes && !show_frames && !show_shells {
        return [node_group, frame_group, shell_group];
    }

    let mut node_window = RowWindow::new(visible, 1, if show_nodes { nodes.len() } else { 0 });
    let sorted_nodes = if show_nodes { nodes.iter_sorted() } else { Vec::new() };
    for (pos, (id, _)) in sorted_nodes.iter().enumerate() {
        if model.expanded(&Branch::Geometry(Object::Node(*id))) {
            // Coordinates and local axes, plus the optional restraint.
            node_window.account_for_expanded_row(pos, 4 + usize::from(restraints.contains(*id)));
        }
    }
    // Both group headers precede the first frame.
    let frame_start = 2 + node_window.total;
    let mut frame_window =
        RowWindow::new(visible, frame_start, if show_frames { frames.len() } else { 0 });
    let sorted_frames = if show_frames { frames.iter_sorted() } else { Vec::new() };
    for (pos, (id, _)) in sorted_frames.iter().enumerate() {
        if model.expanded(&Branch::Geometry(Object::Frame(*id))) {
            frame_window.account_for_expanded_row(pos, 4);
        }
    }
    let mut shell_window =
        RowWindow::new(visible, frame_start + frame_window.total + 1, shells.len());

    node_window.populate_visible_rows(&mut node_group, sorted_nodes.len(), |pos| {
        let (i, node) = sorted_nodes[pos];
        let id = Branch::Geometry(Object::Node(i));
        branch_row(model, id, format!("Node {}", node.label), || {
            let [x, y, z] = node.position;
            let [rx, ry, rz] = node.local_angles_deg;
            let mut rows = vec![
                detail_row(format!("X  {x} m")),
                detail_row(format!("Y  {y} m")),
                detail_row(format!("Z  {z} m")),
                detail_row(format!("Axes  {rx}°, {ry}°, {rz}°")),
            ];
            if let Some(r) = restraints.get(i) {
                rows.push(detail_row(format!("Restraint  {}", state.restraint_summary(*r))));
            }
            rows
        })
    });
    if !show_frames && !show_shells {
        return [node_group, frame_group, shell_group];
    }
    let properties = &state.assignments.frame_assignments;
    let materials = &state.definitions.materials;
    let sections = &state.definitions.frame_sections;
    frame_window.populate_visible_rows(&mut frame_group, sorted_frames.len(), |pos| {
        let (i, frame) = sorted_frames[pos];
        let id = Branch::Geometry(Object::Frame(i));
        branch_row(model, id, format!("Frame {}", frame.label), || {
            let [a, b] = frame.nodes;
            let prop = properties.get(i);
            let material = prop
                .and_then(|p| p.material)
                .and_then(|id| materials.get(id))
                .map_or("None", |m| m.name.as_str());
            let section = prop
                .and_then(|p| p.section)
                .and_then(|id| sections.get(id))
                .map_or("None", |s| s.name.as_str());
            let label_a = nodes.get(a).expect("valid frame node").label.as_str();
            let label_b = nodes.get(b).expect("valid frame node").label.as_str();
            vec![
                detail_row(format!("Nodes  {label_a} → {label_b}")),
                detail_row(format!("Roll  {}°", frame.roll_deg)),
                detail_row(format!("Material  {material}")),
                detail_row(format!("Section  {section}")),
            ]
        })
    });
    if show_shells {
        let sorted_shells = shells.iter_sorted();
        for (pos, (id, _)) in sorted_shells.iter().enumerate() {
            if model.expanded(&Branch::Geometry(Object::Shell(*id))) {
                shell_window.account_for_expanded_row(pos, 4);
            }
        }
        let properties = &state.assignments.shell_assignments;
        let sections = &state.definitions.shell_sections;
        shell_window.populate_visible_rows(&mut shell_group, sorted_shells.len(), |pos| {
            let (i, shell) = sorted_shells[pos];
            let id = Branch::Geometry(Object::Shell(i));
            branch_row(model, id, format!("Shell {}", shell.label), || {
                let prop = properties.get(i);
                let material = prop
                    .and_then(|p| p.material)
                    .and_then(|id| materials.get(id))
                    .map_or("None", |m| m.name.as_str());
                let section = prop
                    .and_then(|p| p.section)
                    .and_then(|id| sections.get(id))
                    .map_or("None", |s| s.name.as_str());
                vec![
                    detail_row(format!("Nodes  {}", state.shell_corner_labels(i))),
                    detail_row(format!("Local angle  {}°", shell.angle_deg)),
                    detail_row(format!("Material  {material}")),
                    detail_row(format!("Section  {section}")),
                ]
            })
        });
    }
    [node_group, frame_group, shell_group]
}
