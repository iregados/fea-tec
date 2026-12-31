use crate::core::domain::geometry::shell::shell_key;
use crate::models::geometry::ShellNodes;

/// Checks whether a shell repeats a corner node.
pub(in crate::core::domain) fn has_duplicates(nodes: ShellNodes) -> bool {
    match nodes {
        ShellNodes::Triangle([a, b, c]) => a == b || a == c || b == c,
        ShellNodes::Quad([a, b, c, d]) => a == b || a == c || a == d || b == c || b == d || c == d,
    }
}

/// Rejects repeated corners and existing faces regardless of winding.
pub(in crate::core::domain) fn validate_create(
    corners: ShellNodes,
    occupied: impl FnOnce(ShellNodes) -> bool,
) -> Result<(), &'static str> {
    if has_duplicates(corners) {
        return Err("Choose a different corner.");
    }
    if occupied(shell_key(corners)) {
        return Err("A shell already connects these nodes.");
    }
    Ok(())
}
