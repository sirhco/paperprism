//! NeurIPS-inspired plotting theme constants.

use plotters::style::RGBColor;

pub const FONT_FAMILY: &str = "sans-serif";
pub const TITLE_PX: u32 = 22;
pub const LABEL_PX: u32 = 14;

pub const PALETTE: &[RGBColor] = &[
    RGBColor(31, 119, 180),  // matplotlib tab:blue
    RGBColor(255, 127, 14),  // tab:orange
    RGBColor(44, 160, 44),   // tab:green
    RGBColor(214, 39, 40),   // tab:red
    RGBColor(148, 103, 189), // tab:purple
    RGBColor(140, 86, 75),   // tab:brown
    RGBColor(227, 119, 194), // tab:pink
    RGBColor(127, 127, 127), // tab:gray
];

pub const GRID_COLOR: RGBColor = RGBColor(220, 220, 220);
pub const AXIS_COLOR: RGBColor = RGBColor(60, 60, 60);
