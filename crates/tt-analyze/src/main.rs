mod analysis;
mod charts;
mod config;
mod load;
mod weeks;

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;

use crate::analysis::render_summary_markdown;
use crate::charts::write_charts;
use crate::config::{charts_dir, stats_dir};
use crate::load::{ensure_dataset, load_care_state};

#[derive(Parser, Debug)]
#[command(name = "tt-analyze", about = "Analyze a Tidy Tuesday dataset and emit charts")]
struct Args {
    /// TidyTuesday week date (YYYY-MM-DD)
    #[arg(long, default_value = config::DEFAULT_WEEK)]
    week: String,

    /// Directory for generated charts and summary files
    #[arg(long, default_value = "output")]
    output_dir: PathBuf,

    /// Path to the vendored CSV file (overrides --week data path)
    #[arg(long)]
    data_path: Option<PathBuf>,

    /// Download the dataset if the local copy is missing
    #[arg(long, default_value_t = false)]
    fetch: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let data_path = args
        .data_path
        .unwrap_or_else(|| config::data_path(&args.week));
    let week_output = args.output_dir.join(&args.week);

    ensure_dataset(&data_path, &args.week, args.fetch)?;
    fs::create_dir_all(&week_output)?;

    let raw = load_care_state(&data_path)?;
    let summary = weeks::run(&args.week, raw)?;

    write_charts(&charts_dir(&week_output), &summary)?;

    let summary_markdown = render_summary_markdown(&summary);
    let stats_path = stats_dir(&week_output);
    fs::create_dir_all(&stats_path)?;
    fs::write(stats_path.join("summary.md"), summary_markdown)
        .with_context(|| format!("failed to write summary to {}", stats_path.display()))?;

    println!(
        "Wrote {} analysis to {}",
        args.week,
        week_output.display()
    );

    Ok(())
}
