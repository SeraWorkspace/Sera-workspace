use crate::bindings::native::{self, NativeInput};
use crate::plot::chart_input::given::{self, Column, Columns, Field, Fields, Numbers, Payload};
use crate::plot::chart_input::{keywords, missing, parse_color_hex};
use crate::plot::label_space;
use serde_json::Value;
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InputKind {
    Json,
    ChartHtml,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OutputKind {
    Html,
    Json,
    Bool,
}

pub struct FnEntry {
    pub name: &'static str,
    pub input: InputKind,
    pub output: OutputKind,
    pub invoke: fn(&str) -> String,
}

inventory::collect!(FnEntry);

pub fn iter_entries() -> impl Iterator<Item = &'static FnEntry> {
    inventory::iter::<FnEntry>()
}

static INDEX: std::sync::OnceLock<std::collections::HashMap<&'static str, &'static FnEntry>> =
    std::sync::OnceLock::new();

fn build_index() -> std::collections::HashMap<&'static str, &'static FnEntry> {
    let mut map: std::collections::HashMap<&'static str, &'static FnEntry> =
        iter_entries().map(|e| (e.name, e)).collect();
    for doc in crate::doc_registry::all_docs() {
        if let Some(entry) = map.get(doc.name).copied() {
            for alias in doc.aliases {
                map.entry(alias).or_insert(entry);
            }
        }
    }
    map
}

pub fn find(name: &str) -> Option<&'static FnEntry> {
    let idx = INDEX.get_or_init(build_index);
    if let Some(entry) = idx.get(name) {
        return Some(*entry);
    }
    let snake = crate::bindings::name_norm::to_snake_case(name);
    if snake != name {
        idx.get(snake.as_str()).copied()
    } else {
        None
    }
}

fn method_args_for(key: &str, value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::Object(_) => Some(value.to_string()),
        serde_json::Value::Bool(on) => {
            if *on {
                Some("{}".to_string())
            } else {
                None
            }
        }
        other => {
            let param = crate::doc_registry::doc_for(key).and_then(|d| d.params.first());
            if param.is_some_and(|p| p.ty.starts_with("str") && !other.is_string()) {
                return None;
            }
            let param_name = param.map(|p| p.name).unwrap_or(key);
            Some(serde_json::json!({ param_name: other }).to_string())
        }
    }
}

impl NativeInput for Request {
    const DRAWS_HIERARCHY: bool = false;

    fn title(&self) -> Cow<'_, str> {
        self.text("title").unwrap_or_default()
    }

    fn numbers(&self, name: &str) -> Option<Cow<'_, [f64]>> {
        if let Some(column) = self.columns.get(name) {
            return column.flat().map(Numbers::floats);
        }

        let items = self.payload.get(name)?.as_array()?;

        if items.iter().any(Value::is_null) {
            return None;
        }

        Some(items.iter().filter_map(Value::as_f64).collect())
    }

    fn positions(&self) -> Option<Cow<'_, [f64]>> {
        self.numbers("x")
    }

    fn texts(&self, name: &str) -> Option<Cow<'_, [String]>> {
        let items = self.payload.get(name)?.as_array()?;
        let texts = items.iter().filter_map(|item| item.as_str());

        Some(texts.map(str::to_string).collect())
    }

    fn whole(&self, name: &str) -> Option<i32> {
        self.payload
            .get(name)?
            .as_i64()
            .map(|number| number as i32)
    }

    fn flag(&self, name: &str) -> Option<bool> {
        self.payload.get(name)?.as_bool()
    }

    fn text(&self, name: &str) -> Option<Cow<'_, str>> {
        self.payload.get(name)?.as_str().map(Cow::Borrowed)
    }

    fn color(&self) -> u32 {
        ["color_hex", "color"]
            .iter()
            .find_map(|name| self.payload.get(*name).and_then(parse_color_hex))
            .unwrap_or(0)
    }

    fn column_count(&self) -> usize {
        self.payload
            .get("col_labels")
            .and_then(|labels| labels.as_array())
            .map_or(0, Vec::len)
    }
}

