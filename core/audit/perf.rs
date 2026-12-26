use serde::{Deserialize, Serialize};

use super::baseline::Baseline;
use super::catalog::Family;
use super::metric::{claim, Gauge, Metric, Verdict};
use super::runner::{Outcome, TIERS};
use super::suite::{Run, Suite, Tally};

pub const PERF: &str = "perf";

const SOURCE: &str = "tests/audit/baseline/perf.json";
const ALLOC_FLOOR: f64 = 64.0;
const BYTE_FLOOR: f64 = 4096.0;
const POINT_FLOOR: f64 = 1.0;
const MS_FLOOR: f64 = 0.5;

claim!("perf.recorded", "bool", Gauge::Holds(Verdict::Warn),
    "every measured case has a performance record from the previous version",
    SOURCE);
claim!("perf.ms", "x", Gauge::Advisory(1.5),
    "generation time against the previous record, corrected by the pace of the whole run, advisory",
    SOURCE);
claim!("perf.size", "x", Gauge::AtMost(1.02, 1.10),
    "output size against the previous record",
    SOURCE);
claim!("perf.allocs", "x", Gauge::AtMost(1.02, 1.10),
    "number of allocations against the previous record",
    SOURCE);
claim!("perf.alloc_bytes", "x", Gauge::AtMost(1.05, 1.15),
    "bytes allocated against the previous record",
    SOURCE);
claim!("perf.peak", "x", Gauge::AtMost(1.05, 1.15),
    "peak heap against the previous record",
    SOURCE);
claim!("perf.bytes_per_point", "x", Gauge::AtMost(1.02, 1.10),
    "output bytes per data point against the previous record",
    SOURCE);

inventory::submit! {
    Suite {
        id: PERF,
        claims: &[
            "perf.recorded",
            "perf.ms",
            "perf.size",
            "perf.allocs",
            "perf.alloc_bytes",
            "perf.peak",
            "perf.bytes_per_point",
        ],
        covers: "time, size, allocations, peak and bytes per point against the previous record",
        run: Run::Outcomes(compare),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub ms: f64,
    pub size: f64,
    pub allocs: f64,
    pub alloc_bytes: f64,
    pub peak: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes_per_point: Option<f64>,
}

type Field = fn(&Entry) -> Option<f64>;

const FIELDS: [(&str, f64, Field); 6] = [
    ("perf.ms", MS_FLOOR, |e| Some(e.ms)),
    ("perf.size", BYTE_FLOOR, |e| Some(e.size)),
    ("perf.allocs", ALLOC_FLOOR, |e| Some(e.allocs)),
    ("perf.alloc_bytes", BYTE_FLOOR, |e| Some(e.alloc_bytes)),
    ("perf.peak", BYTE_FLOOR, |e| Some(e.peak)),
    ("perf.bytes_per_point", POINT_FLOOR, |e| e.bytes_per_point),
];

fn points(tier: &str) -> Option<f64> {
    TIERS.iter().find(|t| t.0 == tier).map(|t| t.1 as f64)
}

fn rounded(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

impl Entry {
    fn of(outcome: &Outcome) -> Option<Entry> {
        let record = outcome.record.as_ref()?;
        let size = record.output_bytes as f64;

        Some(Entry {
            ms: rounded(outcome.ms?),
            size,
            allocs: record.allocs as f64,
            alloc_bytes: record.alloc_bytes as f64,
            peak: record.peak_bytes as f64,
            bytes_per_point: points(&outcome.tier).map(|n| rounded(size / n)),
        })
    }

    fn against(&self, old: &Entry, pace: f64, at: (&str, &str), tally: &mut Tally) {
        for (metric, floor, field) in FIELDS {
            let (Some(now), Some(before)) = (field(self), field(old)) else {
                continue;
            };

            let expected = match metric {
                "perf.ms" => before * pace,
                _ => before,
            };

            let ratio = now.max(floor) / expected.max(floor);

            tally.check(at, metric, ratio, format!("{before} -> {now}"));
        }
    }
}

fn key(outcome: &Outcome) -> String {
    format!("{}/{}/{}", outcome.family, outcome.variant, outcome.tier)
}

fn pace(outcomes: &[Outcome], baseline: &Baseline) -> f64 {
    let mut ratios: Vec<f64> = outcomes
        .iter()
        .filter_map(|o| Entry::of(o).zip(baseline.get::<Entry>(&key(o))))
        .filter(|(_, old)| old.ms > 0.0)
        .map(|(now, old)| now.ms / old.ms)
        .collect();

    ratios.sort_by(f64::total_cmp);
    ratios.get(ratios.len() / 2).copied().unwrap_or(1.0)
}

fn compare(family: &Family, outcomes: &[Outcome], tally: &mut Tally) {
    let baseline = Baseline::load(PERF).unwrap_or_default();
    let pace = pace(outcomes, &baseline);

    for outcome in outcomes.iter().filter(|o| o.family == family.name) {
        let Some(entry) = Entry::of(outcome) else {
            continue;
        };

        let at = (outcome.variant.as_str(), outcome.tier.as_str());
        let key = key(outcome);
        let old: Option<Entry> = baseline.get(&key);

        tally.holds(at, "perf.recorded", old.map(|_| ()).ok_or_else(|| {
            "no performance record, add it with SERA_AUDIT_BLESS=perf".to_string()
        }));

        if let Some(old) = old {
            entry.against(&old, pace, at, tally);
        }

        tally.records.insert(key, serde_json::to_value(entry).unwrap_or_default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OLD: Entry = Entry {
        ms: 1.0,
        size: 20_000.0,
        allocs: 500.0,
        alloc_bytes: 90_000.0,
        peak: 50_000.0,
        bytes_per_point: Some(20.0),
    };

    fn findings(new: Entry) -> Vec<(String, Verdict)> {
        let mut tally = Tally::default();

        new.against(&OLD, 1.0, ("basic", "1k"), &mut tally);

        tally
            .findings
            .into_iter()
            .map(|f| {
                let verdict = super::super::metric::judge(&f.metric, f.value);

                (f.metric, verdict)
            })
            .collect()
    }

    #[test]
    fn the_same_numbers_pass() {
        assert!(findings(OLD).is_empty());
    }

    #[test]
    fn a_slower_chart_warns_and_never_blocks() {
        let slower = Entry { ms: 9.0, ..OLD };

        assert_eq!(findings(slower), [("perf.ms".to_string(), Verdict::Warn)]);
    }

    #[test]
    fn a_slower_machine_is_not_a_slower_chart() {
        let new = Entry { ms: 3.0, ..OLD };
        let mut tally = Tally::default();

        new.against(&OLD, 3.0, ("basic", "1k"), &mut tally);

        assert!(tally.findings.is_empty());
    }

    #[test]
    fn a_heavier_chart_blocks() {
        let heavier = Entry { size: 23_000.0, allocs: 520.0, ..OLD };

        assert_eq!(
            findings(heavier),
            [
                ("perf.size".to_string(), Verdict::Fail),
                ("perf.allocs".to_string(), Verdict::Warn),
            ]
        );
    }

    #[test]
    fn tiny_counts_do_not_turn_into_large_ratios() {
        let old = Entry { allocs: 3.0, ..OLD };
        let new = Entry { allocs: 6.0, ..OLD };
        let mut tally = Tally::default();

        new.against(&old, 1.0, ("basic", "demo"), &mut tally);

        assert!(tally.findings.is_empty());
    }
}
