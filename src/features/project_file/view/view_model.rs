use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use iced::Task;

use super::super::data::ProjectStorage;
use crate::models::ProjectSnapshot;

#[derive(Clone)]
pub(crate) enum Message {
    OpenPicked(Option<PathBuf>),
    Opened(Result<(PathBuf, Arc<ProjectSnapshot>, u64), String>),
    Saved(Result<Option<PathBuf>, String>),
}

#[derive(Clone)]
pub(crate) struct ViewModel {
    storage: ProjectStorage,
    current_path: Option<PathBuf>,
    busy: bool,
    loading: Option<(String, Instant)>,
}

impl ViewModel {
    pub(crate) fn new(storage: ProjectStorage) -> Self {
        Self {
            storage,
            current_path: None,
            busy: false,
            loading: None,
        }
    }

    pub(crate) fn saved_path(&self) -> Option<PathBuf> {
        if self.busy {
            return None;
        }
        self.current_path.clone()
    }

    pub(crate) fn is_busy(&self) -> bool {
        self.busy
    }

    pub(crate) fn loading(&self) -> Option<(&str, Instant)> {
        self.loading.as_ref().map(|(name, start)| (name.as_str(), *start))
    }

    pub(crate) fn open(&mut self) -> Task<Message> {
        if self.busy {
            return Task::none();
        }
        self.busy = true;
        let storage = self.storage;
        let initial = self.current_path.clone();
        Task::perform(
            async move { (storage.pick_open)(initial.as_deref()) },
            Message::OpenPicked,
        )
    }

    pub(crate) fn load_picked(&mut self, path: Option<PathBuf>) -> Task<Message> {
        let Some(path) = path else {
            self.busy = false;
            self.loading = None;
            return Task::none();
        };
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("model.json")
            .to_owned();
        self.loading = Some((name, Instant::now()));
        let storage = self.storage;
        Task::perform(
            async move {
                let snapshot = (storage.read)(&path)?;
                let fingerprint =
                    crate::core::data::model_fingerprint(&(storage.encode)(&snapshot)?);
                Ok((path, Arc::new(snapshot), fingerprint))
            },
            Message::Opened,
        )
    }

    pub(crate) fn save(&mut self, snapshot: ProjectSnapshot) -> Task<Message> {
        self.save_with_mode(snapshot, false)
    }

    pub(crate) fn save_as(&mut self, snapshot: ProjectSnapshot) -> Task<Message> {
        self.save_with_mode(snapshot, true)
    }

    fn save_with_mode(&mut self, snapshot: ProjectSnapshot, force_dialog: bool) -> Task<Message> {
        if self.busy {
            return Task::none();
        }
        self.busy = true;
        let storage = self.storage;
        let current = self.current_path.clone();
        Task::perform(
            async move {
                let target = if force_dialog {
                    (storage.pick_save)(current.as_deref())
                } else {
                    current.or_else(|| (storage.pick_save)(None))
                };
                let Some(path) = target else {
                    return Ok(None);
                };
                (storage.write)(&path, &snapshot)?;
                Ok(Some(path))
            },
            Message::Saved,
        )
    }

    pub(crate) fn finish_open(
        &mut self,
        result: Result<(PathBuf, Arc<ProjectSnapshot>, u64), String>,
    ) -> Result<(PathBuf, ProjectSnapshot, u64), String> {
        self.busy = false;
        self.loading = None;
        match result {
            Ok((path, snapshot, fingerprint)) => {
                self.current_path = Some(path.clone());
                let snapshot = Arc::try_unwrap(snapshot).unwrap_or_else(|arc| ProjectSnapshot {
                    nodes: arc.nodes.clone(),
                    frames: arc.frames.clone(),
                    shells: arc.shells.clone(),
                    materials: arc.materials.clone(),
                    frame_sections: arc.frame_sections.clone(),
                    shell_sections: arc.shell_sections.clone(),
                    restraints: arc.restraints.clone(),
                    frame_properties: arc.frame_properties.clone(),
                    shell_properties: arc.shell_properties.clone(),
                    loads: arc.loads.clone(),
                });
                Ok((path, snapshot, fingerprint))
            }
            Err(error) => Err(error),
        }
    }

    pub(crate) fn finish_save(
        &mut self,
        result: Result<Option<PathBuf>, String>,
    ) -> Result<Option<PathBuf>, String> {
        self.busy = false;
        if let Ok(Some(path)) = &result {
            self.current_path = Some(path.clone());
        }
        result
    }

    /// Prepare the analysis file and signal when a save is needed before prompting or writing.
    pub(crate) fn prepare_run(
        &self,
        snapshot: &ProjectSnapshot,
        locked: bool,
        on_save_start: impl FnOnce(),
    ) -> Result<Option<(PathBuf, Vec<u8>)>, String> {
        if self.busy {
            return Err("A model file operation is still in progress.".into());
        }
        let expected = (self.storage.encode)(snapshot)?;
        if let Some(path) = &self.current_path
            && (self.storage.exists)(path).map_err(|e| format!("Cannot check {}: {e}", path.display()))?
            && (self.storage.saved_model)(path)? == expected
        {
            return Ok(Some((path.clone(), expected)));
        }
        if locked {
            return Err("Unlock the model to save changes before running analysis.".into());
        }
        on_save_start();
        let Some(path) = self.current_path.clone().or_else(|| (self.storage.pick_save)(None)) else {
            return Ok(None);
        };
        (self.storage.write)(&path, snapshot)?;
        Ok(Some((path, expected)))
    }
}
