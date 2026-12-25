#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    Round,
    Flat,
    Stroke,
}


pub struct Mark(pub &'static str, pub Finish, pub bool);


pub struct Group(pub &'static str, pub &'static str);


pub struct Filters<'a> {
    pub round: &'a str,
    pub flat: &'a str,
    pub stroke: &'a str,
    pub extra: &'a str,
}


pub const MARKS: &[Mark] = &[
    Mark("circle", Finish::Round, true),
    Mark("ellipse", Finish::Round, true),
    Mark("path", Finish::Round, true),
    Mark("polygon", Finish::Round, true),
    Mark("polyline", Finish::Round, true),
    Mark("rect", Finish::Flat, true),
    Mark("line", Finish::Stroke, true),
    Mark("text", Finish::Stroke, false),
];

pub const TAGS: &[&str] = &["[data-idx]", "[data-series]"];

pub const GROUPS: &[Group] = &[
    Group("g[data-idx]", "g[data-idx]"),
    Group("g[data-series]", "g[data-series]"),
];

pub const WHOLE: &str = ":is(circle,ellipse,path,polygon,rect):not(.sp-bg)";

const FINISHES: [Finish; 3] = [Finish::Round, Finish::Flat, Finish::Stroke];


impl Filters<'_> {
    fn id(&self, finish: Finish) -> &str {
        match finish {
            Finish::Round => self.round,
            Finish::Flat => self.flat,
            Finish::Stroke => self.stroke,
        }
    }

    fn rule(&self, selectors: &[String], finish: Finish) -> String {
        format!(
            "{}{{filter:url(#{}) {}!important}}",
            selectors.join(","),
            self.id(finish),
            self.extra
        )
    }
}


impl Mark {
    fn selectors(&self, cls: &str) -> Vec<String> {
        let Mark(shape, _, grouped) = *self;

        let tagged = TAGS
            .iter()
            .map(|tag| format!(".{cls} svg {shape}{tag}"));

        let inside = GROUPS
            .iter()
            .filter(|_| grouped)
            .map(|Group(_, css)| format!(".{cls} svg {css} {shape}"));

        tagged.chain(inside).collect()
    }
}


fn open_tag_at(html: &str, at: usize) -> Option<&str> {
    let start = html[..at].rfind('<')?;
    let end = html[at..].find('>').map_or(html.len(), |e| at + e);

    let head = &html[start..at];
    let element = head[1..].starts_with(|c: char| c.is_ascii_alphabetic());
    let attribute = head.ends_with(char::is_whitespace);

    (element && attribute && !head.contains('>')).then(|| &html[start..end])
}


pub fn tagged(html: &str) -> bool {
    TAGS.iter()
        .map(|tag| format!("{}=\"", &tag[1..tag.len() - 1]))
        .any(|needle| {
            html.match_indices(&needle)
                .filter_map(|(at, _)| open_tag_at(html, at))
                .any(|tag| !tag.contains("data-legend"))
        })
}


pub fn css(cls: &str, html: &str, filters: &Filters) -> String {
    if !tagged(html) {
        let whole = vec![format!(".{cls} svg {WHOLE}")];

        return filters.rule(&whole, Finish::Flat);
    }

    FINISHES
        .iter()
        .map(|&finish| {
            let selectors: Vec<String> = MARKS
                .iter()
                .filter(|Mark(_, f, _)| *f == finish)
                .flat_map(|mark| mark.selectors(cls))
                .collect();

            filters.rule(&selectors, finish)
        })
        .collect()
}


pub fn is_themed_mark(key: &str) -> bool {
    let (hook, shape) = key.rsplit_once(' ').unwrap_or(("", key));

    let grouped = GROUPS.iter().any(|Group(name, _)| *name == hook);

    MARKS
        .iter()
        .any(|Mark(s, _, inside)| *s == shape && (hook.is_empty() || (grouped && *inside)))
}


#[cfg(test)]
mod tests {
    use super::*;

    const FILTERS: Filters = Filters {
        round: "r",
        flat: "f",
        stroke: "s",
        extra: "",
    };

    #[test]
    fn every_mark_shape_is_reached_directly_and_inside_tagged_groups() {
        assert!(is_themed_mark("line"));
        assert!(is_themed_mark("text"));
        assert!(is_themed_mark("g[data-idx] circle"));
        assert!(is_themed_mark("g[data-series] polyline"));
        assert!(!is_themed_mark("g[data-idx] text"));
        assert!(!is_themed_mark("foreignObject"));
    }

    #[test]
    fn lines_get_the_viewport_filter_so_flat_strokes_stay_visible() {
        let html = "<svg><line data-idx=\"0\"/></svg>";
        let css = css("sp-t-frost", html, &FILTERS);

        assert!(css.contains(".sp-t-frost svg line[data-idx],"));
        assert!(css.contains("{filter:url(#s) !important}"));
    }

    #[test]
    fn legends_and_script_selectors_do_not_count_as_tagged_marks() {
        let legend = "<svg><g data-legend=\"1\" data-series=\"0\"><rect/></g><path d=\"M0 0\"/></svg>";

        let script = "<svg><path d=\"M0 0\"/></svg><script>q('[data-idx=\"'+i+'\"]')</script>";

        assert!(!tagged(legend));
        assert!(!tagged(script));
        assert!(tagged("<svg><rect data-idx=\"3\"/></svg>"));
    }

    #[test]
    fn an_untagged_chart_themes_its_shapes_but_not_its_background() {
        let css = css("sp-t-glow", "<svg><path d=\"M0 0\"/></svg>", &FILTERS);

        assert_eq!(css, format!(".sp-t-glow svg {WHOLE}{{filter:url(#f) !important}}"));
    }
}
