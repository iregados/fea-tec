use std::ops::Range;

use super::{
    Branch, ModelInput, Object, Objects, RestraintMap, Row, ViewModel, branch, detail, group,
};

// The range starts in flattened row coordinates. Each expanded object
// converts part of it to object indices, retaining partially visible details.
struct Window {
    indices: Range<usize>,
    before: usize,
    after: usize,
    total: usize,
}

impl Window {
    fn new(visible: &Range<usize>, offset: usize, count: usize) -> Self {
        Self {
            indices: visible.start.saturating_sub(offset)..visible.end.saturating_sub(offset),
            before: 0,
            after: 0,
            total: count,
        }
    }

    // Called in ascending object order, so earlier details are already accounted for.
    fn expand(&mut self, index: usize, details: usize) {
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

    fn fill<'a>(self, row: &mut Row<'a>, count: usize, build: impl Fn(usize) -> Row<'a>) {
        if row.expanded == Some(true) {
            let start = self.indices.start.min(count);
            let end = self.indices.end.min(count);
            row.skipped = (start + self.before, count - end + self.after);
            row.children = (start..end).map(build).collect();
        }
    }
}

pub(super) fn groups<'a>(
    model: &ViewModel,
    data: &ModelInput,
    objects: &Objects<'_>,
    restraints: &RestraintMap,
    visible: &Range<usize>,
) -> [Row<'a>; 3] {
    let Objects { nodes, frames, shells } = objects;
    let mut node_group = group(model, Branch::Nodes, "Nodes", nodes.len(), Vec::new);
    let mut frame_group = group(model, Branch::Frames, "Frames", frames.len(), Vec::new);
    let mut shell_group = group(model, Branch::Shells, "Shells", shells.len(), Vec::new);
    let show_nodes = node_group.expanded == Some(true);
    let show_frames = frame_group.expanded == Some(true);
    let show_shells = shell_group.expanded == Some(true);
    if !show_nodes && !show_frames && !show_shells {
        return [node_group, frame_group, shell_group];
    }

    let mut node_window = Window::new(visible, 1, if show_nodes { nodes.len() } else { 0 });
    if show_nodes {
        model.for_each_expanded(Object::Node, nodes.len(), |i| {
            // Coordinates and local axes, plus the optional restraint.
            node_window.expand(i, 4 + usize::from(restraints.contains_key(&i)));
        });
    }
    // Both group headers precede the first frame.
    let frame_start = 2 + node_window.total;
    let mut frame_window = Window::new(visible, frame_start, if show_frames { frames.len() } else { 0 });
    if show_frames {
        model.for_each_expanded(Object::Frame, frames.len(), |i| frame_window.expand(i, 4));
    }
    let mut shell_window = Window::new(visible, frame_start + frame_window.total + 1, shells.len());

    node_window.fill(&mut node_group, nodes.len(), |i| {
        let node = &nodes[i];
        let id = Branch::Geometry(Object::Node(i));
        branch(model, id, format!("Node {}", node.label), || {
            let [x, y, z] = node.position;
            let [rx, ry, rz] = node.local_angles_deg;
            let mut rows = vec![
                detail(format!("X  {x} m")),
                detail(format!("Y  {y} m")),
                detail(format!("Z  {z} m")),
                detail(format!("Axes  {rx}°, {ry}°, {rz}°")),
            ];
            if let Some(r) = restraints.get(&i) {
                rows.push(detail(format!("Restraint  {}", r.summary())));
            }
            rows
        })
    });
    if !show_frames && !show_shells {
        return [node_group, frame_group, shell_group];
    }
    let properties = data.frame_properties.lock_ref();
    let materials = data.materials.lock_ref();
    let sections = data.frame_sections.lock_ref();
    frame_window.fill(&mut frame_group, frames.len(), |i| {
        let frame = &frames[i];
        let id = Branch::Geometry(Object::Frame(i));
        branch(model, id, format!("Frame {}", frame.label), || {
            let [a, b] = frame.nodes;
            let prop = properties.get(&i);
            let material = prop
                .and_then(|p| p.material)
                .and_then(|id| materials.iter().find(|m| m.id == id))
                .map_or("None", |m| m.name.as_str());
            let section = prop
                .and_then(|p| p.section)
                .and_then(|id| sections.iter().find(|s| s.id == id))
                .map_or("None", |s| s.name.as_str());
            vec![
                detail(format!("Nodes  {} → {}", nodes[a].label, nodes[b].label)),
                detail(format!("Roll  {}°", frame.roll_deg)),
                detail(format!("Material  {material}")),
                detail(format!("Section  {section}")),
            ]
        })
    });
    if show_shells {
        model.for_each_expanded(Object::Shell, shells.len(), |i| shell_window.expand(i, 4));
        let properties = data.shell_properties.lock_ref();
        let sections = data.shell_sections.lock_ref();
        shell_window.fill(&mut shell_group, shells.len(), |i| {
            let shell = &shells[i];
            let id = Branch::Geometry(Object::Shell(i));
            branch(model, id, format!("Shell {}", shell.label), || {
                let corners = shell.nodes.indices().iter()
                    .map(|&index| nodes[index].label.as_str())
                    .collect::<Vec<_>>()
                    .join(" → ");
                let prop = properties.get(&i);
                let material = prop
                    .and_then(|p| p.material)
                    .and_then(|id| materials.iter().find(|m| m.id == id))
                    .map_or("None", |m| m.name.as_str());
                let section = prop
                    .and_then(|p| p.section)
                    .and_then(|id| sections.iter().find(|s| s.id == id))
                    .map_or("None", |s| s.name.as_str());
                vec![
                    detail(format!("Nodes  {corners}")),
                    detail(format!("Local angle  {}°", shell.angle_deg)),
                    detail(format!("Material  {material}")),
                    detail(format!("Section  {section}")),
                ]
            })
        });
    }
    [node_group, frame_group, shell_group]
}
