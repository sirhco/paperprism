//! Plot rendering. Pure-Rust via `plotters` by default. Optional `python`
//! feature enables a matplotlib sidecar so users can submit existing plot
//! code unchanged.

pub mod theme;

#[cfg(feature = "python")]
pub mod python;

use std::io::Cursor;

use image::{ImageBuffer, Rgb};
use plotters::prelude::*;
use serde::{Deserialize, Serialize};

use crate::theme::{AXIS_COLOR, FONT_FAMILY, GRID_COLOR, LABEL_PX, PALETTE, TITLE_PX};

const DEFAULT_W: u32 = 1024;
const DEFAULT_H: u32 = 720;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlotSpec {
    pub chart_type: ChartType,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub x_label: Option<String>,
    #[serde(default)]
    pub y_label: Option<String>,
    #[serde(default)]
    pub series: Vec<Series>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ChartType {
    Line,
    Bar,
    GroupedBar,
    Scatter,
    Histogram,
    Box,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Series {
    pub name: String,
    #[serde(default)]
    pub xs: Vec<f64>,
    pub ys: Vec<f64>,
}

#[derive(Debug, thiserror::Error)]
pub enum PlotError {
    #[error("unsupported chart type for current backend: {0:?}")]
    Unsupported(ChartType),
    #[error("empty series")]
    EmptySeries,
    #[error("render failed: {0}")]
    Render(String),
    #[error("encode failed: {0}")]
    Encode(String),
}

pub fn render(spec: &PlotSpec) -> Result<Vec<u8>, PlotError> {
    if spec.series.is_empty() {
        return Err(PlotError::EmptySeries);
    }
    let mut buf = vec![0u8; (DEFAULT_W * DEFAULT_H * 3) as usize];
    {
        let root = BitMapBackend::with_buffer(&mut buf, (DEFAULT_W, DEFAULT_H)).into_drawing_area();
        root.fill(&WHITE)
            .map_err(|e| PlotError::Render(e.to_string()))?;
        match spec.chart_type {
            ChartType::Line => draw_line(spec, &root)?,
            ChartType::Scatter => draw_scatter(spec, &root)?,
            ChartType::Bar | ChartType::GroupedBar => draw_bar(spec, &root)?,
            ChartType::Histogram => draw_histogram(spec, &root)?,
            ChartType::Box => return Err(PlotError::Unsupported(ChartType::Box)),
        }
        root.present()
            .map_err(|e| PlotError::Render(e.to_string()))?;
    }
    encode_png(buf, DEFAULT_W, DEFAULT_H)
}

fn xy_bounds(spec: &PlotSpec) -> (f64, f64, f64, f64) {
    let mut xmin = f64::INFINITY;
    let mut xmax = f64::NEG_INFINITY;
    let mut ymin = f64::INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    for s in &spec.series {
        for &x in &s.xs {
            xmin = xmin.min(x);
            xmax = xmax.max(x);
        }
        for &y in &s.ys {
            ymin = ymin.min(y);
            ymax = ymax.max(y);
        }
    }
    if xmin == xmax {
        xmin -= 0.5;
        xmax += 0.5;
    }
    if ymin == ymax {
        ymin -= 0.5;
        ymax += 0.5;
    }
    let yspan = ymax - ymin;
    (xmin, xmax, ymin - 0.05 * yspan, ymax + 0.05 * yspan)
}

fn build_chart<'a, DB: DrawingBackend>(
    spec: &PlotSpec,
    root: &'a DrawingArea<DB, plotters::coord::Shift>,
    xs: (f64, f64),
    ys: (f64, f64),
) -> Result<
    ChartContext<
        'a,
        DB,
        plotters::coord::cartesian::Cartesian2d<
            plotters::coord::types::RangedCoordf64,
            plotters::coord::types::RangedCoordf64,
        >,
    >,
    PlotError,
>
where
    DB::ErrorType: 'static,
{
    let title = spec.title.clone().unwrap_or_default();
    let mut chart = ChartBuilder::on(root)
        .caption(title, (FONT_FAMILY, TITLE_PX).into_font())
        .margin(20)
        .x_label_area_size(60)
        .y_label_area_size(70)
        .build_cartesian_2d(xs.0..xs.1, ys.0..ys.1)
        .map_err(|e| PlotError::Render(e.to_string()))?;

    chart
        .configure_mesh()
        .x_desc(spec.x_label.clone().unwrap_or_default())
        .y_desc(spec.y_label.clone().unwrap_or_default())
        .label_style((FONT_FAMILY, LABEL_PX).into_font().color(&AXIS_COLOR))
        .axis_style(AXIS_COLOR.stroke_width(1))
        .light_line_style(GRID_COLOR)
        .draw()
        .map_err(|e| PlotError::Render(e.to_string()))?;
    Ok(chart)
}

fn color(idx: usize) -> RGBColor {
    PALETTE[idx % PALETTE.len()]
}

fn draw_line<DB: DrawingBackend>(
    spec: &PlotSpec,
    root: &DrawingArea<DB, plotters::coord::Shift>,
) -> Result<(), PlotError>
where
    DB::ErrorType: 'static,
{
    let (xmin, xmax, ymin, ymax) = xy_bounds(spec);
    let mut chart = build_chart(spec, root, (xmin, xmax), (ymin, ymax))?;
    for (i, s) in spec.series.iter().enumerate() {
        let c = color(i);
        let xs: Vec<f64> = if s.xs.len() == s.ys.len() {
            s.xs.clone()
        } else {
            (0..s.ys.len()).map(|i| i as f64).collect()
        };
        let pts: Vec<(f64, f64)> = xs.into_iter().zip(s.ys.iter().copied()).collect();
        chart
            .draw_series(LineSeries::new(pts.clone(), c.stroke_width(2)))
            .map_err(|e| PlotError::Render(e.to_string()))?
            .label(&s.name)
            .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 18, y)], c.stroke_width(2)));
    }
    chart
        .configure_series_labels()
        .border_style(AXIS_COLOR)
        .background_style(WHITE.mix(0.85))
        .label_font((FONT_FAMILY, LABEL_PX))
        .draw()
        .map_err(|e| PlotError::Render(e.to_string()))?;
    Ok(())
}

