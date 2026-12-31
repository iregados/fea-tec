use std::fmt;
use std::hash::Hash;

/// Stable identifier convertible to a store key.
pub(crate) trait EntityId: Copy + Eq + Ord + Hash + fmt::Debug {
    fn raw(self) -> u64;
    fn from_raw(raw: u64) -> Self;
}

macro_rules! entity_id {
    ($id:ident) => {
        /// Identifies an entity independently of its position in the store.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub(crate) struct $id(pub(crate) u64);

        impl EntityId for $id {
            fn raw(self) -> u64 {
                self.0
            }

            fn from_raw(raw: u64) -> Self {
                Self(raw)
            }
        }
    };
}

entity_id!(NodeId);
entity_id!(FrameId);
entity_id!(ShellId);
entity_id!(MaterialId);
entity_id!(FrameSectionId);
entity_id!(ShellSectionId);
entity_id!(LoadCaseId);
