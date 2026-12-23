pub mod alloc;
pub mod catalog;
pub mod contracts;
pub mod metric;
pub mod probe;
pub mod report;
pub mod runner;
pub mod scale;
pub mod signature;

pub use probe::{Phase, Probe};

use std::path::Path;
use std::time::Duration;

use catalog::Family;
use runner::{Isolate, Outcome, Sample, Tier, TIERS};

pub struct Plan<'a> {
    pub isolate: Option<&'a Path>,
    pub only: Vec<String>,
    pub scaled: bool,
}

pub fn case_args(family: &str, variant: &str, n: usize, max_points: usize) -> Vec<String> {
    vec!["--case".into(), family.into(), variant.into(), n.to_string(), max_points.to_string()]
}

pub fn case(args: &[String]) -> Option<String> {
    let at = args.iter().position(|a| a == "--case")?;
    let family = args.get(at + 1)?;
    let variant = args.get(at + 2)?;
    let n: usize = args.get(at + 3)?.parse().ok()?;
    let max_points: usize = args.get(at + 4).and_then(|m| m.parse().ok()).unwrap_or(0);
    let f = catalog::families().into_iter().find(|f| &f.name == family)?;
    let sample = runner::scaled_case(&f, variant, n, (max_points > 0).then_some(max_points))?;
    serde_json::to_string(&sample).ok()
}

fn measure(plan: &Plan, f: &Family, variant: &str, n: usize, max_points: usize, secs: u64) -> (Option<Sample>, Option<String>) {
    match plan.isolate {
        Some(exe) => match Isolate(exe, Duration::from_secs(secs)).run(&case_args(&f.name, variant, n, max_points)) {
            Ok(s) => (Some(s), None),
            Err(e) => (None, Some(e)),
        },
        None => (runner::scaled_case(f, variant, n, (max_points > 0).then_some(max_points)), None),
    }
}

fn scaled(plan: &Plan, families: &[Family], outcomes: &mut Vec<Outcome>) {
    let mut exhausted: Vec<String> = Vec::new();
    for tier in TIERS {
        let Tier(_, n, scope, secs) = tier;
        for f in families {
            for v in f.variants.iter().filter(|v| v.demo.is_some()) {
                if !runner::in_scope(f, &v.key, scope) || exhausted.contains(&f.name) {
                    continue;
                }
                let (sample, failure) = measure(plan, f, &v.key, n, 0, secs);
                let o = runner::judge_scaled(f, &v.key, tier, sample.as_ref(), failure);
                if sample.is_none() && runner::in_scope(f, &v.key, runner::Scope::Defaults) {
                    exhausted.push(f.name.clone());
                }
                outcomes.push(o);
            }
        }
    }
    for f in families.iter().filter(|f| f.max_points) {
        let Some(v) = f.default_variant().filter(|v| v.demo.is_some()) else {
            continue;
        };
        let (small, _) = measure(plan, f, &v.key, 1_000, 0, 20);
        let (big, _) = measure(plan, f, &v.key, 100_000, 1_000, 60);
        outcomes.extend(runner::judge_decimation(f, &v.key, small.as_ref(), big.as_ref()));
    }
}

pub fn audit(plan: &Plan) -> report::Report {
    let families: Vec<Family> = catalog::families()
        .into_iter()
        .filter(|f| plan.only.is_empty() || plan.only.contains(&f.name))
        .collect();
    let mut outcomes: Vec<Outcome> = families.iter().flat_map(runner::demo).map(|(o, _)| o).collect();
    if plan.scaled {
        scaled(plan, &families, &mut outcomes);
    }
    if plan.only.is_empty() {
        outcomes.extend(runner::contract_outcomes());
    }
    report::Report::new(families, outcomes)
}
