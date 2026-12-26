use std::collections::BTreeMap;

use crate::bindings::chart_methods::census;
use crate::bindings::method_registry;
use crate::doc_registry::FnDoc;

use super::catalog::Family;
use super::metric::{claim, Gauge, Metric, Verdict};
use super::runner;
use super::signature::Signature;
use super::suite::{Bench, Depth, Run, Suite, Tally};
use super::traits::{self, Subject};

pub struct MethodCase {
    pub name: &'static str,
    pub on: &'static [&'static str],
    pub shows: &'static str,
    pub args: &'static str,
}

inventory::collect!(MethodCase);

claim!("method.safe", "bool", Gauge::Holds(Verdict::Fail),
    "a chart method never panics, empties the chart, breaks its markup or leaks NaN",
    "core/audit/methods.rs");
claim!("method.edits", "bool", Gauge::Holds(Verdict::Fail),
    "a chart method edits every chart that has what the method works on",
    "core/audit/methods.rs");
claim!("method.sampled", "bool", Gauge::Holds(Verdict::Fail),
    "every dispatchable chart method has arguments the audit can call it with",
    "core/audit/methods.rs");
claim!("method.used", "bool", Gauge::Holds(Verdict::Fail),
    "every chart method applies to at least one variant, and names only registered chart traits",
    "core/audit/methods.rs");

inventory::submit! {
    Suite {
        id: "methods",
        claims: &["method.safe", "method.edits"],
        covers: "every chart method alone on every variant it applies to: output edited and intact",
        run: Run::Family(alone),
    }
}

inventory::submit! {
    Suite {
        id: "method_catalog",
        claims: &["method.sampled", "method.used"],
        covers: "every dispatchable chart method is callable by the audit and has a chart to act on",
        run: Run::Catalog(reach),
    }
}

pub struct Method {
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    pub args: String,
    pub on: &'static [&'static str],
    pub shows: &'static str,
}

fn case(name: &str) -> Option<&'static MethodCase> {
    inventory::iter::<MethodCase>().find(|c| c.name == name)
}

fn args(doc: &FnDoc) -> Option<String> {
    let declared = case(doc.name).map(|c| c.args).filter(|args| !args.is_empty());

    match declared {
        Some(args) => Some(args.to_string()),
        None => census::sample_args(doc),
    }
}

fn method(doc: &'static FnDoc) -> Option<Method> {
    let case = case(doc.name);

    Some(Method {
        name: doc.name,
        aliases: doc.aliases,
        args: args(doc)?,
        on: case.map_or(&[], |c| c.on),
        shows: case.map_or("", |c| c.shows),
    })
}

pub fn methods() -> Vec<Method> {
    census::methods().into_iter().filter_map(method).collect()
}

pub fn apply(html: &str, name: &str, args: &str) -> Result<String, String> {
    runner::guard(|| method_registry::apply_by_name(html, name, args))?
        .ok_or_else(|| format!("`{name}` is not dispatchable"))
}

struct Health(bool, usize, usize);

impl Health {
    fn of(html: &str) -> Health {
        let signature = Signature::of(html);

        Health(signature.xml_error.is_none(), signature.non_finite.len(), html.trim().len())
    }

    fn after(&self, html: &str) -> Result<(), String> {
        let signature = Signature::of(html);

        if html.trim().is_empty() {
            return Err("the chart is empty afterwards".to_string());
        }

        if let (true, Some(error)) = (self.0, &signature.xml_error) {
            return Err(format!("the markup is broken afterwards: {error}"));
        }

        match signature.non_finite.len() > self.1 {
            true => Err(format!("leaks {}", signature.non_finite.join(", "))),
            false => Ok(()),
        }
    }
}

