use crate::models::utils::EntityStore;
pub(crate) use crate::models::utils::ShellSectionId;

/// Shell sections indexed by their stable IDs.
pub(crate) type ShellSectionLibrary = EntityStore<ShellSectionId, ShellSection>;

/// Named shell section with thickness in metres.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ShellSection {
    pub(crate) id: ShellSectionId,
    pub(crate) name: String,
    pub(crate) thickness: f64,
}
