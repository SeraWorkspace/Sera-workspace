use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::doc_registry::{self, FnDoc, ParamDoc};
use crate::bindings::{alias_registry, fn_registry, method_registry};

pub(crate) struct Base(pub &'static str, pub &'static str, pub Group);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Group {
    Flat,
    Scene,
    Map,
    Page,
}

impl Group {
    pub(crate) const ALL: [Group; 4] = [Group::Flat, Group::Scene, Group::Map, Group::Page];

    pub(crate) fn title(self) -> &'static str {
        match self {
            Group::Flat => "2D",
            Group::Scene => "3D",
            Group::Map => "Maps",
            Group::Page => "Pages",
        }
    }
}

pub(crate) const BASES: [Base; 12] = [
    Base("bar", "basic", Group::Flat),
    Base("line", "basic", Group::Flat),
    Base("scatter", "basic", Group::Flat),
    Base("pie", "basic", Group::Flat),
    Base("heatmap", "basic", Group::Flat),
    Base("boxplot", "basic", Group::Flat),
    Base("scatter_3d", "basic", Group::Scene),
    Base("bar_3d", "basic", Group::Scene),
    Base("choropleth", "sequential", Group::Map),
    Base("globe", "basic", Group::Map),
    Base("joint", "basic", Group::Page),
    Base("facet", "basic", Group::Page),
];

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) struct Marks(pub u8);

impl Marks {
    pub(crate) const CSS: u8 = 1;
    pub(crate) const SCRIPT: u8 = 2;
    pub(crate) const SCENE: u8 = 4;
    pub(crate) const MARKUP: u8 = 8;
    pub(crate) const SURGERY: u8 = 16;

