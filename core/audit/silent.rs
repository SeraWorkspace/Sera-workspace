use rayon::prelude::*;

use super::catalog;
use crate::bindings::fn_registry::{find, invoke};
use crate::Chart;

struct Check(&'static str, fn(&str) -> bool, fn(&Chart) -> Chart);

const CHECKS: [Check; 3] = [
    Check("set_bg(None)", |_| true, |chart| chart.set_bg(None)),
    Check("compose", |_| true, |chart| chart.compose(chart, None)),
    Check("downsample", |family| family == "line", |chart| chart.downsample(3, "lttb")),
];

fn silent_on(family: &catalog::Family) -> Vec<String> {
    let Some(entry) = find(&family.builder) else {
        return Vec::new();
    };

    family
        .variants
        .iter()
        .filter_map(|variant| Some((&variant.key, variant.demo.as_deref()?)))
        .flat_map(|(key, demo)| {
            let chart = Chart {
                html: invoke(entry, demo),
                doc_str: "",
            };

            CHECKS
                .iter()
                .filter(|Check(_, applies, _)| applies(&family.name))
                .filter(|Check(_, _, call)| call(&chart).html == chart.html)
                .map(|Check(method, _, _)| format!("{method} on {}/{key}", family.name))
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn these_methods_change_every_chart_they_apply_to() {
    let silent: Vec<String> = catalog::families().par_iter().flat_map_iter(silent_on).collect();

    assert!(silent.is_empty(), "no effect:\n{}", silent.join("\n"));
}
