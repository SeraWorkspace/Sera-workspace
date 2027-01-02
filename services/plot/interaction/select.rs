use super::navigate::{scripts, Gesture};
use super::Asset;

static SELECT_JS: Asset = Asset::js(include_str!("assets/select.js"));

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection;

impl Gesture for Selection {
    fn code(&self) -> String {
        format!("{}\n{}", scripts(), SELECT_JS.text())
    }

    fn scene(&self, html: &str) -> String {
        html.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plot::interaction::Navigation;

    const PAGE: &str = "<html><head></head><body><svg></svg></body></html>";
    const SCENE: &str = "<html><body><div class=\"c3w\"></div></body></html>";

    #[test]
    fn only_a_page_that_asks_for_it_selects() {
        assert!(Selection.apply(PAGE).contains("__spSelect"));
        assert!(!Navigation::new(false).apply(PAGE).contains("__spSelect"));
        assert!(Navigation::new(false).select(true).apply(PAGE).contains("__spSelect"));
    }

    #[test]
    fn a_selection_never_starts_the_wheel_and_the_pan() {
        assert!(!Selection.apply(PAGE).contains("__spNavigate.start()"));
        assert!(Navigation::default().apply(PAGE).contains("__spNavigate.start()"));
    }

    #[test]
    fn a_scene_is_left_as_it_is() {
        assert_eq!(Selection.apply(SCENE), SCENE);
    }
}
