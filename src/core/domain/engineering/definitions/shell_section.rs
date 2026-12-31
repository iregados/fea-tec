/// Increments the highest numbered shell section name.
pub(crate) fn next_name<'a>(names: impl Iterator<Item = &'a str>) -> String {
    crate::core::domain::engineering::util::next_name("Shell", names)
}
