#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    Round,
    Flat,
    Stroke,
}


pub struct Mark(pub &'static str, pub Finish, pub bool);


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Census {
    pub tagged: usize,
    pub loose: usize,
}


pub struct Scene<'a> {
    pub filter: &'a str,
    pub shadow: &'a str,
}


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

pub const GROUPS: &[&str] = &["g[data-idx]", "g[data-series]"];

pub const LOOSE: &str = ":is(circle,ellipse,path,polygon,polyline,rect):not(.sp-bg)";

pub const ROOT: &str = ":is(svg,canvas):not(svg *)";

const OPEN: &str = "[fill=\"none\"]";

const UNSEEN: &str = "[fill=\"transparent\"]:not([stroke])";

const OPEN_SHAPES: &[&str] = &["path", "polyline"];

const LOOSE_BUDGET: usize = 60;

const MARK_BUDGET: usize = 400;

const HIDDEN: &[&str] = &["defs", "clipPath", "mask", "pattern", "marker", "symbol"];

const OPAQUE: &[&str] = &["script", "style"];

const FINISHES: [Finish; 3] = [Finish::Round, Finish::Flat, Finish::Stroke];


impl Filters<'_> {
    fn value(&self, finish: Finish) -> String {
        match finish {
            Finish::Round => format!("url(#{}) {}", self.round, self.extra),
            Finish::Flat => format!("url(#{}) {}", self.flat, self.extra),
            Finish::Stroke => self.stroke.to_string(),
        }
    }

    fn rule(&self, selectors: &[String], finish: Finish) -> String {
        format!("{}{{filter:{}!important}}", selectors.join(","), self.value(finish))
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
            .map(|group| format!(".{cls} svg {group} {shape}"));

        tagged.chain(inside).collect()
    }

    fn open_selectors(&self, cls: &str) -> Vec<String> {
        let Mark(shape, _, _) = *self;

        match OPEN_SHAPES.contains(&shape) {
            true => self
                .selectors(cls)
                .into_iter()
                .map(|selector| format!("{selector}{OPEN}"))
                .collect(),
            false => Vec::new(),
        }
    }
}


#[derive(Clone, Copy, PartialEq, Eq)]
enum Zone {
    Plain,
    Tagged,
    Skipped,
}


impl Zone {
    fn inside(self, name: &str, tag: &str) -> Zone {
        let skipped = HIDDEN.contains(&name) || tag.contains("data-legend");

        match (self, skipped, is_tagged(tag)) {
            (Zone::Skipped, _, _) | (_, true, _) => Zone::Skipped,
            (Zone::Tagged, _, _) | (_, _, true) => Zone::Tagged,
            _ => Zone::Plain,
        }
    }
}


fn is_tagged(tag: &str) -> bool {
    TAGS.iter()
        .map(|hook| &hook[1..hook.len() - 1])
        .any(|name| tag.contains(&format!(" {name}=")))
}


fn is_shape(name: &str) -> bool {
    MARKS.iter().any(|Mark(shape, _, _)| *shape == name)
}


fn is_loose(name: &str, tag: &str) -> bool {
    let chrome = ["line", "text"].contains(&name);
    let unseen = ["sp-bg", "\"transparent\""].iter().any(|hint| tag.contains(hint));

    is_shape(name) && !chrome && !unseen
}


fn tag_name(tag: &str) -> &str {
    let end = tag
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(tag.len());

    &tag[..end]
}


impl Census {
    pub fn of(html: &str) -> Census {
        let mut census = Census::default();
        let mut zones: Vec<(&str, Zone)> = Vec::new();
        let mut rest = html;

        while let Some(at) = rest.find('<') {
            rest = &rest[at + 1..];

            if let Some(closing) = rest.strip_prefix('/') {
                let name = tag_name(closing);

                if zones.last().is_some_and(|(open, _)| *open == name) {
                    zones.pop();
                }

                continue;
            }

            let tag = &rest[..rest.find('>').unwrap_or(rest.len())];
            let name = tag_name(tag);

            if OPAQUE.contains(&name) {
                rest = rest
                    .find(&format!("</{name}"))
                    .map_or("", |end| &rest[end..]);

                continue;
            }

            let zone = zones
                .last()
                .map_or(Zone::Plain, |(_, zone)| *zone)
                .inside(name, tag);

            census.count(name, tag, zone);

            let nests = name == "g" || HIDDEN.contains(&name);

            if nests && !tag.ends_with('/') {
                zones.push((name, zone));
            }
        }

        census
    }

    fn count(&mut self, name: &str, tag: &str, zone: Zone) {
        match zone {
            Zone::Tagged if is_shape(name) => self.tagged += 1,
            Zone::Plain if is_loose(name, tag) => self.loose += 1,
            _ => {}
        }
    }

    pub fn needs_scene(self) -> bool {
        self.tagged == 0 || self.loose > LOOSE_BUDGET || self.tagged > MARK_BUDGET
    }
}


