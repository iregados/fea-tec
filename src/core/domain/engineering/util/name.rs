/// Increments the highest numbered name matching the prefix, starting at 1.
pub(in crate::core::domain::engineering) fn next_name<'a>(
    prefix: &str,
    names: impl Iterator<Item = &'a str>,
) -> String {
    let next = names
        .filter_map(|name| {
            let (label, number) = name.trim().rsplit_once(' ')?;
            if !label.eq_ignore_ascii_case(prefix) {
                return None;
            }
            number.parse::<u64>().ok()?.checked_add(1)
        })
        .max()
        .unwrap_or(1);
    format!("{prefix} {next}")
}
