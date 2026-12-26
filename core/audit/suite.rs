use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::catalog::{self, Family, Variant};
use super::effects::{self, Emit};
use super::metric::{self, Verdict};
use super::runner::{self, Isolate, Outcome};
use super::Plan;

pub const CATALOG: &str = "*";

const TIMEOUT: Duration = Duration::from_secs(1500);
const BROWSER_TIMEOUT: Duration = Duration::from_secs(5400);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Depth {
    #[default]
    Fast,
    Full,
}

impl Depth {
    pub fn key(self) -> &'static str {
        match self {
            Depth::Fast => "fast",
            Depth::Full => "full",
        }
    }

    pub fn parse(key: &str) -> Depth {
        match key {
            "full" => Depth::Full,
            _ => Depth::Fast,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    pub variant: String,
    pub case: String,
    pub metric: String,
    pub value: f64,
    pub note: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Tally {
    pub checked: BTreeMap<String, usize>,
    #[serde(default)]
    pub cases: BTreeMap<String, usize>,
    pub findings: Vec<Finding>,
    pub records: BTreeMap<String, Value>,
}

impl Tally {
    pub fn check(&mut self, at: (&str, &str), metric: &str, value: f64, note: impl Into<String>) {
        let (variant, case) = at;

        *self.checked.entry(metric.to_string()).or_default() += 1;
        *self.cases.entry(format!("{case}/{metric}")).or_default() += 1;

        if metric::judge(metric, value) != Verdict::Pass {
            self.findings.push(Finding {
                variant: variant.to_string(),
                case: case.to_string(),
                metric: metric.to_string(),
                value,
                note: note.into(),
            });
        }
    }

    pub fn holds(&mut self, at: (&str, &str), metric: &str, result: Result<(), String>) {
        let ok = result.is_ok();

        self.check(at, metric, f64::from(u8::from(ok)), result.err().unwrap_or_default());
    }

    pub fn count(&mut self, label: &str, amount: usize) {
        *self.checked.entry(label.to_string()).or_default() += amount;
    }

    fn outcomes(&self, family: &str) -> Vec<Outcome> {
        self.findings
            .iter()
            .map(|f| {
                let metric = metric::metric(&f.metric).id;

                Outcome::single((family, &f.variant, &f.case), metric, f.value, f.note.clone())
            })
            .collect()
    }
}

pub struct Bench<'a> {
    pub family: &'a Family,
    pub depth: Depth,
}

impl<'a> Bench<'a> {
    pub fn every(&self) -> impl Iterator<Item = (&'a Variant, &'a str)> {
        let family = self.family;

        family
            .variants
            .iter()
            .filter_map(|v| v.demo.as_deref().map(|demo| (v, demo)))
    }

    pub fn sampled(&self) -> impl Iterator<Item = (&'a Variant, &'a str)> {
        let depth = self.depth;
        let default = self.family.default_variant().map(|v| v.key.as_str());

        self.every()
            .filter(move |(v, _)| depth == Depth::Full || Some(v.key.as_str()) == default)
    }

    pub fn render(&self, json: &str) -> Result<String, String> {
        let entry = self
            .family
            .entry()
            .ok_or_else(|| format!("`{}` is not registered", self.family.builder))?;

        runner::guard(|| crate::bindings::fn_registry::invoke(entry, json))
    }
}

pub enum Run {
    Family(fn(&Bench, &mut Tally)),
    Catalog(fn(&[Family], Depth, &mut Tally)),
    Pages(fn(&Bench, Emit)),
    Outcomes(fn(&Family, &[Outcome], &mut Tally)),
}

pub struct Browser {
    pub chrome: String,
    pub probe: PathBuf,
}

pub struct Suite {
    pub id: &'static str,
    pub claims: &'static [&'static str],
    pub covers: &'static str,
    pub run: Run,
}

inventory::collect!(Suite);

pub fn suites() -> Vec<&'static Suite> {
    let mut all: Vec<&'static Suite> = inventory::iter::<Suite>().collect();

    all.sort_by_key(|s| s.id);
    all
}

struct Job<'a>(&'static Suite, &'a str, Option<&'a Family>);

