use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Pass,
    Warn,
    Fail,
}

impl Verdict {
    pub fn key(self) -> &'static str {
        match self {
            Verdict::Pass => "pass",
            Verdict::Warn => "warn",
            Verdict::Fail => "fail",
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Gauge {
    AtMost(f64, f64),
    AtLeast(f64, f64),
    Advisory(f64),
    Holds(Verdict),
}

impl Gauge {
    pub fn judge(self, value: f64) -> Verdict {
        match self {
            Gauge::AtMost(pass, _) if value <= pass => Verdict::Pass,
            Gauge::AtMost(_, warn) if value <= warn => Verdict::Warn,
            Gauge::AtMost(..) => Verdict::Fail,
            Gauge::AtLeast(pass, _) if value >= pass => Verdict::Pass,
            Gauge::AtLeast(_, warn) if value >= warn => Verdict::Warn,
            Gauge::AtLeast(..) => Verdict::Fail,
            Gauge::Advisory(pass) if value <= pass => Verdict::Pass,
            Gauge::Advisory(_) => Verdict::Warn,
            Gauge::Holds(_) if value >= 1.0 => Verdict::Pass,
            Gauge::Holds(otherwise) => otherwise,
        }
    }

    pub fn describe(self) -> String {
        match self {
            Gauge::AtMost(pass, warn) => format!("pass <= {pass}, warn <= {warn}, fail above"),
            Gauge::AtLeast(pass, warn) => format!("pass >= {pass}, warn >= {warn}, fail below"),
            Gauge::Advisory(pass) => format!("pass <= {pass}, warn above, never fails"),
            Gauge::Holds(Verdict::Fail) => "must hold, fail otherwise".to_string(),
            Gauge::Holds(_) => "should hold, warn otherwise".to_string(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Metric {
    pub id: &'static str,
    pub unit: &'static str,
    pub claim: &'static str,
    pub source: &'static str,
    pub gauge: Gauge,
}

inventory::collect!(Metric);

pub fn metrics() -> Vec<&'static Metric> {
    let mut all: Vec<&'static Metric> = inventory::iter::<Metric>().collect();
    all.sort_by_key(|m| m.id);
    all
}

pub fn metric(id: &str) -> &'static Metric {
    inventory::iter::<Metric>()
        .find(|m| m.id == id)
        .unwrap_or_else(|| panic!("audit metric `{id}` is not registered"))
}

pub fn judge(id: &str, value: f64) -> Verdict {
    metric(id).gauge.judge(value)
}

macro_rules! claim {
    ($id:literal, $unit:literal, $gauge:expr, $claim:literal, $source:expr) => {
        inventory::submit! {
            Metric { id: $id, unit: $unit, claim: $claim, source: $source, gauge: $gauge }
        }
    };
}

pub(crate) use claim;

const INTRO: &str = "docs/getting-started/intro-seraplot.md";

claim!("gen_ms.demo", "ms", Gauge::AtMost(1.0, 5.0),
    "0.19 ms per chart, built and written to disk",
    "docs/getting-started/intro-seraplot.md#real-self-contained-delivery");
claim!("gen_ms.1k", "ms", Gauge::AtMost(3.0, 16.0),
    "8x-135x faster than Plotly (Plotly needs ~130 ms at 1k points; SeraPlot published 2.1-5.6 ms through Python)",
    "tools/benchmarks/results/*.csv");
claim!("gen_ms.100k", "ms", Gauge::AtMost(150.0, 300.0),
    "faster than Plotly at 100k points (Plotly 250-470 ms; SeraPlot published 85-410 ms through Python)",
    "tools/benchmarks/results/*.csv");
claim!("gen_ms.1m", "ms", Gauge::AtMost(1000.0, 2000.0),
    "handles 1,000,000 points (Plotly 1.35-2.4 s; SeraPlot published 0.8-1.4 s through Python)",
    "tools/benchmarks/results/*.csv");
claim!("gen_ms.10k", "ms", Gauge::AtMost(20.0, 80.0),
    "10,000-point charts build in tens of milliseconds, between the 1k and 100k budgets",
    "tools/benchmarks/results/*.csv");
claim!("kb.demo.2d", "KB", Gauge::AtMost(40.0, 80.0),
    "self-contained 19-39 KB HTML per 2D chart, no CDN",
    "docs/getting-started/intro-seraplot.md#output-file-size");
claim!("kb.demo.3d", "KB", Gauge::AtMost(160.0, 473.0),
    "only the JS a chart needs is embedded; at least 10x lighter than Plotly's 4,733 KB",
    "docs/getting-started/intro-seraplot.md#what-seraplot-actually-is");
claim!("kb.demo.map", "KB", Gauge::AtMost(250.0, 473.0),
    "maps out of the box, self-contained; at least 10x lighter than Plotly's 4,733 KB",
    "PYPI_README.md#why-not-matplotlib-or-plotly");
claim!("bytes_per_point.100k", "B/pt", Gauge::AtMost(40.0, 200.0),
    "downsampling and native canvas rendering for large datasets",
    "docs/getting-started/intro-seraplot.md#render-core-speed");
claim!("decimation.ratio", "x", Gauge::AtMost(1.5, 3.0),
    "max_points decimation keeps 100k-point output within 1.5x of a 1k-point chart",
    "services/plot/decimate.rs");
claim!("native.switch", "bool", Gauge::Holds(Verdict::Fail),
    "native canvas/WebGL renderer takes over above each family's registered threshold",
    "services/plot/canvas_points.rs");
claim!("peak_mb.1m", "MB", Gauge::AtMost(256.0, 512.0),
    "Rust-native memory management at 1,000,000 points",
    "tools/benchmarks/results/*.csv peak_mem_mb");
claim!("allocs.demo", "count", Gauge::AtMost(4000.0, 40000.0),
    "native CPU optimisations and memory allocation management",
    "README.md");
claim!("demo.available", "bool", Gauge::Holds(Verdict::Fail),
    "every registered family and variant ships a working demo",
    "NEW_CHART_TYPE.md#3-demo-data");
claim!("dispatch.resolves", "bool", Gauge::Holds(Verdict::Fail),
    "every family resolves to a builder reachable from Python, WASM, C, C++, C# and Java",
    "ARCHITECTURE.md#5-the-registrymacro-system");
claim!("output.no_panic", "bool", Gauge::Holds(Verdict::Fail),
    "no family or variant panics, whatever kwargs it is given",
    INTRO);
claim!("output.non_empty", "bool", Gauge::Holds(Verdict::Fail),
    "every family and variant renders a chart",
    INTRO);
claim!("xml.valid", "bool", Gauge::Holds(Verdict::Fail),
    "well-formed SVG markup",
    INTRO);
claim!("plot.area", "bool", Gauge::Holds(Verdict::Fail),
    "a non-empty plot area",
    INTRO);
claim!("marks.present", "bool", Gauge::Holds(Verdict::Fail),
    "data marks tagged data-idx/data-series for every input (NEW_CHART_TYPE.md)",
    "NEW_CHART_TYPE.md#1-renderer");
claim!("marks.thickness", "bool", Gauge::Holds(Verdict::Warn),
    "marks are drawn at a visible size",
    INTRO);
claim!("values.finite", "bool", Gauge::Holds(Verdict::Fail),
    "no NaN, Infinity or undefined leaks into the output",
    INTRO);
claim!("backdrop.light", "bool", Gauge::Holds(Verdict::Fail),
    "white sp-bg background by default, like every other chart",
    "NEW_CHART_TYPE.md");
claim!("backdrop.classed", "bool", Gauge::Holds(Verdict::Warn),
    "the background rect carries class sp-bg so set_bg and themes reach it",
    "services/plot/html/hover.rs");
claim!("self_contained", "bool", Gauge::Holds(Verdict::Fail),
    "no CDN, no external script or stylesheet",
    "PYPI_README.md");
claim!("a11y.role", "bool", Gauge::Holds(Verdict::Warn),
    "accessibility-tagged SVG",
    INTRO);
claim!("variant.distinct", "bool", Gauge::Holds(Verdict::Warn),
    "a named variant renders differently from the family default",
    "NEW_CHART_TYPE.md#adding-a-new-variant-of-an-existing-family");
claim!("variant.by_name", "bool", Gauge::Holds(Verdict::Warn),
    "naming a variant on the family's default demo data still renders a chart",
    "NEW_CHART_TYPE.md#adding-a-new-variant-of-an-existing-family");
claim!("suite.completed", "bool", Gauge::Holds(Verdict::Fail),
    "every suite runs to its end on every family, inside its time and memory limits",
    "core/audit/suite.rs");
claim!("suite.checks_something", "bool", Gauge::Holds(Verdict::Fail),
    "no suite passes by checking nothing",
    "core/audit/suite.rs");
claim!("contract", "bool", Gauge::Holds(Verdict::Fail),
    "chart-specific kwargs contracts registered in core/audit/contracts.rs",
    "core/audit/contracts.rs");

const FLUIDITY: &str = "tests/audit/browser.py";

claim!("ready_ms.10k", "ms", Gauge::AtMost(300.0, 1000.0),
    "a 10,000-point chart is drawn and interactive in under 300 ms",
    FLUIDITY);
claim!("tbt_ms.10k", "ms", Gauge::AtMost(50.0, 300.0),
    "opening a 10,000-point chart does not block the page",
    FLUIDITY);
claim!("hover_fps.10k", "fps", Gauge::AtLeast(55.0, 30.0),
    "hovering a 10,000-point chart stays at 60 frames per second",
    FLUIDITY);
claim!("hover_ms.10k", "ms", Gauge::AtMost(50.0, 100.0),
    "the tooltip follows the pointer within 50 ms (95th percentile, pointer move to painted update)",
    FLUIDITY);
claim!("drag_fps.10k", "fps", Gauge::AtLeast(55.0, 30.0),
    "zoom and pan drags on a 10,000-point chart stay at 60 frames per second",
    FLUIDITY);
claim!("legend_fps.10k", "fps", Gauge::AtLeast(55.0, 30.0),
    "toggling a legend entry on a 10,000-point chart stays at 60 frames per second",
    FLUIDITY);
claim!("heap_mb.10k", "MB", Gauge::AtMost(16.0, 64.0),
    "a 10,000-point chart keeps a small JavaScript heap",
    FLUIDITY);
claim!("dom_nodes.10k", "count", Gauge::AtMost(3000.0, 15000.0),
    "large charts draw on canvas instead of one DOM node per point",
    FLUIDITY);


const MEMORY: &str = "ARCHITECTURE.md#memory-breakdown";

claim!("temp_ratio.demo", "x", Gauge::Advisory(16.0),
    "a demo chart allocates and releases at most a few times the size of its output",
    MEMORY);
claim!("residue_kb.demo", "KB", Gauge::AtMost(4.0, 64.0),
    "a call keeps no heap beyond the chart it returns",
    MEMORY);
claim!("serde_ratio.demo", "x", Gauge::AtMost(2.0, 16.0),
    "JSON in and out of a demo chart costs at most a couple of copies of its output",
    MEMORY);
claim!("emit_ratio.demo", "x", Gauge::AtMost(6.0, 12.0),
    "the page shell and post-processing passes stay within a few copies of the output",
    MEMORY);
claim!("binding_ratio.demo", "x", Gauge::AtMost(1.1, 2.0),
    "crossing the binding boundary costs at most one copy of the output",
    MEMORY);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_floor_gauge_passes_at_its_floor_and_fails_below_its_warn_level() {
        let fps = Gauge::AtLeast(55.0, 30.0);

        assert_eq!(fps.judge(60.0), Verdict::Pass);
        assert_eq!(fps.judge(55.0), Verdict::Pass);
        assert_eq!(fps.judge(40.0), Verdict::Warn);
        assert_eq!(fps.judge(12.0), Verdict::Fail);
    }

    #[test]
    fn every_fluidity_metric_is_registered_with_a_budget() {
        let ids = [
            "ready_ms.10k",
            "tbt_ms.10k",
            "hover_fps.10k",
            "hover_ms.10k",
            "drag_fps.10k",
            "legend_fps.10k",
            "heap_mb.10k",
            "dom_nodes.10k",
            "gen_ms.10k",
        ];

        for id in ids {
            assert!(!matches!(metric(id).gauge, Gauge::Holds(_)), "{id} has no numeric budget");
        }
    }

    #[test]
    fn advisory_budgets_warn_above_their_target_but_never_fail() {
        let gauge = Gauge::Advisory(16.0);

        assert_eq!(gauge.judge(3.0), Verdict::Pass);
        assert_eq!(gauge.judge(1e9), Verdict::Warn);
    }

    #[test]
    fn every_memory_category_has_a_registered_budget() {
        let ids = ["temp_ratio.demo", "residue_kb.demo", "serde_ratio.demo", "emit_ratio.demo"];

        for id in ids.into_iter().chain(["binding_ratio.demo"]) {
            assert_eq!(metric(id).source, "ARCHITECTURE.md#memory-breakdown");
        }
    }
}
