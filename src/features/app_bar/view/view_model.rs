use futures_signals::signal::{Mutable, ReadOnlyMutable};

use super::super::domain::Mode;

#[derive(Default)]
pub(crate) struct ViewModel {
    mode: Mutable<Option<Mode>>,
}

impl ViewModel {
    pub(crate) fn mode(&self) -> ReadOnlyMutable<Option<Mode>> {
        self.mode.read_only()
    }

    pub(crate) fn cancel(&self) {
        self.mode.set_neq(None);
    }

    pub(super) fn toggle(&self, mode: Mode) {
        self.mode.set((self.mode.get() != Some(mode)).then_some(mode));
    }
}
