use crate::plot::statistical::sheet::Look;

crate::chart_config!(ScatterConfig, 900, 500;
    struct {
        pub variant: super::variant::ScatterVariant,
        pub x_values: &'a [f64],
        pub y_values: &'a [f64],
        pub categories: &'a [String],
        pub categories2: &'a [String],
        pub labels: &'a [String],
        pub color_values: &'a [f64],
        pub symbols: &'a [String],
        pub palette: &'a [u32],
        pub color_hex: u32,
        pub color_low: u32,
        pub color_high: u32,
        pub point_size: f64,
        pub stroke_width: f64,
        pub show_text: bool,
        pub symbol: &'a str,
        pub regression_type: &'a str,
        pub series: &'a [(String, Vec<f64>)],
        pub size_min: f64,
        pub size_max: f64,
        pub x_threshold: f64,
        pub p_threshold: Option<f64>,
        pub p_suggestive: Option<f64>,
        pub p_adjust: &'a str,
    }
    defaults {
        variant: super::variant::ScatterVariant::Basic,
        x_values: &[],
        y_values: &[],
        categories: &[],
        categories2: &[],
        labels: &[],
        color_values: &[],
        symbols: &[],
        palette: &[],
        color_hex: 0x636EFA,
        color_low: 0x636EFA,
        color_high: 0xF43F5E,
        point_size: 5.0,
        stroke_width: 1.0,
        show_text: false,
        symbol: "circle",
        regression_type: "linear",
        series: &[],
        size_min: 4.0,
        size_max: 18.0,
        x_threshold: 1.0,
        p_threshold: None,
        p_suggestive: None,
        p_adjust: "none",
    }
);

impl<'a> From<&ScatterConfig<'a>> for Look<'a> {
    fn from(cfg: &ScatterConfig<'a>) -> Self {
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
            show_points: true,
            fill_opacity: 0.1,
        }
    }
}
