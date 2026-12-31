use crate::models::geometry::NodeId;

/// Orders endpoint IDs for direction-independent comparisons.
pub(in crate::core::domain) fn ordered([a, b]: [NodeId; 2]) -> [NodeId; 2] {
    [a.min(b), a.max(b)]
}

/// Rejects an existing connection even if the endpoints are reversed.
pub(in crate::core::domain) fn validate_create(
    nodes: [NodeId; 2],
    occupied: impl FnOnce([NodeId; 2]) -> bool,
) -> Result<(), &'static str> {
    if occupied(ordered(nodes)) {
        return Err("These nodes are already connected.");
    }
    Ok(())
}
