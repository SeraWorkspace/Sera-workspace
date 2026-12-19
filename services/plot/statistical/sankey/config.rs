crate::chart_config!(SankeyConfig, 900, 520;
    struct {
        pub variant: super::variant::SankeyVariant,
        pub labels:  &'a [String],
        pub sources: &'a [i32],
        pub targets: &'a [i32],
        pub weights: &'a [f64],
        pub palette: &'a [u32],
        pub node_width: i32,
        pub node_gap:   i32,
        pub node_x:      &'a [f64],
        pub node_y:      &'a [f64],
        pub node_colors: &'a [String],
        pub link_colors: &'a [String],
        pub link_labels: &'a [String],
    }
    defaults {
        variant:    super::variant::SankeyVariant::Basic,
        labels:     &[],
        sources:    &[],
        targets:    &[],
        weights:    &[],
        palette:    &[],
        node_width: 18,
        node_gap:   10,
        node_x:      &[],
        node_y:      &[],
        node_colors: &[],
        link_colors: &[],
        link_labels: &[],
    }
);