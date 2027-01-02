use super::model::Model;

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
