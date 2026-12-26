# SeraPlot benchmarks

Closes #17 and #55. Two suites live here:

- `run.py` times SeraPlot, Plotly, Matplotlib, Altair and Bokeh stage by
  stage, then SeraPlot's engine from every language it ships in. One command,
  described just below.
- The [Docker suite](#docker-suite-three-libraries-three-resource-tiers)
  measures cold starts, warm loops and file delivery for SeraPlot, Plotly and
  Matplotlib under three CPU and memory limits.

## One command

```bash
python tools/benchmarks/run.py
```

It creates a virtual environment in `tools/benchmarks/.work`, installs the
versions pinned in `requirements.txt`, builds SeraPlot from this checkout and
writes `results/results.json`. Expect more than an hour. `--profile smoke`
runs every script once on the smallest sizes in a few minutes, and
`--skip png paint` leaves sections out.

`python tools/benchmarks/report.py` writes the tables of this page and of the
documentation from that file, and `--check` fails when a page is out of date.
No figure below is typed by hand.

It needs Python 3.12, Rust and a Chromium that Playwright installs. The
language section also needs Node with `wasm-pack`, .NET 8, Java 17 with Maven
and a C++17 compiler. A missing tool is listed under `errors` in the results
and its column is left out.

## What is timed

| Section | From | To |
|---|---|---|
| HTML | the data in memory | the text of a self-contained page |
| On the page | the data in memory | the first frame that shows the marks, in headless Chromium |
| Animation finished | the data in memory | the first frame after every entry animation has ended |
| PNG | the data in memory | the image file on disk |
| Import | a fresh process | the library is ready to use |
| Engine | the JSON input | the page, inside Rust, with input reading and page assembly timed apart |
| Languages | the values in the caller's language | the page, so the binding is included |

- Same data for everyone: one seeded generator per workload, in `suite/data.py`.
- Same page: 900 x 500, JavaScript inlined, no CDN, and no downsampling in SeraPlot.
- Every library uses its documented way to draw that many points; Plotly
  switches to WebGL above 1,000.
- The libraries take turns in separate processes, so a slow moment of the
  machine does not land on one of them.

## Results

<!-- benchmark machine en -->
<!-- /benchmark -->

### Where SeraPlot is slower or tied

A row is here when another library has a lower median. It counts as tied when
the middle halves of the two series of runs overlap.

<!-- benchmark losses en -->
<!-- /benchmark -->

SeraPlot writes PNG files from SVG. Above a few thousand points `line` and
`scatter` are drawn on a canvas, which has no PNG export from Python yet, so
they count as losses. Entry animations are on by default in SeraPlot, which
is why its charts settle later than they appear.

### HTML text, ms

<!-- benchmark html en -->
<!-- /benchmark -->

### Marks on the page, ms

<!-- benchmark drawn en -->
<!-- /benchmark -->

### Entry animation finished, ms

<!-- benchmark settled en -->
<!-- /benchmark -->

### PNG file, ms

<!-- benchmark png en -->
<!-- /benchmark -->

### Size of the page

<!-- benchmark size en -->
<!-- /benchmark -->

### Import, ms

<!-- benchmark imports en -->
<!-- /benchmark -->

### Inside the engine, ms

<!-- benchmark engine en -->
<!-- /benchmark -->

### The same call from each language, ms

<!-- benchmark languages en -->
<!-- /benchmark -->

## Docker suite: three libraries, three resource tiers

A Docker-isolated comparison of SeraPlot, Plotly and Matplotlib on the same
chart types, the same data and the same hardware limits.

### Methodology

Two separate regimes are measured, because they give genuinely different
numbers and conflating them is misleading:

- **Cold** (`bench_worker.py` + `orchestrator.py`): one fresh Python
  subprocess per trial. Measures import + data generation + build + render,
  each timed separately. `total_ms` is the full pipeline (every phase
  included); `lib_ms` is `import_ms + build_ms + render_ms` alone, excluding
  data generation, useful when isolating the library's own cost from the
  Python-level random-data loop. Ratios reported in `analyze.py` use
  `total_ms` and are computed per (chart_type, n, env) cell first, then
  summarized as a median/min/max across cells -- not a single ratio of
  blended medians across every size and environment at once.
- **Warm** (`warm_worker.py` + `warm_orchestrator.py`): one process builds
  the same chart `K=500` times in a loop. Import is paid once; this is the
  realistic cost of a long-running dashboard or app that builds many charts
  per process lifetime.
- **Delivery** (`delivery_worker.py` + `delivery_orchestrator.py`): one
  process builds and actually writes 1,000 self-contained files to disk
  (SeraPlot/Plotly HTML, Matplotlib PNG), measuring real wall-clock
  delivery cost and output size -- not just in-memory object construction.
  Plotly is built with `include_plotlyjs=True` (the whole engine embedded
  inline) rather than `include_plotlyjs="cdn"`, so every tool's output is
  genuinely self-contained and comparable; Matplotlib's pie chart keeps its
  labels at every size instead of silently dropping them above 50
  categories, so every tool renders the same chart.

Both run across three Docker resource tiers to rule out "it only wins on a
beefy machine":

| Tier | Resources |
|---|---|
| `constrained` | 1 CPU, 512 MB RAM |
| `standard` | 2 CPU, 1.5 GB RAM |
| `generous` | 3 CPU, 3 GB RAM |

Chart types: `bar`, `line`, `scatter`, `histogram`, `pie`, `boxplot`.
Cold sizes go from 10 to 1,000,000 points/categories; warm sizes are
100/1,000/10,000 (chosen to stay inside a sane time budget at K=500
iterations). Every trial is seeded (`seed = 1000*n + trial` cold,
`2000*n + trial` warm) for reproducibility. A trial that exceeds its
timeout (45s cold, 90s warm) is recorded as a failure, never silently
dropped -- `results/*.csv`'s `success`/`error` columns carry every outcome.

### Running the Docker suite

```bash
cd tools/benchmarks
docker build --build-arg TOOL=seraplot -t bench-seraplot .
docker build --build-arg TOOL=matplotlib -t bench-matplotlib .
docker build --build-arg TOOL=plotly -t bench-plotly .

# cold sweep, one container per (tool, tier)
docker run --rm --cpus=1 --memory=512m -v "$PWD/results:/results" \
  bench-seraplot python -I orchestrator.py seraplot constrained /results/seraplot_constrained.csv /tmp/out

# warm sweep, same shape
docker run --rm --cpus=1 --memory=512m -v "$PWD/results:/results" \
  bench-seraplot python -I warm_orchestrator.py seraplot constrained /results/warm_seraplot_constrained.csv

# delivery sweep, same shape
docker run --rm --cpus=1 --memory=512m -v "$PWD/results:/results" \
  bench-seraplot python -I delivery_orchestrator.py seraplot constrained /results/delivery_seraplot_constrained.csv /tmp/out

python -I analyze.py
```

Repeat for `matplotlib`/`plotly` and the `standard`/`generous` tiers
(`--cpus=2 --memory=1536m` / `--cpus=3 --memory=3072m`). `analyze.py`
reads every CSV in `results/`, writes the merged `raw_cold.csv` /
`raw_warm.csv` into `report/`, and generates the comparison charts.

### What's in `results/`

- `results.json` -- the last full run of `run.py`.
- `{tool}_{tier}.csv` -- cold trials, one row per (chart_type, n, trial).
- `{tool}_{tier}_env.json` -- the exact environment each cold sweep ran
  in (Python version, platform, CPU count, tool version).
- `warm_{tool}_{tier}.csv` -- warm-loop trials.
- `warm_supplementary_bar_pie.csv` -- a smaller, separate K=20 run for
  `bar`/`pie` at n=1,000, needed because Matplotlib timed out on 30/30
  of the real K=500 trials for those two chart types in every tier (a
  real, reported finding, not a methodology gap -- see the failure data
  in `warm_*.csv` itself).
- `delivery_{tool}_{tier}.csv` -- real-file delivery trials, 1,000
  self-contained files per trial, 10 trials per (tool, tier).

### Issues this benchmark surfaced

- #29 -- chart builders silently dropped positional arguments beyond the
  title instead of raising an error. Fixed.
- #30 -- native fast-path builders (`bar`/`line`/`heatmap`/...) paid a
  ~100ms one-time numpy-import tax on the first call of a cold process,
  even when the caller never touched numpy. Fixed.
- #31 -- the old render-speed table compared non-equivalent columns,
  inflating its multiplier by roughly 46x. Fixed.
- Cold ratios were computed from `lib_ms` (library cost only) while being
  described as a full-pipeline comparison, output formats weren't
  equivalent (Plotly used CDN mode, not self-contained), Matplotlib's pie
  chart silently dropped labels above 50 categories, and ratios were a
  single number blended across every size and environment instead of a
  per-cell distribution. All four fixed above.
