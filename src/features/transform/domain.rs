pub(super) mod spatial;

use std::collections::BTreeSet;

use crate::models::geometry::{Copies, Frame, MergedMove, Model, Node, Positions, Shell, ShellContext};

pub(crate) enum TransformPlan {
    Move { before: Positions, after: Positions },
    MoveMerge(MergedMove),
    Copy {
        nodes: Vec<Node>,
        frames: Vec<Frame>,
        shells: Vec<Shell>,
        copies: Copies,
    },
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum TranslationMethod {
    Delta,
    Points,
}

impl std::fmt::Display for TranslationMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Delta => "ΔX / ΔY / ΔZ",
            Self::Points => "Two Points",
        })
    }
}

pub(super) fn selection_summary(nodes: usize, frames: usize, shells: usize) -> String {
    let mut parts = Vec::new();
    if nodes > 0 {
        parts.push(format!("{nodes} {}", if nodes == 1 { "node" } else { "nodes" }));
    }
    if frames > 0 {
        parts.push(format!("{frames} {}", if frames == 1 { "frame" } else { "frames" }));
    }
    if shells > 0 {
        parts.push(format!("{shells} {}", if shells == 1 { "shell" } else { "shells" }));
    }
    if parts.is_empty() {
        "Select nodes, frames, or shells in the view.".to_owned()
    } else {
        format!("{} selected", parts.join(" · "))
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Translation {
    Move,
    Copy(u32),
}

#[derive(Clone, Copy)]
pub(crate) enum Operation {
    Copy,
    Move,
}

impl Operation {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Copy => "Copy",
            Self::Move => "Move",
        }
    }

    pub(super) fn action(self, count: &str) -> Result<Translation, &'static str> {
        match self {
            Self::Move => Ok(Translation::Move),
            Self::Copy => super::copy::parse_count(count),
        }
    }
}

pub(super) fn displacement(fields: &[String; 3]) -> Result<[f64; 3], &'static str> {
    let mut delta = [0.0; 3];
    for (axis, field) in fields.iter().enumerate() {
        if !field.trim().is_empty() {
            delta[axis] = field.trim().parse::<f64>().ok().filter(|v| v.is_finite())
                .ok_or("Enter a finite number for each displacement.")?;
        }
    }
    Ok(delta)
}

fn translated(origin: [f64; 3], offset: [f64; 3]) -> [f64; 3] {
    let result = std::array::from_fn(|i| origin[i] + offset[i]);
    let grid = crate::models::geometry::Node::rounded_position(result);
    std::array::from_fn(|i| {
        // Allow a few rounding errors from subtraction, scaling and addition.
        // Cap at 1 nm (1/1000 of the merge tolerance) to preserve fine offsets.
        let scale = origin[i].abs().max(offset[i].abs()).max(result[i].abs());
        let tolerance = (8.0 * f64::EPSILON * scale).min(1e-9);
        if offset[i] != 0.0 && (result[i] - grid[i]).abs() <= tolerance {
            if grid[i] == 0.0 { 0.0 } else { grid[i] }
        } else {
            result[i]
        }
    })
}

pub(super) fn between(base: [f64; 3], point: [f64; 3]) -> [f64; 3] {
    translated(point, base.map(|v| -v))
}

pub(super) struct TranslationInput<'a> {
    pub(super) nodes: &'a [Node],
    pub(super) frames: &'a [Frame],
    pub(super) shells: &'a [Shell],
    pub(super) selected_frames: &'a [usize],
    pub(super) selected_shells: &'a [usize],
    pub(super) delta: [f64; 3],
    pub(super) shells_ctx: &'a ShellContext<'a>,
}

impl TranslationInput<'_> {
    pub(super) fn plan(
        &self,
        selected_nodes: &[usize],
        action: Translation,
    ) -> Result<TransformPlan, &'static str> {
        let Self { selected_frames, selected_shells, frames, shells, delta, .. } = *self;
        if selected_nodes.is_empty() && selected_frames.is_empty() && selected_shells.is_empty() {
            return Err("Nothing is selected.");
        }
        if !delta.iter().all(|v| v.is_finite()) || delta == [0.0; 3] {
            return Err("Enter a nonzero displacement or choose a different point.");
        }
        let mut ids: BTreeSet<_> = selected_nodes.iter().copied().collect();
        for &i in selected_frames {
            ids.extend(frames.get(i).ok_or("Select an existing frame.")?.nodes);
        }
        for &i in selected_shells {
            ids.extend(shells.get(i).ok_or("Select an existing shell.")?.nodes.indices());
        }
        match action {
            Translation::Move => super::r#move::plan(self, &ids),
            Translation::Copy(count) => super::copy::plan(self, &ids, count),
        }
    }

    pub(super) fn destination(&self, i: usize, step: u32) -> Result<[f64; 3], &'static str> {
        let p = self.nodes.get(i).ok_or("Select an existing node.")?.position;
        let next = translated(p, self.delta.map(|v| f64::from(step) * v));
        Model::validate_position(next)?;
        Ok(next)
    }
}
