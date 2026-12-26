use seraplot_macros::sera_impl;

use crate::plot::interaction::Emphasis;
use crate::Chart;

#[sera_impl]
impl Chart {
    #[sera_doc(
        category = "chart_method",
        aliases("hover_style", "hover_highlight", "mark_hover", "on_hover"),
        file = "charts/chart.md",
        en = "Chooses what a mark does while the pointer is on it. 'darken' (default) shades it in place, 'lighten' brightens it, 'grow' shades and enlarges it, 'none' leaves it unchanged. Also accepted as a parameter of every chart function, for example hover_effect='grow'.",
        fr = "Choisit ce que fait une marque sous le pointeur. 'darken' (défaut) l'assombrit sur place, 'lighten' l'éclaircit, 'grow' l'assombrit et l'agrandit, 'none' la laisse telle quelle. Accepté aussi en paramètre de chaque fonction de graphique, par exemple hover_effect='grow'.",
        param(
            name = "effect",
            ty = "str",
            en = "'darken', 'lighten', 'grow' or 'none'. Default: 'darken'.",
            fr = "'darken', 'lighten', 'grow' ou 'none'. Défaut : 'darken'."
        ),
        param(
            name = "scale",
            ty = "float | None",
            en = "Size factor used by 'grow', for example 1.2. Default: 1.03 for bars and shapes, 1.3 for points.",
            fr = "Facteur de taille utilisé par 'grow', par exemple 1.2. Défaut : 1.03 pour les barres et les formes, 1.3 pour les points."
        )
    )]
    #[sera_sig(effect = "darken", scale = None)]
    pub fn hover_effect(&self, effect: &str, scale: Option<f64>) -> Chart {
        self.propagate(Emphasis::new(effect, scale).apply(&self.html))
    }

    #[sera_doc(
        category = "chart_method",
        aliases("grow_on_hover", "hover_scale", "hover_enlarge", "enlarge_on_hover"),
        file = "charts/chart.md",
        en = "Enlarges a mark while the pointer is on it. Same as hover_effect('grow'). Also accepted as a parameter of every chart function, for example hover_grow=True or hover_grow=1.2.",
        fr = "Agrandit une marque sous le pointeur. Équivaut à hover_effect('grow'). Accepté aussi en paramètre de chaque fonction de graphique, par exemple hover_grow=True ou hover_grow=1.2.",
        param(
            name = "scale",
            ty = "float | None",
            en = "Size factor, for example 1.2. Default: 1.03 for bars and shapes, 1.3 for points.",
            fr = "Facteur de taille, par exemple 1.2. Défaut : 1.03 pour les barres et les formes, 1.3 pour les points."
        )
    )]
    #[sera_sig(scale = None)]
    pub fn hover_grow(&self, scale: Option<f64>) -> Chart {
        self.propagate(Emphasis::grow(scale).apply(&self.html))
    }
}

#[cfg(test)]
mod tests {
    use crate::bindings::{fn_registry, method_registry};

    const PAGE: &str = "<html><head></head><body></body></html>";

    fn method(name: &str, args: &str) -> String {
        method_registry::apply_by_name(PAGE, name, args).expect("the method is registered")
    }

    fn bar(extra: &str) -> String {
        let entry = fn_registry::find("build_bar").expect("build_bar is registered");

        fn_registry::invoke(entry, &format!(r#"{{"labels":["a","b"],"values":[1,2]{extra}}}"#))
    }

    #[test]
    fn every_alias_writes_the_same_page_as_its_method() {
        for alias in ["hover_style", "hover_highlight", "mark_hover", "on_hover"] {
            let args = r#"{"effect":"grow","scale":1.2}"#;
            assert_eq!(method(alias, args), method("hover_effect", args), "{alias}");
        }

        for alias in ["grow_on_hover", "hover_scale", "hover_enlarge", "enlarge_on_hover"] {
            let args = r#"{"scale":1.2}"#;
            assert_eq!(method(alias, args), method("hover_grow", args), "{alias}");
        }
    }

    #[test]
    fn a_bar_never_grows_unless_the_parameter_asks_for_it() {
        assert!(!bar("").contains("--sp-hover:grow"));
        assert!(!bar("").contains(":hover{transform"));

        assert!(bar(r#","hover_effect":"grow""#).contains("--sp-hover:grow;--sp-bar:1.03"));
        assert!(bar(r#","hover_grow":true"#).contains("--sp-hover:grow;--sp-bar:1.03"));
        assert!(bar(r#","hover_scale":1.4"#).contains("--sp-bar:1.4;--sp-dot:1.4"));
    }
}
