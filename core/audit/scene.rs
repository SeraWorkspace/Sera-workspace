use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::markup::{visit, Node};
use super::signature::{attr, Renderer};

const KEPT_TEXTS: usize = 80;
const KEPT_COLORS: usize = 32;
const PLUMBING: [&str; 4] = ["script", "style", "meta", "link"];
const PAINTS: [&str; 5] = ["fill", "stroke", "stop-color", "flood-color", "color"];
const GEOMETRY: [&str; 16] = [
    "d", "points", "x", "y", "x1", "y1", "x2", "y2", "cx", "cy", "r", "rx", "ry", "width",
    "height", "transform",
];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub renderer: String,
    pub tags: BTreeMap<String, usize>,
    pub marks: usize,
    pub texts: Vec<String>,
    pub text_count: usize,
    pub text_hash: String,
    pub colors: BTreeMap<String, usize>,
    pub color_hash: String,
    pub bounds: [i64; 4],
    pub geometry: String,
    pub numbers: usize,
    pub data: String,
    pub css: String,
    pub code: String,
}

#[derive(Clone, Copy)]
struct Digest(u64);

impl Digest {
    fn new() -> Self {
        Digest(0xcbf2_9ce4_8422_2325)
    }

    fn feed(&mut self, text: &str) {
        for byte in text.bytes().chain([0]) {
            self.0 = (self.0 ^ byte as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }

    fn of(blocks: &BTreeSet<String>) -> String {
        let mut digest = Digest::new();

        blocks.iter().for_each(|block| digest.feed(block));
        digest.hex()
    }

    fn hex(self) -> String {
        format!("{:016x}", self.0)
    }
}

struct Bounds(f64, f64, f64, f64);

impl Bounds {
    fn new() -> Self {
        Bounds(f64::MAX, f64::MAX, f64::MIN, f64::MIN)
    }

    fn point(&mut self, x: f64, y: f64) {
        self.0 = self.0.min(x);
        self.1 = self.1.min(y);
        self.2 = self.2.max(x);
        self.3 = self.3.max(y);
    }

    fn pairs(&mut self, text: &str) {
        let numbers = numbers(text);

        for pair in numbers.chunks_exact(2) {
            self.point(pair[0], pair[1]);
        }
    }

    fn rounded(&self) -> [i64; 4] {
        match self.0 > self.2 {
            true => [0; 4],
            false => [self.0, self.1, self.2, self.3].map(|v| v.round() as i64),
        }
    }
}

fn pattern(cell: &'static OnceLock<regex::Regex>, source: &str) -> &'static regex::Regex {
    cell.get_or_init(|| regex::Regex::new(source).expect("audit pattern"))
}

pub fn without_ids(html: &str) -> String {
    static IDS: OnceLock<regex::Regex> = OnceLock::new();

    pattern(&IDS, r"(c3d|c3w|\bsp[a-z_-]*|\bg|\bclip|\bgrad)\d+")
        .replace_all(html, "${1}#")
        .into_owned()
}

fn numbers(text: &str) -> Vec<f64> {
    static NUMBER: OnceLock<regex::Regex> = OnceLock::new();

    pattern(&NUMBER, r"-?\d*\.?\d+(?:e-?\d+)?")
        .find_iter(text)
        .filter_map(|m| m.as_str().parse().ok())
        .collect()
}

fn arrays() -> &'static regex::Regex {
    static ARRAYS: OnceLock<regex::Regex> = OnceLock::new();

    pattern(&ARRAYS, r"\[\s*-?[\d.][\d.eE+\-\s,]*\]")
}

fn literal_colors() -> &'static regex::Regex {
    static COLORS: OnceLock<regex::Regex> = OnceLock::new();

    pattern(&COLORS, r"#[0-9a-fA-F]{6}\b")
}

struct Painter {
    scene: Scene,
    bounds: Bounds,
    texts: Digest,
    geometry: Digest,
    data: BTreeSet<String>,
    css: BTreeSet<String>,
    code: BTreeSet<String>,
}

impl Painter {
    fn new(renderer: Renderer) -> Self {
        Painter {
            scene: Scene {
                renderer: renderer.key().to_string(),
                ..Scene::default()
            },
            bounds: Bounds::new(),
            texts: Digest::new(),
            geometry: Digest::new(),
            data: BTreeSet::new(),
            css: BTreeSet::new(),
            code: BTreeSet::new(),
        }
    }

