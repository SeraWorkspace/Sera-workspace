use std::collections::BTreeSet;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::sync::OnceLock;

use crate::bindings::chart_methods::census;
use crate::bindings::{chart_ffi, method_registry};
use crate::doc_registry;

use super::catalog::Family;
use super::methods::{self, MethodCase};
use super::metric::{claim, Gauge, Metric, Verdict};
use super::suite::{Bench, Depth, Run, Suite, Tally};

pub struct Surface {
    pub language: &'static str,
    pub sources: &'static [&'static str],
    pub entry_points: &'static [&'static str],
}

inventory::collect!(Surface);

const VALUE: &str = "value";

const NATIVE: &[&str] = &[
    "sera_call",
    "sera_list",
    "sera_version",
    "sera_params_json",
    "sera_required_params_json",
    "sera_chart_variants_json",
    "sera_chart_themes_json",
    "sera_docs_json",
    "sera_chart_from_html",
    "sera_chart_html",
    "sera_chart_call",
    "sera_chart_methods_json",
    "sera_chart_to_svg",
    "sera_pulse_call",
];

inventory::submit! {
    Surface {
        language: "cpp",
        sources: &[
            include_str!("../../v2/cpp/include/seraplot.g.h"),
            include_str!("../../v2/cpp/include/chart.hpp"),
        ],
        entry_points: NATIVE,
    }
}

inventory::submit! {
    Surface {
        language: "csharp",
        sources: &[
            include_str!("../../v2/csharp/SeraPlot/SeraPlot.g.cs"),
            include_str!("../../v2/csharp/SeraPlot/Chart.cs"),
            include_str!("../../v2/csharp/SeraPlot/PulseApi.cs"),
        ],
        entry_points: NATIVE,
    }
}

inventory::submit! {
    Surface {
        language: "java",
        sources: &[
            include_str!("../../v2/java/src/main/java/io/github/feur25/seraplot/SeraPlotNative.java"),
        ],
        entry_points: NATIVE,
    }
}

const WASM: &[&str] = &[
    "applyChartMethod",
    "call",
    "chartMethods",
    "chartThemes",
    "chartVariants",
    "docs",
    "list",
    "params",
    "requiredParams",
    "version",
];

claim!("binding.symbol", "bool", Gauge::Holds(Verdict::Fail),
    "every native symbol a language wrapper declares is exported by the library",
    "bindings/codegen");
claim!("binding.entry_point", "bool", Gauge::Holds(Verdict::Fail),
    "every language reaches the calls that give access to all charts, variants and methods",
    "bindings/codegen");
claim!("binding.family", "bool", Gauge::Holds(Verdict::Fail),
    "every family draws the same chart through the C ABI, by its name and by its aliases",
    "bindings/chart_ffi.rs");
claim!("binding.method", "bool", Gauge::Holds(Verdict::Fail),
    "every documented chart method is callable by name outside Python",
    "bindings/method_registry.rs");

inventory::submit! {
    Suite {
        id: "bindings",
        claims: &["binding.symbol", "binding.entry_point", "binding.method"],
        covers: "symbols and entry points of each language, methods callable by name",
        run: Run::Catalog(surfaces),
    }
}

inventory::submit! {
    Suite {
        id: "binding_families",
        claims: &["binding.family", "binding.method"],
        covers: "every variant through the C ABI against the direct call, every alias by name",
        run: Run::Family(families),
    }
}

fn words(pattern: &str, text: &str) -> BTreeSet<String> {
    regex::Regex::new(pattern)
        .expect("symbol pattern")
        .captures_iter(text)
        .map(|found| found[1].to_string())
        .collect()
}

fn adapters() -> &'static str {
    include_str!(concat!(env!("OUT_DIR"), "/adapters.rs"))
}

