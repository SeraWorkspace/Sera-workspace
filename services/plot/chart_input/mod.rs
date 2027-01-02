mod annotate;
mod classes;
pub mod diagnostics;
pub mod given;
mod html;
pub mod keywords;
mod layout;
pub mod missing;
mod parse;
mod types;

pub use annotate::apply_annotations;
pub use classes::{Class, Scores};
pub use html::{apply, apply_bg3d, apply_h, build_html_chart};
pub use layout::{
    detect, log_groups, sort_groups, AxisHide, Background, ChartLayout, Font, Note, Size, Surface,
    SurfaceEntry, TickAngle, TitleStyle, LAYOUT_METHODS,
};
pub use parse::{non_finite_as, parse_all, parse_args, parse_opts, sanitize_non_finite_json};
pub use types::{parse_color_hex, Annotation, ChartArgs, ChartOpts, Seeds};
