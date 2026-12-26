use serde_json::{Map, Value};

use crate::bindings::chart_methods::census;

use super::methods::{self, Method};
use super::metric::{claim, Gauge, Metric, Verdict};
use super::scale;
use super::scene::{Change, Scene};
use super::suite::{Bench, Run, Suite, Tally};
use super::traits::Subject;

pub struct Setting {
    pub kwargs: &'static str,
    pub method: &'static str,
    pub args: &'static str,
    pub on: &'static [&'static str],
    pub visual: bool,
}

inventory::collect!(Setting);

macro_rules! setting {
    ($kwargs:literal => $method:literal, $args:literal) => {
        $crate::core::audit::equivalence::setting!(@ $kwargs, $method, $args, [], false);
    };
    (visual $kwargs:literal => $method:literal, $args:literal) => {
        $crate::core::audit::equivalence::setting!(@ $kwargs, $method, $args, [], true);
    };
    ($kwargs:literal => $method:literal, $args:literal, on = [$($on:literal),*]) => {
        $crate::core::audit::equivalence::setting!(@ $kwargs, $method, $args, [$($on),*], false);
    };
    (@ $kwargs:literal, $method:literal, $args:literal, [$($on:literal),*], $visual:literal) => {
        inventory::submit! {
            $crate::core::audit::equivalence::Setting {
                kwargs: $kwargs,
                method: $method,
                args: $args,
                on: &[$($on),*],
                visual: $visual,
            }
        }
    };
}

pub(crate) use setting;

claim!("equiv.setting", "bool", Gauge::Holds(Verdict::Fail),
    "a builder parameter and the chart method of the same setting give the same chart",
    "services/plot/chart_input/html.rs");
claim!("equiv.kwarg", "bool", Gauge::Holds(Verdict::Fail),
    "passing a chart method to the builder as a parameter equals calling it on the chart",
    "bindings/fn_registry.rs");
claim!("equiv.short", "bool", Gauge::Holds(Verdict::Fail),
    "the short form of a method parameter (true, or its only value) equals the full form",
    "bindings/fn_registry.rs");
claim!("equiv.alias", "bool", Gauge::Holds(Verdict::Fail),
    "every alias of a chart method gives the same chart as its canonical name",
    "bindings/method_registry.rs");

inventory::submit! {
    Suite {
        id: "equivalence",
        claims: &["equiv.setting", "equiv.kwarg", "equiv.short", "equiv.alias"],
        covers: "a setting given as a parameter, as a method or through an alias gives one result",
        run: Run::Family(equivalent),
    }
}

fn same(expected: &str, actual: &str) -> Result<(), String> {
    if census::normalize(expected) == census::normalize(actual) {
        return Ok(());
    }

    let notes: Vec<String> = Scene::of(expected)
        .changes(&Scene::of(actual))
        .into_iter()
        .map(|change| match change {
            Change::Drawn(note) | Change::Code(note) => note,
        })
        .collect();

    match notes.is_empty() {
        true => Ok(()),
        false => Err(notes.join("; ")),
    }
}

pub(super) fn merged(demo: &str, extra: &str) -> Option<String> {
    let mut base: Map<String, Value> = serde_json::from_str(demo).ok()?;
    let extra: Map<String, Value> = serde_json::from_str(extra).ok()?;

    base.extend(extra);
    Some(Value::Object(base).to_string())
}

fn short_form(method: &Method) -> Option<Value> {
    let args: Map<String, Value> = serde_json::from_str(&method.args).ok()?;

    match args.len() {
        0 => Some(Value::Bool(true)),
        1 => args.into_iter().next().map(|(_, value)| value).filter(|v| !v.is_boolean()),
        _ => None,
    }
}

struct Trial<'a> {
    bench: &'a Bench<'a>,
    demo: &'a str,
    html: &'a str,
}

impl Trial<'_> {
    fn called(&self, name: &str, args: &str) -> Result<String, String> {
        methods::apply(self.html, name, args)
    }

    fn settle(&self, json: Option<String>, name: &str, args: &str) -> Result<(), String> {
        let json = json.ok_or("the parameters are not a JSON object")?;

        same(&self.called(name, args)?, &self.bench.render(&json)?)
    }

    fn method(&self, at: &str, method: &Method, tally: &mut Tally) {
        let at = (at, method.name);
        let full: Value = serde_json::from_str(&method.args).unwrap_or_default();
        let as_kwarg = |value: Value| Some(scale::with(self.demo, method.name, value));

        tally.holds(at, "equiv.kwarg", self.settle(as_kwarg(full), method.name, &method.args));

        if let Some(short) = short_form(method) {
            tally.holds(
                at,
                "equiv.short",
                self.settle(as_kwarg(short), method.name, &method.args),
            );
        }

    }

    fn aliases(&self, at: &str, method: &Method, tally: &mut Tally) {
        let at = (at, method.name);

        let Ok(canonical) = self.called(method.name, &method.args) else {
            return;
        };

        for alias in method.aliases {
            let result = self
                .called(alias, &method.args)
                .and_then(|out| same(&canonical, &out))
                .map_err(|e| format!("`{alias}`: {e}"));

            tally.holds(at, "equiv.alias", result);
        }
    }

    fn setting(&self, at: &str, setting: &Setting, tally: &mut Tally) {
        let json = merged(self.demo, setting.kwargs);
        let result = self.settle(json, setting.method, setting.args);

        let result = result.map_err(|e| format!("{}: {e}", setting.kwargs));

        tally.holds((at, setting.method), "equiv.setting", result);
    }
}

fn equivalent(bench: &Bench, tally: &mut Tally) {
    let methods = methods::methods();

    for (variant, demo) in bench.sampled() {
        let Ok(html) = bench.render(demo) else {
            continue;
        };

        let steady = bench.render(demo).is_ok_and(|again| same(&html, &again).is_ok());

        if !steady {
            continue;
        }

        let trial = Trial { bench, demo, html: &html };
        let subject = Subject { family: bench.family, html: &html };

        for method in methods.iter().filter(|m| subject.fits(m.on)) {
            trial.method(&variant.key, method, tally);

            if variant.default {
                trial.aliases(&variant.key, method, tally);
            }
        }

        for setting in inventory::iter::<Setting>().filter(|s| !s.visual && subject.fits(s.on)) {
            trial.setting(&variant.key, setting, tally);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_charts_that_differ_only_by_their_counter_ids_are_the_same() {
        assert!(same("<svg id=\"spp1\"/>", "<svg id=\"spp2\"/>").is_ok());
        assert!(same("<svg><rect/></svg>", "<svg/>").unwrap_err().contains("rect 1 -> 0"));
    }

    #[test]
    fn a_method_without_arguments_is_switched_on_with_true() {
        let method = |args: &str| Method {
            name: "m",
            aliases: &[],
            args: args.to_string(),
            on: &[],
            shows: "",
        };

        assert_eq!(short_form(&method("{}")), Some(Value::Bool(true)));
        assert_eq!(short_form(&method(r#"{"px":3}"#)), Some(serde_json::json!(3)));
        assert_eq!(short_form(&method(r#"{"a":1,"b":2}"#)), None);
    }
}
