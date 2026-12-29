use super::Asset;

static NAVIGATE_JS: Asset = Asset::js(include_str!("assets/navigate.js"));

const SCENE: &str = "class=\"c3w\"";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Navigation {
    unlimited: bool,
}

impl Navigation {
    pub fn new(unlimited: bool) -> Self {
        Self { unlimited }
    }

    pub fn code(&self) -> String {
        format!(
            "window.__spNavigation={{unlimited:{unlimited}}};\n{script}",
            unlimited = self.unlimited,
            script = NAVIGATE_JS.text(),
        )
    }

    pub fn apply(&self, html: &str) -> String {
        if html.contains(SCENE) {
            return self.camera(html);
        }

        let script = format!("<script>{}</script></body>", self.code());

        crate::html::hover::inject_before_body(html, &script)
    }

    fn camera(&self, html: &str) -> String {
        let options = format!("{{unlimited:{}}}", self.unlimited);

        crate::apply_3d_cfg(html.to_owned(), &options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "<html><head></head><body><svg></svg></body></html>";

    #[test]
    fn a_view_is_bounded_unless_the_limit_is_lifted() {
        assert!(Navigation::default().apply(PAGE).contains("{unlimited:false}"));
        assert!(Navigation::new(true).apply(PAGE).contains("{unlimited:true}"));
    }

    #[test]
    fn the_last_call_decides_when_zoom_is_chained() {
        let html = Navigation::new(true).apply(&Navigation::default().apply(PAGE));

        assert!(html.rfind("{unlimited:true}") > html.rfind("{unlimited:false}"));
    }

    #[test]
    fn a_scene_keeps_its_own_camera_and_only_learns_the_limit() {
        let entry = crate::bindings::fn_registry::find("build_scatter3d_chart")
            .expect("build_scatter3d_chart is registered");
        let scene = crate::bindings::fn_registry::invoke(
            entry,
            r#"{"x":[1,2,3],"y":[1,2,3],"z":[1,2,3]}"#,
        );
        let html = Navigation::new(true).apply(&scene);

        assert!(scene.contains(SCENE));
        assert!(html.contains("({unlimited:true})"));
        assert!(!html.contains("__spNavigate"));
    }

    #[test]
    fn no_page_selects_by_itself() {
        let entry = crate::bindings::fn_registry::find("build_bar").expect("build_bar");
        let html = crate::bindings::fn_registry::invoke(
            entry,
            r#"{"labels":["a","b"],"values":[1,2]}"#,
        );

        for mark in ["sp-sel-ov", "sp-cpanel", "dblZoomed", "__spNavigate"] {
            assert!(!html.contains(mark), "{mark}");
        }
    }
}
