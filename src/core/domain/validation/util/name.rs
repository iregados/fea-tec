use std::collections::HashSet;

/// Records a trimmed, nonblank name once, ignoring ASCII case.
pub(crate) fn validate_name(names: &mut HashSet<String>, name: &str) -> bool {
    let name = name.trim();
    !name.is_empty() && names.insert(name.to_ascii_lowercase())
}
