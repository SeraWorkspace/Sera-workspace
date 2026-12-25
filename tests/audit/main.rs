mod settings;

use std::path::{Path, PathBuf};
use std::{env, fs, process};

use seraplot::core::audit::baseline::{self, Baseline};
use seraplot::core::audit::known::Known;
use seraplot::core::audit::report::Report;
use seraplot::core::audit::suite::feed;
use seraplot::core::audit::{audit, child, Plan};

use settings::Settings;

fn known_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("audit").join("known.json")
}

fn write(path: &Path, text: &str) {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).unwrap_or_else(|e| panic!("create {}: {e}", dir.display()));
    }

    fs::write(path, text).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
}

fn timing(key: &str) -> bool {
    key.rsplit('/').next().is_some_and(|metric| metric.starts_with("gen_ms."))
}

fn gated(report: &Report, settings: &Settings) -> Vec<String> {
    let mut keys: Vec<String> = report
        .failures()
        .into_iter()
        .map(|(key, _, _)| key)
        .filter(|key| settings.gate_time || !timing(key))
        .collect();

    keys.sort();
    keys.dedup();
    keys
}

fn save_baselines(report: &Report, settings: &Settings) {
    for (name, records) in report.records.iter().filter(|(_, records)| !records.is_empty()) {
        let mut entries = match settings.only.is_empty() {
            true => Default::default(),
            false => Baseline::load(name).unwrap_or_default().entries,
        };

        entries.extend(records.clone());

        let text = Baseline::new(entries).text();

        write(&settings.out.join("baseline").join(format!("{name}.json")), &text);

        if settings.blesses(name) {
            write(&baseline::path(name), &text);
        }
    }
}

fn load_known() -> Known {
    let text = fs::read_to_string(known_path()).expect("read known.json");

    Known::parse(&text).unwrap_or_else(|e| panic!("{e}"))
}

fn listed(title: &str, keys: &[&str]) {
    if keys.is_empty() {
        return;
    }

    println!("{} {title}:", keys.len());

    for key in keys {
        println!("  {key}");
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.iter().any(|a| a == "--case" || a == "--suite") {
        if let Some(line) = child(&args) {
            println!("{line}");
        }

        return;
    }

    if args.iter().any(|a| a == "--pages") {
        feed(&args).expect("--pages <family> <depth>");
        return;
    }

    let settings = Settings::from_env();
    let exe = env::current_exe().ok();

    let report = audit(&Plan {
        isolate: exe.as_deref(),
        only: settings.only.clone(),
        scaled: settings.scaled,
        demos: settings.demos,
        suites: settings.suites.clone(),
        depth: settings.depth,
        jobs: settings.jobs,
        browser: settings.browser(),
    });

    write(&settings.out.join("report.json"), &report.json());
    write(&settings.out.join("report.md"), &report.markdown());
    save_baselines(&report, &settings);

    let failures = gated(&report, &settings);
    let blessed = load_known().blessed(&failures, &report.cases);

    write(&settings.out.join("known.json"), &blessed.json());

    if settings.blesses("known") {
        write(&known_path(), &blessed.json());
    }

    let known = load_known();

    let fresh: Vec<&str> = failures
        .iter()
        .map(String::as_str)
        .filter(|key| known.reason(key).is_none())
        .collect();

    let fixed: Vec<&str> = known
        .keys()
        .into_iter()
        .filter(|key| settings.complete() && !key.contains("/*/"))
        .filter(|key| !failures.iter().any(|f| f == key))
        .collect();

    let unexplained = known.unexplained();
    let too_wide = known.too_wide(&failures, &report.cases);

    println!("audit report: {}", settings.out.join("report.md").display());
    println!("checks: {:?}", report.verdicts);

    listed("known failures now pass, remove them from tests/audit/known.json", &fixed);
    listed("known failures have no reason in tests/audit/known.json", &unexplained);
    listed("wildcards of tests/audit/known.json now cover passing cases, narrow them", &too_wide);
    listed("new audit failures", &fresh);

    if [fresh, unexplained, too_wide].iter().any(|keys| !keys.is_empty()) {
        process::exit(1);
    }
}
