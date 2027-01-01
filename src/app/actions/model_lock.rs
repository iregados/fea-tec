use crate::app::App;

impl App {
    /// Check whether editing is allowed and report any lock error.
    pub(in crate::app) fn allow_edit(&mut self) -> bool {
        if let Err(err) = self.locker.allow_edit() {
            self.notifications.error(err);
            return false;
        }
        true
    }
}