fn exported() -> &'static BTreeSet<String> {
    static EXPORTED: OnceLock<BTreeSet<String>> = OnceLock::new();

    EXPORTED.get_or_init(|| {
        [adapters(), include_str!("../../bindings/chart_ffi.rs")]
            .iter()
            .flat_map(|source| words(r#"extern "C" fn (\w+)"#, source))
            .collect()
    })
}

fn declared(surface: &Surface) -> BTreeSet<String> {
    surface
        .sources
        .iter()
        .flat_map(|source| words(r"\b(sera_[a-z0-9_]+|seraplot_free)\b", source))
        .collect()
}

fn held(ok: bool, problem: impl FnOnce() -> String) -> Result<(), String> {
    match ok {
        true => Ok(()),
        false => Err(problem()),
    }
}

fn judge_surface(surface: &Surface, exports: &BTreeSet<String>, tally: &mut Tally) {
    let declared = declared(surface);

    for symbol in &declared {
        let result = held(exports.contains(symbol), || format!("`{symbol}` is not exported"));

        tally.holds((surface.language, symbol), "binding.symbol", result);
    }

    for entry in surface.entry_points {
        let result = held(declared.contains(*entry), || format!("`{entry}` is not reachable"));

        tally.holds((surface.language, entry), "binding.entry_point", result);
    }
}

fn is_value(name: &str) -> bool {
    inventory::iter::<MethodCase>().any(|case| case.name == name && case.shows == VALUE)
}

fn surfaces(_: &[Family], _: Depth, tally: &mut Tally) {
    for surface in inventory::iter::<Surface>() {
        judge_surface(surface, exported(), tally);
    }

    let wasm = words(r#"js_name = "(\w+)""#, adapters());

    for entry in WASM {
        let result = held(wasm.contains(*entry), || format!("`{entry}` is not exported"));

        tally.holds(("wasm", entry), "binding.entry_point", result);
    }

    let documented = doc_registry::all_docs()
        .into_iter()
        .filter(|doc| doc.category == "chart_method" && !is_value(doc.name));

    for doc in documented {
        let result = held(method_registry::find(doc.name).is_some(), || {
            "documented, but C, C++, C#, Java and JavaScript cannot call it".to_string()
        });

        tally.holds(("*", doc.name), "binding.method", result);
    }
}

fn taken(raw: *mut c_char) -> Option<String> {
    if raw.is_null() {
        return None;
    }

    unsafe { CString::from_raw(raw) }.into_string().ok()
}

fn through_c(name: &str, json: &str) -> Option<String> {
    let (name, json) = (CString::new(name).ok()?, CString::new(json).ok()?);

    taken(unsafe { chart_ffi::sera_call(name.as_ptr(), json.as_ptr()) })
}

fn method_through_c(html: &str, method: &str, args: &str) -> Option<String> {
    let html = CString::new(html).ok()?;
    let method = CString::new(method).ok()?;
    let args = CString::new(args).ok()?;

    unsafe {
        let chart = chart_ffi::sera_chart_from_html(html.as_ptr());
        let after = chart_ffi::sera_chart_call(chart, method.as_ptr(), args.as_ptr());

        chart_ffi::sera_chart_free(chart);

        if after.is_null() {
            return None;
        }

        let raw = chart_ffi::sera_chart_html(after);
        let out = (!raw.is_null()).then(|| CStr::from_ptr(raw).to_string_lossy().into_owned());

        chart_ffi::sera_chart_free_string(raw);
        chart_ffi::sera_chart_free(after);
        out
    }
}

fn families(bench: &Bench, tally: &mut Tally) {
    let same = |a: &str, b: &str| census::normalize(a) == census::normalize(b);
    let family = bench.family;

    for (variant, demo) in bench.every() {
        let Ok(direct) = bench.render(demo) else {
            continue;
        };

        let result = match through_c(&family.name, demo) {
            Some(out) if same(&direct, &out) => Ok(()),
            Some(_) => Err("the C ABI draws another chart".to_string()),
            None => Err(format!("`{}` is unknown to the C ABI", family.name)),
        };

        tally.holds((&variant.key, "ffi"), "binding.family", result);
    }

    let Some((variant, demo)) = bench.every().find(|(v, _)| v.default) else {
        return;
    };

    let Ok(direct) = bench.render(demo) else {
        return;
    };

    for alias in &family.aliases {
        let result = held(through_c(alias, demo).is_some_and(|out| same(&direct, &out)), || {
            format!("alias `{alias}` does not give the chart of `{}`", family.name)
        });

        tally.holds((&variant.key, "alias"), "binding.family", result);
    }

    for method in methods::methods() {
        let expected = methods::apply(&direct, method.name, &method.args).ok();
        let native = method_through_c(&direct, method.name, &method.args);

        let agrees = expected.zip(native).is_some_and(|(a, b)| same(&a, &b));

        let result = held(agrees, || {
            format!("`{}` through the C ABI differs from the direct call", method.name)
        });

        tally.holds((&variant.key, method.name), "binding.method", result);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn findings(source: &'static str, exports: &[&str]) -> Vec<String> {
        let surface = Surface {
            language: "test",
            sources: Box::leak(Box::new([source])),
            entry_points: &["sera_call"],
        };

        let exports = exports.iter().map(|name| name.to_string()).collect();
        let mut tally = Tally::default();

        judge_surface(&surface, &exports, &mut tally);
        tally.findings.into_iter().map(|f| f.metric).collect()
    }

    #[test]
    fn a_wrapper_that_declares_a_missing_symbol_fails() {
        assert!(findings("char* sera_call();", &["sera_call"]).is_empty());
        assert_eq!(findings("sera_call(); sera_gone();", &["sera_call"]), ["binding.symbol"]);
    }

    #[test]
    fn a_wrapper_without_the_generic_call_fails() {
        assert_eq!(findings("sera_list();", &["sera_list"]), ["binding.entry_point"]);
    }

    #[test]
    fn an_unknown_method_gives_nothing_through_the_c_abi() {
        assert_eq!(method_through_c("<svg/>", "not_a_method", "{}"), None);
        assert_eq!(through_c("not_a_chart", "{}"), None);
    }
}
