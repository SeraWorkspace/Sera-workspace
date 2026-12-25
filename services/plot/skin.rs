use std::cell::Cell;

pub struct ThemeSkin(pub &'static str, pub &'static str);

inventory::collect!(ThemeSkin);

inventory::submit! {
    ThemeSkin("ledger", include_str!("skins/ledger.css"))
}

thread_local! {
    static ACTIVE: Cell<Option<&'static ThemeSkin>> = const { Cell::new(None) };
}

impl ThemeSkin {
    pub fn find(name: &str) -> Option<&'static ThemeSkin> {
        inventory::iter::<ThemeSkin>().find(|skin| skin.0 == name)
    }

    pub fn name(&self) -> &'static str {
        self.0
    }

    pub fn css(&self) -> String {
        self.1.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn marker(&self) -> String {
        format!("data-sp-skin=\"{}\"", self.0)
    }

    pub fn apply(&self, html: String) -> String {
        let marker = self.marker();

        if html.contains(&marker) {
            return html;
        }

        let style = format!("<style {marker}>{}</style></head>", self.css());

        crate::html::hover::inject_before_head(&html, &style)
    }
}

pub fn activate(theme: &str) {
    ACTIVE.with(|active| active.set(ThemeSkin::find(theme)));
}

pub fn deactivate() {
    ACTIVE.with(|active| active.set(None));
}

pub fn active() -> Option<&'static ThemeSkin> {
    ACTIVE.with(Cell::get)
}

pub fn apply_active(html: String) -> String {
    match active() {
        Some(skin) => skin.apply(html),
        None => html,
    }
}

#[cfg(test)]
mod tests {
    use super::{activate, active, apply_active, deactivate, ThemeSkin};

    const PAGE: &str = "<html><head><title>t</title></head><body><svg></svg></body></html>";

    #[test]
    fn the_ledger_skin_is_registered() {
        let skin = ThemeSkin::find("ledger").expect("ledger skin");

        assert_eq!(skin.name(), "ledger");
        assert!(skin.css().contains(".sp-gl"));
        assert!(!skin.css().contains('\n'));
    }

    #[test]
    fn a_theme_without_a_skin_clears_the_active_skin() {
        activate("ledger");
        assert!(active().is_some());

        activate("dark");
        assert!(active().is_none());
    }

    #[test]
    fn the_active_skin_is_injected_once() {
        activate("ledger");

        let once = apply_active(PAGE.to_string());
        let twice = apply_active(once.clone());

        assert_eq!(once, twice);
        assert_eq!(once.matches("data-sp-skin=\"ledger\"").count(), 1);
        assert!(once.find("data-sp-skin").unwrap() < once.find("</head>").unwrap());

        deactivate();
    }

    #[test]
    fn nothing_changes_without_an_active_skin() {
        deactivate();

        assert_eq!(apply_active(PAGE.to_string()), PAGE);
    }

    #[test]
    fn every_chart_family_and_variant_built_under_the_ledger_theme_wears_its_skin() {
        use crate::bindings::fn_registry::{find, invoke};
        use crate::plot::chart_demo_registry::{demo_payload, iter_entries};

        crate::plot::utils::set_theme("ledger");

        let mut checked = 0;

        let bare: Vec<String> = iter_entries()
            .filter_map(demo_payload)
            .filter_map(|payload| {
                let entry = find(&payload.builder)?;
                let html = invoke(entry, &payload.json);

                if !html.contains("<head") {
                    return None;
                }

                checked += 1;

                let skinned = html.contains("data-sp-skin=\"ledger\"");

                (!skinned).then(|| format!("{}:{}", payload.family, payload.variant))
            })
            .collect();

        crate::plot::utils::reset_theme("");

        assert!(checked > 300, "only {checked} variants rendered");
        assert!(bare.is_empty(), "no ledger skin on {bare:?}");
    }

    #[test]
    fn the_ledger_palette_reaches_the_marks_and_leaves_with_the_theme() {
        use crate::bindings::fn_registry::{find, invoke};

        let entry = find("build_bar").expect("build_bar is registered");
        let input = r#"{"title":"T","labels":["a","b"],"values":[1,2]}"#;

        crate::plot::utils::set_theme("ledger");

        let bar = invoke(entry, input);

        crate::plot::utils::reset_theme("");

        assert!(bar.to_ascii_lowercase().contains("257de0"));
        assert!(!invoke(entry, input).contains("data-sp-skin"));
    }
}
