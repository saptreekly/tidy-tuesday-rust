use anyhow::{Context, Result};
use polars::prelude::*;

use crate::analysis::{
    AnalysisSummary, EdMeasureSummary, StateWaitExtreme, StateWaitTime, WaitTimeBin,
};
use crate::load::cleaned_care_state;

pub const WEEK: &str = "2025-04-08";
pub const DATASET_FILE: &str = "care_state.csv";
pub const FOCAL_MEASURE_ID: &str = "OP_18b";

pub const DATASET_URL: &str =
    "https://raw.githubusercontent.com/rfordatascience/tidytuesday/main/data/2025/2025-04-08/care_state.csv";

pub fn run(raw_lf: LazyFrame) -> Result<AnalysisSummary> {
    let raw = raw_lf.clone().collect()?;
    let cleaned = cleaned_care_state(raw_lf).collect()?;

    let total_rows = raw.height() as u64;
    let rows_with_score = cleaned.height() as u64;
    let missing_score_rows = total_rows.saturating_sub(rows_with_score);

    let state_count = cleaned
        .column("state")?
        .n_unique()
        .context("failed to count unique states")? as u64;

    let condition_count = cleaned
        .column("condition")?
        .n_unique()
        .context("failed to count unique conditions")? as u64;

    let cleaned_lf = cleaned.clone().lazy();
    let top_states_by_wait = top_states_by_ed_wait(cleaned_lf.clone())?;
    let national_median_wait_minutes = median_ed_wait_minutes(cleaned_lf.clone())?;
    let wait_extremes = wait_extremes(&top_states_by_wait, national_median_wait_minutes);
    let wait_time_bins = wait_time_histogram(&top_states_by_wait)?;
    let ed_measures = ed_measure_summaries(cleaned_lf.clone())?;

    let longest = top_states_by_wait
        .last()
        .context("expected at least one state in wait-time ranking")?;
    let shortest = top_states_by_wait
        .first()
        .context("expected at least one state in wait-time ranking")?;

    Ok(AnalysisSummary {
        total_rows,
        rows_with_score,
        state_count,
        condition_count,
        missing_score_rows,
        national_median_wait_minutes,
        longest_wait_state: longest.state.clone(),
        longest_wait_minutes: longest.minutes,
        shortest_wait_state: shortest.state.clone(),
        shortest_wait_minutes: shortest.minutes,
        top_states_by_wait,
        wait_extremes,
        wait_time_bins,
        ed_measures,
    })
}

fn ed_wait_frame(lf: LazyFrame) -> LazyFrame {
    lf.filter(col("measure_id").eq(lit(FOCAL_MEASURE_ID)))
}

fn top_states_by_ed_wait(lf: LazyFrame) -> Result<Vec<StateWaitTime>> {
    let df = ed_wait_frame(lf)
        .select([col("state"), col("score").alias("minutes")])
        .sort(["minutes"], SortMultipleOptions::default())
        .collect()?;

    let states = df.column("state")?.str()?.into_no_null_iter();
    let minutes = df.column("minutes")?.f64()?.into_no_null_iter();

    Ok(states
        .zip(minutes)
        .map(|(state, minutes)| StateWaitTime {
            state: state.to_string(),
            minutes,
        })
        .collect())
}

fn wait_extremes(states: &[StateWaitTime], national_median: f64) -> Vec<StateWaitExtreme> {
    let mut extremes: Vec<StateWaitExtreme> = states
        .iter()
        .take(10)
        .chain(states.iter().rev().take(10))
        .map(|row| StateWaitExtreme {
            state: row.state.clone(),
            minutes: row.minutes,
            deviation: row.minutes - national_median,
        })
        .collect();

    extremes.sort_by(|a, b| {
        b.minutes
            .partial_cmp(&a.minutes)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    extremes
}

fn wait_time_histogram(states: &[StateWaitTime]) -> Result<Vec<WaitTimeBin>> {
    const BIN_WIDTH: f64 = 25.0;
    let min = states
        .iter()
        .map(|row| row.minutes)
        .fold(f64::INFINITY, f64::min);
    let max = states
        .iter()
        .map(|row| row.minutes)
        .fold(f64::NEG_INFINITY, f64::max);

    let start = (min / BIN_WIDTH).floor() * BIN_WIDTH;
    let end = ((max / BIN_WIDTH).ceil() + 1.0) * BIN_WIDTH;

    let mut bins = Vec::new();
    let mut edge = start;
    while edge < end {
        let upper = edge + BIN_WIDTH;
        let count = states
            .iter()
            .filter(|row| row.minutes >= edge && row.minutes < upper)
            .count() as u32;
        bins.push(WaitTimeBin {
            start: edge,
            end: upper,
            count,
        });
        edge = upper;
    }

    Ok(bins)
}

fn median_ed_wait_minutes(lf: LazyFrame) -> Result<f64> {
    let median = ed_wait_frame(lf)
        .select([col("score").median().alias("median_minutes")])
        .collect()?
        .column("median_minutes")?
        .f64()?
        .get(0)
        .context("failed to compute national median ED wait time")?;

    Ok(median)
}

fn ed_measure_summaries(lf: LazyFrame) -> Result<Vec<EdMeasureSummary>> {
    let metadata = [
        (
            "OP_18b",
            "Overall ED stay",
            "min",
            "lower is better",
        ),
        (
            "OP_18c",
            "Psychiatric / MH stay",
            "min",
            "lower is better",
        ),
        (
            "OP_22",
            "Left before seen",
            "%",
            "lower is better",
        ),
        (
            "OP_23",
            "Stroke scan within 45 min",
            "%",
            "higher is better",
        ),
    ];

    let mut summaries = Vec::new();
    for (measure_id, label, unit, direction) in metadata {
        let median = lf
            .clone()
            .filter(col("measure_id").eq(lit(measure_id)))
            .select([col("score").median().alias("median")])
            .collect()?
            .column("median")?
            .f64()?
            .get(0)
            .with_context(|| format!("failed to compute median for {measure_id}"))?;

        summaries.push(EdMeasureSummary {
            measure_id: measure_id.to_string(),
            label: label.to_string(),
            national_median: median,
            unit,
            direction,
        });
    }

    Ok(summaries)
}
