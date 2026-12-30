use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct ShellSectionId(pub u64);

pub(crate) type ShellSectionLibrary = Vec<Arc<ShellSection>>;

#[derive(Debug, PartialEq)]
pub(crate) struct ShellSection {
    pub(crate) id: ShellSectionId,
    pub(crate) name: String,
    thickness_m: f64,
}

impl ShellSection {
    pub(crate) fn new(id: ShellSectionId, name: &str, thickness_m: f64) -> Result<Self, &'static str> {
        if id.0 == 0 {
            return Err("Invalid shell section ID.");
        }
        if name.trim().is_empty() {
            return Err("Enter a shell section name.");
        }
        if !thickness_m.is_finite() || thickness_m <= 0.0 {
            return Err("Enter a finite positive thickness in metres.");
        }
        Ok(Self { id, name: name.trim().to_owned(), thickness_m })
    }

    pub(crate) fn thickness_m(&self) -> f64 {
        self.thickness_m
    }
}
