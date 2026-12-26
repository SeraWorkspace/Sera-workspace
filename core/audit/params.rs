use std::collections::BTreeSet;
use std::sync::OnceLock;

use serde::de::{self, DeserializeOwned, Deserializer, Visitor};
use serde_json::{json, Map, Value};

use crate::bindings::chart_methods::census;
use crate::bindings::method_registry;
use crate::doc_registry::{self, ParamDoc};
use crate::plot::chart_input::{ChartArgs, ChartOpts};

use super::catalog::Family;
use super::methods::{self, Method};
use super::metric::{claim, Gauge, Metric, Verdict};
use super::scene::Scene;
use super::suite::{Bench, Depth, Run, Suite, Tally};

claim!("param.default", "bool", Gauge::Holds(Verdict::Fail),
    "leaving a chart method parameter out equals passing its documented default",
    "bindings/chart_methods");
claim!("param.used", "bool", Gauge::Holds(Verdict::Fail),
    "every documented parameter of a chart method changes the result of at least one chart",
    "bindings/chart_methods");
claim!("param.known", "bool", Gauge::Holds(Verdict::Fail),
    "every documented parameter of a chart exists under that name",
    "services/plot/chart_input/types.rs");
claim!("param.demo", "bool", Gauge::Holds(Verdict::Fail),
    "every parameter shown in a demo changes the chart when its value changes",
    "NEW_CHART_TYPE.md#3-demo-data");

inventory::submit! {
    Suite {
        id: "method_params",
        covers: "documented names and defaults of chart method parameters against their behaviour",
        run: Run::Catalog(method_params),
    }
}

inventory::submit! {
    Suite {
        id: "chart_params",
        covers: "documented and demonstrated chart parameters against what the builders read",
        run: Run::Family(chart_params),
    }
}

const SHAPES: [&str; 8] = [
    "bar", "line", "scatter", "pie", "heatmap", "boxplot", "scatter_3d", "candlestick",
];

fn documented_default(doc: &str) -> Option<Value> {
    static DEFAULT: OnceLock<regex::Regex> = OnceLock::new();

    let pattern = DEFAULT.get_or_init(|| {
        regex::Regex::new(r"Default:?\s+(?:'([^']*)'|(None|True|False|true|false)|(-?\d+(?:\.\d+)?)|(#[0-9a-fA-F]{3,8}))")
            .expect("default pattern")
    });

    let found = pattern.captures(doc)?;

    if let Some(text) = found.get(1).or(found.get(4)) {
        return Some(json!(text.as_str()));
    }

    if let Some(number) = found.get(3) {
        return serde_json::from_str(number.as_str()).ok();
    }

    match found.get(2)?.as_str() {
        "None" => Some(Value::Null),
        word => Some(json!(word.eq_ignore_ascii_case("true"))),
    }
}

fn documented_choices(doc: &str) -> Vec<Value> {
    static CHOICE: OnceLock<regex::Regex> = OnceLock::new();

    CHOICE
        .get_or_init(|| regex::Regex::new(r"'([A-Za-z0-9_-]+)'").expect("choice pattern"))
        .captures_iter(doc)
        .map(|found| json!(&found[1]))
        .collect()
}

fn other_text(text: &str) -> Value {
    match text {
        "top" => json!("left"),
        "right" | "left" | "bottom" => json!("top"),
        color if color.starts_with('#') => json!("#123456"),
        other => json!(format!("{other} x")),
    }
}

fn altered(value: &Value) -> Vec<Value> {
    match value {
        Value::Bool(on) => vec![json!(!on)],
        Value::Number(n) if n.is_f64() => {
            let x = n.as_f64().unwrap_or(0.0);

            vec![json!(x * 0.5 + 0.1), json!(x * 2.0 + 1.0)]
        }
        Value::Number(n) => {
            let x = n.as_i64().unwrap_or(0);

            vec![json!(x + 1), json!((x / 2).max(0)), json!(x * 3 + 2)]
        }
        Value::String(text) => vec![other_text(text)],
        Value::Array(items) => {
            let shorter: Vec<Value> = items.iter().take(items.len().saturating_sub(1)).cloned().collect();
            let changed: Vec<Value> = items
                .iter()
                .map(|item| altered(item).into_iter().next().unwrap_or_else(|| item.clone()))
                .collect();

            vec![Value::Array(changed), Value::Array(shorter)]
        }
        _ => Vec::new(),
    }
}