    const LABELS: [(u8, &'static str); 5] = [
        (Marks::CSS, "css"),
        (Marks::SCRIPT, "js"),
        (Marks::SCENE, "3d-cfg"),
        (Marks::MARKUP, "markup"),
        (Marks::SURGERY, "surgery"),
    ];

    pub(crate) fn has(self, flag: u8) -> bool {
        self.0 & flag != 0
    }

    pub(crate) fn label(self) -> String {
        let parts: Vec<&str> = Marks::LABELS
            .iter()
            .filter(|(flag, _)| self.has(*flag))
            .map(|(_, name)| *name)
            .collect();

        match parts.is_empty() {
            true => "-".to_string(),
            false => parts.join("+"),
        }
    }

    pub(crate) fn parse(label: &str) -> Marks {
        let bits = Marks::LABELS
            .iter()
            .filter(|(_, name)| label.split('+').any(|part| part == *name))
            .fold(0, |acc, (flag, _)| acc | flag);

        Marks(bits)
    }

    pub(crate) fn mechanism(self) -> Mechanism {
        match self {
            m if m.has(Marks::SURGERY) => Mechanism::Surgery,
            m if m.0 == 0 => Mechanism::Noop,
            _ => Mechanism::Injected,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum Mechanism {
    Model,
    Injected,
    Surgery,
    Noop,
}

impl Mechanism {
    pub(crate) const ALL: [Mechanism; 4] = [
        Mechanism::Model,
        Mechanism::Injected,
        Mechanism::Surgery,
        Mechanism::Noop,
    ];

    pub(crate) fn title(self) -> &'static str {
        match self {
            Mechanism::Model => "structured model or kwargs",
            Mechanism::Injected => "injected JS/CSS",
            Mechanism::Surgery => "string search/replace on the output",
            Mechanism::Noop => "no visible effect on the sample charts",
        }
    }
}

pub(crate) fn split_injection<'a>(base: &str, out: &'a str) -> Option<(&'a str, &'a str)> {
    let head = base.find("</head>")?;
    let body = base.find("</body>")?;

    if head > body || !out.starts_with(&base[..head]) || !out.ends_with(&base[body..]) {
        return None;
    }

    let tail = out.len().checked_sub(base.len() - body)?;
    let middle = out.get(head..tail)?;
    let kept = &base[head..body];
    let at = middle.find(kept)?;

    Some((&middle[..at], &middle[at + kept.len()..]))
}

fn strip_blocks(fragment: &str, open: &str, close: &str) -> String {
    let mut rest = fragment;
    let mut out = String::new();

    while let Some(start) = rest.find(open) {
        out.push_str(&rest[..start]);

        let Some(end) = rest[start..].find(close) else {
            return out;
        };

        rest = &rest[start + end + close.len()..];
    }

    out.push_str(rest);
    out
}

fn marks_of(fragment: &str) -> Marks {
    let without_styles = strip_blocks(fragment, "<style", "</style>");
    let leftover = strip_blocks(&without_styles, "<script", "</script>");

    let flags = [
        (fragment.contains("<style"), Marks::CSS),
        (fragment.contains("<script"), Marks::SCRIPT),
        (fragment.contains("__sp3dCfg_"), Marks::SCENE),
        (!leftover.trim().is_empty(), Marks::MARKUP),
    ];

    Marks(flags.iter().filter(|(on, _)| *on).fold(0, |acc, (_, flag)| acc | flag))
}

fn srcdoc_bounds(html: &str) -> Vec<(usize, usize)> {
    let needle = "srcdoc=\"";
    let mut bounds = Vec::new();
    let mut from = 0;

    while let Some(rel) = html[from..].find(needle) {
        let start = from + rel + needle.len();

        let Some(len) = html[start..].find('"') else {
            break;
        };

        bounds.push((start, start + len));
        from = start + len;
    }

    bounds
}

pub(crate) fn split_srcdocs(html: &str) -> (String, Vec<String>) {
    let mut outer = String::with_capacity(html.len());
    let mut inner = Vec::new();
    let mut cursor = 0;

    for (start, end) in srcdoc_bounds(html) {
        outer.push_str(&html[cursor..start]);
        inner.push(crate::html::hover::html_unescape_attr(&html[start..end]));
        cursor = end;
    }

    outer.push_str(&html[cursor..]);
    (outer, inner)
}

fn classify_document(base: &str, out: &str) -> Marks {
    if base == out {
        return Marks::default();
    }

    match split_injection(base, out) {
        Some((head, body)) => Marks(marks_of(head).0 | marks_of(body).0),
        None => Marks(Marks::SURGERY),
    }
}

pub(crate) fn classify(base: &str, out: &str) -> Marks {
    let (base_outer, base_inner) = split_srcdocs(base);
    let (out_outer, out_inner) = split_srcdocs(out);

    if base_inner.is_empty() || base_inner.len() != out_inner.len() {
        return classify_document(base, out);
    }

    let nested = base_inner
        .iter()
        .zip(&out_inner)
        .fold(0, |acc, (b, o)| acc | classify(b, o).0);

    Marks(nested | classify_document(&base_outer, &out_outer).0)
}

const TEXT_ARGS: [(&str, &str); 12] = [
    ("position", "top"),
    ("mode", "show"),
    ("order", "desc"),
    ("method", "lttb"),
    ("pattern", "dots"),
    ("colorscale", "viridis"),
    ("name", "Georgia"),
    ("css", ".sp-census{opacity:1}"),
    ("js", "window.__spCensus=1;"),
    ("slots_json", "[]"),
    ("radius", "6"),
    ("kind", "circle"),
];

const INT_ARGS: [(&str, i64); 14] = [
    ("px", 14),
    ("index", 1),
    ("top_n", 2),
    ("window", 2),
    ("periods", 2),
    ("decimals", 1),
    ("deg", 90),
    ("degrees", 30),
    ("duration", 300),
    ("blur", 12),
    ("min_size", 9),
    ("idx2", 2),
    ("n", 50),
    ("sides", 6),
];

const FLOAT_ARGS: [(&str, f64); 12] = [
    ("opacity", 0.3),
    ("factor", 1.25),
    ("ratio", 0.3),
    ("eps", 1.5),
    ("threshold", 5.0),
    ("value", 5.0),
    ("low", 2.0),
    ("high", 6.0),
    ("low_pct", 10.0),
    ("high_pct", 90.0),
    ("margin", 1.0),
    ("width", 2.0),
];

fn lookup<T: Copy>(table: &[(&str, T)], name: &str) -> Option<T> {
    table.iter().find(|(key, _)| *key == name).map(|(_, value)| *value)
}

fn sample(param: &ParamDoc) -> Option<Value> {
    let ty = param.ty.trim_end_matches(" | None");
    let name = param.name;

    let value = match ty {
        "str" if name.contains("color") => json!("#ef4444"),
        "str" => json!(lookup(&TEXT_ARGS, name).unwrap_or("Sample")),
        "int" => json!(lookup(&INT_ARGS, name).unwrap_or(2)),
        "float" => json!(lookup(&FLOAT_ARGS, name).unwrap_or(0.5)),
        "bool" => json!(true),
        "list[int]" if name == "colors" => json!([0xef4444, 0x22c55e]),
        "list[int]" => json!([0, 2]),
        "list[str]" => json!(["A", "B"]),
        "list[float]" => json!([1.5, 0.5]),
        "list[list[float]]" => json!([[0.0, 1.0], [1.0, 0.0]]),
        _ => return None,
    };

    Some(value)
}

pub(crate) fn sample_args(doc: &FnDoc) -> Option<String> {
    let mut args = serde_json::Map::new();

    for param in doc.params {
        args.insert(param.name.to_string(), sample(param)?);
    }

    Some(Value::Object(args).to_string())
}

pub(crate) fn methods() -> Vec<&'static FnDoc> {
    doc_registry::all_docs()
        .into_iter()
        .filter(|doc| doc.category == "chart_method")
        .filter(|doc| method_registry::iter_entries().any(|entry| entry.name == doc.name))
        .collect()
}

pub(crate) fn build_base(base: &Base) -> Option<String> {
    let Base(family, variant, _) = base;
    let kwargs = crate::demo_kwargs(family, variant)?;
    let target = alias_registry::resolve_call_target(family);
    let entry = fn_registry::find(&target)?;
    let json = crate::plot::chart_demo_registry::kwargs_to_json(kwargs);

    Some(fn_registry::invoke(entry, &json))
}

pub(crate) fn normalize(html: &str) -> String {
    static IDS: OnceLock<regex::Regex> = OnceLock::new();

    let ids = IDS.get_or_init(|| {
        regex::Regex::new(r"(spp|c3d|spmc|sp-media-clip-|sp-media-|sp-csp-)\d+").expect("id pattern")
    });

    ids.replace_all(&html.replace("\r\n", "\n"), "${1}#").into_owned()
}

pub(crate) fn fingerprint(html: &str) -> String {
    let hash = normalize(html)
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3));

    format!("{hash:016x}")
}

