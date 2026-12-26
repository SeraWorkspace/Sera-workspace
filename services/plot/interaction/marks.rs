use super::Asset;

pub static MARKS_JS: Asset = Asset::new(include_str!("assets/marks.js"));
pub static MARKS_CSS: Asset = Asset::new(include_str!("assets/marks.css"));

#[cfg(test)]
mod tests {
    use super::*;
    use crate::html::hover::build_chart_html;

    const SVG: &str = "<svg><rect data-idx=\"0\"/></svg>";

    #[test]
    fn a_page_carries_the_mark_runtime_before_the_script_that_reads_it() {
        let html = build_chart_html("t", SVG, "[]");

        let defined = html.find("win.__spMarks = {").expect("runtime");
        let used = html.find("window.__spMarks.of(svg)").expect("caller");

        assert!(defined < used);
    }

    #[test]
    fn entry_animations_only_apply_under_the_mark_budget() {
        let css = MARKS_CSS.text();
        let animated = css.matches("animation:").count();

        assert!(animated > 0);
        assert_eq!(animated, css.matches("svg:where(:not(.sp-many))").count());
        assert!(MARKS_JS.text().contains("classList.toggle('sp-many', this.many)"));
    }

    #[test]
    fn marks_never_get_a_listener_each() {
        let runtime = MARKS_JS.text();

        assert!(!runtime.contains("el.addEventListener"));
        assert_eq!(runtime.matches("this.svg.addEventListener('focus").count(), 2);
    }
}
