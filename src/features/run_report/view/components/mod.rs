use std::time::Instant;

use iced::widget::{column, container, progress_bar, row, space, text};
use iced::{Alignment, Element, Fill};

use super::ViewModel;
use super::super::domain::{Phase, Report, STEPS};
use crate::core::components::{modal, modal_frame, scrollable, text_button};
use crate::core::theme::{colors, sizes, typography};
use crate::eng::RunStage;

fn label(stage: RunStage) -> String {
    match stage {
        RunStage::Preparing => "Preparing model".into(),
        RunStage::Verifying => "Verifying saved model".into(),
        RunStage::Validating { .. } => "Checking nodes and loads".into(),
        RunStage::Assembling { completed, total } => {
            format!("Assembling matrix · {completed} of {total} elements complete")
        }
        RunStage::Compressing { .. } => "Compressing stiffness matrix".into(),
        RunStage::Factoring { .. } => "Factoring stiffness matrix".into(),
        RunStage::Solving => "Solving load cases".into(),
        RunStage::Recovering { completed, total } => {
            format!("Recovering results · {completed} of {total} steps complete")
        }
        RunStage::Writing => "Saving results".into(),
        RunStage::Finalizing => "Finalizing analysis".into(),
    }
}

fn time(seconds: u64) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn detail(name: &'static str, value: String, active: bool) -> Element<'static, ()> {
    let name = text(name).size(typography::SMALL);
    let value = text(value).size(typography::SMALL);
    if active {
        row![name.style(colors::accent), space::horizontal(), value.style(colors::accent)].into()
    } else {
        row![name.style(colors::muted), space::horizontal(), value].into()
    }
}

fn timings(report: &Report, end: Option<Instant>) -> Element<'static, ()> {
    let at = end.unwrap_or_else(Instant::now);
    let mut rows = column![text("Stage timings").size(typography::SUBTITLE)]
        .width(Fill).spacing(sizes::NAV_GAP);
    for (phase, _) in STEPS {
        let name = match phase {
            Phase::Prepare => "Preparation",
            Phase::Verify => "Verification",
            Phase::Validate => "Validation",
            Phase::Assemble => "Assembly",
            Phase::Compress => "Compression",
            Phase::Factor => "Factorization",
            Phase::Solve => "Solution",
            Phase::Recover => "Recovery",
            Phase::Write => "Saving results",
            Phase::Finalize => "Finalization",
        };
        let active = end.is_none() && phase == Phase::from(report.stage);
        let value = match report.seconds(phase, at) {
            Some(seconds) if seconds < 0.01 && !active => "<0.01 s".into(),
            Some(seconds) => format!("{seconds:.2} s"),
            None if (phase as usize) < Phase::from(report.stage) as usize => "Skipped".into(),
            None => "—".into(),
        };
        rows = rows.push(detail(name, value, active));
    }
    rows.into()
}

fn statistics(report: &Report) -> Element<'static, ()> {
    let stats = report.stats();
    let known = stats.nodes > 0;
    let mut rows = column![text("Model and matrix").size(typography::SUBTITLE)]
        .width(Fill).spacing(sizes::NAV_GAP);
    for (name, count) in [
        ("Nodes", known.then_some(stats.nodes)),
        ("Elements", known.then_some(stats.elements)),
        ("Load cases", known.then_some(stats.cases)),
        ("Free DOFs", stats.free_dofs),
        ("Stored lower entries", stats.stored_entries),
    ] {
        rows = rows.push(detail(name, count.map_or_else(|| "—".into(), |n| n.to_string()), false));
    }
    rows.into()
}

pub(crate) fn view(model: &ViewModel, start: Instant) -> Element<'static, ()> {
    let report = model.current();
    let elapsed = start.elapsed();
    let active = (elapsed.as_millis() / 200) % 3;
    let dots = row((0..3).map(|index| {
        container(space::horizontal())
            .width(sizes::RUN_DOT)
            .height(sizes::RUN_DOT)
            .style(move |theme| {
                let palette = colors::get(theme);
                let color = if index == active { palette.accent } else { palette.line };
                container::Style::default().background(color).border(iced::border::rounded(sizes::RUN_DOT))
            })
            .into()
    })).spacing(sizes::HEADER_GAP);
    let (percent, remaining) = report.estimate();
    let percent = percent.min(99.9);
    let bar = progress(percent as f32);
    let estimate = match remaining {
        Some(left) => format!("About {} remaining", time(left.ceil() as u64)),
        None => "Estimating time remaining…".into(),
    };
    let stage = row![
        text(label(report.stage)).size(typography::NORMAL),
        space::horizontal(),
        text(format!("Estimated {:.1}%", (percent * 10.0).floor() / 10.0))
            .size(typography::SUBTITLE).style(colors::accent),
    ].align_y(Alignment::Center);
    let timing = row![
        text(format!("Elapsed {}", time(elapsed.as_secs()))).size(typography::SMALL).style(colors::muted),
        space::horizontal(),
        text(estimate).size(typography::SMALL).style(colors::muted),
    ];
    let details = row![timings(&report, None), statistics(&report)].spacing(sizes::RUN_REPORT_GAP);
    let body = column![stage, bar, timing, scrollable(details)].spacing(sizes::INSET);
    modal_frame(
        "Running analysis",
        (sizes::RUN_REPORT_WIDTH, sizes::RUN_REPORT_HEIGHT),
        body,
        dots,
        None,
    )
}

fn progress(percent: f32) -> Element<'static, ()> {
    progress_bar(0.0..=100.0, percent)
        .girth(sizes::RUN_PROGRESS_HEIGHT)
        .style(|theme| {
            let palette = colors::get(theme);
            progress_bar::Style {
                background: palette.line.into(),
                bar: palette.accent.into(),
                border: iced::border::rounded(sizes::RUN_PROGRESS_HEIGHT),
            }
        })
        .into()
}

pub(crate) fn completed<'a>(
    model: &ViewModel,
    start: Instant,
    end: Instant,
    cases: Vec<String>,
    error: Option<String>,
    close: impl Fn() + Copy + 'a,
) -> Element<'a, ()> {
    let report = model.current();
    let success = error.is_none();
    let title = if success { "Analysis complete · 100%" } else { "Analysis failed" };
    let mut body = column![].spacing(sizes::INSET).padding([sizes::NAV_GAP, sizes::INSET]);
    if let Some(message) = error {
        body = body.push(text(message).size(typography::NORMAL).style(colors::error));
    } else {
        body = body.push(progress(100.0));
    }
    let total = format!("Total time {:.2} s", (end - start).as_secs_f64());
    let details = row![timings(&report, Some(end)), statistics(&report)].spacing(sizes::RUN_REPORT_GAP);
    body = body
        .push(text(total).size(typography::NORMAL))
        .push(details)
        .push(text(format!("Selected load cases ({})", cases.len())).size(typography::SUBTITLE));
    for name in cases {
        let status = if success {
            text("Success").style(colors::accent)
        } else {
            text("No confirmed result").style(colors::muted)
        };
        body = body.push(row![
            text(name).width(Fill).size(typography::NORMAL),
            status.size(typography::SMALL),
        ].spacing(sizes::INSET));
    }
    modal(
        title,
        (sizes::RUN_REPORT_WIDTH, sizes::RUN_REPORT_HEIGHT),
        scrollable(body.width(Fill)),
        text_button("Close").on_press_with(close),
        close,
    )
}