pub(crate) fn apply(html: &str, name: &str, args: &str) -> Option<String> {
    std::panic::catch_unwind(|| method_registry::apply_by_name(html, name, args)).ok().flatten()
}

#[derive(Serialize, Deserialize, Default)]
pub(crate) struct Census {
    pub bases: BTreeMap<String, String>,
    pub methods: BTreeMap<String, BTreeMap<String, (String, String)>>,
}

impl Census {
    pub(crate) fn take() -> Census {
        let built: Vec<(&Base, String)> = BASES
            .iter()
            .filter_map(|base| build_base(base).map(|html| (base, html)))
            .collect();

        let mut census = Census::default();

        for (base, html) in &built {
            census.bases.insert(base.0.to_string(), fingerprint(html));
        }

        for doc in methods() {
            let Some(args) = sample_args(doc) else {
                continue;
            };

            let row = built
                .iter()
                .map(|(base, html)| {
                    let cell = match apply(html, doc.name, &args) {
                        Some(out) => (classify(html, &out).label(), fingerprint(&out)),
                        None => ("panic".to_string(), String::new()),
                    };

                    (base.0.to_string(), cell)
                })
                .collect();

            census.methods.insert(doc.name.to_string(), row);
        }

        census
    }

    pub(crate) fn marks(&self, method: &str, group: Group) -> Marks {
        let row = self.methods.get(method);

        let bits = BASES
            .iter()
            .filter(|base| base.2 == group)
            .filter_map(|base| row.and_then(|r| r.get(base.0)))
            .fold(0, |acc, (label, _)| acc | Marks::parse(label).0);

        Marks(bits)
    }

    pub(crate) fn mechanism(&self, method: &str) -> Mechanism {
        let all = Group::ALL.iter().fold(0, |acc, g| acc | self.marks(method, *g).0);

        Marks(all).mechanism()
    }

    pub(crate) fn now(&self, method: &str) -> Mechanism {
        match modelled(method) {
            true => Mechanism::Model,
            false => self.mechanism(method),
        }
    }

    pub(crate) fn changes(&self, baseline: &Census) -> Vec<String> {
        let mut changed = Vec::new();

        for (method, row) in &self.methods {
            for (base, (_, hash)) in row {
                let same_base = self.bases.get(base) == baseline.bases.get(base);
                let before = baseline.methods.get(method).and_then(|r| r.get(base));

                if let Some((_, old)) = before.filter(|_| same_base) {
                    if old != hash {
                        changed.push(format!("{method} on {base}"));
                    }
                }
            }
        }

        changed
    }

    pub(crate) fn table(&self) -> String {
        let mut md = String::new();
        let groups: Vec<&str> = Group::ALL.iter().map(|g| g.title()).collect();

        let _ = writeln!(md, "| Method | Aliases | Before | Now | {} |", groups.join(" | "));
        let _ = writeln!(md, "|---|---:|---|---|{}|", vec!["---"; groups.len()].join("|"));

        for doc in methods().into_iter().filter(|d| self.methods.contains_key(d.name)) {
            let cells: Vec<String> = Group::ALL
                .iter()
                .map(|g| self.marks(doc.name, *g).label())
                .collect();

            let _ = writeln!(
                md,
                "| `{}` | {} | {} | {} | {} |",
                doc.name,
                doc.aliases.len(),
                self.mechanism(doc.name).title(),
                self.now(doc.name).title(),
                cells.join(" | "),
            );
        }

        md
    }

