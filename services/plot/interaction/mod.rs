pub mod asset;
pub mod emphasis;
pub mod marks;

pub use asset::Asset;
pub use emphasis::{Emphasis, HoverEffect, EMPHASIS_JS};
pub use marks::{MARKS_CSS, MARKS_JS};

pub fn runtime() -> String {
    [&EMPHASIS_JS, &MARKS_JS].map(Asset::script).concat()
}
