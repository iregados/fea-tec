use std::collections::{BTreeMap, BTreeSet};

use super::super::TranslationPlan;
use super::super::util::{TranslationInput, spatial};
use super::merge::plan_move_merge;
use crate::models::geometry::NodeId;
use crate::models::utils::EntityStore;

/// Plans a move and detects merges with stationary nodes.
pub(in super::super) fn plan(
    input: &TranslationInput<'_>,
    ids: &BTreeSet<NodeId>,
) -> Result<TranslationPlan, &'static str> {
    let nodes = input.nodes;
    let stationary = spatial::from_nodes(nodes.iter().filter(|(id, _)| !ids.contains(id)));
    let mut positions = EntityStore::new();
    let mut merges = BTreeMap::new();
    for &i in ids {
        let dest = input.destination(i, 1)?;
        if let Some(target) = spatial::find(&stationary, dest) {
            merges.insert(i, target);
        } else if dest != nodes.get(i).ok_or("Select an existing node.")?.position {
            positions.set(i, Some(dest));
        }
    }
    if merges.is_empty() {
        Ok(TranslationPlan::Move(positions))
    } else {
        plan_move_merge(input, positions, &merges)
    }
}
