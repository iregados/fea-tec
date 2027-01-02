use super::super::domain::{Dialog, FileAction, Mode, ViewAction};

#[derive(Clone, Copy)]
pub(crate) enum Message {
    File(FileAction),
    Unlock,
    Undo,
    Redo,
    ToggleMode(Mode),
    View(ViewAction),
    Open(Dialog),
}

#[derive(Default)]
pub(crate) struct ViewModel {
    mode: Option<Mode>,
}

impl ViewModel {
    pub(crate) fn mode(&self) -> Option<Mode> {
        self.mode
    }

    pub(crate) fn cancel(&mut self) {
        self.mode = None;
    }

    pub(crate) fn toggle(&mut self, mode: Mode) {
        self.mode = (self.mode != Some(mode)).then_some(mode);
    }
}