fn draw_scatter<DB: DrawingBackend>(
    spec: &PlotSpec,
    root: &DrawingArea<DB, plotters::coord::Shift>,
) -> Result<(), PlotError>
where
    DB::ErrorType: 'static,
{
    let (xmin, xmax, ymin, ymax) = xy_bounds(spec);
    let mut chart = build_chart(spec, root, (xmin, xmax), (ymin, ymax))?;
    for (i, s) in spec.series.iter().enumerate() {
        let c = color(i);
        let xs: Vec<f64> = if s.xs.len() == s.ys.len() {
            s.xs.clone()
        } else {
            (0..s.ys.len()).map(|i| i as f64).collect()
        };
        let pts: Vec<(f64, f64)> = xs.into_iter().zip(s.ys.iter().copied()).collect();
        chart
            .draw_series(pts.iter().map(|&(x, y)| Circle::new((x, y), 4, c.filled())))
            .map_err(|e| PlotError::Render(e.to_string()))?
            .label(&s.name)
            .legend(move |(x, y)| Circle::new((x + 9, y), 4, c.filled()));
    }
    chart
        .configure_series_labels()
        .border_style(AXIS_COLOR)
        .background_style(WHITE.mix(0.85))
        .label_font((FONT_FAMILY, LABEL_PX))
        .draw()
        .map_err(|e| PlotError::Render(e.to_string()))?;
    Ok(())
}

fn draw_bar<DB: DrawingBackend>(
    spec: &PlotSpec,
    root: &DrawingArea<DB, plotters::coord::Shift>,
) -> Result<(), PlotError>
where
    DB::ErrorType: 'static,
{
    let n_groups = spec.series.iter().map(|s| s.ys.len()).max().unwrap_or(0);
    if n_groups == 0 {
        return Err(PlotError::EmptySeries);
    }
    let n_series = spec.series.len() as f64;

    let mut ymin = f64::INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    for s in &spec.series {
        for &y in &s.ys {
            ymin = ymin.min(y);
            ymax = ymax.max(y);
        }
    }
    if ymin > 0.0 {
        ymin = 0.0;
    }
    let yspan = ymax - ymin;

    let mut chart = build_chart(
        spec,
        root,
        (-0.5, n_groups as f64 - 0.5),
        (ymin, ymax + 0.05 * yspan),
    )?;

    let bar_w = 0.8 / n_series;
    for (si, s) in spec.series.iter().enumerate() {
        let c = color(si);
        let offset = -0.4 + bar_w * si as f64 + bar_w / 2.0;
        chart
            .draw_series(s.ys.iter().enumerate().map(|(gi, &y)| {
                let cx = gi as f64 + offset;
                Rectangle::new(
                    [(cx - bar_w / 2.0, ymin.max(0.0)), (cx + bar_w / 2.0, y)],
                    c.filled(),
                )
            }))
            .map_err(|e| PlotError::Render(e.to_string()))?
            .label(&s.name)
            .legend(move |(x, y)| Rectangle::new([(x, y - 6), (x + 14, y + 6)], c.filled()));
    }
    chart
        .configure_series_labels()
        .border_style(AXIS_COLOR)
        .background_style(WHITE.mix(0.85))
        .label_font((FONT_FAMILY, LABEL_PX))
        .draw()
        .map_err(|e| PlotError::Render(e.to_string()))?;
    Ok(())
}

