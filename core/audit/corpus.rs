use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;

use super::catalog::{self, Family, Variant};
use crate::bindings::chart_methods::census;
use crate::bindings::{fn_registry, method_registry};

pub const CASES: &str = "cases.tsv";
pub const OUTPUTS: &str = "outputs";

struct Export(&'static str, &'static str, fn(String) -> String);

const EXPORTS: [Export; 2] = [
    Export("svg", "@svg", svg),
    Export("info", "@info", info),
];

const CHAIN: [(&str, &str); 8] = [
    ("title", r#"{"text":"Été — 東京"}"#),
    ("show_grid", "{}"),
    ("show_legend", "{}"),
    ("set_bg", r##"{"color":"#f8fafc"}"##),
    ("palette", r##"{"colors":[15680580,2278750]}"##),
    ("border_radius", r#"{"px":14}"#),
    ("zoom", "{}"),
    ("watermark", r#"{"text":"Sera plot"}"#),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Step(pub String, pub String);

#[derive(Clone, Debug, PartialEq)]
pub struct Case {
    pub id: String,
    pub function: String,
    pub args: String,
    pub steps: Vec<Step>,
}

impl Case {
    fn new(id: String, function: &str, args: &str) -> Case {
        Case {
            id,
            function: function.to_string(),
            args: args.to_string(),
            steps: Vec::new(),
        }
    }

    fn then(mut self, method: &str, args: &str) -> Case {
        self.steps.push(Step(method.to_string(), args.to_string()));
        self
    }

    pub fn line(&self) -> String {
        let steps = self.steps.iter().flat_map(|Step(method, args)| [method, args]);

        [&self.id, &self.function, &self.args]
            .into_iter()
            .chain(steps)
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join("\t")
    }

    pub fn draw(&self) -> Result<String, String> {
        let entry = fn_registry::find(&self.function)
            .ok_or_else(|| format!("{} is not registered", self.function))?;

        let html = fn_registry::invoke(entry, &self.args);

        self.steps.iter().try_fold(html, |html, Step(method, args)| {
            let export = EXPORTS.iter().find(|Export(_, step, _)| step == method);

            if let Some(Export(_, _, write)) = export {
                return Ok(write(html));
            }

            method_registry::apply_by_name(&html, method, args)
                .ok_or_else(|| format!("{method} is not a chart method"))
        })
    }
}

fn svg(html: String) -> String {
    crate::Chart { html, doc_str: "" }.to_svg().unwrap_or_default()
}

fn info(html: String) -> String {
    let request = serde_json::json!({ "html": html }).to_string();

    crate::plot::utils::chart_info(&request)
}

fn compact(json: &str) -> String {
    serde_json::from_str::<Value>(json)
        .map(|value| value.to_string())
        .unwrap_or_else(|_| json.to_string())
}

fn charts(family: &Family) -> impl Iterator<Item = Case> + '_ {
    family.variants.iter().filter_map(move |Variant { key, demo, .. }| {
        let args = compact(demo.as_deref()?);

        Some(Case::new(format!("chart.{}.{key}", family.name), &family.builder, &args))
    })
}

fn chained(family: &Family) -> Option<Case> {
    let args = compact(family.default_variant()?.demo.as_deref()?);
    let chart = Case::new(format!("chain.{}", family.name), &family.builder, &args);

    Some(CHAIN.iter().fold(chart, |case, (method, args)| case.then(method, args)))
}

fn exported(family: &Family) -> Vec<Case> {
    let demo = family.default_variant().and_then(|variant| variant.demo.as_deref());

    let Some(args) = demo.map(compact) else {
        return Vec::new();
    };

    EXPORTS
        .iter()
        .map(|Export(name, step, _)| {
            Case::new(format!("{name}.{}", family.name), &family.builder, &args)
                .then("set_bg", r##"{"color":"#f8fafc"}"##)
                .then(step, "{}")
        })
        .collect()
}

fn methods(families: &[Family]) -> Vec<Case> {
    let bases: Vec<(&str, &str, String)> = census::Group::ALL
        .iter()
        .filter_map(|group| census::BASES.iter().find(|base| base.2 == *group))
        .filter_map(|base| {
            let family = families.iter().find(|f| f.name == base.0)?;
            let demo = catalog::demo_json(base.0, base.1)?;

            Some((base.0, family.builder.as_str(), compact(&demo)))
        })
        .collect();

    census::methods()
        .into_iter()
        .filter_map(|doc| Some((doc.name, census::sample_args(doc)?)))
        .flat_map(|(method, sample)| {
            bases
                .iter()
                .map(|(base, builder, args)| {
                    Case::new(format!("method.{method}.{base}"), builder, args)
                        .then(method, &sample)
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

pub fn cases() -> Vec<Case> {
    let families = catalog::families();
    let families: Vec<Family> = families.into_iter().filter(|f| f.resolved).collect();

    let mut cases: Vec<Case> = families.iter().flat_map(charts).collect();

    cases.extend(families.iter().filter_map(chained));
    cases.extend(families.iter().flat_map(exported));
    cases.extend(methods(&families));
    cases
}

pub fn write(folder: &Path) -> io::Result<usize> {
    let outputs = folder.join(OUTPUTS);
    let cases = cases();
    let lines: Vec<String> = cases.iter().map(|case| case.line() + "\n").collect();

    fs::create_dir_all(&outputs)?;
    fs::write(folder.join(CASES), lines.concat())?;

    for case in &cases {
        match case.draw() {
            Ok(html) => fs::write(outputs.join(format!("{}.html", case.id)), html)?,
            Err(error) => fs::write(outputs.join(format!("{}.error", case.id)), error)?,
        }
    }

    Ok(cases.len())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_variant_with_a_demo_has_a_case() {
        let ids: BTreeSet<String> = cases().into_iter().map(|case| case.id).collect();

        let missing: Vec<String> = catalog::families()
            .iter()
            .filter(|f| f.resolved)
            .flat_map(|f| {
                f.variants
                    .iter()
                    .filter(|v| v.demo.is_some())
                    .map(move |v| format!("chart.{}.{}", f.name, v.key))
            })
            .filter(|id| !ids.contains(id))
            .collect();

        assert!(missing.is_empty(), "{missing:?}");
    }

    #[test]
    fn ids_are_unique_and_every_line_has_a_function_and_pairs_of_steps() {
        let cases = cases();
        let ids: BTreeSet<String> = cases.iter().map(|case| case.id.to_lowercase()).collect();

        assert_eq!(ids.len(), cases.len());

        for case in &cases {
            let line = case.line();
            let fields = line.split('\t').count();

            assert_eq!(fields, 3 + 2 * case.steps.len(), "{}", case.id);
            assert!(!line.contains('\n'), "{}", case.id);
        }
    }

    #[test]
    fn the_chain_uses_registered_methods() {
        for (method, _) in CHAIN {
            assert!(method_registry::find(method).is_some(), "{method}");
        }
    }
}
