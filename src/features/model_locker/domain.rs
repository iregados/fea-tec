use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Clone)]
pub(super) struct Output {
    pub(super) path: PathBuf,
    pub(super) modified: SystemTime,
    pub(super) bytes: u64,
}

#[derive(Default)]
pub(super) enum State {
    #[default]
    Unlocked,
    Checking,
    Locked(Output),
    Removing,
}
