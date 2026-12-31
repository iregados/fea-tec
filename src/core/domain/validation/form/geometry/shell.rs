pub(crate) use super::super::load::shell::parse_patch;
use crate::core::domain::geometry::shell::{default_label, shell_key};
use crate::core::domain::{geometry, validation::shell};
use crate::models::geometry::{EntityStore, Node, NodeId, Shell, ShellId, ShellNodes};

/// Repeating the first corner closes a triangle after three distinct picks.
pub(crate) fn next_face(
    corners: &[NodeId],
    picked: NodeId,
) -> Result<Option<ShellNodes>, &'static str> {
    match *corners {
        [a, b, c] if picked == a => Ok(Some(ShellNodes::Triangle([a, b, c]))),
        _ if corners.contains(&picked) => Err("Choose a different corner."),
        [a, b, c] => Ok(Some(ShellNodes::Quad([a, b, c, picked]))),
        _ => Ok(None),
    }
}

pub(crate) fn validate_create(
    face: ShellNodes,
    nodes: &EntityStore<NodeId, Node>,
    shells: &EntityStore<ShellId, Shell>,
) -> Result<Shell, &'static str> {
    shell::validate_create(face, |key| shells.values().any(|s| shell_key(s.nodes) == key))?;
    geometry::shell(default_label(shells), face, 0.0, |id| nodes.get(id).map(|node| node.position))
}

/// Checks that a trimmed shell label is nonblank and unique.
pub(crate) fn validate_label(
    id: ShellId,
    value: &str,
    shells: &EntityStore<ShellId, Shell>,
) -> Result<String, &'static str> {
    let value = value.trim();
    if value.is_empty() {
        return Err("Enter a label.");
    }
    if shells.iter().any(|(other_id, shell)| other_id != id && shell.label == value) {
        return Err("This label is already in use.");
    }
    Ok(value.to_owned())
}
