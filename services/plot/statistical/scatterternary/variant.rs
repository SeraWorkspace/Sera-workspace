crate::plot_family! {
    pub enum ScatterTernaryVariant default Basic family "scatterternary" {
        Basic    => "basic" | "default" | "classic" | "dots",
        Bubble   => "bubble" | "sized" | "weighted" | "proportional",
        Labeled  => "labeled" | "labelled" | "annotated" | "named",
        Lines    => "lines" | "line" | "path" | "trajectory",
        Filled   => "filled" | "fill" | "area" | "region",
        Contour  => "contour" | "density" | "kde" | "isolines",
    }
}