type Args = Map<String, Value>;

fn args_of(method: &Method) -> Args {
    serde_json::from_str(&method.args).unwrap_or_default()
}

fn with(args: &Args, name: &str, value: Option<Value>) -> String {
    let mut args = args.clone();

    match value {
        Some(value) => args.insert(name.to_string(), value),
        None => args.remove(name),
    };

    Value::Object(args).to_string()
}

fn call(html: &str, method: &Method, args: &str) -> Result<String, String> {
    methods::apply(html, method.name, args).map(|out| census::normalize(&out))
}

fn keeps_default(
    charts: &[String],
    method: &Method,
    param: &ParamDoc,
    default: Value,
) -> Result<(), String> {
    let args = args_of(method);
    let left_out = with(&args, param.name, None);
    let passed = with(&args, param.name, Some(default.clone()));

    for html in charts {
        if call(html, method, &left_out)? != call(html, method, &passed)? {
            return Err(format!("documented default {default}, but leaving it out differs"));
        }
    }

    Ok(())
}

fn has_effect(charts: &[String], method: &Method, param: &ParamDoc) -> Result<(), String> {
    let args = args_of(method);

    let mut trials = vec![with(&args, param.name, None)];

    if let Some(value) = args.get(param.name) {
        let choices = match value.is_string() {
            true => documented_choices(param.en),
            false => Vec::new(),
        };

        let others = altered(value).into_iter().chain(choices);

        trials.extend(others.map(|v| with(&args, param.name, Some(v))));
    }

    for html in charts {
        let expected = call(html, method, &method.args)?;

        for trial in &trials {
            if call(html, method, trial)? != expected {
                return Ok(());
            }
        }
    }

    Err(format!("`{}` is documented but no value of it changes the chart", param.name))
}

fn method_params(families: &[Family], depth: Depth, tally: &mut Tally) {
    let charts: Vec<String> = families
        .iter()
        .filter(|f| SHAPES.contains(&f.name.as_str()))
        .filter_map(|family| {
            let demo = family.default_variant()?.demo.as_deref()?;

            Bench { family, depth }.render(demo).ok()
        })
        .collect();

    for method in methods::methods() {
        let Some(doc) = doc_registry::doc_for(method.name) else {
            continue;
        };

        for param in doc.params {
            let name = format!("{}.{}", method.name, param.name);
            let at = ("*", name.as_str());

            if let Some(default) = documented_default(param.en) {
                let result = keeps_default(&charts, &method, param, default);

                tally.holds(at, "param.default", result);
            }

            tally.holds(at, "param.used", has_effect(&charts, &method, param));
        }
    }
}

#[derive(Debug)]
struct Names(Vec<&'static str>);

impl std::fmt::Display for Names {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.join(","))
    }
}

impl std::error::Error for Names {}

impl de::Error for Names {
    fn custom<T: std::fmt::Display>(_: T) -> Self {
        Names(Vec::new())
    }
}

struct FieldNames;

impl<'de> Deserializer<'de> for FieldNames {
    type Error = Names;

    fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Names> {
        Err(Names(Vec::new()))
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        fields: &'static [&'static str],
        _: V,
    ) -> Result<V::Value, Names> {
        Err(Names(fields.to_vec()))
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf
        option unit unit_struct newtype_struct seq tuple tuple_struct map enum identifier
        ignored_any
    }
}

fn field_names<T: DeserializeOwned>() -> Vec<&'static str> {
    T::deserialize(FieldNames).err().map(|names| names.0).unwrap_or_default()
}