fn judge(
    at: (&str, &str),
    subject: &Subject,
    health: &Health,
    method: &Method,
    tally: &mut Tally,
) {
    let out = match apply(subject.html, method.name, &method.args) {
        Ok(out) => out,
        Err(e) => {
            tally.holds(at, "method.safe", Err(e));
            return;
        }
    };

    let edited = out != subject.html;

    if edited {
        tally.holds(at, "method.safe", health.after(&out));
    }

    if subject.fits(method.on) {
        let result = edited
            .then_some(())
            .ok_or_else(|| format!("{}({}) leaves the chart untouched", method.name, method.args));

        tally.holds(at, "method.edits", result);
    }
}

fn alone(bench: &Bench, tally: &mut Tally) {
    let methods = methods();

    for (variant, demo) in bench.sampled() {
        let Ok(html) = bench.render(demo) else {
            continue;
        };

        let health = Health::of(&html);

        let subject = Subject {
            family: bench.family,
            html: &html,
        };

        for method in &methods {
            judge((&variant.key, method.name), &subject, &health, method, tally);
        }
    }
}

fn reach(families: &[Family], depth: Depth, tally: &mut Tally) {
    for doc in census::methods() {
        let sampled = args(doc)
            .map(|_| ())
            .ok_or_else(|| "a parameter type has no sample, declare args = \"...\"".to_string());

        tally.holds(("*", doc.name), "method.sampled", sampled);
    }

    for case in inventory::iter::<MethodCase>() {
        for name in case.on.iter().flat_map(|wanted| wanted.split('|')) {
            let known = traits::find(name.trim())
                .map(|_| ())
                .ok_or_else(|| format!("`{name}` is not a registered chart trait"));

            tally.holds(("*", case.name), "method.used", known);
        }
    }

    let methods = methods();
    let mut reached: BTreeMap<&str, usize> = methods.iter().map(|m| (m.name, 0)).collect();

    for family in families {
        let bench = Bench { family, depth };

        for (_, demo) in bench.sampled() {
            let Ok(html) = bench.render(demo) else {
                continue;
            };

            let subject = Subject { family, html: &html };

            for method in methods.iter().filter(|m| subject.fits(m.on)) {
                *reached.entry(method.name).or_default() += 1;
            }
        }
    }

    for (name, count) in reached {
        let used = (count > 0)
            .then_some(())
            .ok_or_else(|| "no variant has what this method works on".to_string());

        tally.holds(("*", name), "method.used", used);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "<html><head></head><body><svg viewBox=\"0 0 9 9\"><rect data-idx=\"0\" width=\"4\" height=\"4\"/></svg></body></html>";

    fn verdicts(name: &'static str, args: &str, on: &'static [&'static str]) -> Vec<String> {
        let families = crate::core::audit::catalog::families();
        let family = families.iter().find(|f| f.name == "bar").expect("bar is registered");
        let subject = Subject { family, html: PAGE };
        let mut tally = Tally::default();

        let method = Method {
            name,
            aliases: &[],
            args: args.to_string(),
            on,
            shows: "",
        };

        judge(("basic", name), &subject, &Health::of(PAGE), &method, &mut tally);
        tally.findings.into_iter().map(|f| f.metric).collect()
    }

    #[test]
    fn a_method_that_leaves_the_chart_untouched_fails_only_where_it_applies() {
        assert_eq!(verdicts("orient3d", r#"{"mode":"iso"}"#, &[]), ["method.edits"]);
        assert!(verdicts("orient3d", r#"{"mode":"iso"}"#, &["3d"]).is_empty());
    }

    #[test]
    fn a_method_that_breaks_the_markup_is_unsafe() {
        assert!(Health::of(PAGE).after(&PAGE.replace("</svg>", "</g>")).is_err());
        assert!(Health::of(PAGE).after(&PAGE.replace("width=\"4\"", "width=\"NaN\"")).is_err());
        assert!(Health::of(PAGE).after(PAGE).is_ok());
    }

    #[test]
    fn an_unknown_method_is_unsafe() {
        assert_eq!(verdicts("not_a_method", "{}", &[]), ["method.safe"]);
    }
}