    pub(crate) fn summary(&self) -> String {
        let mut md = String::new();

        let _ = writeln!(md, "| Mechanism | Before | Now |");
        let _ = writeln!(md, "|---|---:|---:|");

        for mechanism in Mechanism::ALL {
            let before = self.methods.keys().filter(|m| self.mechanism(m) == mechanism).count();
            let now = self.methods.keys().filter(|m| self.now(m) == mechanism).count();

            let _ = writeln!(md, "| {} | {before} | {now} |", mechanism.title());
        }

        md
    }
}

fn modelled(method: &str) -> bool {
    crate::plot::chart_input::LAYOUT_METHODS.iter().any(|(name, _)| *name == method)
}

fn out_dir() -> Option<PathBuf> {
    std::env::var("SERA_CENSUS_OUT").ok().map(PathBuf::from)
}

fn baseline() -> Option<Census> {
    let path = std::env::var("SERA_CENSUS_BASELINE").ok()?;
    let text = std::fs::read_to_string(path).ok()?;

    serde_json::from_str(&text).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = concat!(
        "<html><head><title>t</title></head><body>",
        "<svg><text class=\"sp-ttl\">a</text></svg>",
        "</body></html>"
    );

    #[test]
    fn a_style_before_head_and_a_script_before_body_count_as_injection() {
        let css = crate::html::hover::inject_before_head(PAGE, "<style>.x{}</style></head>");
        let both = crate::html::hover::inject_before_body(&css, "<script>var a=1;</script></body>");

        assert_eq!(classify(PAGE, &css).label(), "css");
        assert_eq!(classify(PAGE, &both).label(), "css+js");
        assert_eq!(classify(PAGE, &both).mechanism(), Mechanism::Injected);
    }

    #[test]
    fn rewriting_bytes_inside_the_svg_counts_as_surgery() {
        let edited = PAGE.replace(">a</text>", ">b</text>");

        assert_eq!(classify(PAGE, &edited).mechanism(), Mechanism::Surgery);
        assert_eq!(classify(PAGE, PAGE).mechanism(), Mechanism::Noop);
    }

    #[test]
    fn the_3d_runtime_config_channel_and_extra_markup_are_told_apart() {
        let scene = crate::html::hover::inject_before_body(
            PAGE,
            "<script>(function(){var f=window['__sp3dCfg_c3d1'];if(f)f({});})();</script></body>",
        );
        let markup = crate::html::hover::inject_before_body(
            PAGE,
            "<div class=\"w\">W</div></body>",
        );

        assert_eq!(classify(PAGE, &scene).label(), "js+3d-cfg");
        assert_eq!(classify(PAGE, &markup).label(), "markup");
    }

    #[test]
    fn edits_inside_nested_srcdoc_pages_are_classified_by_what_they_do_inside() {
        let inner = crate::html::hover::html_escape_attr(PAGE);
        let frame = format!("<iframe srcdoc=\"{inner}\"></iframe>");
        let outer = format!("<html><head></head><body>{frame}</body></html>");
        let styled = crate::html::hover::inject_before_head(&outer, "<style>.x{}</style></head>");

        assert_eq!(classify(&outer, &styled).label(), "css");
    }

    #[test]
    fn ids_handed_out_by_global_counters_do_not_change_a_fingerprint() {
        let a = "<div id=\"spp12\"><canvas id=\"c3d4c\"></canvas><i id=\"sp-media-3\"></i></div>";
        let b = "<div id=\"spp7\"><canvas id=\"c3d91c\"></canvas><i id=\"sp-media-40\"></i></div>";

        assert_eq!(fingerprint(a), fingerprint(b));
    }

    #[test]
    #[ignore]
    fn census_of_every_chart_method_on_the_sample_families() {
        let print = |base: &Base| build_base(base).map(|html| fingerprint(&html));

        let unstable: Vec<&str> = BASES
            .iter()
            .filter(|base| print(base) != print(base))
            .map(|base| base.0)
            .collect();

        assert!(unstable.is_empty(), "sample charts render differently twice: {unstable:?}");

        let census = Census::take();
        let families: Vec<&String> = census.bases.keys().collect();

        assert!(census.bases.len() >= 10, "sample families failed to build: {families:?}");
        assert!(census.methods.len() > 100, "too few chart methods: {}", census.methods.len());

        if let Some(dir) = out_dir() {
            let json = serde_json::to_string_pretty(&census).unwrap_or_default();

            std::fs::create_dir_all(&dir).expect("census output folder");
            std::fs::write(dir.join("census.json"), json).expect("census.json");
            std::fs::write(dir.join("summary.md"), census.summary()).expect("summary.md");
            std::fs::write(dir.join("table.md"), census.table()).expect("table.md");
        }

        if let Some(before) = baseline() {
            let changed = census.changes(&before);

            assert!(changed.is_empty(), "outputs changed against the baseline: {changed:#?}");
        }
    }
}