fn jobs<'a>(plan: &Plan, families: &'a [Family]) -> Vec<Job<'a>> {
    suites()
        .into_iter()
        .filter(|s| plan.suites.is_empty() || plan.suites.iter().any(|id| id == s.id))
        .flat_map(|s| -> Vec<Job<'a>> {
            match s.run {
                Run::Pages(_) if plan.browser.is_none() => Vec::new(),
                Run::Outcomes(_) if !plan.demos => Vec::new(),
                Run::Family(_) | Run::Pages(_) | Run::Outcomes(_) => {
                    families.iter().map(|f| Job(s, &f.name, Some(f))).collect()
                }
                Run::Catalog(_) if plan.only.is_empty() => vec![Job(s, CATALOG, None)],
                Run::Catalog(_) => Vec::new(),
            }
        })
        .collect()
}

fn inline(suite: &Suite, family: Option<&Family>, depth: Depth) -> Tally {
    let mut tally = Tally::default();

    match (&suite.run, family) {
        (Run::Family(run), Some(family)) => run(&Bench { family, depth }, &mut tally),
        (Run::Catalog(run), _) => run(&catalog::families(), depth, &mut tally),
        _ => {}
    }

    tally
}

fn browse(plan: &Plan, exe: &Path, family: &str, browser: &Browser) -> Result<Tally, String> {
    Isolate(Path::new("node"), BROWSER_TIMEOUT, runner::mem_cap_mb()).run(&[
        browser.probe.display().to_string(),
        exe.display().to_string(),
        family.to_string(),
        plan.depth.key().to_string(),
        browser.chrome.clone(),
    ])
}

fn execute(plan: &Plan, job: &Job, outcomes: &[Outcome]) -> Result<Tally, String> {
    let Job(suite, name, family) = job;

    if let (Run::Outcomes(review), Some(family)) = (&suite.run, family) {
        let mut tally = Tally::default();

        review(family, outcomes, &mut tally);
        return Ok(tally);
    }

    super::trace(name, "*", suite.id);

    if let (Run::Pages(_), Some(exe), Some(browser)) = (&suite.run, plan.isolate, &plan.browser) {
        return browse(plan, exe, name, browser);
    }

    match plan.isolate {
        Some(exe) => Isolate(exe, TIMEOUT, runner::mem_cap_mb()).run(&[
            "--suite".to_string(),
            suite.id.to_string(),
            name.to_string(),
            plan.depth.key().to_string(),
        ]),
        None => runner::guard(|| inline(suite, *family, plan.depth)),
    }
}

pub fn child(args: &[String]) -> Option<String> {
    let at = args.iter().position(|a| a == "--suite")?;
    let id = args.get(at + 1)?;
    let name = args.get(at + 2)?;
    let depth = Depth::parse(args.get(at + 3)?);

    runner::quiet_panics();

    let suite = suites().into_iter().find(|s| s.id == id)?;
    let family = catalog::families().into_iter().find(|f| &f.name == name);

    match runner::guard(|| inline(suite, family.as_ref(), depth)) {
        Ok(tally) => serde_json::to_string(&tally).ok(),
        Err(e) => Some(format!("!{}", e.replace('\n', " "))),
    }
}

pub fn feed(args: &[String]) -> Option<()> {
    let at = args.iter().position(|a| a == "--pages")?;
    let name = args.get(at + 1)?;
    let depth = Depth::parse(args.get(at + 2)?);

    runner::quiet_panics();

    let family = catalog::families().into_iter().find(|f| &f.name == name)?;
    let bench = Bench { family: &family, depth };

    for suite in suites() {
        if let Run::Pages(run) = suite.run {
            run(&bench, &mut effects::print);
        }
    }

    Some(())
}

#[derive(Debug, Default, Serialize)]
pub struct Coverage {
    pub suite: &'static str,
    pub claims: &'static [&'static str],
    pub covers: &'static str,
    pub runs: usize,
    pub checked: BTreeMap<String, usize>,
}

pub type Cases = BTreeMap<String, BTreeMap<String, usize>>;

pub type Records = BTreeMap<&'static str, BTreeMap<String, Value>>;

