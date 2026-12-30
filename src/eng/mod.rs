mod frame;
pub(crate) mod fem_solver;
pub(crate) mod post_processor;
pub(crate) mod section;

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(crate) enum RunStage {
    Preparing,
    Verifying,
    Validating { nodes: usize, elements: usize, cases: usize },
    Assembling { completed: usize, total: usize },
    Compressing { free_dofs: usize },
    Factoring { stored_entries: usize },
    Solving,
    Recovering { completed: usize, total: usize },
    Writing,
    Finalizing,
}
