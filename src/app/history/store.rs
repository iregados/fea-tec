use std::collections::VecDeque;

use futures_signals::signal::{Mutable, Signal};

// Limit retained edits during long sessions. Each entry owns only the affected values.
const HISTORY_LIMIT: usize = 100;

struct History<T> {
    entries: VecDeque<T>,
    applied: usize,
    // Unlike the undo cursor, this also distinguishes branches and project replacements.
    revision: u64,
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self { entries: VecDeque::new(), applied: 0, revision: 0 }
    }
}

impl<T> History<T> {
    fn availability(&self) -> (bool, bool) {
        (self.applied > 0, self.applied < self.entries.len())
    }

    fn discard_redo(&mut self) {
        self.entries.truncate(self.applied);
    }

    fn clear(&mut self) {
        self.entries.clear();
        self.applied = 0;
        self.revision += 1;
    }

    fn record(&mut self, operation: T) {
        self.discard_redo();
        if self.entries.len() == HISTORY_LIMIT {
            self.entries.pop_front();
        }
        self.entries.push_back(operation);
        self.applied = self.entries.len();
        self.revision += 1;
    }

    fn undo<E>(&mut self, restore: impl FnOnce(&mut T) -> Result<(), E>) -> Result<(), E> {
        if self.applied > 0 {
            restore(&mut self.entries[self.applied - 1])?;
            self.applied -= 1;
            self.revision += 1;
        }
        Ok(())
    }

    fn redo<E>(&mut self, restore: impl FnOnce(&mut T) -> Result<(), E>) -> Result<(), E> {
        if let Some(edit) = self.entries.get_mut(self.applied) {
            restore(edit)?;
            self.applied += 1;
            self.revision += 1;
        }
        Ok(())
    }
}

pub(crate) struct Store<T>(Mutable<History<T>>);

impl<T> Default for Store<T> {
    fn default() -> Self {
        Self(Mutable::new(History::default()))
    }
}

impl<T> Store<T> {
    pub(crate) fn revision(&self) -> u64 {
        self.0.lock_ref().revision
    }

    pub(crate) fn availability(&self) -> (bool, bool) {
        self.0.lock_ref().availability()
    }

    pub(crate) fn changes(&self) -> impl Signal<Item = u64> + use<T> {
        self.0.signal_ref(|history| history.revision)
    }

    pub(crate) fn clear(&self) {
        self.0.lock_mut().clear();
    }

    /// Record one committed edit. Previews and cancelled edits never enter history.
    pub(crate) fn record(&self, edit: T) {
        self.0.lock_mut().record(edit);
    }

    /// The callback must leave the model unchanged on error and must not reenter history.
    pub(crate) fn undo<E>(&self, restore: impl FnOnce(&mut T) -> Result<(), E>) -> Result<(), E> {
        self.0.lock_mut().undo(restore)
    }

    pub(crate) fn redo<E>(&self, restore: impl FnOnce(&mut T) -> Result<(), E>) -> Result<(), E> {
        self.0.lock_mut().redo(restore)
    }
}
