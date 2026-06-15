use std::fs;
use std::path::Path;

use anyhow::Result;
use plotters::coord::Shift;
use plotters::prelude::*;

use crate::analysis::{AnalysisSummary, EdMeasureSummary, StateWaitExtreme, WaitTimeBin};

const WIDE: u32 = 1000;
const TALL: u32 = 720;
const BG: RGBColor = RGBColor(252, 252, 253);
const INK: RGBColor = RGBColor(28, 32, 40);
const MUTED: RGBColor = RGBColor(110, 118, 129);
const GRID: RGBColor = RGBColor(220, 224, 230);
const ABOVE: RGBColor = RGBColor(194, 59, 50);
const BELOW: RGBColor = RGBColor(43, 128, 92);
const MEDIAN: RGBColor = RGBColor(70, 74, 82);
const MINUTES: RGBColor = RGBColor(45, 106, 160);
const PERCENT: RGBColor = RGBColor(118, 76, 153);

pub fn write_charts(output_dir: &Path, summary: &AnalysisSummary) -> Result<()> {
    fs::create_dir_all(output_dir)?;

    write_state_extremes_chart(
        &output_dir.join("state-wait-times.svg"),
        &summary.wait_extremes,
        summary.national_median_wait_minutes,
    )?;

    write_wait_spread_chart(
        &output_dir.join("state-wait-spread.svg"),
        &summary.wait_time_bins,
        summary.national_median_wait_minutes,
    )?;

    write_ed_measures_chart(
        &output_dir.join("ed-measures.svg"),
        &summary.ed_measures,
    )?;

    Ok(())
}

fn write_state_extremes_chart(
    path: &Path,
    extremes: &[StateWaitExtreme],
    national_median: f64,
) -> Result<()> {
    let root = SVGBackend::new(path, (WIDE, TALL)).into_drawing_area();
    root.fill(&BG)?;

    let title_style = ("sans-serif", 26).into_font().color(&INK);
    let subtitle_style = ("sans-serif", 15).into_font().color(&MUTED);

    root.titled(
        "ED wait times: longest and shortest states",
        title_style,
    )?;
    root.draw(&Text::new(
        format!(
            "OP_18b median minutes vs national median ({:.0} min) · top/bottom 10 states",
            national_median
        ),
        (56, 44),
        subtitle_style,
    ))?;

    let n = extremes.len() as f64;
    let max_minutes = extremes
        .iter()
        .map(|row| row.minutes)
        .fold(0.0_f64, f64::max)
        * 1.12;

    let mut chart = ChartBuilder::on(&root)
        .x_label_area_size(48)
        .y_label_area_size(72)
        .margin_top(64)
        .margin(20)
        .build_cartesian_2d(0.0..max_minutes, 0.0..n)?;

    chart
        .configure_mesh()
        .x_desc("Median minutes in ED")
        .y_desc("")
        .y_labels(extremes.len())
        .y_label_formatter(&|index| {
            extremes
                .get(index.round() as usize)
                .map(|row| row.state.clone())
                .unwrap_or_default()
        })
        .x_label_formatter(&|value| format!("{:.0}", value))
        .light_line_style(GRID.filled())
        .bold_line_style(GRID.mix(0.6).filled())
        .draw()?;

    chart.draw_series(extremes.iter().enumerate().map(|(index, row)| {
        let color = if row.minutes >= national_median { ABOVE } else { BELOW };
        Rectangle::new(
            [(0.0, index as f64), (row.minutes, index as f64 + 1.0)],
            color.filled(),
        )
    }))?;

    chart.draw_series(std::iter::once(PathElement::new(
        vec![(national_median, 0.0), (national_median, n)],
        MEDIAN.stroke_width(2),
    )))?
    .label(format!("National median ({:.0} min)", national_median));

    chart.draw_series(extremes.iter().enumerate().map(|(index, row)| {
        let label = if row.deviation >= 0.0 {
            format!("{:.0} (+{:.0})", row.minutes, row.deviation)
        } else {
            format!("{:.0} ({:.0})", row.minutes, row.deviation)
        };
        Text::new(
            label,
            (row.minutes + max_minutes * 0.01, index as f64 + 0.35),
            ("sans-serif", 13).into_font().color(&INK),
        )
    }))?;

    chart
        .configure_series_labels()
        .background_style(BG.mix(0.9))
        .border_style(MUTED)
        .label_font(("sans-serif", 13))
        .draw()?;

    root.present()?;
    Ok(())
}

