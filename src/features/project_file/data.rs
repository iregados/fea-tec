use std::path::{Path, PathBuf};

use crate::models::ProjectSnapshot;

/// Encoding and saved-model reads must produce comparable bytes for analysis.
#[derive(Clone, Copy)]
pub(crate) struct ProjectStorage {
    pub(crate) pick_open: fn(Option<&Path>) -> Option<PathBuf>,
    pub(crate) pick_save: fn(Option<&Path>) -> Option<PathBuf>,
    pub(crate) exists: fn(&Path) -> std::io::Result<bool>,
    pub(crate) read: fn(&Path) -> Result<ProjectSnapshot, String>,
    pub(crate) write: fn(&Path, &ProjectSnapshot) -> Result<(), String>,
    pub(crate) encode: fn(&ProjectSnapshot) -> Result<Vec<u8>, String>,
    pub(crate) saved_model: fn(&Path) -> Result<Vec<u8>, String>,
}

fn model_dialog() -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter(format!("{} Model", crate::core::APP_NAME), &["json"])
}

pub(crate) fn pick_open_path(initial: Option<&Path>) -> Option<PathBuf> {
    let mut dialog = model_dialog();
    if let Some(dir) = initial.and_then(Path::parent) {
        dialog = dialog.set_directory(dir);
    }
    dialog.pick_file()
}

pub(crate) fn pick_save_path(initial: Option<&Path>) -> Option<PathBuf> {
    let mut dialog = model_dialog();
    if let Some(path) = initial {
        if let Some(dir) = path.parent() {
            dialog = dialog.set_directory(dir);
        }
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            dialog = dialog.set_file_name(name);
        }
    } else {
        dialog = dialog.set_file_name("model.json");
    }
    dialog.save_file().map(|mut path| {
        if path.extension().is_none() {
            path.set_extension("json");
        }
        path
    })
}
