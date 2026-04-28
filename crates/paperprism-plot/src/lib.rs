//! Pure-Rust plot rendering. M0 stub — full `plotters` integration lands in M1.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlotSpec {
    pub chart_type: ChartType,
    pub title: Option<String>,
    pub x_label: Option<String>,
    pub y_label: Option<String>,
    pub series: Vec<Series>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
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
    pub xs: Vec<f64>,
    pub ys: Vec<f64>,
}

#[derive(Debug, thiserror::Error)]
pub enum PlotError {
    #[error("unsupported chart type for current backend")]
    Unsupported,
    #[error("render failed: {0}")]
    Render(String),
}

pub fn render(_spec: &PlotSpec) -> Result<Vec<u8>, PlotError> {
    Err(PlotError::Render("not implemented in M0".into()))
}
