use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use futures_signals::signal::{Mutable, Signal};

const AUTO_DISMISS: Duration = Duration::from_secs(5);
const MAX_NOTIFICATIONS: usize = 5;

#[derive(Clone)]
pub(super) struct Notification {
    pub(super) id: u64,
    pub(super) message: Arc<str>,
    pub(super) error: bool,
    expires_at: Instant,
}

struct Shared {
    items: Mutable<Vec<Notification>>,
    wake_lock: Mutex<Option<u64>>,
    wake_cvar: Condvar,
}

pub(crate) struct ViewModel {
    shared: Arc<Shared>,
    next_id: AtomicU64,
}

impl Drop for ViewModel {
    fn drop(&mut self) {
        *self.shared.wake_lock.lock().unwrap_or_else(|e| e.into_inner()) = None;
        self.shared.wake_cvar.notify_one();
    }
}

impl Default for ViewModel {
    fn default() -> Self {
        Self::new()
    }
}

impl ViewModel {
    fn new() -> Self {
        let shared = Arc::new(Shared {
            items: Mutable::new(Vec::new()),
            wake_lock: Mutex::new(Some(0)),
            wake_cvar: Condvar::new(),
        });
        let worker_shared = Arc::clone(&shared);
        let _ = std::thread::Builder::new()
            .name("notification-timer".into())
            .spawn(move || expiry_loop(worker_shared));
        Self { shared, next_id: AtomicU64::new(1) }
    }

    pub(crate) fn notify(&self, message: impl Into<String>) {
        self.show(message.into(), false);
    }

    pub(crate) fn error(&self, message: impl Into<String>) {
        self.show(message.into(), true);
    }

    fn show(&self, message: String, error: bool) {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let expires_at = Instant::now() + AUTO_DISMISS;
        {
            let mut items = self.shared.items.lock_mut();
            if items.len() >= MAX_NOTIFICATIONS {
                let excess = items.len() + 1 - MAX_NOTIFICATIONS;
                items.drain(..excess);
            }
            items.push(Notification { id, message: message.into(), error, expires_at });
        }
        self.wake();
    }

    pub(super) fn current(&self) -> Vec<Notification> {
        self.shared.items.get_cloned()
    }

    pub(crate) fn changes(&self) -> impl Signal<Item = ()> + use<> {
        self.shared.items.signal_ref(|_| ())
    }

    pub(super) fn dismiss(&self, id: u64) {
        let exists = self.shared.items.lock_ref().iter().any(|item| item.id == id);
        if exists {
            self.shared.items.lock_mut().retain(|item| item.id != id);
            self.wake();
        }
    }

    fn wake(&self) {
        let mut generation = self.shared.wake_lock.lock().unwrap_or_else(|e| e.into_inner());
        *generation = generation.map(|value| value.wrapping_add(1));
        self.shared.wake_cvar.notify_one();
    }
}

fn expiry_loop(shared: Arc<Shared>) {
    loop {
        let seen = *shared.wake_lock.lock().unwrap_or_else(|e| e.into_inner());
        if seen.is_none() {
            return;
        }
        let now = Instant::now();
        let has_expired = shared.items.lock_ref().iter().any(|item| item.expires_at <= now);
        if has_expired {
            shared.items.lock_mut().retain(|item| item.expires_at > now);
        }
        let next_expiry = shared.items.lock_ref().iter().map(|item| item.expires_at).min();

        let guard = shared.wake_lock.lock().unwrap_or_else(|e| e.into_inner());
        if *guard != seen {
            continue;
        }
        match next_expiry {
            Some(expiry) => {
                let wait = expiry.saturating_duration_since(Instant::now());
                if !wait.is_zero() {
                    let _ = shared.wake_cvar.wait_timeout(guard, wait);
                }
            }
            None => {
                drop(shared.wake_cvar.wait(guard));
            }
        }
    }
}