#[cfg_attr(feature = "audit", crate::sera_audit(phase = Methods))]
fn apply_method_kwargs(html: String, fields: Fields) -> String {
    let mut methods: Vec<(&str, Field)> = fields
        .iter()
        .filter(|(name, _)| crate::bindings::method_registry::find(name).is_some())
        .collect();

    methods.sort_by_key(|(name, _)| *name);

    let chart = crate::Chart { html, doc_str: "" };

    let drawn = methods.into_iter().fold(chart, |chart, (name, field)| {
        let applied = method_args_for(name, &field.value())
            .and_then(|args| crate::bindings::method_registry::apply_to(&chart, name, &args));

        applied.unwrap_or(chart)
    });

    drawn.html
}

#[derive(Clone, Default)]
pub struct Request {
    payload: Payload,
    columns: Columns,
    text: Option<String>,
    is_rewritten: bool,
}

impl Request {
    pub fn new(payload: Payload, columns: Columns) -> Self {
        Self {
            payload,
            columns,
            text: None,
            is_rewritten: true,
        }
    }

    #[cfg_attr(feature = "audit", crate::sera_audit(phase = Parse))]
    fn read(json: &str) -> Option<Self> {
        if let Ok(payload) = serde_json::from_str(json) {
            return Some(Self {
                payload,
                ..Self::default()
            });
        }

        let text = crate::plot::chart_input::non_finite_as(json, b"null");

        Some(Self {
            payload: serde_json::from_str(&text).ok()?,
            text: Some(text),
            ..Self::default()
        })
    }

    fn resolve_missing(&mut self, builder: &str) {
        if !missing::is_in(&self.payload) {
            return;
        }

        for (name, column) in std::mem::take(&mut self.columns) {
            self.payload.insert(name, column.value());
        }

        self.is_rewritten |= missing::resolve(builder, &mut self.payload);
    }

    fn use_public_keywords(&mut self, builder: &str) {
        let changed = keywords::normalize(&mut self.payload);
        let adopted = self.adopt_rows();

        keywords::check(builder, self.fields().iter().map(|(name, _)| name));

        self.is_rewritten |= changed || adopted;
    }

    fn adopt_rows(&mut self) -> bool {
        let nested = self.columns.get("values").is_some_and(Column::is_rows);

        if !nested || self.fields().get("series").is_some() {
            return false;
        }

        if let Some(rows) = self.columns.remove("values") {
            self.columns.insert("series".to_string(), rows);
        }

        true
    }

    pub fn fields(&self) -> Fields<'_> {
        Fields(&self.payload, &self.columns)
    }

    pub fn json(&self) -> String {
        self.fields().json()
    }

    fn text_or<'a>(&'a self, given: &'a str) -> Cow<'a, str> {
        match self.is_rewritten {
            true => Cow::Owned(self.json()),
            false => Cow::Borrowed(self.text.as_deref().unwrap_or(given)),
        }
    }

    pub fn apply_methods(&self, html: String) -> String {
        apply_method_kwargs(html, self.fields())
    }
}

#[cfg_attr(feature = "audit", crate::sera_audit(call = entry.name))]
pub fn invoke(entry: &FnEntry, json: &str) -> String {
    let html = invoke_noting(entry, json);

    crate::plot::chart_input::diagnostics::report();

    html
}

pub fn invoke_noting(entry: &FnEntry, json: &str) -> String {
    if entry.input != InputKind::Json || entry.output != OutputKind::Html {
        return (entry.invoke)(json);
    }

    crate::tag_axes(crate::plot::skin::apply_active(invoke_chart(entry, json)))
}

fn invoke_chart(entry: &FnEntry, json: &str) -> String {
    match Request::read(json) {
        Some(request) => draw_plain(entry, request, json),
        None => (entry.invoke)(json),
    }
}

pub fn draw(entry: &FnEntry, request: Request) -> String {
    crate::tag_axes(crate::plot::skin::apply_active(draw_plain(entry, request, "{}")))
}

