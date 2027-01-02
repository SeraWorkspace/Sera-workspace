use std::collections::BTreeSet;

use super::baseline::Baseline;
use super::catalog::Family;
use super::metric::{claim, Gauge, Metric, Verdict};
use super::scene::Scene;
use super::suite::{Bench, Depth, Run, Suite, Tally};

pub const SCENES: &str = "scenes";

const DEMO: &str = "demo";
const RECORD: &str = "record it with SERA_AUDIT_BLESS=scenes";
const SOURCE: &str = "tests/audit/baseline/scenes.json";

claim!("snapshot.scene", "bool", Gauge::Holds(Verdict::Fail),
    "a chart draws the same elements, text, colours, bounds and data as in the committed baseline",
    SOURCE);
claim!("snapshot.stable", "bool", Gauge::Holds(Verdict::Fail),
    "the same input renders the same chart twice",
    "core/audit/snapshot.rs");
claim!("snapshot.recorded", "bool", Gauge::Holds(Verdict::Fail),
    "every variant has a readable entry in the committed baseline",
    SOURCE);
claim!("snapshot.present", "bool", Gauge::Holds(Verdict::Fail),
    "no family or variant of the committed baseline disappears, and the baseline is readable",
    SOURCE);

inventory::submit! {
    Suite {
        id: SCENES,
        covers: "normalised drawing of every variant against the committed baseline",
        run: Run::Family(scenes),
    }
}

inventory::submit! {
    Suite {
        id: "presence",
        covers: "families and variants of the committed baseline still exist",
        run: Run::Catalog(presence),
    }
}

fn told(changes: &[String]) -> Result<(), String> {
    match changes.is_empty() {
        true => Ok(()),
        false => Err(changes.join("; ")),
    }
}

fn compare(at: (&str, &str), old: Result<Scene, String>, new: &Scene, tally: &mut Tally) {
    let changes = old.as_ref().map(|old| old.changes(new));
    let recorded = old.as_ref().map(|_| ()).map_err(|e| format!("{e}, {RECORD}"));

    tally.holds(at, "snapshot.recorded", recorded);

    if let Ok(changes) = changes {
        tally.holds(at, "snapshot.scene", told(&changes));
    }
}

fn scenes(bench: &Bench, tally: &mut Tally) {
    let baseline = Baseline::load(SCENES).unwrap_or_default();

    for (variant, demo) in bench.every() {
        let at = (variant.key.as_str(), DEMO);
        let key = format!("{}/{}", bench.family.name, variant.key);

        let (first, second) = match (bench.render(demo), bench.render(demo)) {
            (Ok(first), Ok(second)) => (first, second),
            (Err(e), _) | (_, Err(e)) => {
                tally.holds(at, "snapshot.stable", Err(e));
                continue;
            }
        };

        let scene = Scene::of(&first);

        tally.holds(at, "snapshot.stable", told(&scene.differences(&Scene::of(&second))));
        compare(at, baseline.get(&key), &scene, tally);

        tally.records.insert(key, serde_json::to_value(&scene).unwrap_or_default());
    }
}

fn presence(families: &[Family], _: Depth, tally: &mut Tally) {
    let live: BTreeSet<String> = families
        .iter()
        .flat_map(|f| f.variants.iter().map(move |v| format!("{}/{}", f.name, v.key)))
        .collect();

    let baseline = Baseline::load(SCENES);

    tally.holds(
        ("*", "catalog"),
        "snapshot.present",
        baseline.as_ref().map(|_| ()).map_err(String::clone),
    );

    for key in baseline.unwrap_or_default().entries.keys() {
        let present = live
            .contains(key)
            .then_some(())
            .ok_or_else(|| "in the baseline but no longer registered".to_string());

        tally.holds((key, "catalog"), "snapshot.present", present);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::super::metric::judge;
    use super::*;

    const PAGE: &str = "<svg><rect data-idx=\"0\" fill=\"#ff0000\"/><text>a</text></svg>";

    fn failing(old: &str, new: &str) -> Vec<String> {
        let mut tally = Tally::default();

        compare(("basic", DEMO), Ok(Scene::of(old)), &Scene::of(new), &mut tally);
        tally.findings.into_iter().map(|f| f.metric).collect()
    }

    #[test]
    fn the_same_drawing_passes() {
        assert!(failing(PAGE, PAGE).is_empty());
    }

    #[test]
    fn a_changed_drawing_fails() {
        assert_eq!(failing(PAGE, &PAGE.replace("ff0000", "00ff00")), ["snapshot.scene"]);
    }

    #[test]
    fn a_variant_that_cannot_be_compared_fails() {
        let baseline = Baseline::new(BTreeMap::from([
            ("bar/old".to_string(), serde_json::json!({"marks": 3})),
        ]));

        for key in ["bar/new", "bar/old"] {
            let mut tally = Tally::default();

            compare((key, DEMO), baseline.get(key), &Scene::of(PAGE), &mut tally);

            assert_eq!(tally.findings.len(), 1, "{key}");
            assert_eq!(tally.findings[0].metric, "snapshot.recorded");
            assert_eq!(judge(&tally.findings[0].metric, 0.0), Verdict::Fail);
        }
    }

    #[test]
    fn a_recorded_scene_reads_back_the_same() {
        let scene = Scene::of(PAGE);
        let entries = BTreeMap::from([
            ("bar/basic".to_string(), serde_json::to_value(&scene).unwrap()),
        ]);
        let text = Baseline::new(entries).text();
        let mut tally = Tally::default();

        compare(
            ("basic", DEMO),
            Baseline::parse(&text).unwrap().get("bar/basic"),
            &scene,
            &mut tally,
        );

        assert!(tally.findings.is_empty());
    }
}
