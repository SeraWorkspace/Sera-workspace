use std::env;
use std::path::{Path, PathBuf};

use seraplot::core::audit::suite::Depth;

const JOBS: usize = 2;

pub struct Settings {
    pub only: Vec<String>,
    pub suites: Vec<String>,
    pub depth: Depth,
    pub scaled: bool,
    pub demos: bool,
    pub jobs: usize,
    pub gate_time: bool,
    pub bless: Vec<String>,
    pub out: PathBuf,
}

fn text(var: &str) -> String {
    env::var(var).unwrap_or_default()
}

fn list(var: &str) -> Vec<String> {
    text(var)
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect()
}

fn enabled(var: &str) -> bool {
    text(var) != "0"
}

impl Settings {
    pub fn from_env() -> Settings {
        let out = match text("SERA_AUDIT_OUT") {
            dir if dir.is_empty() => Path::new(env!("CARGO_TARGET_TMPDIR")).join("audit"),
            dir => PathBuf::from(dir),
        };

        Settings {
            only: list("SERA_AUDIT_ONLY"),
            suites: list("SERA_AUDIT_SUITES"),
            depth: Depth::parse(&text("SERA_AUDIT_DEPTH")),
            scaled: enabled("SERA_AUDIT_SCALED"),
            demos: enabled("SERA_AUDIT_DEMOS"),
            jobs: text("SERA_AUDIT_JOBS").parse().unwrap_or(JOBS),
            gate_time: text("SERA_AUDIT_GATE_TIME") == "1",
            bless: list("SERA_AUDIT_BLESS"),
            out,
        }
    }

    pub fn blesses(&self, name: &str) -> bool {
        self.bless.iter().any(|b| b == name || b == "all" || (b == "1" && name == "known"))
    }

    pub fn complete(&self) -> bool {
        self.only.is_empty()
            && self.suites.is_empty()
            && self.scaled
            && self.demos
            && self.depth == Depth::Full
    }
}