fn draw_plain(entry: &FnEntry, mut request: Request, json: &str) -> String {
    request.use_public_keywords(entry.name);
    request.resolve_missing(entry.name);

    let Some(mut drawn) = native::draw(entry.name, &request) else {
        let html = label_space::tidy(entry.build(&request, json));

        return request.apply_methods(html);
    };

    let html = request.apply_methods(std::mem::take(&mut drawn.html));

    #[cfg(feature = "sera-pulse")]
    drawn.register(request);

    html
}

const READS_TEXT: [&str; 5] = [
    "build_facet",
    "build_joint",
    "build_hover_json",
    "build_firehose_chart",
    "build_sysmon",
];

impl FnEntry {
    pub(crate) fn takes_ticket(&self) -> bool {
        self.name.starts_with("build_") && !READS_TEXT.contains(&self.name)
    }

    fn build(&self, request: &Request, json: &str) -> String {
        let ready = match self.takes_ticket() {
            true => request.fields().input().ok(),
            false => None,
        };

        match ready {
            Some(input) => given::hand(input, self.invoke),
            None => (self.invoke)(&request.text_or(json)),
        }
    }
}

#[cfg(test)]
mod native_fast_path_tests {
    use super::{find, invoke};

    #[test]
    fn a_small_bar_call_stays_on_the_plain_svg_builder() {
        let entry = find("build_bar").expect("build_bar is registered");
        let labels: Vec<String> = (0..5).map(|i| i.to_string()).collect();
        let values: Vec<f64> = (0..5).map(|i| i as f64).collect();
        let json = serde_json::json!({ "title": "t", "labels": labels, "values": values }).to_string();
        let html = invoke(entry, &json);
        assert!(html.contains("<svg"));
        assert!(!html.contains("webgl2"));
    }

    #[test]
    fn a_large_bar_call_switches_to_the_native_canvas_renderer_with_a_push_capable_marker() {
        let entry = find("build_bar").expect("build_bar is registered");
        let n = 600;
        let labels: Vec<String> = (0..n).map(|i| i.to_string()).collect();
        let values: Vec<f64> = (0..n).map(|i| (i % 30) as f64).collect();
        let json = serde_json::json!({ "title": "t", "labels": labels, "values": values }).to_string();
        let html = invoke(entry, &json);
        assert!(html.contains("id=\"spbarsvg"));
        assert!(html.contains("sp_apply_"));
    }

    #[test]
    fn a_large_call_keeps_its_theme() {
        let entry = find("build_scatter_chart").expect("build_scatter_chart is registered");
        let x: Vec<f64> = (0..20_000).map(f64::from).collect();

        let draw = |theme: &str| {
            let payload = serde_json::json!({ "x": x, "y": x, "theme": theme });

            invoke(entry, &payload.to_string())
        };

        let plain = draw("none");
        let frost = draw("frost");

        assert!(!plain.contains("sp-t-"));
        assert!(frost.contains("class=\"sp-t-frost\""));
    }

    #[test]
    fn a_large_scatter_call_switches_to_the_native_canvas_renderer() {
        let entry = find("build_scatter_chart").expect("build_scatter_chart is registered");
        let n = 3200;
        let x: Vec<f64> = (0..n).map(|i| i as f64).collect();
        let y: Vec<f64> = (0..n).map(|i| (i as f64) * 1.1).collect();
        let json = serde_json::json!({ "title": "t", "x": x, "y": y }).to_string();
        let html = invoke(entry, &json);
        assert!(html.contains("sp_apply_"));
    }

    #[test]
    fn a_large_line_call_switches_to_the_native_canvas_renderer() {
        let entry = find("build_line").expect("build_line is registered");
        let n = 3200;
        let x: Vec<f64> = (0..n).map(|i| i as f64).collect();
        let y: Vec<f64> = (0..n).map(|i| (i as f64).sin()).collect();
        let json = serde_json::json!({ "title": "t", "x": x, "y": y }).to_string();
        let html = invoke(entry, &json);
        assert!(html.contains("sp_apply_"));
    }

