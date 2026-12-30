use std::path::{Path, PathBuf};
use std::sync::Arc;

use futures_signals::signal::{Mutable, Signal};

use crate::eng::post_processor::SolvedCase;
use crate::models::{ProjectSnapshot, load::{LoadCase, LoadCaseId}};

pub(crate) struct Output<V> {
    pub(crate) case: LoadCaseId,
    pub(crate) view: Arc<V>,
}

pub(crate) struct Session<Opt> {
    pub(crate) selected: Option<LoadCaseId>,
    pub(crate) option: Opt,
    pub(crate) error: Option<String>,
    pub(crate) loading: bool,
}

pub(crate) struct State<Opt> {
    pub(crate) session: Option<Session<Opt>>,
    request: Option<Arc<()>>,
}

impl<Opt> Default for State<Opt> {
    fn default() -> Self {
        Self {
            session: None,
            request: None,
        }
    }
}

pub(crate) type ReadCase = for<'a> fn(
    &Path,
    &'a ProjectSnapshot,
    LoadCaseId,
) -> Result<SolvedCase<'a>, Box<dyn std::error::Error>>;

pub(crate) struct ResultSession<Opt> {
    read_case: ReadCase,
    state: Mutable<State<Opt>>,
}

impl<Opt: Copy + Send + Sync + 'static> ResultSession<Opt> {
    pub(crate) fn new(read_case: ReadCase) -> Self {
        Self { read_case, state: Default::default() }
    }

    pub(crate) fn changes(&self) -> impl Signal<Item = ()> + use<Opt> {
        self.state.signal_ref(|_| ())
    }

    pub(crate) fn is_open(&self) -> bool {
        self.state.lock_ref().session.is_some()
    }

    pub(crate) fn open(&self, cases: &[LoadCase], active: Option<LoadCaseId>, option: Opt) {
        let mut state = self.state.lock_mut();
        let active = active.filter(|id| cases.iter().any(|c| c.id == *id));
        let selected = active.or_else(|| cases.first().map(|c| c.id));
        state.session = Some(Session {
            selected,
            option,
            error: None,
            loading: false,
        });
    }

    pub(crate) fn close(&self) {
        let mut state = self.state.lock_mut();
        state.session = None;
        state.request = None;
    }

    pub(crate) fn clear(&self) {
        let mut state = self.state.lock_mut();
        state.request = None;
        if let Some(session) = state.session.as_mut() {
            session.loading = false;
        }
    }

    pub(crate) fn state(&self) -> impl std::ops::Deref<Target = State<Opt>> + '_ {
        self.state.lock_ref()
    }

    pub(crate) fn select_case(&self, id: LoadCaseId) {
        let mut state = self.state.lock_mut();
        let Some(session) = state.session.as_mut() else { return };
        if session.loading {
            return;
        }
        session.selected = Some(id);
        session.error = None;
    }

    pub(crate) fn set_option(&self, option: Opt) {
        let mut state = self.state.lock_mut();
        let Some(session) = state.session.as_mut() else { return };
        if session.loading {
            return;
        }
        session.option = option;
        session.error = None;
    }

    pub(crate) fn show<V: Send + Sync + 'static>(
        &self,
        snapshot: impl FnOnce() -> Option<(PathBuf, ProjectSnapshot)>,
        build: impl FnOnce(SolvedCase<'_>, Opt) -> Result<V, String> + Send + 'static,
        on_show: impl FnOnce(Output<V>) + Send + 'static,
    ) {
        let (case, option) = {
            let state = self.state.lock_ref();
            let Some(session) = state.session.as_ref() else { return };
            if session.loading {
                return;
            }
            let Some(case) = session.selected else { return };
            (case, session.option)
        };
        let Some((path, model)) = snapshot() else {
            if let Some(session) = self.state.lock_mut().session.as_mut() {
                session.error = Some("Save the model and run analysis before viewing output.".into());
            }
            return;
        };
        let request = Arc::new(());
        {
            let mut state = self.state.lock_mut();
            let Some(session) = state.session.as_mut() else { return };
            session.loading = true;
            session.error = None;
            state.request = Some(request.clone());
        }
        let read_case = self.read_case;
        let target = self.state.clone();
        let worker = std::thread::Builder::new().spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let result = read_case(&path, &model, case)
                    .map_err(|e| e.to_string())?;
                build(result, option)
            }))
            .unwrap_or_else(|_| Err("Could not read analysis output.".into()));
            let mut state = target.lock_mut();
            if !state.request.as_ref().is_some_and(|r| Arc::ptr_eq(r, &request)) {
                return;
            }
            state.request = None;
            match result {
                Ok(view) => {
                    state.session = None;
                    drop(state);
                    on_show(Output { case, view: Arc::new(view) });
                }
                Err(error) => {
                    if let Some(session) = state.session.as_mut() {
                        session.loading = false;
                        session.error = Some(error);
                    }
                }
            }
        });
        if let Err(error) = worker {
            let mut state = self.state.lock_mut();
            state.request = None;
            if let Some(session) = state.session.as_mut() {
                session.loading = false;
                session.error = Some(error.to_string());
            }
        }
    }
}
