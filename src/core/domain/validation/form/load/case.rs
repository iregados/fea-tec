use std::collections::HashSet;

use crate::models::load::LoadName;

/// Trims load case names and checks uniqueness.
pub(crate) fn validate_names(items: &mut [LoadName]) -> Result<(), (usize, &'static str)> {
    let mut names = HashSet::new();
    for (index, item) in items.iter_mut().enumerate() {
        item.name = item.name.trim().to_owned();
        if item.name.is_empty() {
            return Err((index, "Enter a load name."));
        }
        if !names.insert(item.name.to_lowercase()) {
            return Err((index, "A load with this name already exists."));
        }
    }
    Ok(())
}
