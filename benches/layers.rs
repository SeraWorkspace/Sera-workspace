use std::collections::BTreeMap;
use std::hint::black_box;
use std::path::Path;
use std::time::Instant;

use seraplot::bindings::fn_registry::{find, invoke, FnEntry};
use seraplot::html::hover::build_chart_html;
use seraplot::plot::chart_input::parse_all;

type Stage = (&'static str, fn(&Case) -> Option<f64>);

struct Case {
    entry: &'static FnEntry,
    input: String,
    svg: Option<String>,
}

const STAGES: [Stage; 3] = [
    ("decode", |case| Some(timed(|| parse_all(black_box(&case.input))))),
    ("engine", |case| Some(timed(|| invoke(case.entry, black_box(&case.input))))),
    ("page", |case| {
        let svg = case.svg.as_deref()?;

        Some(timed(|| build_chart_html("Benchmark", black_box(svg), "[]")))
    }),
];

impl Case {
    fn read(path: &Path) -> Option<(String, Self)> {
        let name = path.file_stem()?.to_str()?.to_string();
        let chart = name.split('-').next()?;
        let target = seraplot::bindings::alias_registry::resolve_call_target(chart);
        let entry = find(&target)?;
        let input = std::fs::read_to_string(path).ok()?;
        let svg = svg_of(&invoke(entry, &input));

        Some((name, Case { entry, input, svg }))
    }
}

fn svg_of(html: &str) -> Option<String> {
    let start = html.find("<svg")?;
    let end = html.rfind("</svg>")? + "</svg>".len();

    html.get(start..end).map(str::to_string)
}

fn timed<T>(run: impl FnOnce() -> T) -> f64 {
    let started = Instant::now();
    let result = black_box(run());
    let elapsed = started.elapsed().as_secs_f64() * 1e3;

    drop(result);
    elapsed
}

fn measure(case: &Case, warmup: usize, repeat: usize) -> BTreeMap<&'static str, Vec<f64>> {
    STAGES
        .iter()
        .filter_map(|(stage, run)| {
            for _ in 0..warmup {
                run(case);
            }

            let runs: Option<Vec<f64>> = (0..repeat).map(|_| run(case)).collect();

            Some((*stage, runs?))
        })
        .collect()
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).filter(|a| a != "--bench").collect();

    let [folder, warmup, repeat] = arguments.as_slice() else {
        println!("usage: layers <payload folder> <warm-up calls> <timed calls>");
        return;
    };

    let warmup = warmup.parse().expect("warm-up calls");
    let repeat = repeat.parse().expect("timed calls");

    let results: BTreeMap<String, _> = std::fs::read_dir(folder)
        .expect("payload folder")
        .filter_map(|file| Case::read(&file.ok()?.path()))
        .map(|(name, case)| (name, measure(&case, warmup, repeat)))
        .collect();

    println!("{}", serde_json::to_string(&results).expect("results"));
}
