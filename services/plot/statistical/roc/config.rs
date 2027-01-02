use super::model::Model;
use crate::plot::statistical::sheet::Look;

crate::chart_config!(RocConfig, 760, 560;
    struct {
        pub variant: super::variant::RocVariant,
        pub models: &'a [Model],
        pub palette: &'a [u32],
        pub bins: usize,
        pub show_points: bool,
        pub fill_opacity: f64,
    }
    defaults {
        variant: super::variant::RocVariant::Roc,
        models: &[],
        palette: &[],
        bins: 10,
        show_points: true,
        fill_opacity: 0.1,
    }
);

impl<'a> From<&RocConfig<'a>> for Look<'a> {
    fn from(cfg: &RocConfig<'a>) -> Self {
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
