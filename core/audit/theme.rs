use crate::plot::statistical::theme::ChartTheme;
use crate::plot::statistical::theme_reach::{Census, LOOSE, ROOT};

use super::runner::fingerprint;
use super::signature::{Renderer, Signature};

pub struct Reach<'a> {
    pub theme: ChartTheme,
    pub plain: &'a str,
    pub themed: &'a str,
}

const CANVAS_RULE: &str = ".c3w canvas{filter:";

type Rule = fn(&Reach, &Signature) -> Result<(), String>;

const RULES: &[(Renderer, Rule)] = &[
    (Renderer::Empty, drawn),
    (Renderer::Svg, marks_kept),
    (Renderer::Svg, root_classed),
    (Renderer::Svg, styled),
    (Renderer::Svg, shapes_selected),
    (Renderer::Svg, marks_selected),
    (Renderer::Svg, filters_defined),
    (Renderer::Composite, frames_classed),
    (Renderer::Scene3d, canvas_filtered),
    (Renderer::Scene3d, filters_defined),
];

pub fn themes() -> impl Iterator<Item = ChartTheme> {
    ChartTheme::all().iter().copied().filter(|t| *t != ChartTheme::default())
}

impl Reach<'_> {
    pub fn verdict(&self) -> Result<(), String> {
        self.changed()?;

        let signature = Signature::of(self.themed);

        RULES
            .iter()
            .filter(|(renderer, _)| *renderer == signature.renderer)
            .try_for_each(|(_, rule)| rule(self, &signature))
    }

    fn changed(&self) -> Result<(), String> {
        match fingerprint(self.plain) == fingerprint(self.themed) {
            true => Err(format!("theme=\"{}\" leaves the output unchanged", self.theme.name())),
            false => Ok(()),
        }
    }

    fn class(&self) -> String {
        format!("sp-t-{}", self.theme.name())
    }

    fn stylesheet(&self) -> &str {
        let anchors = [
            format!(".{} svg", self.class()),
            format!(".{} {ROOT}", self.class()),
            CANVAS_RULE.to_string(),
        ];

        anchors
            .iter()
            .find_map(|anchor| self.themed.find(anchor.as_str()))
            .map(|at| &self.themed[at..])
            .and_then(|rest| rest.split("</style>").next())
            .unwrap_or("")
    }

    fn scenic(&self) -> bool {
        self.stylesheet().contains(&format!(".{} {ROOT}{{filter:", self.class()))
    }

    fn selects(&self, mark: &str) -> bool {
        if self.scenic() {
            return true;
        }

        let selector = format!(".{} svg {mark}", self.class());

        self.stylesheet()
            .match_indices(&selector)
            .filter_map(|(at, _)| self.stylesheet()[at + selector.len()..].chars().next())
            .any(|next| matches!(next, '[' | ',' | '{'))
    }
}

fn open_tag_around<'a>(html: &'a str, needle: &str) -> Option<&'a str> {
    let at = html.find(needle)?;
    let start = html[..at].rfind('<')?;
    let end = at + html[at..].find('>')?;

    Some(&html[start..=end])
}

fn drawn(reach: &Reach, _: &Signature) -> Result<(), String> {
    match reach.plain.trim().is_empty() {
        true => Ok(()),
        false => Err(format!("theme=\"{}\" draws nothing", reach.theme.name())),
    }
}

fn marks_kept(reach: &Reach, signature: &Signature) -> Result<(), String> {
    let expected = Signature::of(reach.plain).marks;

    match signature.marks >= expected {
        true => Ok(()),
        false => Err(format!("{} of {expected} marks are drawn", signature.marks)),
    }
}

