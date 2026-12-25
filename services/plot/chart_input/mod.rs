mod annotate;
mod html;
mod layout;
mod parse;
#[cfg(feature = "audit")]
mod settings;
mod types;

pub use annotate::apply_annotations;
pub use html::{apply, apply_bg3d, apply_h, build_html_chart};
pub use layout::{
    detect, AxisHide, Background, ChartLayout, Font, Note, Size, Surface, SurfaceEntry, TickAngle,
    TitleStyle, LAYOUT_METHODS,
};
pub use parse::{parse_all, parse_args, parse_opts, sanitize_non_finite_json};
pub use types::{parse_color_hex, Annotation, ChartArgs, ChartOpts, Seeds};
