pub(crate) mod apply;
#[cfg(any(test, feature = "audit"))]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) mod census;
pub(crate) mod compose;
pub(crate) mod methods;
pub(crate) mod extras;
pub(crate) mod hover_effect;
pub(crate) mod interactive;
pub(crate) mod layout;
pub(crate) mod nice_y_axis;
#[allow(dead_code)]
pub(crate) mod js;
pub(crate) mod pages;
pub(crate) mod png_raster;
pub(crate) mod thin;
pub(crate) mod recolor;
pub(crate) mod unified_hover;

#[cfg(feature = "python")]
pub(crate) use pages::{build_compare_page, cmp_score};
pub(crate) use pages::{build_grid_page, chart_iframe};
