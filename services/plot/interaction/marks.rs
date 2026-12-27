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
        let animated = css.matches("animation: sp-").count();

        assert!(animated > 0);
        assert_eq!(animated, css.matches("svg:where(:not(.sp-many))").count());
        assert!(MARKS_JS.text().contains("classList.toggle('sp-many', this.many)"));
    }

    #[test]
    fn a_chart_settles_in_the_same_time_with_ten_or_four_hundred_marks() {
        assert_eq!(MARKS_CSS.text().matches(" 80ms ").count(), 5);
        assert!(MARKS_JS.text().contains("var step = SPREAD / Math.max(this.all.length, 1);"));
    }

    #[test]
    fn a_reader_who_asks_for_less_motion_gets_none() {
        let css = MARKS_CSS.text();
        let (_, calm) = css
            .split_once("@media (prefers-reduced-motion: reduce)")
            .expect("the reduced motion rule");

        assert!(calm.contains("animation: none !important"));
    }

    #[test]
    fn marks_never_get_a_listener_each() {
        let runtime = MARKS_JS.text();

        assert!(!runtime.contains("el.addEventListener"));
        assert_eq!(runtime.matches("this.svg.addEventListener('focus").count(), 2);
    }
}