    fn color(&mut self, value: &str) {
        let color = without_ids(value.trim()).to_ascii_lowercase();

        *self.scene.colors.entry(color).or_default() += 1;
    }

    fn text(&mut self, text: &str) {
        self.texts.feed(text);
        self.scene.text_count += 1;

        if self.scene.texts.len() < KEPT_TEXTS {
            self.scene.texts.push(text.chars().take(60).collect());
        }
    }

    fn extent(&mut self, name: &str, attrs: &[(&str, &str)]) {
        let number = |key: &str| {
            attr(attrs, key).and_then(|v| v.trim_end_matches("px").parse::<f64>().ok())
        };

        match name {
            "rect" | "image" => {
                if let (Some(x), Some(y)) = (number("x"), number("y")) {
                    self.bounds.point(x, y);
                    self.bounds.point(
                        x + number("width").unwrap_or(0.0),
                        y + number("height").unwrap_or(0.0),
                    );
                }
            }
            "circle" | "ellipse" => {
                if let (Some(x), Some(y)) = (number("cx"), number("cy")) {
                    let r = number("r").or(number("rx")).unwrap_or(0.0);

                    self.bounds.point(x - r, y - r);
                    self.bounds.point(x + r, y + r);
                }
            }
            "polygon" | "polyline" => self.bounds.pairs(attr(attrs, "points").unwrap_or("")),
            _ => {}
        }
    }

    fn open(&mut self, name: &str, attrs: &[(&str, &str)]) {
        if !PLUMBING.contains(&name) {
            *self.scene.tags.entry(name.to_string()).or_default() += 1;
        }

        if attr(attrs, "data-idx").is_some() || attr(attrs, "data-series").is_some() {
            self.scene.marks += 1;
        }

        self.extent(name, attrs);

        for (key, value) in attrs {
            if PAINTS.contains(key) {
                self.color(value);
            }

            if GEOMETRY.contains(key) {
                self.geometry.feed(value);
            }

            if *key == "style" {
                self.css.insert(without_ids(value));
            }

            if *key == "srcdoc" {
                self.walk(&crate::html::hover::html_unescape_attr(value));
            }
        }
    }

    fn script(&mut self, body: &str) {
        let mut data = String::new();

        for array in arrays().find_iter(body) {
            self.scene.numbers += array.as_str().matches(',').count() + 1;
            data.push_str(array.as_str());
        }

        self.data.insert(data);

        for color in literal_colors().find_iter(body) {
            self.color(color.as_str());
        }

        self.code.insert(without_ids(&arrays().replace_all(body, "[]")));
    }

    fn walk(&mut self, html: &str) {
        visit(html, |node| match node {
            Node::Open(name, attrs) => self.open(name, &attrs),
            Node::Text(text) => self.text(text),
            Node::Script(body) => self.script(body),
            Node::Style(body) => {
                self.css.insert(without_ids(body));
            }
        });
    }

