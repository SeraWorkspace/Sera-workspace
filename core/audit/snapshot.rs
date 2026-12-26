use std::collections::BTreeSet;

use super::baseline::Baseline;
use super::catalog::Family;
use super::metric::{claim, Gauge, Metric, Verdict};
use super::scene::{Change, Scene};
use super::suite::{Bench, Depth, Run, Suite, Tally};

pub const SCENES: &str = "scenes";

const DEMO: &str = "demo";
const SOURCE: &str = "tests/audit/baseline/scenes.json";

claim!("snapshot.scene", "bool", Gauge::Holds(Verdict::Fail),
    "a chart draws the same elements, text, colours, bounds and data as in the committed baseline",
    SOURCE);
claim!("snapshot.code", "bool", Gauge::Holds(Verdict::Warn),
    "the embedded script and stylesheet are the ones of the committed baseline",
    SOURCE);
claim!("snapshot.stable", "bool", Gauge::Holds(Verdict::Fail),
    "the same input renders the same chart twice",
    "core/audit/snapshot.rs");
claim!("snapshot.recorded", "bool", Gauge::Holds(Verdict::Warn),
    "every variant has an entry in the committed baseline",
    SOURCE);
claim!("snapshot.present", "bool", Gauge::Holds(Verdict::Fail),
    "no family or variant of the committed baseline disappears, and the baseline is readable",
    SOURCE);

inventory::submit! {
    Suite {
        id: SCENES,
        claims: &["snapshot.scene", "snapshot.code", "snapshot.stable", "snapshot.recorded"],
        covers: "normalised drawing of every variant against the committed baseline",
        run: Run::Family(scenes),
    }
}

inventory::submit! {
    Suite {
        id: "presence",
        claims: &["snapshot.present"],
        covers: "families and variants of the committed baseline still exist",
        run: Run::Catalog(presence),
    }
}

fn drawn(change: &Change) -> Option<&str> {
    match change {
        Change::Drawn(note) => Some(note),
        Change::Code(_) => None,
    }
}

fn code(change: &Change) -> Option<&str> {
    match change {
        Change::Code(note) => Some(note),
        Change::Drawn(_) => None,
    }
}

fn any(change: &Change) -> Option<&str> {
    drawn(change).or_else(|| code(change))
}

fn told(changes: &[Change], pick: fn(&Change) -> Option<&str>) -> Result<(), String> {
    let notes: Vec<&str> = changes.iter().filter_map(pick).collect();

    match notes.is_empty() {
        true => Ok(()),
        false => Err(notes.join("; ")),
    }
}

fn compare(at: (&str, &str), old: Option<Scene>, new: &Scene, tally: &mut Tally) {
    let Some(old) = old else {
        let missing = "no baseline entry, record it with SERA_AUDIT_BLESS=scenes";

        tally.holds(at, "snapshot.recorded", Err(missing.to_string()));
        return;
    };

    let changes = old.changes(new);

    tally.holds(at, "snapshot.recorded", Ok(()));
    tally.holds(at, "snapshot.scene", told(&changes, drawn));
    tally.holds(at, "snapshot.code", told(&changes, code));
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

        tally.holds(at, "snapshot.stable", told(&scene.changes(&Scene::of(&second)), any));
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
    use super::*;

    const PAGE: &str = "<svg><rect data-idx=\"0\" fill=\"#ff0000\"/><text>a</text></svg>";

    fn failing(old: &str, new: &str) -> Vec<String> {
        let mut tally = Tally::default();

        compare(("basic", DEMO), Some(Scene::of(old)), &Scene::of(new), &mut tally);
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
    fn a_variant_without_a_baseline_is_reported() {
        let mut tally = Tally::default();

        compare(("new", DEMO), None, &Scene::of(PAGE), &mut tally);

        assert_eq!(tally.findings[0].metric, "snapshot.recorded");
    }
}
