use std::collections::VecDeque;

use super::Target;

const HISTORY_LIMIT: usize = 100;

pub(super) struct Entry {
    undo: Box<dyn Fn(&mut Target<'_>) + Send + Sync>,
    redo: Box<dyn Fn(&mut Target<'_>) + Send + Sync>,
}

impl Entry {
    /// Replay the same operation with its previous or next values.
    pub(super) fn from_pair<S: Send + Sync + 'static>(
        prev: S,
        next: S,
        apply: fn(&mut Target<'_>, &S),
    ) -> Self {
        Self {
            undo: Box::new(move |ctx| apply(ctx, &prev)),
            redo: Box::new(move |ctx| apply(ctx, &next)),
        }
    }
}

pub(crate) struct History {
    entries: VecDeque<Entry>,
    applied: usize,
    revision: u64,
}

impl Default for History {
    /// Start with an empty history.
    fn default() -> Self {
        Self { entries: VecDeque::new(), applied: 0, revision: 0 }
    }
}

impl History {
    /// Return the current edit revision.
    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }

    /// Report whether undo and redo are available.
    pub(crate) fn availability(&self) -> (bool, bool) {
        (self.applied > 0, self.applied < self.entries.len())
    }

    /// Discard both directions of history.
    pub(crate) fn clear(&mut self) {
        self.entries.clear();
        self.applied = 0;
        self.revision += 1;
    }

    /// Append one edit and discard the redo branch.
    pub(super) fn record(&mut self, entry: Entry) {
        let applied = self.applied;
        self.entries.truncate(applied);
        if self.entries.len() == HISTORY_LIMIT {
            self.entries.pop_front();
        }
        self.entries.push_back(entry);
        self.applied = self.entries.len();
        self.revision += 1;
    }

    /// Restore the previous values of the last applied edit.
    pub(crate) fn undo(&mut self, ctx: &mut Target<'_>) {
        if let Some(previous) = self.applied.checked_sub(1) {
            (self.entries[previous].undo)(ctx);
            self.applied = previous;
            self.revision += 1;
        }
    }

    /// Reapply the next edit if available.
    pub(crate) fn redo(&mut self, ctx: &mut Target<'_>) {
        let next = self.applied;
        if let Some(entry) = self.entries.get(next) {
            (entry.redo)(ctx);
            self.applied += 1;
            self.revision += 1;
        }
    }
}