    fn finish(mut self) -> Scene {
        let mut colors = Digest::new();

        for (color, count) in &self.scene.colors {
            colors.feed(&format!("{color}{count}"));
        }

        let mut ranked: Vec<(String, usize)> = std::mem::take(&mut self.scene.colors)
            .into_iter()
            .collect();

        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        self.scene.colors = ranked.into_iter().take(KEPT_COLORS).collect();
        self.scene.color_hash = colors.hex();
        self.scene.text_hash = self.texts.hex();
        self.scene.bounds = self.bounds.rounded();
        self.scene.geometry = self.geometry.hex();
        self.scene.data = Digest::of(&self.data);
        self.scene.css = Digest::of(&self.css);
        self.scene.code = Digest::of(&self.code);
        self.scene
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Drawn(String),
    Code(String),
}

fn counted(label: &str, old: usize, new: usize, out: &mut Vec<Change>) {
    if old != new {
        out.push(Change::Drawn(format!("{label} {old} -> {new}")));
    }
}

fn tallies(
    label: &str,
    old: &BTreeMap<String, usize>,
    new: &BTreeMap<String, usize>,
    out: &mut Vec<Change>,
) {
    let keys: BTreeSet<&String> = old.keys().chain(new.keys()).collect();

    let moved: Vec<String> = keys
        .into_iter()
        .map(|k| (k, old.get(k).unwrap_or(&0), new.get(k).unwrap_or(&0)))
        .filter(|(_, a, b)| a != b)
        .map(|(k, a, b)| format!("{k} {a} -> {b}"))
        .collect();

    if !moved.is_empty() {
        out.push(Change::Drawn(format!("{label}: {}", shortened(&moved))));
    }
}

fn shortened(items: &[String]) -> String {
    const SHOWN: usize = 6;

    match items.len() > SHOWN {
        true => format!("{} (+{} more)", items[..SHOWN].join(", "), items.len() - SHOWN),
        false => items.join(", "),
    }
}

fn only_in(a: &[String], b: &[String]) -> Vec<String> {
    let mut left = b.to_vec();

    a.iter()
        .filter(|text| match left.iter().position(|t| t == *text) {
            Some(at) => {
                left.swap_remove(at);
                false
            }
            None => true,
        })
        .map(|text| format!("`{text}`"))
        .collect()
}

fn reworded(old: &Scene, new: &Scene, out: &mut Vec<Change>) {
    if old.text_hash == new.text_hash {
        return;
    }

    let gone = only_in(&old.texts, &new.texts);
    let added = only_in(&new.texts, &old.texts);

    let parts: Vec<String> = [("removed", gone), ("added", added)]
        .into_iter()
        .filter(|(_, items)| !items.is_empty())
        .map(|(label, items)| format!("{label} {}", shortened(&items)))
        .collect();

    let detail = match parts.is_empty() {
        true => format!("order or text past the first {KEPT_TEXTS}"),
        false => parts.join("; "),
    };

    out.push(Change::Drawn(format!(
        "text ({} -> {}): {detail}",
        old.text_count, new.text_count
    )));
}

impl Scene {
    pub fn of(html: &str) -> Scene {
        let mut painter = Painter::new(Renderer::of(html));

        painter.walk(html);
        painter.finish()
    }

