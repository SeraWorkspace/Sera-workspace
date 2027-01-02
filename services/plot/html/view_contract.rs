use crate::bindings::{alias_registry, fn_registry};
use crate::plot::chart_demo_registry::kwargs_to_json;
use serde_json::{json, Value};

const PAINT: &str = "#123456";

fn page(family: &str, variant: &str, extra: &[(&str, Value)]) -> Option<String> {
    let kwargs = crate::demo_kwargs(family, variant)?;
    let entry = fn_registry::find(&alias_registry::resolve_call_target(family))?;
    let mut input: Value = serde_json::from_str(&kwargs_to_json(kwargs)).ok()?;

    for (key, value) in extra {
        input[*key] = value.clone();
    }

    let html = fn_registry::invoke(entry, &input.to_string());

    html.contains("class=\"c3w\"").then_some(html)
}

fn variants() -> Vec<(String, String)> {
    let registry = crate::chart_variants();
    let families = registry.as_object().cloned().unwrap_or_default();

    families
        .into_iter()
        .flat_map(|(family, entry)| {
            let keys = entry["variants"].as_array().cloned().unwrap_or_default();

            keys.into_iter().filter_map(move |variant| {
                let key = variant["key"].as_str()?;

                Some((family.clone(), key.to_string()))
            })
        })
        .collect()
}

fn background(html: &str) -> &str {
    html.split(",BG='").nth(1).and_then(|rest| rest.split('\'').next()).unwrap_or("missing")
}

#[test]
fn a_3d_chart_paints_a_background_only_when_the_caller_asks_for_one() {
    let mut seen = 0;

    for (family, variant) in variants() {
        let Some(plain) = page(&family, &variant, &[]) else {
            continue;
        };

        let asked = page(&family, &variant, &[("background", json!(PAINT))]).expect("same family");

        assert_eq!(background(&plain), "transparent", "{family}/{variant}");
        assert_eq!(background(&asked), PAINT, "{family}/{variant}");

        seen += 1;
    }

    assert!(seen > 300, "only {seen} 3D variants were checked");
}

#[test]
fn every_input_moves_the_camera_through_the_shared_limit() {
    let html = page("bar_3d", "basic", &[]).expect("bar_3d");

    assert_eq!(html.matches("zoomBy(").count(), 8);
    assert_eq!(html.matches("zoom=Math.m").count(), 1);
    assert!(html.contains("var far=zoom0*(UNBOUND?5:1);"));
}
