use std::path::PathBuf;
use std::sync::Arc;

use iced::Task;

use super::super::data::ProjectStorage;
use crate::models::ProjectSnapshot;

#[derive(Clone)]
pub(crate) enum Message {
    Opened(Result<Option<(PathBuf, Arc<ProjectSnapshot>, u64)>, String>),
    Saved(Result<Option<PathBuf>, String>),
}

#[derive(Clone)]
pub(crate) struct ViewModel {
    storage: ProjectStorage,
    current_path: Option<PathBuf>,
    busy: bool,
}

impl ViewModel {
    pub(crate) fn new(storage: ProjectStorage) -> Self {
        Self {
            storage,
            current_path: None,
            busy: false,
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

    pub(crate) fn open(&mut self) -> Task<Message> {
        if self.busy {
            return Task::none();
        }
        self.busy = true;
        let storage = self.storage;
        let initial = self.current_path.clone();
        Task::perform(
            async move {
                let Some(path) = (storage.pick_open)(initial.as_deref()) else {
                    return Ok(None);
                };
                let snapshot = (storage.read)(&path)?;
                let fingerprint = crate::core::data::model_fingerprint(&(storage.encode)(&snapshot)?);
                Ok(Some((path, Arc::new(snapshot), fingerprint)))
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
        result: Result<Option<(PathBuf, Arc<ProjectSnapshot>, u64)>, String>,
    ) -> Result<Option<(PathBuf, ProjectSnapshot, u64)>, String> {
        self.busy = false;
        match result {
            Ok(Some((path, snapshot, fingerprint))) => {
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
                Ok(Some((path, snapshot, fingerprint)))
            }
            Ok(None) => Ok(None),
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

    /// Called on the analysis thread. Cancelling Save As cancels the run.
    pub(crate) fn prepare_run(
        &self,
        snapshot: &ProjectSnapshot,
        locked: bool,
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
        let Some(path) = self.current_path.clone().or_else(|| (self.storage.pick_save)(None)) else {
            return Ok(None);
        };
        (self.storage.write)(&path, snapshot)?;
        Ok(Some((path, expected)))
    }
}