fn draw_histogram<DB: DrawingBackend>(
    spec: &PlotSpec,
    root: &DrawingArea<DB, plotters::coord::Shift>,
) -> Result<(), PlotError>
where
    DB::ErrorType: 'static,
{
    let series = spec.series.first().ok_or(PlotError::EmptySeries)?;
    let mut data = series.ys.clone();
    if data.is_empty() {
        return Err(PlotError::EmptySeries);
    }
    data.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let xmin = *data.first().unwrap();
    let xmax = *data.last().unwrap();
    let bins = 20usize;
    let bin_w = ((xmax - xmin) / bins as f64).max(1e-9);
    let mut counts = vec![0u32; bins];
    for &v in &data {
        let mut idx = ((v - xmin) / bin_w) as usize;
        if idx >= bins {
            idx = bins - 1;
        }
        counts[idx] += 1;
    }
    let ymax = counts.iter().copied().max().unwrap_or(1) as f64;

    let mut chart = build_chart(spec, root, (xmin, xmax), (0.0, ymax * 1.05))?;
    let c = color(0);
    chart
        .draw_series(counts.iter().enumerate().map(|(i, &cnt)| {
            let x0 = xmin + i as f64 * bin_w;
            let x1 = x0 + bin_w;
            Rectangle::new([(x0, 0.0), (x1, cnt as f64)], c.filled())
        }))
        .map_err(|e| PlotError::Render(e.to_string()))?
        .label(&series.name)
        .legend(move |(x, y)| Rectangle::new([(x, y - 6), (x + 14, y + 6)], c.filled()));
    chart
        .configure_series_labels()
        .border_style(AXIS_COLOR)
        .background_style(WHITE.mix(0.85))
        .label_font((FONT_FAMILY, LABEL_PX))
        .draw()
        .map_err(|e| PlotError::Render(e.to_string()))?;
    Ok(())
}

fn encode_png(rgb: Vec<u8>, w: u32, h: u32) -> Result<Vec<u8>, PlotError> {
    let img: ImageBuffer<Rgb<u8>, _> =
        ImageBuffer::from_raw(w, h, rgb).ok_or_else(|| PlotError::Encode("buf size".into()))?;
    let mut out = Vec::new();
    img.write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png)
        .map_err(|e| PlotError::Encode(e.to_string()))?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(t: ChartType) -> PlotSpec {
        PlotSpec {
            chart_type: t,
            title: Some("Test".into()),
            x_label: Some("x".into()),
            y_label: Some("y".into()),
            series: vec![
                Series {
                    name: "a".into(),
                    xs: vec![0.0, 1.0, 2.0, 3.0],
                    ys: vec![1.0, 4.0, 2.0, 5.0],
                },
                Series {
                    name: "b".into(),
                    xs: vec![0.0, 1.0, 2.0, 3.0],
                    ys: vec![2.0, 3.0, 4.0, 1.0],
                },
            ],
        }
    }

    #[test]
    fn renders_line() {
        let bytes = render(&sample(ChartType::Line)).unwrap();
        assert!(bytes.starts_with(&[0x89, b'P', b'N', b'G']));
    }

    #[test]
    fn renders_scatter() {
        render(&sample(ChartType::Scatter)).unwrap();
    }

    #[test]
    fn renders_grouped_bar() {
        render(&sample(ChartType::GroupedBar)).unwrap();
    }

    #[test]
    fn renders_histogram() {
        render(&sample(ChartType::Histogram)).unwrap();
    }

    #[test]
    fn rejects_box_for_now() {
        assert!(matches!(
            render(&sample(ChartType::Box)),
            Err(PlotError::Unsupported(_))
        ));
    }

    #[test]
    fn rejects_empty_series() {
        let spec = PlotSpec {
            chart_type: ChartType::Line,
            title: None,
            x_label: None,
            y_label: None,
            series: vec![],
        };
        assert!(matches!(render(&spec), Err(PlotError::EmptySeries)));
    }
}
