use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use serde_json::{json, Value};

struct Case(&'static str, &'static str, fn(usize) -> Value, &'static [usize]);

fn wave(n: usize) -> Vec<f64> {
    (0..n).map(|i| ((i as f64) * 0.37).sin() * 40.0 + 50.0 + (i % 7) as f64).collect()
}

fn labels(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("c{i}")).collect()
}

fn bar(n: usize) -> Value {
    json!({ "title": "bench", "labels": labels(n), "values": wave(n) })
}

fn line(n: usize) -> Value {
    json!({ "title": "bench", "x": (0..n).map(|i| i as f64).collect::<Vec<_>>(), "y": wave(n) })
}

fn scatter(n: usize) -> Value {
    json!({ "title": "bench", "x": wave(n).iter().rev().copied().collect::<Vec<_>>(), "y": wave(n) })
}

fn pie(n: usize) -> Value {
    json!({ "title": "bench", "labels": labels(n), "values": wave(n) })
}

fn histogram(n: usize) -> Value {
    json!({ "title": "bench", "values": wave(n) })
}

fn boxplot(n: usize) -> Value {
    let w = wave(n);
    json!({ "title": "bench", "labels": ["a", "b", "c"], "series": [w.clone(), w.iter().map(|v| v * 0.5).collect::<Vec<_>>(), w.iter().map(|v| v + 9.0).collect::<Vec<_>>()] })
}

fn group_label(i: usize, n: usize) -> String {
    format!("group_{}", i * 4 / n.max(1))
}

fn boxplot_flat(n: usize) -> Value {
    let labels: Vec<String> = (0..n).map(|i| group_label(i, n)).collect();
    json!({ "title": "bench", "labels": labels, "values": wave(n) })
}

fn heatmap(n: usize) -> Value {
    json!({ "title": "bench", "labels": labels(n), "col_labels": labels(n), "values": wave(n * n) })
}

const CASES: &[Case] = &[
    Case("bar", "build_bar", bar, &[10, 1_000, 10_000]),
    Case("line", "build_line", line, &[10, 1_000, 10_000]),
    Case("scatter", "build_scatter_chart", scatter, &[10, 1_000, 10_000]),
    Case("pie", "build_pie", pie, &[8, 100]),
    Case("histogram", "build_histogram", histogram, &[100, 10_000]),
    Case("boxplot", "build_boxplot", boxplot, &[100, 10_000]),
    Case("boxplot_flat", "build_boxplot", boxplot_flat, &[10_000, 100_000]),
    Case("heatmap", "build_heatmap", heatmap, &[10, 60]),
];

fn chart_build(c: &mut Criterion) {
    for Case(family, builder, payload, sizes) in CASES {
        let entry = seraplot::bindings::fn_registry::find(builder).expect("builder is registered");
        let mut group = c.benchmark_group(*family);
        for &n in *sizes {
            let input = payload(n).to_string();
            group.bench_with_input(BenchmarkId::from_parameter(n), &input, |b, input| {
                b.iter(|| seraplot::bindings::fn_registry::invoke(entry, black_box(input)))
            });
        }
        group.finish();
    }
}

criterion_group!(benches, chart_build);
criterion_main!(benches);