    #[test]
    fn a_large_candlestick_call_switches_to_the_native_renderer() {
        let entry = find("build_candlestick").expect("build_candlestick is registered");
        let n = 600;
        let o: Vec<f64> = (0..n).map(|i| 100.0 + i as f64 * 0.1).collect();
        let h: Vec<f64> = o.iter().map(|v| v + 1.0).collect();
        let l: Vec<f64> = o.iter().map(|v| v - 1.0).collect();
        let c: Vec<f64> = o.iter().map(|v| v + 0.5).collect();
        let labels: Vec<String> = (0..n).map(|i| i.to_string()).collect();
        let json = serde_json::json!({ "title": "t", "labels": labels, "open": o, "high": h, "low": l, "close": c }).to_string();
        let html = invoke(entry, &json);
        assert!(html.contains("sp_apply_"));
    }

    #[test]
    fn an_unrelated_function_name_never_takes_the_native_fast_path_even_with_a_big_values_array() {
        let entry = find("build_heatmap3d_chart").expect("build_heatmap3d_chart is registered");
        let n = 5000;
        let labels: Vec<String> = (0..n).map(|i| i.to_string()).collect();
        let values: Vec<f64> = (0..n).map(|i| i as f64).collect();
        let json = serde_json::json!({ "title": "t", "labels": labels, "values": values }).to_string();
        let html = invoke(entry, &json);
        assert!(!html.contains("sp_apply_"));
    }
}

#[cfg(test)]
mod alias_dispatch_tests {
    use super::find;

    #[test]
    fn every_declared_fn_alias_resolves_to_its_canonical_entry() {
        let mut checked = 0;
        for doc in crate::doc_registry::all_docs() {
            if doc.aliases.is_empty() {
                continue;
            }
            let canonical = match find(doc.name) {
                Some(e) => e,
                None => continue,
            };
            for alias in doc.aliases {
                let via_alias = find(alias).unwrap_or_else(|| {
                    panic!("alias '{alias}' of fn '{}' does not resolve -- declared in #[sera_doc(aliases(...))] but never dispatchable", doc.name)
                });
                assert!(
                    std::ptr::eq(canonical, via_alias),
                    "alias '{alias}' resolved to a different FnEntry than '{}' itself",
                    doc.name
                );
                checked += 1;
            }
        }
        assert!(checked > 0, "no fn_registry aliases were found to check -- doc_registry wiring may be broken");
    }

    #[test]
    fn pascal_case_fn_names_resolve_the_same_entry_as_their_snake_case_form() {
        let snake = find("build_bar").expect("build_bar is a registered fn");
        let pascal = find("BuildBar").expect("'BuildBar' (PascalCase, as a C# caller would naturally write it) must resolve");
        assert!(std::ptr::eq(snake, pascal));
    }