    pub fn changes(&self, new: &Scene) -> Vec<Change> {
        let mut out = Vec::new();

        if self.renderer != new.renderer {
            out.push(Change::Drawn(format!("renderer {} -> {}", self.renderer, new.renderer)));
        }

        counted("marks", self.marks, new.marks, &mut out);
        tallies("elements", &self.tags, &new.tags, &mut out);
        reworded(self, new, &mut out);

        if self.color_hash != new.color_hash {
            let before = out.len();

            tallies("colours", &self.colors, &new.colors, &mut out);

            if out.len() == before {
                out.push(Change::Drawn("colours outside the most used ones".to_string()));
            }
        }

        if self.bounds != new.bounds {
            out.push(Change::Drawn(format!("bounds {:?} -> {:?}", self.bounds, new.bounds)));
        } else if self.geometry != new.geometry {
            out.push(Change::Drawn("shapes moved inside the same bounds".to_string()));
        }

        counted("embedded numbers", self.numbers, new.numbers, &mut out);

        if self.numbers == new.numbers && self.data != new.data {
            out.push(Change::Drawn("embedded data values changed".to_string()));
        }

        if self.css != new.css {
            out.push(Change::Code("stylesheet changed".to_string()));
        }

        if self.code != new.code {
            out.push(Change::Code("script changed".to_string()));
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHART: &str = concat!(
        "<style>.a{color:red}</style><svg id=\"spp12\" width=\"90\" height=\"50\">",
        "<rect data-idx=\"0\" x=\"1\" y=\"2\" width=\"10\" height=\"20\" fill=\"#ff0000\"/>",
        "<text>Paris</text></svg><script>var d=[1,2,3];draw(d)</script>",
    );

    fn diff(new: &str) -> Vec<Change> {
        Scene::of(CHART).changes(&Scene::of(new))
    }

    fn drawn(text: &str) -> Vec<Change> {
        vec![Change::Drawn(text.to_string())]
    }

    #[test]
    fn a_new_counter_id_is_not_a_change() {
        assert!(diff(&CHART.replace("spp12", "spp7")).is_empty());
    }

    #[test]
    fn a_new_counter_id_inside_a_script_name_is_not_a_change() {
        let hooked = CHART.replace("draw(d)", "window['__sp3dCfg_c3d12']=draw");

        let old = Scene::of(&hooked);
        let new = Scene::of(&hooked.replace("c3d12", "c3d9"));

        assert!(old.changes(&new).is_empty());
    }

    #[test]
    fn the_same_stylesheet_twice_is_not_a_change_but_a_new_one_is() {
        let twice = CHART.replace("<svg", "<style>.a{color:red}</style><svg");
        let other = CHART.replace("<svg", "<style>.b{color:red}</style><svg");

        assert!(diff(&twice).is_empty());
        assert_eq!(diff(&other), vec![Change::Code("stylesheet changed".to_string())]);
    }

    #[test]
    fn the_order_of_two_scripts_is_not_a_change() {
        let page = |a: &str, b: &str| format!("{CHART}<script>{a}</script><script>{b}</script>");

        let old = Scene::of(&page("one()", "two()"));

        assert!(old.changes(&Scene::of(&page("two()", "one()"))).is_empty());
        assert!(!old.changes(&Scene::of(&page("two()", "six()"))).is_empty());
    }

    #[test]
    fn a_recoloured_mark_names_both_colours() {
        assert_eq!(
            diff(&CHART.replace("#ff0000", "#00ff00")),
            drawn("colours: #00ff00 0 -> 1, #ff0000 1 -> 0")
        );
    }

    #[test]
    fn a_reworded_label_names_the_old_and_the_new_text() {
        assert_eq!(
            diff(&CHART.replace("Paris", "Rome")),
            drawn("text (1 -> 1): removed `Paris`; added `Rome`")
        );
    }

    #[test]
    fn a_resized_mark_reports_its_bounds() {
        assert_eq!(
            diff(&CHART.replace("height=\"20\"", "height=\"30\"")),
            drawn("bounds [1, 2, 11, 22] -> [1, 2, 11, 32]")
        );
    }

    #[test]
    fn a_missing_mark_changes_the_mark_and_element_counts() {
        let changes = diff(&CHART.replace("<rect data-idx=\"0\"", "<g data-x=\"0\""));

        assert!(changes.contains(&Change::Drawn("marks 1 -> 0".to_string())));
        assert!(changes.contains(&Change::Drawn("elements: g 0 -> 1, rect 1 -> 0".to_string())));
    }

    #[test]
    fn embedded_data_is_a_drawn_change_and_library_code_is_not() {
        assert_eq!(diff(&CHART.replace("[1,2,3]", "[1,2,4]")), drawn("embedded data values changed"));
        assert_eq!(
            diff(&CHART.replace("draw(d)", "paint(d)")),
            vec![Change::Code("script changed".to_string())]
        );
    }

    #[test]
    fn a_change_inside_a_nested_page_is_seen() {
        let frame = |html: &str| {
            format!("<iframe srcdoc=\"{}\"></iframe>", crate::html::hover::html_escape_attr(html))
        };

        let old = Scene::of(&frame(CHART));
        let new = Scene::of(&frame(&CHART.replace("Paris", "Rome")));

        assert_eq!(old.marks, 1);
        assert_eq!(old.changes(&new).len(), 1);
    }
}
