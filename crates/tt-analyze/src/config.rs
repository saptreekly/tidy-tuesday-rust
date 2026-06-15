use std::path::{Path, PathBuf};

pub const DEFAULT_WEEK: &str = "2025-04-08";

pub fn data_path(week: &str) -> PathBuf {
    let file = crate::weeks::dataset_file(week).unwrap_or("care_state.csv");
    Path::new("data").join(week).join(file)
}

pub fn charts_dir(output_dir: &Path) -> PathBuf {
    output_dir.join("charts")
}

pub fn stats_dir(output_dir: &Path) -> PathBuf {
    output_dir.join("stats")
}
