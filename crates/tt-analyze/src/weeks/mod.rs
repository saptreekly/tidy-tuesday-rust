mod care_state_2025_04_08;

use anyhow::{bail, Result};
use polars::prelude::*;

use crate::analysis::AnalysisSummary;

pub fn dataset_file(week: &str) -> Option<&'static str> {
    match week {
        care_state_2025_04_08::WEEK => Some(care_state_2025_04_08::DATASET_FILE),
        _ => None,
    }
}

pub fn dataset_url(week: &str) -> Option<&'static str> {
    match week {
        care_state_2025_04_08::WEEK => Some(care_state_2025_04_08::DATASET_URL),
        _ => None,
    }
}

pub fn run(week: &str, raw: LazyFrame) -> Result<AnalysisSummary> {
    match week {
        care_state_2025_04_08::WEEK => care_state_2025_04_08::run(raw),
        _ => bail!(
            "unsupported week: {week}. Add a module under crates/tt-analyze/src/weeks/"
        ),
    }
}
