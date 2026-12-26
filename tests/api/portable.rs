use std::collections::BTreeSet;

use seraplot::bindings::api_manifest::{ApiManifest, MethodSpec, ParamSpec};

#[derive(Clone, Debug, PartialEq)]
pub enum Portable {
    Float,
    Int,
    Bool,
    Str,
    List(Box<Portable>),
    Optional(Box<Portable>),
    Other(String),
}

impl Portable {
    pub fn parse(ty: &str) -> Self {
        if let Some(inner) = ty.strip_suffix('?') {
            return Self::Optional(Box::new(Self::parse(inner)));
        }

        if let Some(inner) = ty.strip_prefix("list[").and_then(|t| t.strip_suffix(']')) {
            return Self::List(Box::new(Self::parse(inner)));
        }

        match ty {
            "float" => Self::Float,
            "int" => Self::Int,
            "bool" => Self::Bool,
            "str" => Self::Str,
            other => Self::Other(other.to_string()),
        }
    }

    pub fn is_optional(&self) -> bool {
        matches!(self, Self::Optional(_))
    }

    pub fn inner(&self) -> &Portable {
        match self {
            Self::Optional(inner) => inner,
            other => other,
        }
    }
}

pub struct Param<'a> {
    pub spec: &'a ParamSpec,
    pub ty: Portable,
}

impl<'a> Param<'a> {
    fn new(spec: &'a ParamSpec) -> Self {
        Self {
            ty: Portable::parse(spec.ty),
            spec,
        }
    }

    pub fn name(&self) -> &'static str {
        self.spec.name
    }

    pub fn optional(&self) -> bool {
        !self.spec.required
    }
}

pub struct Method<'a> {
    pub name: &'static str,
    pub canonical: &'static str,
    pub params: Vec<Param<'a>>,
}

impl Method<'_> {
    pub fn required(&self) -> usize {
        self.params.iter().filter(|p| !p.optional()).count()
    }
}

fn names_of(spec: &MethodSpec) -> impl Iterator<Item = &'static str> + '_ {
    std::iter::once(spec.name).chain(spec.aliases.iter().copied())
}

fn methods(manifest: &ApiManifest, keep: fn(&MethodSpec) -> bool) -> Vec<Method<'_>> {
    let mut seen = BTreeSet::new();

    manifest
        .chart_methods
        .iter()
        .filter(|spec| keep(spec))
        .flat_map(|spec| names_of(spec).map(move |name| (name, spec)))
        .filter(|(name, _)| seen.insert(*name))
        .map(|(name, spec)| Method {
            name,
            canonical: spec.name,
            params: spec.params.iter().map(Param::new).collect(),
        })
        .collect()
}

pub fn dispatched(manifest: &ApiManifest) -> Vec<Method<'_>> {
    methods(manifest, |spec| spec.dispatch)
}

pub fn every_method(manifest: &ApiManifest) -> Vec<Method<'_>> {
    methods(manifest, |_| true)
}

pub fn families(manifest: &ApiManifest) -> Vec<(&str, Vec<&str>)> {
    let Some(map) = manifest.families.as_object() else {
        return Vec::new();
    };

    map.iter()
        .map(|(name, family)| (name.as_str(), variant_names(family)))
        .collect()
}

fn variant_names(family: &serde_json::Value) -> Vec<&str> {
    let mut names: Vec<&str> = family
        .get("variants")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .flat_map(|variant| {
            let key = variant.get("key").and_then(|k| k.as_str());

            let aliases = variant
                .get("aliases")
                .and_then(|a| a.as_array())
                .into_iter()
                .flatten()
                .filter_map(|a| a.as_str());

            key.into_iter().chain(aliases)
        })
        .collect();

    names.sort_unstable();
    names.dedup();
    names
}

pub fn camel(snake: &str) -> String {
    let mut out = String::with_capacity(snake.len());
    let mut upper = false;

    for ch in snake.chars() {
        if ch == '_' {
            upper = !out.is_empty();
            continue;
        }

        if upper {
            out.extend(ch.to_uppercase());
        } else {
            out.push(ch);
        }

        upper = false;
    }

    out
}

pub fn pascal(snake: &str) -> String {
    let camel = camel(snake);
    let mut chars = camel.chars();

    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

pub fn escape(word: String, reserved: &[&str]) -> String {
    if reserved.contains(&word.as_str()) {
        format!("{word}_")
    } else {
        word
    }
}

pub fn quoted(text: &str) -> String {
    serde_json::Value::String(text.to_string()).to_string()
}

const WIDTH: usize = 100;

pub struct Wrapped<'a> {
    pub indent: &'a str,
    pub head: String,
    pub items: Vec<String>,
    pub tail: String,
    pub trailing: bool,
}

impl Wrapped<'_> {
    pub fn render(&self) -> String {
        let line = format!(
            "{}{}{}{}",
            self.indent,
            self.head,
            self.items.join(", "),
            self.tail
        );

        if line.chars().count() <= WIDTH || self.items.is_empty() {
            return line;
        }

        let inner = format!("{}    ", self.indent);
        let mut body: Vec<String> = self
            .items
            .iter()
            .map(|item| format!("{inner}{item}"))
            .collect();

        if self.trailing {
            if let Some(last) = body.last_mut() {
                last.push(',');
            }
        }

        format!(
            "{indent}{head}\n{body}\n{indent}{tail}",
            indent = self.indent,
            head = self.head,
            body = body.join(",\n"),
            tail = self.tail,
        )
    }
}