impl Scene<'_> {
    fn css(&self, cls: &str) -> String {
        format!(
            ".{cls} {ROOT}{{filter:{}!important;box-shadow:{}!important}}",
            self.filter,
            self.shadow
        )
    }
}


pub fn css(cls: &str, census: Census, filters: &Filters, scene: &Scene) -> String {
    if census.needs_scene() {
        return scene.css(cls);
    }

    let loose = vec![format!(".{cls} svg {LOOSE}")];

    let loose_open: Vec<String> = OPEN_SHAPES
        .iter()
        .map(|shape| format!(".{cls} svg {shape}{OPEN}"))
        .collect();

    let open: Vec<String> = MARKS
        .iter()
        .flat_map(|mark| mark.open_selectors(cls))
        .collect();

    let marks = FINISHES.iter().map(|&finish| {
        let selectors: Vec<String> = MARKS
            .iter()
            .filter(|Mark(_, f, _)| *f == finish)
            .flat_map(|mark| mark.selectors(cls))
            .collect();

        filters.rule(&selectors, finish)
    });

    [
        filters.rule(&loose, Finish::Flat),
        filters.rule(&loose_open, Finish::Stroke),
    ]
    .into_iter()
    .chain(marks)
    .chain([
        filters.rule(&open, Finish::Stroke),
        format!(".{cls} svg {UNSEEN}{{filter:none!important}}"),
    ])
    .collect()
}


#[cfg(test)]
mod tests {
    use super::*;

    const FILTERS: Filters = Filters {
        round: "r",
        flat: "f",
        stroke: "blur(1px)",
        extra: "",
    };

    const SCENE: Scene = Scene {
        filter: "saturate(2)",
        shadow: "0 0 9px red",
    };

    fn sheet(html: &str) -> String {
        css("sp-t-frost", Census::of(html), &FILTERS, &SCENE)
    }

    #[test]
    fn every_mark_shape_is_reached_directly_and_inside_tagged_groups() {
        let css = sheet("<svg><rect data-idx=\"0\"/></svg>");

        let reached = [
            "text[data-idx]",
            "polyline[data-series]",
            "g[data-idx] circle",
            "g[data-series] polyline",
        ];

        for selector in reached {
            assert!(css.contains(&format!(".sp-t-frost svg {selector}")), "{selector}");
        }

        assert!(!css.contains("g[data-idx] text"));
    }

    #[test]
    fn lines_and_open_paths_get_the_stroke_filter_so_flat_strokes_stay_visible() {
        let css = sheet("<svg><line data-idx=\"0\"/></svg>");

        assert!(css.contains(".sp-t-frost svg line[data-idx],"));
        assert!(css.contains(".sp-t-frost svg polyline[data-idx][fill=\"none\"],"));
        assert!(css.contains("{filter:blur(1px)!important}"));
    }

    #[test]
    fn invisible_hit_areas_stay_free_for_the_hover_shade() {
        let css = sheet("<svg><rect data-idx=\"0\" fill=\"transparent\"/></svg>");

        let rule = ".sp-t-frost svg [fill=\"transparent\"]:not([stroke]){filter:none!important}";

        assert!(css.ends_with(rule));
    }

    #[test]
    fn the_census_splits_tagged_marks_from_loose_shapes() {
        let html = "<svg><defs><clipPath id=\"c\"><rect/></clipPath></defs>\
                    <rect class=\"sp-bg\"/><line x2=\"9\"/><path d=\"M0 0\"/>\
                    <g data-idx=\"0\"><circle/><g><rect/></g></g><rect data-series=\"1\"/>\
                    <g data-legend=\"1\" data-series=\"0\"><rect/></g></svg>\
                    <script>q('<rect data-idx=\"0\"/>')</script>";

        assert_eq!(Census::of(html), Census { tagged: 3, loose: 1 });
    }

    #[test]
    fn a_chart_without_tagged_marks_is_themed_as_a_scene() {
        let css = sheet("<svg><path d=\"M0 0\"/><text>a</text></svg>");

        let expected = format!(
            ".sp-t-frost {ROOT}{{filter:saturate(2)!important;\
             box-shadow:0 0 9px red!important}}"
        );

        assert_eq!(css, expected);
    }

    #[test]
    fn a_dense_field_of_shapes_is_themed_as_a_scene() {
        let cells = "<rect/>".repeat(LOOSE_BUDGET + 1);
        let html = format!("<svg>{cells}<circle data-idx=\"0\"/></svg>");

        assert!(sheet(&html).contains(ROOT));
        let marks = "<rect data-idx=\"0\"/>".repeat(MARK_BUDGET + 1);

        assert!(sheet(&format!("<svg>{marks}</svg>")).contains(ROOT));
        assert!(!sheet("<svg><rect/><circle data-idx=\"0\"/></svg>").contains(ROOT));
    }
}
