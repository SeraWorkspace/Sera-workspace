use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::embedded::{self, Code, Script};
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
    pub settings: String,
    pub blocks: usize,
    #[serde(skip)]
    pub code: Code,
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

    fn text(text: &str) -> String {
        let mut digest = Digest::new();

        digest.feed(text);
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
    settings: BTreeSet<String>,
    blocks: BTreeSet<String>,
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
            settings: BTreeSet::new(),
            blocks: BTreeSet::new(),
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
                self.settings.insert(without_ids(value));
            }

            if *key == "srcdoc" {
                self.walk(&crate::html::hover::html_unescape_attr(value));
            }
        }
    }

    fn script(&mut self, body: &str) {
        let Script { code, settings, data, numbers } = Script::new(body);

        self.scene.numbers += numbers;
        self.data.insert(without_ids(&data));
        self.settings.insert(without_ids(&settings));
        self.embed("script", &code);

        for color in literal_colors().find_iter(body) {
            self.color(color.as_str());
        }
    }

    fn embed(&mut self, kind: &str, body: &str) {
        let body = without_ids(body);

        for (name, text) in embedded::parts(kind, &body) {
            self.scene
                .code
                .entry(name)
                .or_default()
                .insert(Digest::text(&text));
        }

        self.blocks.insert(body);
    }

    fn walk(&mut self, html: &str) {
        visit(html, |node| match node {
            Node::Open(name, attrs) => self.open(name, &attrs),
            Node::Text(text) => self.text(text),
            Node::Script(body) => self.script(body),
            Node::Style(body) => self.embed("style", body),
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
        self.scene.settings = Digest::of(&self.settings);
        self.scene.blocks = self.blocks.len();
        self.scene
    }
}

fn counted(label: &str, old: usize, new: usize, out: &mut Vec<String>) {
    if old != new {
        out.push(format!("{label} {old} -> {new}"));
    }
}

fn tallies(
    label: &str,
    old: &BTreeMap<String, usize>,
    new: &BTreeMap<String, usize>,
    out: &mut Vec<String>,
) {
    let keys: BTreeSet<&String> = old.keys().chain(new.keys()).collect();

    let moved: Vec<String> = keys
        .into_iter()
        .map(|k| (k, old.get(k).unwrap_or(&0), new.get(k).unwrap_or(&0)))
        .filter(|(_, a, b)| a != b)
        .map(|(k, a, b)| format!("{k} {a} -> {b}"))
        .collect();

    if !moved.is_empty() {
        out.push(format!("{label}: {}", shortened(&moved)));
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

fn reworded(old: &Scene, new: &Scene, out: &mut Vec<String>) {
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

    out.push(format!(
        "text ({} -> {}): {detail}",
        old.text_count, new.text_count
    ));
}

impl Scene {
    pub fn of(html: &str) -> Scene {
        let mut painter = Painter::new(Renderer::of(html));

        painter.walk(html);
        painter.finish()
    }

    pub fn changes(&self, new: &Scene) -> Vec<String> {
        let mut out = Vec::new();

        if self.renderer != new.renderer {
            out.push(format!("renderer {} -> {}", self.renderer, new.renderer));
        }

        counted("marks", self.marks, new.marks, &mut out);
        tallies("elements", &self.tags, &new.tags, &mut out);
        reworded(self, new, &mut out);

        if self.color_hash != new.color_hash {
            let before = out.len();

            tallies("colours", &self.colors, &new.colors, &mut out);

            if out.len() == before {
                out.push("colours outside the most used ones".to_string());
            }
        }

        if self.bounds != new.bounds {
            out.push(format!("bounds {:?} -> {:?}", self.bounds, new.bounds));
        } else if self.geometry != new.geometry {
            out.push("shapes moved inside the same bounds".to_string());
        }

        counted("embedded numbers", self.numbers, new.numbers, &mut out);

        if self.numbers == new.numbers && self.data != new.data {
            out.push("embedded data values changed".to_string());
        }

        if self.settings != new.settings {
            out.push("chart settings changed".to_string());
        }

        counted("scripts and styles", self.blocks, new.blocks, &mut out);
        out
    }

    pub fn differences(&self, new: &Scene) -> Vec<String> {
        let mut out = self.changes(new);

        let names: BTreeSet<&String> = self.code.keys().chain(new.code.keys()).collect();

        let moved: Vec<String> = names
            .into_iter()
            .filter(|name| self.code.get(*name) != new.code.get(*name))
            .cloned()
            .collect();

        if !moved.is_empty() {
            out.push(format!("code: {}", shortened(&moved)));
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

    fn diff(new: &str) -> Vec<String> {
        Scene::of(CHART).changes(&Scene::of(new))
    }

    fn drawn(text: &str) -> Vec<String> {
        vec![text.to_string()]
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
        assert_eq!(diff(&other), drawn("scripts and styles 2 -> 3"));
    }

    #[test]
    fn the_order_of_two_scripts_is_not_a_change() {
        let page = |a: &str, b: &str| format!("{CHART}<script>{a}</script><script>{b}</script>");

        let old = Scene::of(&page("one()", "two()"));

        assert!(old.changes(&Scene::of(&page("two()", "one()"))).is_empty());
        assert_eq!(
            old.differences(&Scene::of(&page("two()", "six()"))),
            drawn("code: script `one`, script `six`")
        );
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

        assert!(changes.contains(&"marks 1 -> 0".to_string()));
        assert!(changes.contains(&"elements: g 0 -> 1, rect 1 -> 0".to_string()));
    }

    #[test]
    fn embedded_data_is_a_change_and_the_shared_code_is_left_out() {
        assert_eq!(diff(&CHART.replace("[1,2,3]", "[1,2,4]")), drawn("embedded data values changed"));
        assert!(diff(&CHART.replace("draw(d)", "paint(d)")).is_empty());
    }

    #[test]
    fn two_calls_with_different_code_name_the_code_that_moved() {
        let old = Scene::of(CHART);
        let new = Scene::of(&CHART.replace("draw(d)", "paint(d)"));

        assert_eq!(old.differences(&new), drawn("code: script `var d DATA draw d`, script `var d DATA paint d`"));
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
