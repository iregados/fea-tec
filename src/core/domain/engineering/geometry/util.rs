use std::collections::HashSet;

/// Avoid building a lookup set when the first candidate is available.
pub(super) fn default_label<'a>(existing: impl ExactSizeIterator<Item = &'a str> + Clone) -> String {
    let candidate = (existing.len() + 1).to_string();
    if existing.clone().any(|label| label == candidate) {
        unused_labels(existing).next().expect("infinite label sequence")
    } else {
        candidate
    }
}

/// Yields unused numeric labels starting one above the entity count.
pub(super) fn unused_labels<'a>(
    existing: impl ExactSizeIterator<Item = &'a str>,
) -> impl Iterator<Item = String> + 'a {
    let first = existing.len() + 1;
    let used: HashSet<_> = existing.collect();
    (first..)
        .map(|i| i.to_string())
        .filter(move |label| !used.contains(label.as_str()))
}
