/// Reserves original IDs during editing so new definitions cannot inherit deleted assignments.
pub(crate) struct DefinitionIds {
    original: std::collections::HashSet<u64>,
    candidates: std::ops::RangeInclusive<u64>,
}

impl DefinitionIds {
    /// Reserves original IDs to prevent assignment reuse during edits.
    pub(crate) fn new(ids: impl Iterator<Item = u64>) -> Self {
        Self {
            original: ids.collect(),
            candidates: 1..=u64::MAX,
        }
    }

    /// Finds the next ID outside the original set.
    pub(crate) fn allocate(&mut self) -> Option<u64> {
        self.candidates.find(|id| !self.original.contains(id))
    }
}
