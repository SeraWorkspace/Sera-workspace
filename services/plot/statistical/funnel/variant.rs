crate::plot_family! {
    pub enum FunnelVariant default Basic family "funnel" {
        Basic      => "basic" | "default" | "trapezoid" | "classic",
        Stepped    => "stepped" | "bar" | "rect" | "rectangle",
        Rounded    => "rounded" | "round" | "pill" | "smooth",
        Chevron    => "chevron" | "arrow" | "pipeline" | "pointer",
        Pyramid    => "pyramid" | "triangle" | "cone" | "point",
        Inverted   => "inverted" | "inverse" | "reverse" | "upside_down",
        Conversion => "conversion_renamed" | "dropoff" | "rate" | "steps",
        Compare    => "compare" | "multi" | "side_by_side" | "funnels",
        Grouped    => "grouped" | "colored" | "by_color" | "shared_stages",
    }
}
