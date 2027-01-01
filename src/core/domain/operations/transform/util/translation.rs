use std::collections::BTreeSet;

use super::super::{copy, r#move};
use crate::core::domain::geometry::rounded_position;
use crate::core::domain::geometry::shell::corner_ids;
use crate::core::domain::operation_validate::validate_translation;
use crate::core::domain::validation::node::validate_position;
use crate::models::edits::ActionDelta;
use crate::models::geometry::{Frame, FrameId, Node, NodeId, Shell, ShellId};
use crate::app::state::{AssignmentsState, GeometryState, SelectionState};
use crate::models::utils::EntityStore;

pub(crate) enum MoveResult {
    Repositioned(EntityStore<NodeId, [f64; 3]>),
    Merged {
        nodes: Vec<NodeId>,
        frames: Vec<FrameId>,
        shells: Vec<ShellId>,
        positions: EntityStore<NodeId, [f64; 3]>,
        moved: Box<ActionDelta>,
    },
}

/// Adds an offset and checks the resulting coordinates.
fn translated(origin: [f64; 3], offset: [f64; 3]) -> [f64; 3] {
    let result = std::array::from_fn(|i| origin[i] + offset[i]);
    let grid = rounded_position(result);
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

/// Computes the displacement from the base to a point.
pub(crate) fn between(base: [f64; 3], point: [f64; 3]) -> [f64; 3] {
    translated(point, base.map(|v| -v))
}

pub(in super::super) struct TranslationInput<'a> {
    pub(in super::super) nodes: &'a EntityStore<NodeId, Node>,
    pub(in super::super) frames: &'a EntityStore<FrameId, Frame>,
    pub(in super::super) shells: &'a EntityStore<ShellId, Shell>,
    pub(in super::super) selected_frames: &'a [FrameId],
    pub(in super::super) selected_shells: &'a [ShellId],
    delta: [f64; 3],
}

/// Resolve moved nodes and any merges with stationary nodes.
pub(crate) fn moved_elements(
    geometry: &GeometryState,
    selection: &SelectionState,
    delta: [f64; 3],
) -> Result<MoveResult, &'static str> {
    let (input, ids) = translation_input(geometry, selection, delta)?;
    r#move::plan(&input, &ids)
}

/// Collect copied geometry and assignments for the requested repetitions.
pub(crate) fn copied_elements(
    geometry: &GeometryState,
    assignments: &AssignmentsState,
    selection: &SelectionState,
    delta: [f64; 3],
    count: u32,
) -> Result<ActionDelta, &'static str> {
    let (input, ids) = translation_input(geometry, selection, delta)?;
    Ok(*copy::copied_elements(&input, assignments, &ids, count)?)
}

/// Include every selected frame endpoint and shell corner exactly once.
fn translation_input<'a>(
    geometry: &'a GeometryState,
    selection: &'a SelectionState,
    delta: [f64; 3],
) -> Result<(TranslationInput<'a>, BTreeSet<NodeId>), &'static str> {
    let input = TranslationInput {
        nodes: &geometry.nodes,
        frames: &geometry.frames,
        shells: &geometry.shells,
        selected_frames: &selection.frames,
        selected_shells: &selection.shells,
        delta,
    };
    let selected = &selection.nodes;
    validate_translation(selected, input.selected_frames, input.selected_shells, delta)?;
    let mut ids: BTreeSet<_> = selected.iter().copied().collect();
    for &id in input.selected_frames {
        let frame = input.frames.get(id).ok_or("Select an existing frame.")?;
        ids.extend(frame.nodes);
    }
    for &id in input.selected_shells {
        let shell = input.shells.get(id).ok_or("Select an existing shell.")?;
        ids.extend(corner_ids(&shell.nodes));
    }
    Ok((input, ids))
}

impl TranslationInput<'_> {
    /// Computes a node's translated position.
    pub(in super::super) fn destination(&self, i: NodeId, step: u32) -> Result<[f64; 3], &'static str> {
        let p = self.nodes.get(i).ok_or("Select an existing node.")?.position;
        let next = translated(p, self.delta.map(|v| f64::from(step) * v));
        validate_position(next)?;
        Ok(next)
    }
}