    #[test]
    fn a_bool_kwarg_matching_a_chart_method_name_applies_that_method() {
        let entry = find("build_bar").expect("build_bar is a registered fn");
        let plain = super::invoke(entry, r#"{"title":"T","labels":["a","b"],"values":[1,2]}"#);
        let with_grid = super::invoke(entry, r#"{"title":"T","labels":["a","b"],"values":[1,2],"grid":true}"#);
        assert_ne!(plain, with_grid, "a 'grid: true' kwarg alongside chart data must apply the grid method during construction");
        assert!(with_grid.contains(".sp-gl{display:block"));
    }

    #[test]
    fn a_false_bool_kwarg_matching_a_chart_method_name_is_a_no_op() {
        let entry = find("build_bar").expect("build_bar is a registered fn");
        let with_grid_off = super::invoke(entry, r#"{"title":"T","labels":["a","b"],"values":[1,2],"grid":false}"#);
        assert!(!with_grid_off.contains(".sp-gl{display:block"));
    }

    #[test]
    fn an_object_kwarg_matching_a_chart_method_name_forwards_its_fields_as_that_methods_args() {
        let entry = find("build_bar").expect("build_bar is a registered fn");
        let with_bg = super::invoke(entry, r##"{"title":"T","labels":["a","b"],"values":[1,2],"set_bg":{"color":"#111111"}}"##);
        assert!(with_bg.contains("#111111"));
    }

    #[test]
    fn ordinary_data_kwargs_are_left_alone_when_they_do_not_match_any_method_name() {
        let entry = find("build_bar").expect("build_bar is a registered fn");
        let html = super::invoke(entry, r#"{"title":"T","labels":["a","b"],"values":[1,2]}"#);
        assert!(html.contains("<svg"));
    }

    #[test]
    fn a_builder_s_own_width_and_height_kwargs_are_not_reapplied_as_the_width_px_height_px_methods() {
        let entry = find("build_bar").expect("build_bar is a registered fn");
        let html = super::invoke(
            entry,
            r#"{"title":"T","labels":["a","b"],"values":[1,2],"width":500,"height":400}"#,
        );
        assert!(
            html.contains("width=\"500\"") && html.contains("height=\"400\""),
            "the chart's own width/height kwargs must size the svg directly, not get \
             reinterpreted as the aliased width_px/height_px chart methods (whose 'px' \
             param would be missing from {{\"width\":500}} and silently default to 0): {html}"
        );
    }

    #[test]
    fn a_large_bar_call_still_applies_a_chart_method_kwarg_after_switching_to_the_native_renderer() {
        let entry = find("build_bar").expect("build_bar is a registered fn");
        let n = 600;
        let labels: Vec<String> = (0..n).map(|i| i.to_string()).collect();
        let values: Vec<f64> = (0..n).map(|i| (i % 30) as f64).collect();
        let plain = serde_json::json!({ "title": "t", "labels": labels, "values": values }).to_string();
        let with_grid = serde_json::json!({ "title": "t", "labels": labels, "values": values, "grid": true }).to_string();
        let plain_html = super::invoke(entry, &plain);
        let grid_html = super::invoke(entry, &with_grid);
        assert!(grid_html.contains("sp_apply_"), "must still be on the native canvas renderer path");
        assert_ne!(plain_html, grid_html, "a 'grid: true' kwarg must apply even when the native fast path is taken");
        assert!(grid_html.contains(".sp-gl{display:block"));
    }
}
#[cfg(test)]
mod builder_color_kwarg_tests {
    use super::{find, invoke};

    fn render(builder: &str, extra: serde_json::Value) -> String {
        let entry = find(builder).expect("builder is registered");
        let mut payload = serde_json::json!({ "title": "t", "labels": ["a", "b", "c"], "values": [1.0, 3.0, 2.0] });
        payload.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        invoke(entry, &payload.to_string())
    }

    #[test]
    fn an_integer_color_hex_kwarg_colors_the_bars_instead_of_blanking_every_fill() {
        let html = render("build_bar", serde_json::json!({ "color_hex": 0xFF0000 }));
        assert!(!html.contains("fill=\"\""), "an integer color_hex must not be re-applied as an empty CSS color");
        assert!(html.contains("fill=\"#ff0000\"") || html.contains("fill=\"#FF0000\""));
    }

    #[test]
    fn the_color_kwarg_is_an_alias_of_color_hex_on_bar_lollipop_and_line() {
        for builder in ["build_bar", "build_lollipop_chart", "build_line"] {
            let html = render(builder, serde_json::json!({ "color": "#ff0000" })).to_ascii_lowercase();
            assert!(html.contains("#ff0000"), "{builder} ignored the color kwarg");
            assert!(!html.contains("fill=\"\"") && !html.contains("stroke=\"\""), "{builder} blanked a paint attribute");
        }
    }
}

#[cfg(test)]
mod axis_class_tests {
    use super::{find, invoke};

    #[test]
    fn every_binding_gets_the_axis_tagging_script_once() {
        let entry = find("build_bar").expect("build_bar is registered");
        let html = invoke(entry, r#"{"labels":["a","b"],"values":[1,2]}"#);

        assert_eq!(html.matches("window.__spac__=1").count(), 1);
        assert_eq!(crate::tag_axes(html.clone()), html);
    }
}
