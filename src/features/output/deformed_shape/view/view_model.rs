use std::path::PathBuf;

use iced::Task;

use crate::core::domain::output::deformed::display_scale;
use crate::app::state::Output;
use crate::features::output::result_session::{ReadCase, ResultSession, State};
use crate::core::theme::sizes::DEFORMATION_RATIO;
use crate::eng::post_processor;
use crate::models::{ProjectSnapshot, output::deformed::DeformedView, load::{LoadCase, LoadCaseId}, utils::EntityStore};

#[derive(Clone, Copy)]
pub(crate) enum Message {
    SelectCase(LoadCaseId),
    Show,
    Close,
}

pub(crate) struct ViewModel(ResultSession<()>);

impl ViewModel {
    pub(crate) fn new(read_case: ReadCase) -> Self {
        Self(ResultSession::new(read_case))
    }

    pub(crate) fn is_open(&self) -> bool {
        self.0.is_open()
    }

    pub(crate) fn open(&mut self, cases: &EntityStore<LoadCaseId, LoadCase>, active: Option<&Output<DeformedView>>) {
        self.0.open(cases, active.map(|o| o.case), ());
    }

    pub(crate) fn close(&mut self) {
        self.0.close();
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }

    pub(super) fn state(&self) -> &State<()> {
        self.0.state()
    }

    pub(crate) fn select(&mut self, id: LoadCaseId) {
        self.0.select_case(id);
    }

    pub(crate) fn show(
        &mut self,
        snapshot: impl FnOnce() -> Option<(PathBuf, ProjectSnapshot)>,
    ) -> Task<(u64, Result<Output<DeformedView>, String>)> {
        self.0.show(
            snapshot,
            |result, ()| {
                let shape = post_processor::deformed_shape(&result)
                    .map_err(|_| "Could not construct the deformed shape.".to_owned())?;
                let scale = display_scale(&shape, DEFORMATION_RATIO);
                let caption = format!("Deformed shape · {}", result.name());
                Ok(DeformedView {
                    shape,
                    displacements: result.into_displacements(),
                    scale,
                    caption,
                })
            },
        )
    }

    pub(crate) fn finish(
        &mut self,
        request_id: u64,
        result: Result<Output<DeformedView>, String>,
    ) -> Option<Output<DeformedView>> {
        self.0.finish(request_id, result)
    }
}
