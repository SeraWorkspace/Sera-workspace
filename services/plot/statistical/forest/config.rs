use super::study::Study;
use crate::plot::statistical::sheet::Look;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pooling {
    Fixed,
    Random,
    Both,
}

impl Pooling {
    pub fn from_str(text: &str) -> Option<Self> {
        match text {
            "fixed" | "common" | "fixed_effect" => Some(Self::Fixed),
            "random" | "random_effects" | "dl" => Some(Self::Random),
            "both" | "" => Some(Self::Both),
            _ => None,
        }
    }
}

crate::chart_config!(ForestConfig, 900, 0;
    struct {
        pub variant: super::variant::ForestVariant,
        pub studies: &'a [Study],
        pub palette: &'a [u32],
        pub color_hex: u32,
        pub ratio: bool,
        pub reference: f64,
        pub confidence: f64,
        pub pooling: Pooling,
        pub lower: &'a str,
        pub higher: &'a str,
    }
    defaults {
        variant: super::variant::ForestVariant::Basic,
        studies: &[],
        palette: &[],
        color_hex: 0,
        ratio: false,
        reference: 0.0,
        confidence: 0.95,
        pooling: Pooling::Both,
        lower: "",
        higher: "",
    }
);

impl<'a> From<&ForestConfig<'a>> for Look<'a> {
    fn from(cfg: &ForestConfig<'a>) -> Self {
        Self {
            title: cfg.title,
            x_label: cfg.x_label,
            y_label: cfg.y_label,
            width: cfg.width,
            height: cfg.height,
            gridlines: cfg.gridlines,
            legend_position: "none",
            palette: cfg.palette,
            hover: cfg.hover,
            show_points: true,
            fill_opacity: 0.1,
        }
    }
}
