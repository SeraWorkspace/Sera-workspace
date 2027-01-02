use super::arms::Arm;
use crate::html::hover::HoverSlot;
use crate::plot::statistical::sheet::Look;

pub struct LineConfig<'a> {
    pub variant: super::variant::LineVariant,

    pub title: &'a str,
    pub x_label: &'a str,
    pub y_label: &'a str,
    pub width: i32,
    pub height: i32,
    pub gridlines: bool,
    pub sort_order: &'a str,
    pub legend_position: &'a str,
    pub hover: &'a [HoverSlot],
    pub palette: &'a [u32],

    pub labels: &'a [String],
    pub values: &'a [f64],
    pub color_hex: u32,
    pub show_points: bool,

    pub series: &'a [(String, Vec<f64>)],
    pub x_labels: &'a [String],

    pub step_shape: &'a str,
    pub spline_tension: f64,
    pub fill_opacity: f64,
    pub stack_fill: bool,

    pub dash_pattern: &'a str,
    pub stroke_width: f64,
    pub marker_size: i32,

    pub gap_threshold: f64,
    pub spark_cols: usize,
    pub spark_cell_h: i32,
    pub spark_cell_w: i32,

    pub epoch_pos_color: u32,
    pub epoch_neg_color: u32,
    pub epoch_flat_color: u32,

    pub pace_target: Option<f64>,
    pub pace_ahead_color: u32,
    pub pace_behind_color: u32,

    pub arms: &'a [Arm],
    pub confidence: f64,
}

impl<'a> LineConfig<'a> {
    pub fn solo_color(&self) -> u32 {
        match self.color_hex {
            0 => self.palette.first().copied().unwrap_or(0x636EFA),
            c => c,
        }
    }
}

impl<'a> Default for LineConfig<'a> {
    fn default() -> Self {
        Self {
            variant: super::variant::LineVariant::Basic,
            title: "",
            x_label: "",
            y_label: "",
            width: 900,
            height: 480,
            gridlines: false,
            sort_order: "none",
            legend_position: "right",
            hover: &[],
            palette: &[],
            labels: &[],
            values: &[],
            color_hex: 0,
            show_points: true,
            series: &[],
            x_labels: &[],
            step_shape: "hv",
            spline_tension: 0.5,
            fill_opacity: 0.3,
            stack_fill: false,
            dash_pattern: "8,4",
            stroke_width: 2.0,
            marker_size: 4,
            gap_threshold: f64::NAN,
            spark_cols: 3,
            spark_cell_h: 60,
            spark_cell_w: 220,

            epoch_pos_color: 0xB91C1C,
            epoch_neg_color: 0x1D4ED8,
            epoch_flat_color: 0x64748B,

            pace_target: None,
            pace_ahead_color: 0x16A34A,
            pace_behind_color: 0xDC2626,

            arms: &[],
            confidence: 0.95,
        }
    }
}

impl<'a> From<&LineConfig<'a>> for Look<'a> {
    fn from(cfg: &LineConfig<'a>) -> Self {
        Self {
            title: cfg.title,
            x_label: cfg.x_label,
            y_label: cfg.y_label,
            width: cfg.width,
            height: cfg.height,
            gridlines: cfg.gridlines,
            legend_position: cfg.legend_position,
            palette: cfg.palette,
            hover: cfg.hover,
            show_points: cfg.show_points,
            fill_opacity: cfg.fill_opacity,
        }
    }
}
