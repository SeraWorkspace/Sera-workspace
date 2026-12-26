use seraplot::bindings::api_manifest::ApiManifest;
use serde_json::Value;

use crate::portable::{every_method, families, quoted, Method, Param, Portable, Wrapped};
use crate::Emitter;

const KEYWORDS: &[&str] = &[
    "and", "as", "assert", "class", "def", "del", "elif", "except", "finally", "from", "global",
    "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "try", "while",
    "with", "yield",
];

const HEADER: &str = "from typing import Any, Literal, Optional

class Chart:
    html: str
    def __init__(self, html: str = ...) -> None: ...
    def __getattr__(self, name: str) -> Any: ...
";

const FOOTER: &str = "
def api_manifest() -> dict[str, Any]: ...
def chart_methods() -> list[str]: ...
def chart_variants() -> dict[str, Any]: ...
def __getattr__(name: str) -> Any: ...
";

fn type_of(ty: &Portable) -> String {
    match ty {
        Portable::Float => "float".to_string(),
        Portable::Int => "int".to_string(),
        Portable::Bool => "bool".to_string(),
        Portable::Str => "str".to_string(),
        Portable::List(inner) => format!("list[{}]", type_of(inner)),
        Portable::Optional(inner) => format!("Optional[{}]", type_of(inner)),
        Portable::Other(name) if name == "chart" => "Chart".to_string(),
        Portable::Other(_) => "Any".to_string(),
    }
}

fn literal(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        other => other.to_string(),
    }
}

fn param(param: &Param) -> String {
    let head = format!("{}: {}", param.name(), type_of(&param.ty));

    match (param.optional(), &param.spec.default) {
        (false, _) => head,
        (true, Some(value)) => format!("{head} = {}", literal(value)),
        (true, None) => format!("{head} = ..."),
    }
}

fn speakable(method: &Method) -> bool {
    !KEYWORDS.contains(&method.name) && method.params.iter().all(|p| !KEYWORDS.contains(&p.name()))
}

fn method(method: &Method) -> String {
    let params: Vec<String> = std::iter::once("self".to_string())
        .chain(method.params.iter().map(param))
        .collect();

    let signature = Wrapped {
        indent: "    ",
        head: format!("def {}(", method.name),
        items: params,
        tail: ") -> Chart: ...".to_string(),
        trailing: true,
    };

    signature.render() + "\n"
}

fn family(name: &str, variants: &[&str]) -> String {
    let mut lines = vec![
        format!("def {name}("),
        "    title: str = ...,".to_string(),
        "    /,".to_string(),
        "    *,".to_string(),
    ];

    if variants.is_empty() {
        lines.push("    variant: str = ...,".to_string());
    } else {
        lines.push("    variant: Literal[".to_string());
        lines.extend(variants.iter().map(|v| format!("        {},", quoted(v))));
        lines.push("    ] | str = ...,".to_string());
    }

    lines.push("    **kwargs: Any,".to_string());
    lines.push(") -> Chart: ...".to_string());

    lines.join("\n") + "\n"
}

fn function(name: &str) -> String {
    format!("def {name}(*args: Any, **kwargs: Any) -> Any: ...\n")
}

fn render(manifest: &ApiManifest) -> String {
    let mut out = String::from(HEADER);

    for item in every_method(manifest).iter().filter(|m| speakable(m)) {
        out.push_str(&method(item));
    }

    out.push('\n');

    let families = families(manifest);
    let family_names: Vec<&str> = families.iter().map(|(name, _)| *name).collect();

    for (name, variants) in &families {
        out.push_str(&family(name, variants));
    }

    let functions = manifest
        .functions
        .iter()
        .chain(manifest.chart_aliases.iter().map(|(alias, _)| alias))
        .filter(|name| !family_names.contains(name) && !KEYWORDS.contains(name));

    let mut seen = std::collections::BTreeSet::new();

    for name in functions.filter(|name| seen.insert(**name)) {
        out.push_str(&function(name));
    }

    out.push_str(FOOTER);
    out
}

inventory::submit! { Emitter("python/seraplot/__init__.pyi", render) }
