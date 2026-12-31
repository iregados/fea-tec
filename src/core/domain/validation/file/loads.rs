use crate::models::{
    FrameId, NodeId, ShellId,
    geometry::{Frame, Node, Shell},
    load::{DEAD, DEAD_ID, FrameLoad, LoadCase, LoadCaseKind, NodeLoad, ShellLoad},
    utils::EntityStore,
};

/// Checks that the first case is the built-in DEAD case.
pub(crate) fn validate_dead(cases: &[LoadCase]) -> Result<(), String> {
    if !cases.first().is_some_and(|c| c.id == DEAD_ID && c.name == DEAD && c.kind == LoadCaseKind::Dead) {
        return Err("The first load case must be DEAD with ID 1 and kind Dead.".into());
    }
    Ok(())
}

/// Rejects nonfinite self-weight factors.
pub(crate) fn self_weight(name: &str, factor: f64) -> Result<(), String> {
    if !factor.is_finite() {
        return Err(format!("Load case '{name}' has a non-finite self-weight factor."));
    }
    Ok(())
}

/// Checks the target node and node load values.
pub(crate) fn node_load(
    name: &str,
    id: NodeId,
    load: &NodeLoad,
    nodes: &EntityStore<NodeId, Node>,
) -> Result<(), String> {
    if !nodes.contains(id) {
        return Err(format!("Load case '{name}' references missing node {}.", id.0));
    }
    if !load.force.iter().chain(&load.moment).all(|v| v.is_finite()) {
        return Err(format!("Load case '{name}' has a non-finite load on node {}.", id.0));
    }
    Ok(())
}

/// Checks the target frame and distributed load values.
pub(crate) fn frame_load(
    name: &str,
    id: FrameId,
    load: &FrameLoad,
    frames: &EntityStore<FrameId, Frame>,
) -> Result<(), String> {
    if !frames.contains(id) {
        return Err(format!("Load case '{name}' references missing frame {}.", id.0));
    }
    if !load.uniform.iter().all(|v| v.is_finite()) {
        return Err(format!("Load case '{name}' has a non-finite load on frame {}.", id.0));
    }
    Ok(())
}

/// Checks the target shell and surface load values.
pub(crate) fn shell_load(
    name: &str,
    id: ShellId,
    load: &ShellLoad,
    shells: &EntityStore<ShellId, Shell>,
) -> Result<(), String> {
    if !shells.contains(id) {
        return Err(format!("Load case '{name}' references missing shell {}.", id.0));
    }
    if !load.uniform.iter().all(|v| v.is_finite()) {
        return Err(format!("Load case '{name}' has a non-finite load on shell {}.", id.0));
    }
    Ok(())
}