fn frames_classed(reach: &Reach, _: &Signature) -> Result<(), String> {
    let class = format!("class=&quot;{}&quot;", reach.class());

    let bare = reach
        .themed
        .split("srcdoc=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .filter(|frame| frame.contains("&lt;svg") && !frame.contains(&class))
        .count();

    match bare {
        0 => Ok(()),
        _ => Err(format!("{bare} nested charts stay unthemed")),
    }
}

fn root_classed(reach: &Reach, _: &Signature) -> Result<(), String> {
    let needle = format!("class=\"{}\"", reach.class());

    let tag = open_tag_around(reach.themed, &needle)
        .ok_or_else(|| format!("no element carries the `{}` class", reach.class()))?;

    let name = tag[1..].split(|c: char| c.is_whitespace()).next().unwrap_or("");

    if name == "svg" {
        return Err(format!(
            "`{}` sits on the <svg> itself, the theme selectors need an ancestor",
            reach.class(),
        ));
    }

    match tag.matches(" class=").count() {
        1 => Ok(()),
        _ => Err(format!("the chart root already has a class, so `{}` is dropped", reach.class())),
    }
}

fn styled(reach: &Reach, _: &Signature) -> Result<(), String> {
    match reach.stylesheet().is_empty() {
        false => Ok(()),
        true => Err(format!("no `{}` stylesheet reaches the chart", reach.class())),
    }
}

fn shapes_selected(reach: &Reach, _: &Signature) -> Result<(), String> {
    let Census { tagged, loose } = Census::of(reach.themed);

    let selected = reach.stylesheet().contains(&format!(".{} svg {LOOSE}", reach.class()));

    match (tagged, loose) {
        (1.., 0) => Ok(()),
        _ if reach.scenic() || (tagged > 0 && selected) => Ok(()),
        _ => Err(format!("{loose} shapes drawn outside the marks stay unthemed")),
    }
}

fn marks_selected(reach: &Reach, signature: &Signature) -> Result<(), String> {
    let missed: Vec<&str> = signature
        .mark_tags
        .iter()
        .map(String::as_str)
        .filter(|mark| !reach.selects(mark))
        .collect();

    match missed.is_empty() {
        true => Ok(()),
        false => Err(format!("<{}> marks are outside the theme selectors", missed.join(">, <"))),
    }
}

fn filters_defined(reach: &Reach, _: &Signature) -> Result<(), String> {
    let dangling = reach
        .stylesheet()
        .split("url(#")
        .skip(1)
        .filter_map(|rest| rest.split(')').next())
        .find(|id| !reach.themed.contains(&format!("<filter id='{id}'")));

    match dangling {
        Some(id) => Err(format!("the stylesheet points at the missing filter `{id}`")),
        None => Ok(()),
    }
}

fn canvas_filtered(reach: &Reach, _: &Signature) -> Result<(), String> {
    let value = reach
        .stylesheet()
        .strip_prefix(CANVAS_RULE)
        .and_then(|rest| rest.split(['!', '}']).next())
        .unwrap_or("");

    match value.trim().is_empty() {
        true => Err(format!(
            "theme=\"{}\" adds no canvas filter to the 3D scene",
            reach.theme.name(),
        )),
        false => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plot::statistical::apply_chart_theme;

    const PLAIN: &str = "<title>t</title><div id=\"sp1\"><svg viewBox=\"0 0 9 9\">\
                         <rect data-idx=\"0\" width=\"4\" height=\"4\"/></svg></div>";

    fn verdict(plain: &str) -> Result<(), String> {
        let themed = apply_chart_theme(plain.to_string(), "frost");

        Reach { theme: ChartTheme::Frost, plain, themed: &themed }.verdict()
    }

    #[test]
    fn a_themed_svg_with_selected_marks_passes() {
        assert_eq!(verdict(PLAIN), Ok(()));
    }

    #[test]
    fn a_theme_that_draws_nothing_fails() {
        let reach = Reach { theme: ChartTheme::Frost, plain: PLAIN, themed: "" };

        assert!(reach.verdict().unwrap_err().contains("draws nothing"));
    }

    #[test]
    fn a_theme_that_drops_marks_fails() {
        let plain = PLAIN.replace("</svg>", "<rect data-idx=\"1\"/></svg>");
        let themed = apply_chart_theme(PLAIN.to_string(), "frost");
        let reach = Reach { theme: ChartTheme::Frost, plain: &plain, themed: &themed };

        assert!(reach.verdict().unwrap_err().contains("1 of 2 marks"));
    }

    #[test]
    fn a_nested_chart_without_the_theme_fails() {
        let plain = "<iframe srcdoc=\"&lt;svg&gt;&lt;/svg&gt;\"></iframe>";
        let themed = format!("{plain}<p></p>");
        let reach = Reach { theme: ChartTheme::Frost, plain, themed: &themed };

        assert!(reach.verdict().unwrap_err().contains("nested charts"));
    }

    #[test]
    fn an_unchanged_output_fails() {
        let reach = Reach { theme: ChartTheme::Frost, plain: PLAIN, themed: PLAIN };

        assert!(reach.verdict().unwrap_err().contains("unchanged"));
    }

    #[test]
    fn a_root_with_a_second_class_attribute_fails() {
        let plain = PLAIN.replace("id=\"sp1\"", "class=\"x\" id=\"sp1\"");

        assert!(verdict(&plain).unwrap_err().contains("dropped"));
    }

    #[test]
    fn a_chart_without_a_title_slot_gets_no_stylesheet() {
        let plain = PLAIN.replace("<title>t</title>", "");

        assert!(verdict(&plain).unwrap_err().contains("stylesheet"));
    }

    #[test]
    fn marks_outside_the_selectors_fail() {
        let stray = "<foreignObject data-idx=\"1\"></foreignObject></svg>";
        let plain = PLAIN.replace("</svg>", stray);

        assert!(verdict(&plain).unwrap_err().contains("<foreignObject>"));
    }

    #[test]
    fn line_marks_and_untagged_charts_are_reached() {
        let lines = PLAIN.replace("<rect", "<line");
        let untagged = PLAIN.replace(" data-idx=\"0\"", "");

        assert_eq!(verdict(&lines), Ok(()));
        assert_eq!(verdict(&untagged), Ok(()));
    }

    #[test]
    fn a_stylesheet_that_points_at_a_missing_filter_fails() {
        let themed = apply_chart_theme(PLAIN.to_string(), "frost").replace("<filter ", "<g ");

        let reach = Reach { theme: ChartTheme::Frost, plain: PLAIN, themed: &themed };

        assert!(reach.verdict().unwrap_err().contains("missing filter"));
    }

    #[test]
    fn a_scene_with_an_empty_canvas_filter_fails() {
        let plain = "<style>.c3w{}</style><div class=\"c3w\"><canvas></canvas></div>";
        let themed = plain.replace("</style>", ".c3w canvas{filter:!important}</style>");

        let reach = Reach { theme: ChartTheme::Frost, plain, themed: &themed };

        assert!(reach.verdict().unwrap_err().contains("no canvas filter"));
    }
}
