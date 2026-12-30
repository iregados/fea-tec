use std::path::PathBuf;

use futures_signals::signal::{Mutable, Signal};

use super::super::data::ProjectStorage;
use crate::models::ProjectSnapshot;
use crate::core::notification::Notifications;

struct BusyGuard(Mutable<bool>);

impl Drop for BusyGuard {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

#[derive(Clone)]
pub(crate) struct ViewModel {
    storage: ProjectStorage,
    notifications: Notifications,
    current_path: Mutable<Option<PathBuf>>,
    busy: Mutable<bool>,
    pending_load: Mutable<Option<(PathBuf, ProjectSnapshot, u64)>>,
}

impl ViewModel {
    pub(crate) fn new(storage: ProjectStorage, notifications: Notifications) -> Self {
        Self {
            notifications,
            storage,
            current_path: Mutable::new(None),
            busy: Mutable::new(false),
            pending_load: Mutable::new(None),
        }
    }

    pub(crate) fn saved_path(&self) -> Option<PathBuf> {
        if self.is_busy() || self.pending_load.lock_ref().is_some() {
            return None;
        }
        self.current_path.get_cloned()
    }

    pub(crate) fn is_busy(&self) -> bool {
        self.busy.get()
    }

    pub(crate) fn changes(&self) -> impl Signal<Item = ()> + use<> {
        futures_signals::map_ref! {
            let _busy = self.busy.signal(),
            let _path = self.current_path.signal_ref(|_| ()),
            let _pending = self.pending_load.signal_ref(|_| ()) => ()
        }
    }

    pub(crate) fn take_loaded(&self) -> Option<(PathBuf, ProjectSnapshot, u64)> {
        let mut pending = self.pending_load.lock_mut();
        // Mutably dereferencing an empty slot would wake update again.
        pending.as_ref()?;
        pending.take()
    }

    pub(crate) fn open(&self) {
        let storage = self.storage;
        let current_path = self.current_path.clone();
        let pending_load = self.pending_load.clone();
        self.run_file_task("open", move || {
            let initial = current_path.get_cloned();
            if let Some(path) = (storage.pick_open)(initial.as_deref()) {
                let snapshot = (storage.read)(&path)?;
                let fingerprint = crate::core::data::model_fingerprint(&(storage.encode)(&snapshot)?);
                current_path.set(Some(path.clone()));
                pending_load.set(Some((path, snapshot, fingerprint)));
            }
            Ok(())
        });
    }

    pub(crate) fn save(&self, snapshot: ProjectSnapshot) {
        self.save_with_mode(snapshot, false);
    }

    pub(crate) fn save_as(&self, snapshot: ProjectSnapshot) {
        self.save_with_mode(snapshot, true);
    }

    /// Called on the analysis thread. Cancelling Save As cancels the run.
    pub(crate) fn prepare_run(
        &self,
        snapshot: &ProjectSnapshot,
        locked: bool,
    ) -> Result<Option<(PathBuf, Vec<u8>)>, String> {
        if self.is_busy() || self.pending_load.lock_ref().is_some() {
            return Err("A model file operation is still in progress.".into());
        }
        let expected = (self.storage.encode)(snapshot)?;
        let existing = self.current_path.get_cloned();
        if let Some(path) = &existing
            && (self.storage.exists)(path).map_err(|e| format!("Cannot check {}: {e}", path.display()))?
            && (self.storage.saved_model)(path)? == expected
        {
            return Ok(Some((path.clone(), expected)));
        }
        if locked {
            return Err("Unlock the model to save changes before running analysis.".into());
        }
        let Some(path) = existing.or_else(|| (self.storage.pick_save)(None)) else {
            return Ok(None);
        };
        (self.storage.write)(&path, snapshot)?;
        self.current_path.set(Some(path.clone()));
        Ok(Some((path, expected)))
    }

    fn save_with_mode(&self, snapshot: ProjectSnapshot, force_dialog: bool) {
        let storage = self.storage;
        let notifications = self.notifications.clone();
        let current_path = self.current_path.clone();
        self.run_file_task("save", move || {
            let existing = current_path.get_cloned();
            let target = if force_dialog || existing.is_none() {
                (storage.pick_save)(existing.as_deref())
            } else {
                existing
            };
            if let Some(path) = target {
                (storage.write)(&path, &snapshot)?;
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                let message = format!("Saved {name}");
                current_path.set(Some(path));
                notifications.notify(message);
            }
            Ok(())
        });
    }

    fn run_file_task(
        &self,
        operation: &'static str,
        task: impl FnOnce() -> Result<(), String> + Send + 'static,
    ) {
        if self.busy.get() {
            return;
        }
        self.busy.set(true);
        // Dropping the closure also clears the flag if thread creation fails.
        let guard = BusyGuard(self.busy.clone());
        let notifications = self.notifications.clone();
        let worker = std::thread::Builder::new().spawn(move || {
            let _guard = guard;
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(task)) {
                Ok(Ok(())) => {}
                Ok(Err(error)) => notifications.error(error),
                Err(payload) => {
                    let reason = payload.downcast_ref::<String>().map(String::as_str)
                        .or_else(|| payload.downcast_ref::<&str>().copied())
                        .unwrap_or("Unexpected worker failure.");
                    notifications.error(format!("Could not {operation} model. {reason}"));
                }
            }
        });
        if let Err(error) = worker {
            self.notifications.error(format!("Could not start model {operation}. {error}"));
        }
    }
}
