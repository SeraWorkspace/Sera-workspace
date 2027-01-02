crate::plot_family! {
    pub enum ForestVariant default Basic family "forest" {
        Basic    => "basic" | "default" | "estimates" | "coefficients",
        Summary  => "summary" | "pooled" | "meta" | "meta_analysis",
        Subgroup => "subgroup" | "subgroups" | "grouped" | "by_group",
    }
}
