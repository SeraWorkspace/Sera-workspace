use std::io::Write;

use serde::Serialize;

use super::chains::Chain;
use super::equivalence::{merged, Setting};
use super::methods::{self, Method};
use super::metric::{claim, Gauge, Metric, Verdict};
use super::suite::{Bench, Run, Suite};
use super::traits::Subject;

claim!("effect.visible", "bool", Gauge::Holds(Verdict::Fail),
    "a chart method changes what a browser draws, at rest or on the gesture it declares",
    "tests/audit/dom/probe.mjs");
claim!("effect.same_picture", "bool", Gauge::Holds(Verdict::Fail),
    "a chart method that only rewrites the source draws the same picture",
    "tests/audit/dom/probe.mjs");
claim!("effect.errors", "bool", Gauge::Holds(Verdict::Fail),
    "a chart method raises no script error that the plain chart does not raise",
    "tests/audit/dom/probe.mjs");
claim!("effect.chain", "bool", Gauge::Holds(Verdict::Fail),
    "every visible effect of a registered chain is still drawn at its end",
    "tests/audit/dom/probe.mjs");
claim!("effect.setting", "bool", Gauge::Holds(Verdict::Fail),
    "a setting draws the same picture as a builder parameter and as a chart method",
    "tests/audit/dom/probe.mjs");
claim!("effect.stable", "bool", Gauge::Holds(Verdict::Fail),
    "the same page draws the same picture twice",
    "tests/audit/dom/probe.mjs");
claim!("effect.control", "bool", Gauge::Holds(Verdict::Fail),
    "a script that does nothing is not counted as an effect",
    "tests/audit/dom/probe.mjs");

inventory::submit! {
    Suite {
        id: "effects",
        covers: "what a browser draws after each method, registered chain and setting",
        run: Run::Pages(pages),
    }
}

#[derive(Serialize)]
pub struct Step<'a> {
    pub name: &'a str,
    pub html: String,
}

#[derive(Default, Serialize)]
pub struct Page<'a> {
    pub kind: &'static str,
    pub variant: &'a str,
    pub case: &'a str,
    pub shows: &'a str,
    pub html: &'a str,
    pub expected: &'a str,
    pub steps: &'a [Step<'a>],
}

pub type Emit<'a> = &'a mut dyn FnMut(&Page);

fn method_page(variant: &str, html: &str, method: &Method, emit: Emit) {
    if let Ok(out) = methods::apply(html, method.name, &method.args) {
        emit(&Page {
            kind: "method",
            variant,
            case: method.name,
            shows: method.shows,
            html: &out,
            ..Page::default()
        });
    }
}

fn chain_page(variant: &str, html: &str, chain: &Chain, emit: Emit) -> Result<(), String> {
    let mut steps = Vec::new();
    let mut out = html.to_string();

    for (name, args) in chain.steps.iter().copied() {
        steps.push(Step {
            name,
            html: methods::apply(html, name, args)?,
        });

        out = methods::apply(&out, name, args)?;
    }

    emit(&Page {
        kind: "chain",
        variant,
        case: chain.id,
        html: &out,
        steps: &steps,
        ..Page::default()
    });

    Ok(())
}

fn setting_page(
    bench: &Bench,
    at: (&str, &str),
    html: &str,
    setting: &Setting,
    emit: Emit,
) -> Result<(), String> {
    let (variant, demo) = at;
    let json = merged(demo, setting.kwargs).ok_or("the parameters are not a JSON object")?;
    let expected = methods::apply(html, setting.method, setting.args)?;

    emit(&Page {
        kind: "setting",
        variant,
        case: setting.method,
        html: &bench.render(&json)?,
        expected: &expected,
        ..Page::default()
    });

    Ok(())
}

fn pages(bench: &Bench, emit: Emit) {
    let methods = methods::methods();

    for (variant, demo) in bench.sampled() {
        let variant = variant.key.as_str();

        let Ok(html) = bench.render(demo) else {
            continue;
        };

        let subject = Subject { family: bench.family, html: &html };

        emit(&Page { kind: "base", variant, html: &html, ..Page::default() });

        for method in methods.iter().filter(|m| subject.fits(m.on)) {
            method_page(variant, &html, method, emit);
        }

        for chain in inventory::iter::<Chain>().filter(|c| subject.fits(c.on)) {
            let _ = chain_page(variant, &html, chain, emit);
        }

        for setting in inventory::iter::<Setting>().filter(|s| subject.fits(s.on)) {
            let _ = setting_page(bench, (variant, demo), &html, setting, emit);
        }
    }
}

pub fn print(page: &Page) {
    let mut out = std::io::stdout().lock();

    if let Ok(line) = serde_json::to_string(page) {
        let _ = writeln!(out, "{line}");
    }
}
