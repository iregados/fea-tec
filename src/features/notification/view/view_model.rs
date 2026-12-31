use std::time::{Duration, Instant};

const AUTO_DISMISS: Duration = Duration::from_secs(5);
const MAX_NOTIFICATIONS: usize = 5;

#[derive(Clone)]
pub(super) struct Notification {
    pub(super) id: u64,
    pub(super) message: String,
    pub(super) error: bool,
    expires_at: Instant,
}

#[derive(Default)]
pub(crate) struct ViewModel {
    items: Vec<Notification>,
    next_id: u64,
}

impl ViewModel {
    pub(crate) fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub(crate) fn notify(&mut self, message: impl Into<String>) {
        self.show(message.into(), false);
    }

    pub(crate) fn error(&mut self, message: impl Into<String>) {
        self.show(message.into(), true);
    }

    fn show(&mut self, message: String, error: bool) {
        self.next_id = self.next_id.wrapping_add(1);
        let id = self.next_id;
        let expires_at = Instant::now() + AUTO_DISMISS;
        if self.items.len() >= MAX_NOTIFICATIONS {
            let excess = self.items.len() + 1 - MAX_NOTIFICATIONS;
            self.items.drain(..excess);
        }
        self.items.push(Notification { id, message, error, expires_at });
    }

    pub(super) fn current(&self) -> &[Notification] {
        &self.items
    }

    pub(crate) fn dismiss(&mut self, id: u64) {
        self.items.retain(|item| item.id != id);
    }

    pub(crate) fn prune_expired(&mut self) {
        let now = Instant::now();
        self.items.retain(|item| item.expires_at > now);
    }
}