fn write_wait_spread_chart(
    path: &Path,
    bins: &[WaitTimeBin],
    national_median: f64,
) -> Result<()> {
    let root = SVGBackend::new(path, (WIDE, 420)).into_drawing_area();
    root.fill(&BG)?;

    root.titled(
        "How OP_18b wait times are distributed across states",
        ("sans-serif", 24).into_font().color(&INK),
    )?;

    let max_count = bins
        .iter()
        .map(|bin| bin.count)
        .max()
        .unwrap_or(1) as f64
        * 1.15;

    let x_max = bins.last().map(|bin| bin.end).unwrap_or(320.0);

    let mut chart = ChartBuilder::on(&root)
        .x_label_area_size(48)
        .y_label_area_size(42)
        .margin_top(52)
        .margin(20)
        .build_cartesian_2d(0.0..x_max, 0.0..max_count)?;

    chart
        .configure_mesh()
        .x_desc("Median ED minutes (25-minute bins)")
        .y_desc("Number of states")
        .y_label_formatter(&|value| format!("{:.0}", value))
        .light_line_style(GRID.filled())
        .draw()?;

    chart.draw_series(bins.iter().map(|bin| {
        Rectangle::new(
            [(bin.start, 0.0), (bin.end, bin.count as f64)],
            MINUTES.mix(0.85).filled(),
        )
    }))?;

    chart.draw_series(std::iter::once(PathElement::new(
        vec![(national_median, 0.0), (national_median, max_count)],
        MEDIAN.stroke_width(2),
    )))?
    .label(format!("National median ({:.0} min)", national_median));

    chart
        .configure_series_labels()
        .background_style(BG.mix(0.9))
        .border_style(MUTED)
        .draw()?;

    root.present()?;
    Ok(())
}

fn write_ed_measures_chart(path: &Path, measures: &[EdMeasureSummary]) -> Result<()> {
    let root = SVGBackend::new(path, (WIDE, 580)).into_drawing_area();
    root.fill(&BG)?;

    root.titled(
        "Emergency department measures (national median across states)",
        ("sans-serif", 24).into_font().color(&INK),
    )?;
    root.draw(&Text::new(
        "Wait times in minutes · compliance metrics in percent",
        (56, 46),
        ("sans-serif", 14).into_font().color(&MUTED),
    ))?;

    let minute_measures: Vec<_> = measures
        .iter()
        .filter(|row| row.unit == "min")
        .collect();
    let percent_measures: Vec<_> = measures
        .iter()
        .filter(|row| row.unit == "%")
        .collect();

    let (top, bottom) = root
        .margin(12, 12, 12, 12)
        .split_vertically(310);

    draw_measure_panel(
        &top,
        "Minutes (lower is better)",
        &minute_measures,
        MINUTES,
    )?;
    draw_measure_panel(
        &bottom,
        "Percent (direction varies by measure)",
        &percent_measures,
        PERCENT,
    )?;

    root.present()?;
    Ok(())
}

fn draw_measure_panel(
    area: &DrawingArea<SVGBackend, Shift>,
    subtitle: &str,
    measures: &[&EdMeasureSummary],
    color: RGBColor,
) -> Result<()> {
    area.draw(&Text::new(
        subtitle,
        (8, 6),
        ("sans-serif", 14).into_font().color(&MUTED),
    ))?;

    if measures.is_empty() {
        return Ok(());
    }

    let n = measures.len() as f64;
    let max_value = measures
        .iter()
        .map(|row| row.national_median)
        .fold(0.0_f64, f64::max)
        * 1.2;

    let mut chart = ChartBuilder::on(area)
        .x_label_area_size(36)
        .y_label_area_size(150)
        .margin_left(8)
        .margin_top(28)
        .build_cartesian_2d(0.0..max_value, 0.0..n)?;

    chart
        .configure_mesh()
        .y_labels(measures.len())
        .y_label_formatter(&|index| {
            measures
                .get(index.round() as usize)
                .map(|row| format!("{} · {}", row.measure_id, row.label))
                .unwrap_or_default()
        })
        .x_label_formatter(&|value| format!("{:.0}", value))
        .light_line_style(GRID.filled())
        .draw()?;

    chart.draw_series(measures.iter().enumerate().map(|(index, row)| {
        Rectangle::new(
            [(0.0, index as f64), (row.national_median, index as f64 + 1.0)],
            color.filled(),
        )
    }))?;

    chart.draw_series(measures.iter().enumerate().map(|(index, row)| {
        Text::new(
            format!("{:.0} {}", row.national_median, row.unit),
            (row.national_median + max_value * 0.02, index as f64 + 0.35),
            ("sans-serif", 12).into_font().color(&INK),
        )
    }))?;

    Ok(())
}
