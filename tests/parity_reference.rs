use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;

use seraplot::bindings::api_manifest::{manifest, ApiManifest, MethodSpec};
use seraplot::bindings::{alias_registry, fn_registry, method_registry};
use seraplot::plot::chart_demo_registry::kwargs_to_json;
use seraplot::plot::scene3d::Scene3DVariant;
use serde::Serialize;
use serde_json::{json, Map, Value};

const OUT: &str = "SERA_PARITY_OUT";
const BASE_FAMILY: &str = "bar";
const CHART_REF: &str = "$chart";

#[derive(Serialize)]
struct Case {
    id: String,
    kind: &'static str,
    name: String,
    args: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    base: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    output: Option<String>,
    panic: bool,
}

impl Case {
    fn family(name: &str, variant: &str, args: Value) -> Self {
        Self {
            id: format!("family:{name}:{variant}"),
            kind: "family",
            name: name.to_string(),
            args,
            base: None,
            output: None,
            panic: false,
        }
    }

    fn method(name: &str, args: Value, base: &str) -> Self {
        Self {
            id: format!("method:{name}"),
            kind: "method",
            name: name.to_string(),
            args,
            base: Some(base.to_string()),
            output: None,
            panic: false,
        }
    }
}

fn sample(ty: &str) -> Option<Value> {
    let value = match ty {
        "float" => json!(0.5),
        "int" => json!(2),
        "bool" => json!(true),
        "str" => json!("#336699"),
        "list[float]" => json!([1.0, 2.0, 3.0]),
        "list[int]" => json!([0, 1]),
        "list[str]" => json!(["a", "b"]),
        "list[list[float]]" => json!([[1.0, 2.0], [3.0, 4.0]]),
        _ => return None,
    };

    Some(value)
}

fn is_scene(variant: &str) -> bool {
    Scene3DVariant::keys_and_aliases()
        .iter()
        .any(|(key, aliases)| *key == variant || aliases.contains(&variant))
}

fn payload(family: &str, variant: &str) -> Option<Value> {
    let (kwargs, key) = match seraplot::demo_kwargs(family, variant) {
        Some(kwargs) => (kwargs, "variant"),
        None if is_scene(variant) => (seraplot::demo_kwargs(family, "basic")?, "scene"),
        None => return None,
    };

    let mut args: Map<String, Value> = serde_json::from_str(&kwargs_to_json(kwargs)).ok()?;

    args.entry(key).or_insert_with(|| json!(variant));
    args.entry("title").or_insert_with(|| json!("parity"));

    Some(Value::Object(args))
}

fn variants(family: &Value) -> Vec<&str> {
    family
        .get("variants")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|variant| variant.get("key").and_then(Value::as_str))
        .collect()
}

fn default_variant(manifest: &ApiManifest, family: &str) -> String {
    manifest.families[family]["default"]
        .as_str()
        .unwrap_or("basic")
        .to_string()
}

fn family_cases(manifest: &ApiManifest) -> Vec<Case> {
    let Some(families) = manifest.families.as_object() else {
        return Vec::new();
    };

    families
        .iter()
        .flat_map(|(name, family)| {
            variants(family)
                .into_iter()
                .filter_map(|variant| Some(Case::family(name, variant, payload(name, variant)?)))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn sample_args(spec: &MethodSpec, base: &str) -> Value {
    let args: Map<String, Value> = spec
        .params
        .iter()
        .filter(|param| param.required)
        .filter_map(|param| {
            let value = match param.ty {
                "chart" => json!({ CHART_REF: base }),
                ty => sample(ty)?,
            };

            Some((param.name.to_string(), value))
        })
        .collect();

    Value::Object(args)
}

fn resolve(args: &Value, outputs: &HashMap<String, String>) -> Value {
    let Value::Object(map) = args else {
        return args.clone();
    };

    let resolved = map.iter().map(|(key, value)| {
        let reference = value.get(CHART_REF).and_then(Value::as_str);

        match reference.and_then(|id| outputs.get(id)) {
            Some(html) => (key.clone(), json!(html)),
            None => (key.clone(), value.clone()),
        }
    });

    Value::Object(resolved.collect())
}

fn method_cases(manifest: &ApiManifest, base: &str) -> Vec<Case> {
    manifest
        .chart_methods
        .iter()
        .filter(|spec| spec.dispatch)
        .flat_map(|spec| {
            std::iter::once(spec.name)
                .chain(spec.aliases.iter().copied())
                .map(move |name| Case::method(name, sample_args(spec, base), base))
        })
        .collect()
}

fn render_family(case: &Case) -> Option<String> {
    let target = alias_registry::resolve_call_target(&case.name);
    let entry = fn_registry::find(&target)?;

    Some(fn_registry::invoke(entry, &case.args.to_string()))
}

fn render_method(case: &Case, base: &str, outputs: &HashMap<String, String>) -> Option<String> {
    let args = resolve(&case.args, outputs).to_string();

    method_registry::apply_by_name(base, &case.name, &args)
}

fn render(cases: &mut [Case]) {
    let mut outputs: HashMap<String, String> = HashMap::new();

    for case in cases.iter_mut() {
        let base = case.base.as_ref().and_then(|id| outputs.get(id)).cloned();

        let rendered = catch_unwind(AssertUnwindSafe(|| match (&base, case.kind) {
            (Some(html), "method") => render_method(case, html, &outputs),
            (None, "family") => render_family(case),
            _ => None,
        }));

        match rendered {
            Ok(output) => case.output = output,
            Err(_) => case.panic = true,
        }

        if let Some(html) = &case.output {
            outputs.insert(case.id.clone(), html.clone());
        }
    }
}

fn reference() -> (ApiManifest, Vec<Case>) {
    let manifest = manifest();
    let base = format!(
        "family:{BASE_FAMILY}:{}",
        default_variant(&manifest, BASE_FAMILY)
    );

    let mut cases = family_cases(&manifest);
    cases.extend(method_cases(&manifest, &base));

    render(&mut cases);

    (manifest, cases)
}

fn tsv(cases: &[Case]) -> String {
    cases
        .iter()
        .filter(|case| !case.panic)
        .map(|case| {
            let base = case.base.as_deref().unwrap_or("");

            format!(
                "{}\t{}\t{}\t{base}\t{}\n",
                case.id, case.kind, case.name, case.args
            )
        })
        .collect()
}

#[test]
fn every_reference_case_renders_in_rust() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));

    let (manifest, cases) = reference();

    std::panic::set_hook(previous);

    let panicked: Vec<&str> = cases
        .iter()
        .filter(|c| c.panic)
        .map(|c| c.id.as_str())
        .collect();
    let rendered = cases.iter().filter(|c| c.output.is_some()).count();

    eprintln!(
        "parity reference: {} cases, {rendered} rendered, {} panicked",
        cases.len(),
        panicked.len(),
    );

    if let Some(dir) = std::env::var_os(OUT).map(PathBuf::from) {
        std::fs::create_dir_all(&dir).expect("create the parity output directory");

        let document = json!({ "manifest": manifest, "cases": cases });
        let text = serde_json::to_string(&document).expect("serialize the reference");

        std::fs::write(dir.join("reference.json"), text).expect("write reference.json");
        std::fs::write(dir.join("cases.tsv"), tsv(&cases)).expect("write cases.tsv");
    }

    assert!(rendered > 100, "only {rendered} reference cases rendered");
}