fn accepted() -> &'static BTreeSet<&'static str> {
    static ACCEPTED: OnceLock<BTreeSet<&'static str>> = OnceLock::new();

    ACCEPTED.get_or_init(|| {
        field_names::<ChartArgs>()
            .into_iter()
            .chain(field_names::<ChartOpts>())
            .chain(["title"])
            .collect()
    })
}

fn reacts(bench: &Bench, demo: &Args, key: &str, base: &Scene) -> bool {
    let trials = demo
        .get(key)
        .map(altered)
        .unwrap_or_default()
        .into_iter()
        .map(|value| with(demo, key, Some(value)))
        .chain([with(demo, key, None)]);

    trials
        .filter_map(|json| bench.render(&json).ok())
        .any(|html| !base.changes(&Scene::of(&html)).is_empty())
}

fn documented(bench: &Bench, demos: &BTreeSet<String>, tally: &mut Tally) {
    let Some(doc) = doc_registry::doc_for(&bench.family.builder) else {
        return;
    };

    for param in doc.params {
        let known = accepted().contains(param.name)
            || demos.contains(param.name)
            || method_registry::find(param.name).is_some();

        let result = known
            .then_some(())
            .ok_or_else(|| format!("`{}` is documented but nothing reads it", param.name));

        tally.holds(("*", param.name), "param.known", result);
    }
}

fn chart_params(bench: &Bench, tally: &mut Tally) {
    let mut demos = BTreeSet::new();

    for (variant, demo) in bench.every() {
        let args: Args = serde_json::from_str(demo).unwrap_or_default();

        demos.extend(args.keys().cloned());

        let sampled = bench.sampled().any(|(v, _)| v.key == variant.key);

        let Some(base) = sampled.then(|| bench.render(demo).ok()).flatten() else {
            continue;
        };

        let base = Scene::of(&base);
        let chosen = |key: &&String| *key != "variant" && *key != "scene";

        for key in args.keys().filter(chosen) {
            let result = reacts(bench, &args, key, &base)
                .then_some(())
                .ok_or_else(|| format!("no other value of `{key}` changes the chart"));

            tally.holds((&variant.key, key), "param.demo", result);
        }
    }

    documented(bench, &demos, tally);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documented_defaults_are_read_from_the_prose() {
        assert_eq!(documented_default("Side. Default: 'bottom'."), Some(json!("bottom")));
        assert_eq!(documented_default("Color. Default: #ef4444."), Some(json!("#ef4444")));
        assert_eq!(documented_default("Opacity. Default 0.2."), Some(json!(0.2)));
        assert_eq!(documented_default("Digits. Default: 0."), Some(json!(0)));
        assert_eq!(documented_default("Label. Default: None."), Some(Value::Null));
        assert_eq!(documented_default("Defaults to the value itself."), None);
    }

    #[test]
    fn documented_choices_are_the_quoted_words() {
        let doc = "Kind: 'image', 'video' or 'text'.";

        assert_eq!(documented_choices(doc), [json!("image"), json!("video"), json!("text")]);
    }

    #[test]
    fn a_wrong_default_and_an_unread_parameter_are_reported() {
        let page = "<html><head></head><body><svg><rect data-idx=\"0\"/></svg></body></html>";
        let charts = [page.to_string()];

        let method = Method {
            name: "watermark",
            aliases: &[],
            args: r#"{"text":"W","opacity":0.5}"#.to_string(),
            on: &[],
            shows: "",
        };

        let param = |name: &'static str| ParamDoc { name, ty: "float", en: "", fr: "" };

        assert!(keeps_default(&charts, &method, &param("opacity"), json!(0.08)).is_ok());
        assert!(keeps_default(&charts, &method, &param("opacity"), json!(0.9)).is_err());
        assert!(has_effect(&charts, &method, &param("opacity")).is_ok());
        assert!(has_effect(&charts, &method, &param("nope")).is_err());
    }

    #[test]
    fn the_accepted_names_come_from_the_real_input_types() {
        assert!(accepted().contains("values"));
        assert!(accepted().contains("legend_position"));
        assert!(accepted().contains("color"));
        assert!(!accepted().contains("not_a_parameter"));
    }
}
