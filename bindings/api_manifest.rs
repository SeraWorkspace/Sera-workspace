use serde::Serialize;
use serde_json::Value;

use crate::bindings::{fn_registry, method_registry};

pub const SCHEMA: u32 = 1;

#[derive(Serialize)]
pub struct ParamSpec {
    pub name: &'static str,
    #[serde(rename = "type")]
    pub ty: &'static str,
    pub required: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<Value>,
}

#[derive(Serialize)]
pub struct MethodSpec {
    pub name: &'static str,
    pub aliases: Vec<&'static str>,
    pub dispatch: bool,
    pub params: Vec<ParamSpec>,
}

#[derive(Serialize)]
pub struct ApiManifest {
    pub schema: u32,
    pub families: Value,
    pub functions: Vec<&'static str>,
    pub chart_aliases: Vec<(&'static str, &'static str)>,
    pub chart_methods: Vec<MethodSpec>,
    pub themes: Vec<String>,
}

impl From<&method_registry::MethodParam> for ParamSpec {
    fn from(param: &method_registry::MethodParam) -> Self {
        Self {
            name: param.name(),
            ty: param.ty(),
            required: param.required(),
            default: param
                .default_json()
                .and_then(|json| serde_json::from_str(json).ok()),
        }
    }
}

impl From<&method_registry::MethodSig> for MethodSpec {
    fn from(sig: &method_registry::MethodSig) -> Self {
        let mut aliases = sig.aliases.to_vec();
        aliases.sort_unstable();

        Self {
            name: sig.name,
            aliases,
            dispatch: sig.dispatch,
            params: sig.params.iter().map(ParamSpec::from).collect(),
        }
    }
}

fn sorted<T: Ord>(mut items: Vec<T>) -> Vec<T> {
    items.sort();
    items.dedup();
    items
}

fn families() -> Value {
    let mut families = crate::chart_variants();

    if let Value::Object(map) = &mut families {
        for (name, family) in map.iter_mut() {
            let call = crate::bindings::alias_registry::resolve_call_target(name);

            if let Value::Object(fields) = family {
                fields.insert("call".to_string(), Value::String(call.to_string()));
            }
        }
    }

    families
}

fn chart_methods() -> Vec<MethodSpec> {
    let mut methods: Vec<MethodSpec> = method_registry::iter_sigs().map(MethodSpec::from).collect();

    methods.sort_by(|a, b| a.name.cmp(b.name));
    methods.dedup_by(|a, b| a.name == b.name);
    methods
}

pub fn manifest() -> ApiManifest {
    ApiManifest {
        schema: SCHEMA,
        families: families(),
        functions: sorted(fn_registry::iter_entries().map(|e| e.name).collect()),
        chart_aliases: sorted(crate::CHART_ALIAS_REGISTRY.to_vec()),
        chart_methods: chart_methods(),
        themes: crate::themes(),
    }
}

pub fn manifest_json() -> String {
    serde_json::to_string_pretty(&manifest()).unwrap_or_default()
}

#[crate::sera_register(custom, chart)]
pub fn api_manifest(input: &str) -> String {
    let _ = input;

    serde_json::to_string(&manifest()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::manifest;

    #[test]
    fn every_dispatched_method_is_in_the_method_registry() {
        let missing: Vec<&str> = manifest()
            .chart_methods
            .iter()
            .filter(|m| m.dispatch)
            .map(|m| m.name)
            .filter(|name| crate::bindings::method_registry::find(name).is_none())
            .collect();

        assert!(
            missing.is_empty(),
            "dispatched but unregistered: {missing:?}"
        );
    }

    #[test]
    fn every_function_in_the_manifest_resolves() {
        let missing: Vec<&str> = manifest()
            .functions
            .into_iter()
            .filter(|name| crate::bindings::fn_registry::find(name).is_none())
            .collect();

        assert!(
            missing.is_empty(),
            "functions that do not resolve: {missing:?}"
        );
    }

    fn is_json(text: &str) -> bool {
        serde_json::from_str::<serde_json::Value>(text).is_ok()
    }

    #[test]
    fn defaults_are_valid_json_values() {
        let broken: Vec<String> = crate::bindings::method_registry::iter_sigs()
            .flat_map(|sig| sig.params.iter().map(move |p| (sig.name, p)))
            .filter(|(_, p)| p.default_json().is_some_and(|d| !is_json(d)))
            .map(|(name, p)| format!("{name}.{}", p.name()))
            .collect();

        assert!(broken.is_empty(), "defaults that are not JSON: {broken:?}");
    }
}
