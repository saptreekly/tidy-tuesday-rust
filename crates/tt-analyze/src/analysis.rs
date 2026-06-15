#[derive(Debug, Clone)]
pub struct StateWaitTime {
    pub state: String,
    pub minutes: f64,
}

#[derive(Debug, Clone)]
pub struct StateWaitExtreme {
    pub state: String,
    pub minutes: f64,
    pub deviation: f64,
}

#[derive(Debug, Clone)]
pub struct WaitTimeBin {
    pub start: f64,
    pub end: f64,
    pub count: u32,
}

#[derive(Debug, Clone)]
pub struct EdMeasureSummary {
    pub measure_id: String,
    pub label: String,
    pub national_median: f64,
    pub unit: &'static str,
    pub direction: &'static str,
}

#[derive(Debug)]
pub struct AnalysisSummary {
    pub total_rows: u64,
    pub rows_with_score: u64,
    pub state_count: u64,
    pub condition_count: u64,
    pub missing_score_rows: u64,
    pub national_median_wait_minutes: f64,
    pub longest_wait_state: String,
    pub longest_wait_minutes: f64,
    pub shortest_wait_state: String,
    pub shortest_wait_minutes: f64,
    pub top_states_by_wait: Vec<StateWaitTime>,
    pub wait_extremes: Vec<StateWaitExtreme>,
    pub wait_time_bins: Vec<WaitTimeBin>,
    pub ed_measures: Vec<EdMeasureSummary>,
}

pub fn render_summary_markdown(summary: &AnalysisSummary) -> String {
    let top_states = summary
        .top_states_by_wait
        .iter()
        .rev()
        .take(15)
        .map(|row| format!("| {} | {:.0} |", row.state, row.minutes))
        .collect::<Vec<_>>()
        .join("\n");

    let ed_measures = summary
        .ed_measures
        .iter()
        .map(|row| {
            format!(
                "| {} | {} | {:.1} {} ({}) |",
                row.measure_id, row.label, row.national_median, row.unit, row.direction
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        r#"# Generated summary

## Dataset coverage

| Metric | Value |
| --- | ---: |
| Total rows | {} |
| Rows with usable scores | {} |
| Rows excluded (missing or footnote 5) | {} |
| States / territories | {} |
| Condition categories | {} |

## Emergency department wait times (`OP_18b`)

| Metric | Value |
| --- | ---: |
| National median | {:.0} minutes |
| Shortest wait | {} ({:.0} min) |
| Longest wait | {} ({:.0} min) |

### Top 15 states by ED wait time (minutes)

| State | Minutes |
| --- | ---: |
{}

## ED measures (national median across states)

| ID | Measure | Median |
| --- | --- | ---: |
{}
"#,
        summary.total_rows,
        summary.rows_with_score,
        summary.missing_score_rows,
        summary.state_count,
        summary.condition_count,
        summary.national_median_wait_minutes,
        summary.shortest_wait_state,
        summary.shortest_wait_minutes,
        summary.longest_wait_state,
        summary.longest_wait_minutes,
        top_states,
        ed_measures,
    )
}
