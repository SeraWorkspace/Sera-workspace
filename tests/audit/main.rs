use std::path::{Path, PathBuf};
use std::{env, fs, process};

use seraplot::core::audit::{audit, case, corpus, Plan};

fn list(var: &str) -> Vec<String> {
    env::var(var)
        .map(|s| s.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect())
        .unwrap_or_default()
}

fn known_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("audit").join("known.json")
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--case") {
        if let Some(line) = case(&args) {
            println!("{line}");
        }
        return;
    }

    if let Some(at) = args.iter().position(|a| a == "--corpus") {
        let folder = PathBuf::from(args.get(at + 1).expect("--corpus <folder>"));
        let count = corpus::write(&folder).expect("write the compatibility corpus");

        println!("{count} reference charts in {}", folder.display());
        return;
    }

    let exe = env::current_exe().ok();
    let only = list("SERA_AUDIT_ONLY");
    let plan = Plan {
        isolate: exe.as_deref(),
        scaled: env::var("SERA_AUDIT_SCALED").map(|v| v != "0").unwrap_or(true),
        only: only.clone(),
    };
    let report = audit(&plan);
    let out = env::var("SERA_AUDIT_OUT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| Path::new(env!("CARGO_TARGET_TMPDIR")).join("audit"));
    fs::create_dir_all(&out).expect("create the audit output folder");
    fs::write(out.join("report.json"), report.json()).expect("write report.json");
    fs::write(out.join("report.md"), report.markdown()).expect("write report.md");
    let gate_time = env::var("SERA_AUDIT_GATE_TIME").is_ok_and(|v| v == "1");
    let failures: Vec<String> = report
        .failures()
        .into_iter()
        .map(|(k, _, _)| k)
        .filter(|k| gate_time || !k.rsplit('/').next().is_some_and(|metric| metric.starts_with("gen_ms.")))
        .collect();
    if env::var("SERA_AUDIT_BLESS").is_ok_and(|v| v == "1") {
        let mut sorted = failures.clone();
        sorted.sort();
        sorted.dedup();
        fs::write(known_path(), serde_json::to_string_pretty(&sorted).unwrap_or_default() + "\n").expect("write known.json");
    }
    let known: Vec<String> = fs::read_to_string(known_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let fresh: Vec<&String> = failures.iter().filter(|k| !known.contains(k)).collect();
    let fixed: Vec<&String> = known.iter().filter(|k| !failures.contains(k)).collect();
    println!("audit report: {}", out.join("report.md").display());
    println!("checks: {:?}", report.verdicts);
    if only.is_empty() && !fixed.is_empty() {
        println!("{} known failures now pass, remove them from tests/audit/known.json:", fixed.len());
        for k in &fixed {
            println!("  {k}");
        }
    }
    if !fresh.is_empty() {
        eprintln!("{} new audit failures:", fresh.len());
        for k in &fresh {
            eprintln!("  {k}");
        }
        process::exit(1);
    }
}
