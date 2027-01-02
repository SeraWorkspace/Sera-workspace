pub mod alloc;
pub mod baseline;
#[cfg(test)]
mod method_calls;
pub mod catalog;
pub mod contracts;
pub mod corpus;
pub mod embedded;
pub mod interaction;
pub mod known;
pub mod markup;
pub mod metric;
#[cfg(test)]
mod silent;
pub mod probe;
pub mod report;
pub mod runner;
pub mod scale;
pub mod scene;
pub mod signature;
pub mod snapshot;
pub mod suite;
#[cfg(test)]
mod stability;

pub use probe::{Phase, Probe};

use std::path::Path;
use std::time::Duration;

use catalog::Family;
use runner::{Isolate, Outcome, Sample, Tier};
use suite::Depth;

pub struct Plan<'a> {
    pub isolate: Option<&'a Path>,
    pub only: Vec<String>,
    pub scaled: bool,
    pub demos: bool,
    pub suites: Vec<String>,
    pub depth: Depth,
    pub jobs: usize,
}

pub fn case_args(family: &str, variant: &str, n: usize, max_points: usize) -> Vec<String> {
    vec!["--case".into(), family.into(), variant.into(), n.to_string(), max_points.to_string()]
}

pub fn child(args: &[String]) -> Option<String> {
    suite::child(args).or_else(|| case(args))
}

pub fn case(args: &[String]) -> Option<String> {
    let at = args.iter().position(|a| a == "--case")?;
    let family = args.get(at + 1)?;
    let variant = args.get(at + 2)?;
    let n: usize = args.get(at + 3)?.parse().ok()?;
    let max_points: usize = args.get(at + 4).and_then(|m| m.parse().ok()).unwrap_or(0);
    runner::quiet_panics();
    let f = catalog::families().into_iter().find(|f| &f.name == family)?;
    match runner::scaled_case(&f, variant, n, (max_points > 0).then_some(max_points)) {
        Ok(sample) => serde_json::to_string(&sample).ok(),
        Err(e) => Some(format!("!{}", e.replace('\n', " "))),
    }
}

fn trace(family: &str, variant: &str, tier: &str) {
    if std::env::var("SERA_AUDIT_TRACE").is_ok_and(|v| v == "1") {
        eprintln!("audit: {family}/{variant} {tier}");
    }
}

fn measure(plan: &Plan, f: &Family, variant: &str, n: usize, max_points: usize, secs: u64) -> Result<Option<Sample>, String> {
    trace(&f.name, variant, &format!("{n}/{max_points}"));
    match plan.isolate {
        Some(exe) => Isolate(exe, Duration::from_secs(secs), runner::mem_cap_mb()).run(&case_args(&f.name, variant, n, max_points)),
        None => runner::scaled_case(f, variant, n, (max_points > 0).then_some(max_points)),
    }
}

fn scaled(plan: &Plan, families: &[Family], outcomes: &mut Vec<Outcome>) {
    let mut exhausted: Vec<String> = Vec::new();
    for tier in runner::tiers() {
        let Tier(_, n, scope, secs) = tier;
        for f in families {
            for v in f.variants.iter().filter(|v| v.demo.is_some()) {
                if !runner::in_scope(f, &v.key, scope) || exhausted.contains(&f.name) {
                    continue;
                }
                let result = match measure(plan, f, &v.key, n, 0, secs) {
                    Ok(Some(sample)) => Ok(sample),
                    Ok(None) => continue,
                    Err(e) => Err(e),
                };
                if result.is_err() && runner::in_scope(f, &v.key, runner::Scope::Defaults) {
                    exhausted.push(f.name.clone());
                }
                outcomes.push(runner::judge_scaled(f, &v.key, tier, &result));
            }
        }
    }
    for f in families.iter().filter(|f| f.max_points) {
        let Some(v) = f.default_variant().filter(|v| v.demo.is_some()) else {
            continue;
        };
        let small = measure(plan, f, &v.key, 1_000, 0, 20).ok().flatten();
        let big = measure(plan, f, &v.key, 100_000, 1_000, 60).ok().flatten();
        outcomes.extend(runner::judge_decimation(f, &v.key, small.as_ref(), big.as_ref()));
    }
}

pub fn audit(plan: &Plan) -> report::Report {
    runner::quiet_panics();
    let families: Vec<Family> = catalog::families()
        .into_iter()
        .filter(|f| plan.only.is_empty() || plan.only.contains(&f.name))
        .collect();

    if let Some(pages) = interaction::Pages::from_env() {
        match pages.export(&families) {
            Ok(count) => eprintln!("audit: {count} pages in {}", pages.dir().display()),
            Err(e) => eprintln!("audit: pages not written: {e}"),
        }
    }

    let mut outcomes: Vec<Outcome> = families
        .iter()
        .filter(|_| plan.demos)
        .flat_map(|f| {
            trace(&f.name, "*", "demo");
            runner::demo(f)
        })
        .map(|(o, _)| o)
        .collect();
    if plan.scaled {
        scaled(plan, &families, &mut outcomes);
    }
    outcomes.extend(runner::contract_outcomes().into_iter().filter(|o| plan.only.is_empty() || plan.only.contains(&o.family)));

    let results = suite::run(plan, &families);
    outcomes.extend(results.outcomes);

    report::Report::new(families, outcomes, results.coverage, results.records)
}
