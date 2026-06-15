use std::path::Path;

use anyhow::{Context, Result};
use polars::prelude::*;

pub fn load_care_state(path: &Path) -> Result<LazyFrame> {
    LazyCsvReader::new(path)
        .with_has_header(true)
        .with_try_parse_dates(true)
        .with_null_values(Some(NullValues::AllColumns(vec![
            "NA".into(),
            "Not Available".into(),
        ])))
        .finish()
        .with_context(|| format!("failed to read CSV at {}", path.display()))
}

pub fn cleaned_care_state(lf: LazyFrame) -> LazyFrame {
    lf.filter(
        col("score")
            .is_not_null()
            .and(col("footnote").is_null().or(col("footnote").neq(lit("5")))),
    )
}

#[cfg(feature = "fetch")]
pub fn fetch_dataset(url: &str, destination: &Path) -> Result<()> {
    use std::fs;

    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }

    let response = reqwest::blocking::get(url)
        .with_context(|| format!("failed to download dataset from {url}"))?;
    let bytes = response
        .bytes()
        .context("failed to read downloaded dataset bytes")?;
    fs::write(destination, bytes)
        .with_context(|| format!("failed to write dataset to {}", destination.display()))?;

    Ok(())
}

pub fn ensure_dataset(data_path: &Path, week: &str, fetch: bool) -> Result<()> {
    if data_path.exists() {
        return Ok(());
    }

    if fetch {
        #[cfg(feature = "fetch")]
        {
            let url = crate::weeks::dataset_url(week)
                .with_context(|| format!("no remote dataset URL configured for week {week}"))?;
            fetch_dataset(url, data_path)?;
            return Ok(());
        }

        #[cfg(not(feature = "fetch"))]
        {
            anyhow::bail!(
                "dataset not found at {} and fetch support is disabled",
                data_path.display()
            );
        }
    }

    anyhow::bail!(
        "dataset not found at {}. Run with --fetch or vendor the CSV locally.",
        data_path.display()
    )
}
