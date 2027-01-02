use std::time::{Duration, Instant};

const AUTO_DISMISS: Duration = Duration::from_secs(5);
const MAX_NOTIFICATIONS: usize = 5;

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
    /// Return the earliest dismissal deadline, if any cards remain.
    pub(crate) fn next_expiration(&self) -> Option<Instant> {
        self.items.first().map(|item| item.expires_at)
    }

    /// Show an informational notification.
    pub(crate) fn notify(&mut self, message: impl Into<String>) {
        self.push_notification(message.into(), false);
    }

    /// Show an error notification.
    pub(crate) fn error(&mut self, message: impl Into<String>) {
        self.push_notification(message.into(), true);
    }

    /// Append a timed notification, evicting the oldest when full.
    fn push_notification(&mut self, message: String, error: bool) {
        self.next_id = self.next_id.wrapping_add(1);
        let id = self.next_id;
        let expires_at = Instant::now() + AUTO_DISMISS;
        if self.items.len() == MAX_NOTIFICATIONS {
            self.items.remove(0);
        }
        self.items.push(Notification { id, message, error, expires_at });
    }

    /// List notifications from oldest to newest.
    pub(super) fn notifications(&self) -> &[Notification] {
        &self.items
    }

    /// Remove the notification closed by the user.
    pub(crate) fn dismiss(&mut self, id: u64) {
        self.items.retain(|item| item.id != id);
    }

    /// Remove all notifications whose deadlines have passed.
    pub(crate) fn prune_expired(&mut self) {
        let now = Instant::now();
        self.items.retain(|item| item.expires_at > now);
    }
}
