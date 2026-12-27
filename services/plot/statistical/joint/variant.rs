use crate::plot::statistical::chart_registry::dispatch;

crate::plot_family! {
    pub enum JointVariant default Basic family "joint" {
        Basic              => "basic",
        HexbinKde          => "hexbin_kde",
        HexbinOutlinedKde  => "hexbin_outlined_kde",
        KdeHistogram       => "kde_histogram",
        LayeredBivariate   => "layered_bivariate",
        ScatterBar         => "scatter_bar",
    }
}

pub struct Preset(pub &'static str, pub &'static str, pub &'static str);

impl JointVariant {
    pub const fn preset(self) -> Preset {
        match self {
            JointVariant::Basic => Preset("hexbin", "", "histogram"),
            JointVariant::HexbinKde => Preset("hexbin", "", "kde"),
            JointVariant::HexbinOutlinedKde => Preset("hexbin", "outlined", "kde"),
            JointVariant::KdeHistogram => Preset("kde", "", "histogram"),
            JointVariant::LayeredBivariate => Preset("kde", "contour", "histogram"),
            JointVariant::ScatterBar => Preset("scatter", "", "bar"),
        }
    }

    pub fn preset_named(name: &str) -> Option<Preset> {
        JointVariant::all().iter().find(|v| v.name() == name).map(|v| v.preset())
    }
}

pub fn is_panel(name: &str) -> bool {
    let family = resolve_legacy_panel(name).unwrap_or(name);

    JointVariant::preset_named(name).is_some() || dispatch(family).is_some()
}

pub fn is_marginal(name: &str) -> bool {
    let family = resolve_legacy_panel(name).unwrap_or(name);

    ["", "none"].contains(&name) || dispatch(family).is_some()
}

pub fn resolve_legacy_panel(name: &str) -> Option<&'static str> {
    Some(match name {
        "hexbin_marginal" | "hexbin_marginals" => "hexbin",
        "density_heat" | "joint_histogram" | "histogram2d" | "hist2d" | "three_variable_histogram" => "hexbin",
        "layered_bivariate" | "kde_scatter" | "layered" | "joint_kde" | "kde_joint" | "bivariate_kde" | "kde_smooth"
        | "smooth_bivariate_kde" | "smooth_kde" => "kde",
        "multiple_bivariate_kde" | "kde_multi" | "overlapping_kde" => "kde",
        "marginal_ticks" | "rug_marginal" | "rug" => "scatter",
        "regression_marginals" | "regression_joint" | "joint_regression" => "scatter",
        _ => return None,
    })
}

pub fn resolve_legacy_panel_variant(name: &str) -> Option<&'static str> {
    match name {
        "layered_bivariate" | "kde_scatter" | "layered" | "joint_kde" | "kde_joint" | "bivariate_kde"
        | "kde_smooth" | "smooth_bivariate_kde" | "smooth_kde" | "multiple_bivariate_kde" | "kde_multi"
        | "overlapping_kde" => Some("contour"),
        _ => None,
    }
}
