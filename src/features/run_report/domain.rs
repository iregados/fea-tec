use std::time::{Duration, Instant};

use crate::eng::RunStage;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    Prepare,
    Verify,
    Validate,
    Assemble,
    Compress,
    Factor,
    Solve,
    Recover,
    Write,
    Finalize,
}

// Each milestone fixes a lower bound for overall progress, even if the ETA changes.
pub(super) const STEPS: [(Phase, u8); 10] = [
    (Phase::Prepare, 0),
    (Phase::Verify, 2),
    (Phase::Validate, 5),
    (Phase::Assemble, 10),
    (Phase::Compress, 40),
    (Phase::Factor, 50),
    (Phase::Solve, 75),
    (Phase::Recover, 85),
    (Phase::Write, 95),
    (Phase::Finalize, 99),
];

impl From<RunStage> for Phase {
    /// Group progress updates by timing phase.
    fn from(stage: RunStage) -> Self {
        match stage {
            RunStage::Preparing => Self::Prepare,
            RunStage::Verifying => Self::Verify,
            RunStage::Validating { .. } => Self::Validate,
            RunStage::Assembling { .. } => Self::Assemble,
            RunStage::Compressing { .. } => Self::Compress,
            RunStage::Factoring { .. } => Self::Factor,
            RunStage::Solving { .. } => Self::Solve,
            RunStage::Recovering { .. } => Self::Recover,
            RunStage::Writing => Self::Write,
            RunStage::Finalizing => Self::Finalize,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Stats {
    pub(super) nodes: usize,
    pub(super) elements: usize,
    pub(super) cases: usize,
    pub(super) free_dofs: Option<usize>,
    pub(super) stored_entries: Option<usize>,
}

#[derive(Clone, Copy, Default)]
struct Sample {
    stats: Stats,
    seconds: [Option<f64>; STEPS.len()],
}

#[derive(Clone, Copy)]
pub(super) struct Report {
    pub(super) stage: RunStage,
    current: Sample,
    previous: Option<Sample>,
    entered: Instant,
    updated: Instant,
    saving_since: Option<Instant>,
    save_duration: Duration,
}

impl Default for Report {
    /// Start a fresh preparation clock.
    fn default() -> Self {
        let now = Instant::now();
        Self {
            stage: RunStage::Preparing,
            current: Sample::default(),
            previous: None,
            entered: now,
            updated: now,
            saving_since: None,
            save_duration: Duration::ZERO,
        }
    }
}

impl Report {
    /// Freeze preparation and total time before the model save.
    pub(super) fn pause_for_save(&mut self, at: Instant) {
        self.saving_since = Some(at);
    }

    /// Exclude the save interval from preparation when the model is ready.
    pub(super) fn resume_after_save(&mut self, at: Instant) {
        if let Some(start) = self.saving_since.take() {
            self.save_duration = at - start;
            self.entered += self.save_duration;
        }
    }

    /// Return run time without the save prompt or model write.
    pub(super) fn elapsed(&self, start: Instant, at: Instant) -> Duration {
        (self.saving_since.unwrap_or(at) - start) - self.save_duration
    }

    /// Keep the last successful sample when starting another run.
    pub(super) fn reset(&mut self) {
        *self = Self { previous: self.previous, ..Self::default() };
    }

    /// Return model and matrix counts reported so far.
    pub(super) fn stats(&self) -> Stats {
        self.current.stats
    }

    /// Return active or recorded seconds for a phase.
    pub(super) fn phase_seconds(&self, phase: Phase, at: Instant) -> Option<f64> {
        if phase == Phase::from(self.stage) {
            Some((self.saving_since.unwrap_or(at) - self.entered).as_secs_f64())
        } else {
            self.current.seconds[phase as usize]
        }
    }

    /// Save the completed run for future estimates.
    pub(super) fn record_success(&mut self) {
        self.current.seconds[Phase::from(self.stage) as usize] = Some(self.entered.elapsed().as_secs_f64());
        self.previous = Some(self.current);
    }

    /// Record phase transitions and collect solver statistics.
    pub(super) fn advance(&mut self, stage: RunStage) {
        self.updated = Instant::now();
        let old = Phase::from(self.stage);
        if old != Phase::from(stage) {
            self.current.seconds[old as usize] = Some((self.updated - self.entered).as_secs_f64());
            self.entered = self.updated;
        }
        let stats = &mut self.current.stats;
        match stage {
            RunStage::Validating { nodes, elements, cases } => {
                stats.nodes = nodes;
                stats.elements = elements;
                stats.cases = cases;
            }
            RunStage::Compressing { free_dofs } => stats.free_dofs = Some(free_dofs),
            RunStage::Factoring { stored_entries } => stats.stored_entries = Some(stored_entries),
            _ => {}
        }
        self.stage = stage;
    }

    /// Estimate phase time from a matching run, scaling case-dependent work.
    fn historical_seconds(&self, phase: Phase) -> Option<f64> {
        let sample = self.previous?;
        let a = self.stats();
        let b = sample.stats;
        if a.nodes != b.nodes || a.elements != b.elements
            || (a.free_dofs.is_some() && a.free_dofs != b.free_dofs)
            || (a.stored_entries.is_some() && a.stored_entries != b.stored_entries)
        {
            return None;
        }
        let seconds = sample.seconds[phase as usize]?;
        match phase {
            Phase::Factor if a.stored_entries.is_none() => None,
            Phase::Solve | Phase::Recover | Phase::Write | Phase::Finalize => {
                Some(seconds * a.cases as f64 / b.cases.max(1) as f64)
            }
            _ => Some(seconds),
        }
    }

    /// Estimate progress and remaining seconds from milestones and past timings.
    pub(super) fn estimate_progress(&self) -> (f64, Option<f64>) {
        let index = Phase::from(self.stage) as usize;
        let start = f64::from(STEPS[index].1);
        if index <= Phase::Verify as usize {
            return (start, None);
        }
        // Estimate unmeasured work from verification onward.
        let spent: f64 = self.current.seconds[1..index].iter().flatten().sum();
        let rate = spent / (start - f64::from(STEPS[Phase::Verify as usize].1));
        let width = |i: usize| {
            f64::from(STEPS.get(i + 1).map_or(100, |step| step.1) - STEPS[i].1)
        };
        let forecast = |i: usize| {
            let phase = STEPS[i].0;
            if self.stats().free_dofs == Some(0) && matches!(phase, Phase::Factor | Phase::Solve) {
                return 0.0;
            }
            self.historical_seconds(phase).unwrap_or(rate * width(i))
        };
        let elapsed = self.entered.elapsed().as_secs_f64();
        let (fraction, remaining) = match self.stage {
            RunStage::Assembling { completed, total }
            | RunStage::Solving { completed, total }
            | RunStage::Recovering { completed, total } => {
                let fraction = completed as f64 / total.max(1) as f64;
                let expected = if completed > 0 {
                    (self.updated - self.entered).as_secs_f64() / fraction
                } else {
                    forecast(index)
                };
                (fraction, expected - elapsed)
            }
            _ => {
                let expected = forecast(index);
                // Advance linearly to 75% of the stage, then ease toward the milestone.
                // A slow tail keeps long overruns visible without claiming completion.
                let ratio = elapsed / expected.max(0.001);
                let fraction = if ratio <= 0.75 {
                    ratio
                } else {
                    1.0 - 0.25 / (1.0 + 8.0 * (ratio - 0.75)).sqrt()
                };
                (fraction, expected - elapsed)
            }
        };
        let percent = start + width(index) * fraction;
        let later: f64 = (index + 1..STEPS.len()).map(forecast).sum();
        // An overdue stage cannot consume the budget for work that has yet to start.
        (percent, (remaining > 0.0).then_some(remaining + later))
    }
}
