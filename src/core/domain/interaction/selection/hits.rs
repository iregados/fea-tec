/// Merges prior selections in geometry order, testing only visible, unselected objects.
pub(super) fn collect_hits<Id: Copy + PartialEq, T>(
    objects: impl Iterator<Item = (Id, T)>,
    selected: &[Id],
    visible: bool,
    hit: impl Fn(T) -> bool,
) -> Vec<Id> {
    let mut prior = selected.iter().copied().peekable();
    objects
        .filter_map(|(id, object)| {
            (prior.next_if_eq(&id).is_some() || (visible && hit(object))).then_some(id)
        })
        .collect()
}