#[derive(Default)]
pub struct Results {
    pub outcomes: Vec<Outcome>,
    pub coverage: Vec<Coverage>,
    pub cases: Cases,
    pub records: Records,
}

impl Results {
    fn coverage_of(&mut self, suite: &'static Suite) -> &mut Coverage {
        let at = match self.coverage.iter().position(|c| c.suite == suite.id) {
            Some(at) => at,
            None => {
                self.coverage.push(Coverage {
                    suite: suite.id,
                    claims: suite.claims,
                    covers: suite.covers,
                    ..Coverage::default()
                });
                self.coverage.len() - 1
            }
        };

        &mut self.coverage[at]
    }

    fn add(&mut self, job: &Job, result: Result<Tally, String>) {
        let Job(suite, name, _) = *job;
        let completed = result.as_ref().map(|_| ()).map_err(String::clone);

        self.outcomes.push(Outcome::held((name, CATALOG, suite.id), "suite.completed", completed));

        let coverage = self.coverage_of(suite);
        coverage.runs += 1;

        let Ok(tally) = result else {
            return;
        };

        for (metric, count) in &tally.checked {
            *coverage.checked.entry(metric.clone()).or_default() += count;
        }

        self.outcomes.extend(tally.outcomes(name));

        let cases = self.cases.entry(name.to_string()).or_default();

        for (case, count) in tally.cases {
            *cases.entry(case).or_default() += count;
        }

        self.records.entry(suite.id).or_default().extend(tally.records);
    }

    fn require_checks(&mut self) {
        for coverage in &self.coverage {
            let unused: Vec<&str> = coverage
                .claims
                .iter()
                .copied()
                .filter(|claim| !coverage.checked.contains_key(*claim))
                .collect();

            let result = match unused.is_empty() {
                true => Ok(()),
                false => Err(format!("never checked: {}", unused.join(", "))),
            };

            self.outcomes.push(Outcome::held(
                (CATALOG, CATALOG, coverage.suite),
                "suite.checks_something",
                result,
            ));
        }
    }
}

pub fn run(plan: &Plan, families: &[Family], outcomes: &[Outcome]) -> Results {
    let jobs = jobs(plan, families);
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Result<Tally, String>)>> = Mutex::new(Vec::new());

    std::thread::scope(|scope| {
        for _ in 0..plan.jobs.max(1) {
            scope.spawn(|| loop {
                let at = next.fetch_add(1, Ordering::Relaxed);

                let Some(job) = jobs.get(at) else {
                    break;
                };

                let result = execute(plan, job, outcomes);

                if let Ok(mut done) = done.lock() {
                    done.push((at, result));
                }
            });
        }
    });

    let mut done = done.into_inner().unwrap_or_default();
    done.sort_by_key(|(at, _)| *at);

    let mut results = Results::default();

    for (at, result) in done {
        results.add(&jobs[at], result);
    }

    if plan.only.is_empty() {
        results.require_checks();
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tally_counts_every_check_and_keeps_only_what_did_not_pass() {
        let mut tally = Tally::default();

        tally.holds(("basic", "demo"), "suite.completed", Ok(()));
        tally.holds(("basic", "demo"), "suite.completed", Err("broken".to_string()));

        assert_eq!(tally.checked["suite.completed"], 2);
        assert_eq!(tally.findings.len(), 1);
        assert_eq!(tally.findings[0].note, "broken");
    }

    #[test]
    fn a_suite_that_checks_nothing_fails() {
        let mut results = Results {
            coverage: vec![Coverage {
                suite: "empty",
                claims: &["suite.completed"],
                ..Coverage::default()
            }],
            ..Results::default()
        };

        results.require_checks();

        assert_eq!(results.outcomes[0].worst(), Verdict::Fail);
    }

    #[test]
    fn a_crashed_suite_is_a_failure_and_not_a_silent_gap() {
        let suite = suites()[0];
        let mut results = Results::default();

        results.add(&Job(suite, "bar", None), Err("killed".to_string()));

        assert_eq!(results.outcomes[0].worst(), Verdict::Fail);
    }
}
