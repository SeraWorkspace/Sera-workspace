<div align="center">

# SeraPlot

**Plot anything. Train anything. Ship anywhere.**

*A Rust-native engine for visualization, machine learning, and zero-friction delivery — benchmarked at a median 8× to 135× faster than Plotly and Matplotlib depending on the chart type, with files up to 149× smaller than Plotly's and NumPy as the only dependency.*

[![PyPI](https://img.shields.io/pypi/v/seraplot)](https://pypi.org/project/seraplot/)
[![npm](https://img.shields.io/npm/v/seraplot)](https://www.npmjs.com/package/seraplot)
[![NuGet](https://img.shields.io/nuget/v/SeraPlot)](https://www.nuget.org/packages/SeraPlot)
[![Maven Central](https://img.shields.io/maven-central/v/io.github.feur25/seraplot)](https://central.sonatype.com/artifact/io.github.feur25/seraplot)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/SeraWorkspace/Sera-workspace/blob/main/LICENSE)

</div>

<div class="lang-en">

## Seraplot, More than a charting library

SeraPlot is a complete data toolkit written in Rust. The same engine powers your visualizations, your machine learning, and the way you ship results to other people.

| Pillar | What you get |
|---|---|
| **Plot** | 109 chart types — 47 2D families, 55 3D charts, 7 map types. Built-in themes, palettes, animation, zoom, crosshair, export. |
| **Train** | Scikit-learn-compatible ML in Rust — DBSCAN, K-Means, RandomForest, GradientBoosting, SVM, PCA, GridSearchCV, train/test split. 1.3× to 686× faster. |
| **Stream & scale** | Live updates, downsampling for millions of points, drift detection, AutoML, diff mode, facet grids. |
| **Ship** | Self-contained HTML of a few tens of KB — no CDN, no backend; works offline, by email, in S3 and in air-gapped CI. |
| **Integrate** | Python, JavaScript, TypeScript, C#, Java, C++ and Rust. Pandas / NumPy native. |
| **Author** | Native VS Code extension — live preview, gallery, theme studio, snippets, auto-detection of `labels` / `values` from your code. |
| **Explore** | [Sera Desktop](../tooling/desktop.md), the SeraPlot data studio for Windows, macOS and Linux — every chart of your SeraPlot, notebooks, pipelines and dashboards, offline. |
| **Persist & export** | Save to HTML, PNG, SVG, PDF, pickle. Re-load trained ML models. CSP-safe output. |
| **Stay accessible** | A11y-tagged SVG, semantic HTML, keyboard navigation, locale-aware number formatting. |

> **One library replaces:** matplotlib + plotly + dash + streamlit + seaborn + parts of scikit-learn — with one `pip install` and NumPy as the only dependency.

---

## Same chart — three libraries

<style>
.sp-tabs{border:1px solid var(--sp-border);border-radius:8px;overflow:hidden;margin:1.5em 0}
.sp-tab-btns{display:flex;background:var(--sp-surface);border-bottom:1px solid var(--sp-border);overflow-x:auto}
.sp-tb{padding:9px 22px;border:none;background:none;color:var(--sp-text-muted);cursor:pointer;font-size:13px;font-weight:600;border-bottom:2px solid transparent;transition:color .15s,border-color .15s;white-space:nowrap;flex:0 0 auto}
.sp-tc pre{margin:0;border-radius:0;overflow-x:auto;overflow-y:hidden;padding:14px 16px;box-sizing:border-box}
</style>

<div class="sp-tabs" id="g1">
<div class="sp-tab-btns">
<button class="sp-tb sp-act" onclick="spTab('g1','g1a',this)">SeraPlot — 2 lines</button>
<button class="sp-tb" onclick="spTab('g1','g1b',this)">Plotly — 4 lines</button>
<button class="sp-tb" onclick="spTab('g1','g1c',this)">Matplotlib — 7 lines</button>
</div>
<div id="g1a" class="sp-tc sp-on"><pre><code class="language-python">import seraplot as sp
sp.bar("Revenue by Product", labels=labels, values=values).save("chart.html")</code></pre></div>
<div id="g1b" class="sp-tc"><pre><code class="language-python">import plotly.express as px
fig = px.bar(x=labels, y=values, title="Revenue by Product")
fig.update_layout(template="plotly_white")
fig.write_html("chart.html")</code></pre></div>
<div id="g1c" class="sp-tc"><pre><code class="language-python">import matplotlib.pyplot as plt
fig, ax = plt.subplots(figsize=(9, 5))
ax.bar(labels, values, color="#6366f1")
ax.set_title("Revenue by Product")
ax.set_ylabel("Revenue")
plt.tight_layout()
plt.savefig("chart.png")</code></pre></div>
</div>

|               |  SeraPlot | Plotly | Matplotlib |
| ------------- | :-------: | :----: | :--------: |
| Lines of code |   **2**   |    4   |      7     |
| Output        |    HTML   |  HTML  |     PNG    |
| File size     | **34.9 KB** | 4,460 KB | 13.1 KB |
| Interactive   |     ✅     |    ✅   |      ❌     |
| Required packages | 1 (NumPy) | 2 | 9 |

File sizes come from the delivery benchmark below; required packages from each project's PyPI metadata (SeraPlot 2.8.9, Plotly 5.24.1, Matplotlib 3.9.2).

---

## Why SeraPlot?

**Fun facts, all measured** — full raw data and the scripts to reproduce every one of them live in [`tools/benchmarks/`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks):

- A dashboard that builds 500 bar charts in a row finishes before Matplotlib has drawn its 30th — Matplotlib didn't complete a single 500-build sustained loop on categorical charts within a 90-second cap, in any of 3 tested environments.
- One `pip install seraplot` replaces Matplotlib + Plotly + Dash + Streamlit + Seaborn and part of scikit-learn — one engine, NumPy as the only dependency, no CDN, no backend.
- SeraPlot isn't faster at everything. At very large datasets (1,000,000+ points), Matplotlib actually wins on a couple of chart types — we measure that too and say so, because a benchmark you can't contradict isn't a benchmark.
- SeraPlot is also available across JS/TS, Rust, Python, C#, Java and C++, with the same command names in every language.

### Why SeraPlot, and not Plotly or Matplotlib?

Plotly and Matplotlib are mature, excellent tools — SeraPlot isn't trying to replace them for every job. Reach for SeraPlot when:

- You're shipping charts to people who don't control their environment — email, S3, air-gapped networks. A self-contained HTML file a few tens of KB large just works, without a multi-megabyte bundle or a static image.
- You're building something that renders a lot of charts fast — a live dashboard, a report generator, a CLI tool — where the gap is widest.
- You want one engine for plotting, basic ML, and dataframe work instead of stitching three ecosystems together, with a chunk-resume system for recovering from a crash and multiple aliases for the same method (e.g. `sp.build_bar_chart` / `sp.bar_chart` / `sp.bar` / `sp.bars`).

---

## 1000 charts. Measured.

An earlier version of this section timed SeraPlot's in-memory HTML string against Plotly's HTML *with a CDN reference* and Matplotlib's PNG *written to disk* -- three different operations, presented as one comparison. That was a real methodology bug, flagged by outside review, and it's gone: every number below comes from the [real self-contained delivery benchmark](#real-self-contained-delivery) further down this page, where all three tools do the exact same job -- build a chart and actually write a complete, self-contained file to disk. No CDN mode, no in-memory shortcut, no disk-write exemption for anyone.

| Scale | SeraPlot | Plotly | Matplotlib |
|-------|:--------:|:------:|:----------:|
| 1,000 files written to disk | **0.19 s** | 38.2 s | 53.4 s |
| 10,000 files written to disk | **~1.9 s** | ~6.4 min | ~8.9 min |
| 100,000 files written to disk | **~19 s** | ~64 min | ~89 min |

SeraPlot is ~204x faster than Plotly and ~285x faster than Matplotlib at this exact, apples-to-apples task -- see the full breakdown, every environment tested separately, and the raw per-trial data in [`tools/benchmarks/`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks).

---

## Render core speed

**Benchmark: 10,548 cold-process trials + 1,620 warm-loop sweeps (810,000 chart builds), 6 chart types, 6 sizes (10 to 1,000,000), 3 Docker resource tiers, against Plotly and Matplotlib. Full pipeline timed end to end — import, build, and HTML serialization, for every tool, on the same footing. Raw CSVs, environment specs, and the scripts to reproduce every number below are checked into [`tools/benchmarks/`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks).**

<iframe src="../previews/bench-cold-speed.html?v=20261129c" style="width:100%;height:480px;border:none;border-top:1px solid #334155"></iframe>

| Chart type | vs Plotly (median, range) | vs Matplotlib (median, range) |
|-------|:--------:|:--------:|
| Bar | **15.8×** [2.9×–28.5×] | **135×** [70×–605×] |
| Line | **9.3×** [2.1×–18.6×] | **28×** [0.6×–53×] |
| Scatter | **8.8×** [1.9×–16.6×] | **26×** [2.2×–56×] |
| Histogram | **8.7×** [1.2×–15.2×] | **28×** [1.1×–47×] |
| Pie | **13.3×** [1.1×–20.4×] | **71×** [39×–187×] |
| Box Plot | **7.9×** [0.8×–15.3×] | **23×** [0.35×–50×] |

Median per-cell ratio (chart type × size × resource tier), with the full min-max range shown so the spread isn't hidden — one fresh process per call. In a long-running process that builds many charts in a row (a dashboard, an app), import cost is paid once and the gap widens further — on categorical charts specifically, Matplotlib didn't finish the warm-loop sweep at all within its timeout, which is where "thousands of times faster" comes from. Full breakdown, methodology, and reproduction instructions in [`tools/benchmarks/README.md`](https://github.com/SeraWorkspace/Sera-workspace/blob/main/tools/benchmarks/README.md).

---

## Real self-contained delivery

Not simulated: 1,000 real chart files, fully self-contained, actually written to disk by each tool — the exact scenario of shipping a batch of reports. The timer starts after each library is already imported (import cost is measured and reported separately above) and covers everything else: generating the data, building the chart, and writing the complete file to disk. SeraPlot and Plotly both produce interactive HTML here; Matplotlib produces a static PNG -- that difference is the whole point of the next two paragraphs, not something papered over by putting all three on one axis.

<iframe src="../previews/bench-delivery-cost.html?v=20261129f" style="width:100%;height:480px;border:none;border-top:1px solid #334155"></iframe>
<iframe src="../previews/bench-delivery-size.html?v=20261129f" style="width:100%;height:480px;border:none;border-top:1px solid #334155"></iframe>
<iframe src="../previews/bench-delivery-trend.html?v=20261129f" style="width:100%;height:480px;border:none;border-top:1px solid #334155"></iframe>
<iframe src="../previews/bench-delivery-by-env.html?v=20261129f" style="width:100%;height:480px;border:none;border-top:1px solid #334155"></iframe>

| Tool | ms/chart | KB/chart |
|---|:--:|:--:|
| SeraPlot | **0.19 ms** | **34.9 KB** |
| Plotly | 38.2 ms (204× slower) | 4,460 KB (128× larger) |
| Matplotlib | 53.4 ms (285× slower) | 13.1 KB (PNG, not interactive) |

SeraPlot's file is bigger than Matplotlib's PNG for a concrete reason, not a regression: it ships a full interactive system (tooltip, drag-to-zoom selection, legend support, accessibility) in every file by default, while a PNG has none of that built in -- about 26 KB of the 34.9 KB is that JS, not chart data. Matplotlib's PNG is smaller and loads instantly, but can't be interacted with at all.

The third tab is easy to misread as "who's best" -- it isn't. It shows each tool's own run-to-run swing as a *percentage* of its own median, which makes SeraPlot's line look like the shakiest of the three. In absolute milliseconds it's the opposite: across the same 10 trials, SeraPlot's best-to-worst spread is **0.13 ms** (0.13-0.26 ms), versus **12.2 ms** for Matplotlib and **20.2 ms** for Plotly -- SeraPlot is the most stable by 95-158x in real terms. The percentage view just makes a tiny, irrelevant amount of OS scheduling jitter look large next to a 0.19 ms baseline, and small next to a 53 ms one. Reported as-is, not smoothed over, precisely so a chart like this doesn't get mistaken for the opposite of what the raw numbers say.

The fourth tab breaks the median down by resource tier instead of hiding the three Docker environments behind one blended number. SeraPlot's advantage doesn't shrink on weaker hardware -- it's actually *wider*: 421x faster than Matplotlib on the 1-CPU/512MB tier, versus 223x on the 3-CPU/3GB tier (Plotly: 286x down to 214x). Every environment's own CSV is in the repo, nothing is aggregated away in the raw data.

Raw data and reproduction script in [`tools/benchmarks/`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks).

---

## Real-browser interactive benchmark

Building a file fast doesn't mean a browser displays it fast. This scenario, proposed directly by an external review, opens the actual output in a real, visible Chromium instance (Playwright-driven, 30 trials per tool) and times what the browser itself reports -- not a guess from the HTML size.

100,000-point interactive scatter chart, identical data for both tools: SeraPlot's canvas renderer against Plotly's WebGL renderer (`Scattergl`, the correct comparison at this point count -- plain SVG `Scatter` wouldn't be representative). Matplotlib is left out of this specific comparison for the same reason it's called out everywhere else on this page: its output is a static PNG with no zoom, no pan, nothing for a browser to interact with. Forcing a number into that gap would be exactly the kind of apples-to-oranges comparison the rest of this page exists to avoid.

<iframe src="../previews/bench-interactive-timing.html?v=20261129f" style="width:100%;height:480px;border:none;border-top:1px solid #334155"></iframe>
<iframe src="../previews/bench-interactive-memory.html?v=20261129f" style="width:100%;height:480px;border:none;border-top:1px solid #334155"></iframe>

| Metric | SeraPlot | Plotly | Ratio |
|---|---:|---:|---:|
| Full page load | 554 ms | 953 ms | 1.72x |
| First contentful paint | 560 ms | 964 ms | 1.72x |
| Zoom (5 wheel steps) | 176 ms | 181 ms | ~tied |
| Pan (drag) | 217 ms | 433 ms | 2.0x |
| JS heap after load+interaction | 1.85 MB | 25.6 MB | 13.8x |

Zoom is reported as a genuine tie, not rounded into a win -- both renderers keep up with the input at this point count. Pan and the page-weight metrics show a real, repeatable gap. Full methodology (First Contentful Paint read from the browser's own Performance API, memory via the Chrome DevTools Protocol, synthetic wheel/drag events settled to the next animation frame) and raw per-trial data in [`tools/benchmarks/interactive/`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks/interactive).

---

## Five libraries, stage by stage

The comparisons above cover three libraries. This one adds Altair and Bokeh and times each stage on its own, with pinned versions and one command to run it again: `python tools/benchmarks/run.py`.

<!-- benchmark machine en -->

Measured on 2026-12-27 at commit `16c84163`, AMD EPYC 7763 64-Core Processor, 4 logical cores, 15.6 GB, Linux-7.0.0-1024-azure-x86_64-with-glibc2.43, Python 3.12.16 (GitHub-hosted runner). Each value is the median of up to 45 runs in 3 separate processes, after 5 warm-up runs per process, with the middle half of the runs in brackets. Browser and import times come from 15 runs in one pass. A `*` marks a value whose middle half is wider than 25% of the median.

Versions: numpy 2.5.5, seraplot 2.8.9.post5, plotly 7.3.0, kaleido 1.5.2, matplotlib 3.11.2, altair 6.4.0, vl-convert-python 1.9.0.post1, pandas 3.1.2, bokeh 3.10.2, selenium 4.55.0, rust rustc 1.101.0 (4fe83d837 2026-12-22), node v22.24.0, java openjdk version "17.0.21.1" 2026-11-17, dotnet 11.0.101, c++ c++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0, chromium 161.0.8219.4.

<!-- /benchmark -->

**Marks on the page, in ms** — from the data in memory to the first frame that shows the marks in headless Chromium:

<!-- benchmark drawn en -->

| Chart | Items | SeraPlot | Plotly | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 34.5\* (28.7 to 35.8) | 498 (496 to 505) | 155 (153 to 164) | 303 (301 to 306) |
| Bar | 100 | 44.5\* (43.3 to 45.3) | 529 (516 to 536) | 171 (158 to 175) | 306 (300 to 308) |
| Bar | 1,000 | 42.9\* (41.7 to 44.6) | 573 (570 to 577) | 251 (241 to 258) | 370 (368 to 374) |
| Pie | 5 | 32.5\* (23.8 to 35.2) | 549 (541 to 551) | 154 (150 to 159) | 307 (305 to 309) |
| Pie | 20 | 35.6\* (29.0 to 37.1) | 617 (615 to 622) | 154 (153 to 157) | 314 (312 to 318) |
| Pie | 100 | 43.4\* (41.2 to 47.2) | 759 (745 to 769) | 173 (167 to 183) | 340 (334 to 344) |
| Histogram | 100 | 35.2\* (29.5 to 36.8) | 515 (502 to 518) | 164 (149 to 166) | 294 (292 to 300) |
| Histogram | 10,000 | 37.6 (31.4 to 39.5) | 505 (504 to 520) | 203 (189 to 206) | 298 (294 to 299) |
| Histogram | 100,000 | 46.2\* (43.6 to 56.6) | 563 (557 to 573) | 538 (530 to 543) | 294 (292 to 300) |
| Line | 100 | 31.9\* (22.0 to 32.8) | 512 (500 to 516) | 156 (155 to 174) | 284 (280 to 292) |
| Line | 10,000 | 55.9 (48.7 to 57.0) | 797 (792 to 804) | 268 (266 to 269) | 311 (305 to 315) |
| Line | 100,000 | 175 (173 to 176) | 1,609 (1,598 to 1,615) | 1,150 (1,136 to 1,159) | 402 (397 to 409) |
| Scatter | 100 | 38.7\* (30.3 to 40.6) | 513 (502 to 516) | 158 (156 to 174) | 294 (291 to 296) |
| Scatter | 10,000 | 49.0 (46.4 to 54.5) | 698 (691 to 703) | 401 (388 to 408) | 393 (389 to 395) |
| Scatter | 100,000 | 190 (189 to 197) | 907 (899 to 915) | 2,544 (2,509 to 2,585) | 873 (870 to 880) |

<!-- /benchmark -->

**Where SeraPlot is slower or tied, in ms:**

<!-- benchmark losses en -->

| Comparison | Chart | Items | SeraPlot | Faster than SeraPlot | Tied with SeraPlot |
| --- | --- | ---: | ---: | ---: | ---: |
| HTML text in memory | Line | 100,000 | 101 | Plotly 44.7, Bokeh 63.4 | – |
| HTML text in memory | Scatter | 100,000 | 100 | Plotly 45.5, Bokeh 85.4 | – |
| entry animation finished | Bar | 10 | 701 | Plotly 515, Altair 171, Bokeh 318 | – |
| entry animation finished | Bar | 100 | 1,205 | Plotly 545, Altair 186, Bokeh 318 | – |
| entry animation finished | Pie | 5 | 604 | Plotly 563, Altair 169, Bokeh 319 | – |
| entry animation finished | Pie | 20 | 871 | Plotly 631, Altair 171, Bokeh 320 | – |
| entry animation finished | Pie | 100 | 1,190 | Plotly 772, Altair 188, Bokeh 351 | – |
| entry animation finished | Histogram | 100 | 1,072 | Plotly 529, Altair 177, Bokeh 309 | – |
| entry animation finished | Histogram | 10,000 | 1,072 | Plotly 522, Altair 216, Bokeh 315 | – |
| entry animation finished | Histogram | 100,000 | 1,093 | Plotly 573, Altair 550, Bokeh 300 | – |
| entry animation finished | Scatter | 100 | 1,105 | Plotly 528, Altair 174, Bokeh 302 | – |
| as PNG | Line | 10,000 | not available | Plotly 482, Matplotlib 72.0, Altair 294, Bokeh 413 | – |
| as PNG | Line | 100,000 | not available | Plotly 1,304, Matplotlib 78.1, Altair 1,607, Bokeh 510 | – |
| as PNG | Scatter | 10,000 | not available | Plotly 369, Matplotlib 72.1, Altair 565, Bokeh 527 | – |
| as PNG | Scatter | 100,000 | not available | Plotly 623, Matplotlib 133, Altair 4,542, Bokeh 1,063 | – |

<!-- /benchmark -->

HTML, PNG, import, engine and per-language timings are in the [benchmark README](https://github.com/SeraWorkspace/Sera-workspace/blob/main/tools/benchmarks/README.md).

---

## Output file size

Plotly embeds its whole JavaScript library in every self-contained HTML file. A SeraPlot file holds the finished chart and a small inline script for tooltips, zoom and the legend. Median file size at 100 points, from the cold benchmark in [`tools/benchmarks/`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks):

| Chart | SeraPlot | Plotly | Matplotlib (PNG) |
|---|---:|---:|---:|
| Bar | 70.5 KB | 4,462 KB | 21.7 KB |
| Line | 34.6 KB | 4,462 KB | 33.3 KB |
| Scatter | 38.4 KB | 4,462 KB | 13.5 KB |
| Histogram | 29.9 KB | 4,461 KB | 9.9 KB |
| Box plot | 36.2 KB | 4,462 KB | 12.7 KB |
| Pie | 70.0 KB | 4,462 KB | 141.6 KB |

Matplotlib writes static PNG, SVG or PDF images: usually smaller than an interactive HTML file, but with nothing to hover, zoom or click.

---

## What SeraPlot actually is

SeraPlot is not a wrapper around Plotly, Chart.js, or D3.

It is a **Rust-native rendering engine**: it writes the finished chart as SVG or canvas, plus a small inline script for interaction. No charting library is bundled in the file.

That's why a chart weighs tens of KB instead of 4.4 MB.

---

## Deploy from an API

<div class="sp-tabs" id="g2">
<div class="sp-tab-btns">
<button class="sp-tb sp-act" onclick="spTab('g2','g2a',this)">SeraPlot — 7 lines</button>
<button class="sp-tb" onclick="spTab('g2','g2b',this)">Plotly — 8 lines</button>
<button class="sp-tb" onclick="spTab('g2','g2c',this)">Matplotlib — 16 lines</button>
</div>
<div id="g2a" class="sp-tc sp-on"><pre><code class="language-python">from fastapi import FastAPI
from fastapi.responses import HTMLResponse
import seraplot as sp
app = FastAPI()
@app.get("/chart", response_class=HTMLResponse)
def revenue_chart():
    return sp.bar("Revenue", labels=labels, values=values).html</code></pre></div>
<div id="g2b" class="sp-tc"><pre><code class="language-python">from fastapi import FastAPI
from fastapi.responses import HTMLResponse
import plotly.express as px
app = FastAPI()
@app.get("/chart", response_class=HTMLResponse)
def revenue_chart():
    fig = px.bar(x=labels, y=values, title="Revenue")
    return fig.to_html(full_html=True)</code></pre></div>
<div id="g2c" class="sp-tc"><pre><code class="language-python">from fastapi import FastAPI
from fastapi.responses import FileResponse
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import tempfile
app = FastAPI()
@app.get("/chart")
def revenue_chart():
    fig, ax = plt.subplots(figsize=(9, 5))
    ax.bar(labels, values)
    ax.set_title("Revenue")
    path = tempfile.mktemp(suffix=".png")
    plt.savefig(path)
    plt.close()
    return FileResponse(path, media_type="image/png")</code></pre></div>
</div>

<script>
function spTab(g, id, btn) {
  var root = document.getElementById(g);
  root.querySelectorAll('.sp-tc').forEach(function(e){e.classList.remove('sp-on');});
  root.querySelectorAll('.sp-tb').forEach(function(b){b.classList.remove('sp-act');});
  document.getElementById(id).classList.add('sp-on');
  btn.classList.add('sp-act');
  if (window.hljs) document.getElementById(id).querySelectorAll('code').forEach(function(c){try{(hljs.highlightElement||hljs.highlightBlock).call(hljs,c);}catch(e){}});
}
document.addEventListener('DOMContentLoaded', function() {
  if (window.hljs) document.querySelectorAll('.sp-tc code').forEach(function(c){try{(hljs.highlightElement||hljs.highlightBlock).call(hljs,c);}catch(e){}});
});
</script>

Plotly returns about 4.4 MB per request, with its library embedded. Matplotlib returns a static PNG.
SeraPlot returns about 35 KB of interactive HTML, built in memory.

---

## Everything SeraPlot does

- **109 chart types** — 47 2D families, 55 3D charts and 7 map types, most 2D families with a 3D version
- **Pandas & NumPy native** — pass Series and arrays directly as labels and values
- **7 built-in themes** — dark, light, scientific, apple, notion, minimal, neon
- **Global config** — `sp.config()` sets font, zoom, crosshair, animation across all charts
- **One dependency** — NumPy; the renderer itself is pure Rust
- **63× to 149× smaller files than Plotly** — no charting library bundled in the file
- **Multi-language** — Python, JavaScript/TypeScript (npm), C# (NuGet), Java (Maven Central), C++ and Rust
- **DBSCAN up to 600× faster** than scikit-learn
- **Native machine learning** — some ML methods are included by default
- **Works everywhere** — Python 3.9+, pre-built wheels for Windows, macOS and Linux

---

## See it in action

<figure class="sp-video-embed">

<video controls preload="metadata" poster="../media/video/tuto_doc_poster.jpg" playsinline>
<source src="../media/video/tuto_doc.mp4" type="video/mp4">
</video>

<figcaption>A walkthrough of the SeraPlot documentation site</figcaption>

</figure>

## Navigation

- **[Installation](installation.md)** — `pip install seraplot`
- **[Showcase](../showcase.md)** — every chart type in one gallery
- **[Chart Methods](chart-methods.md)** — all universal Chart methods
- **[2D Charts](../charts/2d/index.md)** — 47 chart families
- **[3D Charts](../charts/3d/index.md)** — 55 interactive 3D charts

</div>

<div class="lang-fr">

## Seraplot - Bien plus qu'une bibliothèque de graphiques

> **« Tout tracer. Tout entraîner. Partout déployer. »**

SeraPlot est une boîte à outils data complète écrite en Rust. Le même moteur propulse vos visualisations, votre machine learning, et la façon dont vous livrez les résultats à vos collègues.

| Pilier | Ce que vous obtenez |
|---|---|
| **Tracer** | 109 types de graphiques — 47 familles 2D, 55 graphiques 3D, 7 types de cartes. Thèmes intégrés, palettes, animations, zoom, crosshair, export. |
| **Entraîner** | ML compatible scikit-learn en Rust — DBSCAN, K-Means, RandomForest, GradientBoosting, SVM, PCA, GridSearchCV, train/test split. De 1,3× à 686× plus rapide. |
| **Streamer & passer à l'échelle** | Mises à jour en direct, downsampling pour des millions de points, détection de drift, AutoML, mode diff, grilles de facettes. |
| **Déployer** | HTML autonome de quelques dizaines de Ko — pas de CDN, pas de backend ; fonctionne hors-ligne, par e-mail, sur S3 et en CI isolée. |
| **Intégrer** | Python, JavaScript, TypeScript, C#, Java, C++ et Rust. Pandas / NumPy nativement. |
| **Coder** | Extension VS Code native — aperçu en direct, galerie, studio de thèmes, snippets, détection automatique des `labels` / `values` depuis votre code. |
| **Explorer** | [Sera Desktop](../tooling/desktop.md), le studio de données SeraPlot pour Windows, macOS et Linux — tous les graphiques de votre SeraPlot, notebooks, pipelines et tableaux de bord, hors ligne. |
| **Persister & exporter** | Export HTML, PNG, SVG, PDF, pickle. Rechargement des modèles ML entraînés. Sortie compatible CSP. |
| **Rester accessible** | SVG balisé a11y, HTML sémantique, navigation clavier, formatage numérique localisé. |

> **Une seule librairie remplace :** matplotlib + plotly + dash + streamlit + seaborn + une partie de scikit-learn — avec un seul `pip install` et NumPy pour seule dépendance.

---

## Même graphique — trois bibliothèques

<div class="sp-tabs" id="g1fr">
<div class="sp-tab-btns">
<button class="sp-tb sp-act" onclick="spTab('g1fr','g1fra',this)">SeraPlot — 2 lignes</button>
<button class="sp-tb" onclick="spTab('g1fr','g1frb',this)">Plotly — 4 lignes</button>
<button class="sp-tb" onclick="spTab('g1fr','g1frc',this)">Matplotlib — 7 lignes</button>
</div>
<div id="g1fra" class="sp-tc sp-on"><pre><code class="language-python">import seraplot as sp
sp.bar("Chiffre d'affaires par produit", labels=labels, values=values).save("chart.html")</code></pre></div>
<div id="g1frb" class="sp-tc"><pre><code class="language-python">import plotly.express as px
fig = px.bar(x=labels, y=values, title="Chiffre d'affaires par produit")
fig.update_layout(template="plotly_white")
fig.write_html("chart.html")</code></pre></div>
<div id="g1frc" class="sp-tc"><pre><code class="language-python">import matplotlib.pyplot as plt
fig, ax = plt.subplots(figsize=(9, 5))
ax.bar(labels, values, color="#6366f1")
ax.set_title("Chiffre d'affaires par produit")
ax.set_ylabel("Chiffre d'affaires")
plt.tight_layout()
plt.savefig("chart.png")</code></pre></div>
</div>

|                    |  SeraPlot | Plotly | Matplotlib |
| ------------------ | :-------: | :----: | :--------: |
| Lignes de code     |   **2**   |    4   |      7     |
| Sortie             |    HTML   |  HTML  |     PNG    |
| Taille fichier     | **34,9 Ko** | 4 460 Ko | 13,1 Ko |
| Interactif         |     ✅    |    ✅  |      ❌    |
| Paquets requis     | 1 (NumPy) | 2 | 9 |

Les tailles de fichier viennent du benchmark de livraison plus bas ; les paquets requis, des métadonnées PyPI de chaque projet (SeraPlot 2.8.9, Plotly 5.24.1, Matplotlib 3.9.2).

---

## Pourquoi SeraPlot ?

**Fun facts, tous mesurés** — données brutes et scripts de reproduction complets dans [`tools/benchmarks/`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks) :

- Un dashboard qui construit 500 graphiques en barres d'affilée a terminé avant que Matplotlib n'ait dessiné le 30e — Matplotlib n'a jamais terminé une seule boucle soutenue de 500 constructions sur des graphiques catégoriels dans les 90 secondes imparties, dans aucun des 3 environnements testés.
- Un seul `pip install seraplot` remplace Matplotlib + Plotly + Dash + Streamlit + Seaborn et une partie de scikit-learn — un seul moteur, NumPy pour seule dépendance, pas de CDN, pas de backend.
- SeraPlot n'est pas plus rapide sur tout. Sur de très gros volumes (1 000 000+ points), Matplotlib l'emporte réellement sur deux types de graphiques — on le mesure aussi et on le dit, parce qu'un benchmark qu'on ne peut pas contredire n'en est pas un.
- SeraPlot est aussi disponible en JS/TS, Rust, Python, C#, Java et C++, avec les mêmes noms de commandes dans chaque langage.

### Pourquoi SeraPlot, et pas Plotly ou Matplotlib ?

Plotly et Matplotlib sont des outils matures et excellents — SeraPlot ne cherche pas à les remplacer pour tous les usages. Préférez SeraPlot quand :

- Vous livrez des graphiques à des gens qui ne contrôlent pas leur environnement — email, S3, réseaux isolés. Un fichier HTML autonome de quelques dizaines de Ko fonctionne tout simplement, sans bundle de plusieurs mégaoctets ni image statique.
- Vous construisez quelque chose qui génère beaucoup de graphiques rapidement — un dashboard en direct, un générateur de rapports, un outil CLI — là où l'écart est le plus large.
- Vous voulez un seul moteur pour la visualisation, le ML de base et le travail sur dataframes plutôt que d'assembler trois écosystèmes, avec un système de reprise par chunks en cas de crash et plusieurs alias pour une même méthode (ex : `sp.build_bar_chart` / `sp.bar_chart` / `sp.bar` / `sp.bars`).

---

## 1 000 graphiques. Mesurés.

Une version precedente de cette section chronometrait la chaine HTML en memoire de SeraPlot contre le HTML de Plotly *avec une reference CDN* et le PNG de Matplotlib *ecrit sur disque* -- trois operations differentes, presentees comme une seule comparaison. C'etait un vrai bug de methodologie, signale par une revue externe, et il n'existe plus : chaque chiffre ci-dessous vient du [vrai benchmark de livraison autonome](#livraison-reelle-de-fichiers-autonomes) plus bas sur cette page, ou les trois outils font exactement le meme travail -- construire un graphique et reellement ecrire un fichier complet et autonome sur disque. Pas de mode CDN, pas de raccourci en memoire, pas d'exemption d'ecriture disque pour personne.

| Échelle | SeraPlot | Plotly | Matplotlib |
|---------|:--------:|:------:|:----------:|
| 1 000 fichiers ecrits sur disque | **0,19 s** | 38,2 s | 53,4 s |
| 10 000 fichiers ecrits sur disque | **~1,9 s** | ~6,4 min | ~8,9 min |
| 100 000 fichiers ecrits sur disque | **~19 s** | ~64 min | ~89 min |

SeraPlot est ~204x plus rapide que Plotly et ~285x plus rapide que Matplotlib sur cette tache exacte, comparable point par point -- detail complet, chaque environnement teste separement, et donnees brutes par essai dans [`tools/benchmarks/`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks).

---

## Vitesse du moteur de rendu

**Benchmark : 10 548 essais a froid + 1 620 boucles chaudes (810 000 graphiques construits), 6 types de graphique, 6 tailles (10 a 1 000 000), 3 paliers de ressources Docker, face a Plotly et Matplotlib. Pipeline complet chronometre de bout en bout — import, construction et serialisation HTML, pour chaque outil, sur un pied d'egalite. CSV bruts, specs d'environnement et scripts de reproduction dans [`tools/benchmarks/`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks).**

<iframe src="../previews/bench-cold-speed.html?v=20261129c" style="width:100%;height:480px;border:none;border-top:1px solid #334155"></iframe>

| Type de graphique | vs Plotly (mediane, plage) | vs Matplotlib (mediane, plage) |
|-------|:--------:|:--------:|
| Barres | **15,8×** [2,9×–28,5×] | **135×** [70×–605×] |
| Ligne | **9,3×** [2,1×–18,6×] | **28×** [0,6×–53×] |
| Nuage de points | **8,8×** [1,9×–16,6×] | **26×** [2,2×–56×] |
| Histogramme | **8,7×** [1,2×–15,2×] | **28×** [1,1×–47×] |
| Camembert | **13,3×** [1,1×–20,4×] | **71×** [39×–187×] |
| Boîte à moustaches | **7,9×** [0,8×–15,3×] | **23×** [0,35×–50×] |

Mediane du ratio par cellule (type de graphique × taille × palier de ressources), plage min-max affichee pour ne pas cacher la dispersion — un process neuf par appel. Dans un process qui construit beaucoup de graphiques d'affilee (un dashboard, une appli), le cout d'import n'est paye qu'une fois et l'ecart se creuse encore — sur les graphiques categoriels specifiquement, Matplotlib n'a meme pas termine le sweep chaud dans son delai, d'ou le "des milliers de fois plus rapide". Detail complet, methodologie et instructions de reproduction dans [`tools/benchmarks/README.md`](https://github.com/SeraWorkspace/Sera-workspace/blob/main/tools/benchmarks/README.md).

---

## Livraison reelle de fichiers autonomes

Pas simule : 1000 vrais fichiers de graphique, entierement autonomes, reellement ecrits sur disque par chaque outil — le scenario exact de la livraison d'un lot de rapports. Le chronometre demarre une fois chaque bibliotheque deja importee (le cout d'import est mesure et rapporte separement plus haut) et couvre tout le reste : generer les donnees, construire le graphique, et ecrire le fichier complet sur disque. SeraPlot et Plotly produisent tous deux du HTML interactif ici ; Matplotlib produit un PNG statique -- cette difference est tout le sujet des deux paragraphes suivants, pas quelque chose de dissimule en mettant les trois sur un seul axe.

<iframe src="../previews/bench-delivery-cost.html?v=20261129f" style="width:100%;height:480px;border:none;border-top:1px solid #334155"></iframe>
<iframe src="../previews/bench-delivery-size.html?v=20261129f" style="width:100%;height:480px;border:none;border-top:1px solid #334155"></iframe>
<iframe src="../previews/bench-delivery-trend.html?v=20261129f" style="width:100%;height:480px;border:none;border-top:1px solid #334155"></iframe>
<iframe src="../previews/bench-delivery-by-env.html?v=20261129f" style="width:100%;height:480px;border:none;border-top:1px solid #334155"></iframe>

| Outil | ms/graphique | Ko/graphique |
|---|:--:|:--:|
| SeraPlot | **0,19 ms** | **34,9 Ko** |
| Plotly | 38,2 ms (204× plus lent) | 4 460 Ko (128× plus gros) |
| Matplotlib | 53,4 ms (285× plus lent) | 13,1 Ko (PNG, non interactif) |

Le fichier de SeraPlot est plus gros que le PNG de Matplotlib pour une raison concrete, pas une regression : il embarque par defaut un systeme interactif complet (infobulle, selection par glisser-zoomer, support de legende, accessibilite) dans chaque fichier, alors qu'un PNG n'a rien de tout ca -- environ 26 Ko sur les 34,9 Ko sont ce JS, pas les donnees du graphique. Le PNG de Matplotlib est plus petit et s'affiche instantanement, mais ne peut etre interagi avec du tout.

Le troisieme onglet se lit facilement a l'envers si on y cherche "qui est le meilleur" -- ce n'est pas sa question. Il montre l'ecart de chaque outil autour de sa propre mediane, en *pourcentage*, ce qui fait paraitre la ligne de SeraPlot comme la plus instable des trois. En millisecondes absolues, c'est l'inverse : sur les 10 memes essais, l'ecart entre le meilleur et le pire essai de SeraPlot est de **0,13 ms** (0,13-0,26 ms), contre **12,2 ms** pour Matplotlib et **20,2 ms** pour Plotly -- SeraPlot est le plus stable des trois, par un facteur de 95 a 158x en reel. La vue en pourcentage fait juste paraitre grande une gigue d'ordonnancement OS minuscule et sans consequence face a une base de 0,19 ms, et petite face a une base de 53 ms. Rapporte tel quel, sans etre lisse, precisement pour qu'un graphique comme celui-ci ne soit pas pris pour l'inverse de ce que disent les chiffres bruts.

Le quatrieme onglet decompose la mediane par palier de ressources plutot que de cacher les trois environnements Docker derriere un seul chiffre mélangé. L'avantage de SeraPlot ne retrecit pas sur du materiel plus faible -- il est au contraire *plus large* : 421x plus rapide que Matplotlib sur le palier 1 CPU/512 Mo, contre 223x sur le palier 3 CPU/3 Go (Plotly : 286x jusqu'a 214x). Le CSV propre a chaque environnement est dans le depot, rien n'est agrege dans les donnees brutes.

Donnees brutes et script de reproduction dans [`tools/benchmarks/`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks).

---

## Benchmark interactif en navigateur reel

Construire un fichier rapidement ne signifie pas qu'un navigateur l'affiche rapidement. Ce scenario, propose directement par une revue externe, ouvre la vraie sortie dans une instance Chromium reelle et visible (pilotee par Playwright, 30 essais par outil) et chronometre ce que le navigateur rapporte lui-meme -- pas une estimation a partir de la taille du HTML.

Graphique de nuage de points interactif a 100 000 points, donnees identiques pour les deux outils : le rendu canvas de SeraPlot contre le rendu WebGL de Plotly (`Scattergl`, la comparaison correcte a ce nombre de points -- un `Scatter` SVG classique ne serait pas representatif). Matplotlib est exclu de cette comparaison specifique pour la meme raison que partout ailleurs sur cette page : sa sortie est un PNG statique, sans zoom, sans deplacement, rien avec quoi un navigateur puisse interagir. Forcer un chiffre dans cet ecart serait exactement le genre de comparaison malhonnete que le reste de cette page cherche a eviter.

<iframe src="../previews/bench-interactive-timing.html?v=20261129f" style="width:100%;height:480px;border:none;border-top:1px solid #334155"></iframe>
<iframe src="../previews/bench-interactive-memory.html?v=20261129f" style="width:100%;height:480px;border:none;border-top:1px solid #334155"></iframe>

| Metrique | SeraPlot | Plotly | Ratio |
|---|---:|---:|---:|
| Chargement complet de la page | 554 ms | 953 ms | 1,72x |
| Premier affichage de contenu | 560 ms | 964 ms | 1,72x |
| Zoom (5 crans de molette) | 176 ms | 181 ms | ~egalite |
| Deplacement (glisser) | 217 ms | 433 ms | 2,0x |
| Tas memoire JS apres chargement+interaction | 1,85 Mo | 25,6 Mo | 13,8x |

Le zoom est rapporte comme une vraie egalite, pas arrondi en victoire -- les deux moteurs suivent l'entree utilisateur a ce nombre de points. Le deplacement et les metriques de poids de page montrent un ecart reel et reproductible. Methodologie complete (First Contentful Paint lu depuis l'API Performance du navigateur, memoire via le Chrome DevTools Protocol, evenements de molette/glisser synthetiques stabilises jusqu'a la prochaine frame d'animation) et donnees brutes par essai dans [`tools/benchmarks/interactive/`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks/interactive).

---

## Cinq bibliothèques, étape par étape

Les comparaisons ci-dessus portent sur trois bibliothèques. Celle-ci ajoute Altair et Bokeh et mesure chaque étape séparément, avec des versions figées et une seule commande pour la relancer : `python tools/benchmarks/run.py`.

<!-- benchmark machine fr -->

Mesuré le 2026-12-27 au commit `16c84163`, AMD EPYC 7763 64-Core Processor, 4 cœurs logiques, 15.6 GB, Linux-7.0.0-1024-azure-x86_64-with-glibc2.43, Python 3.12.16 (machine hébergée par GitHub). Chaque valeur est la médiane de 45 mesures au plus dans 3 processus séparés, après 5 mesures de chauffe par processus, avec la moitié centrale des mesures entre parenthèses. Les temps du navigateur et d'import viennent de 15 mesures en une seule passe. Un `*` signale une moitié centrale plus large que 25 % de la médiane.

Versions: numpy 2.5.5, seraplot 2.8.9.post5, plotly 7.3.0, kaleido 1.5.2, matplotlib 3.11.2, altair 6.4.0, vl-convert-python 1.9.0.post1, pandas 3.1.2, bokeh 3.10.2, selenium 4.55.0, rust rustc 1.101.0 (4fe83d837 2026-12-22), node v22.24.0, java openjdk version "17.0.21.1" 2026-11-17, dotnet 11.0.101, c++ c++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0, chromium 161.0.8219.4.

<!-- /benchmark -->

**Éléments affichés, en ms** — des données en mémoire à la première image qui montre les éléments dans Chromium sans interface :

<!-- benchmark drawn fr -->

| Graphique | Éléments | SeraPlot | Plotly | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Barres | 10 | 34.5\* (28.7 à 35.8) | 498 (496 à 505) | 155 (153 à 164) | 303 (301 à 306) |
| Barres | 100 | 44.5\* (43.3 à 45.3) | 529 (516 à 536) | 171 (158 à 175) | 306 (300 à 308) |
| Barres | 1,000 | 42.9\* (41.7 à 44.6) | 573 (570 à 577) | 251 (241 à 258) | 370 (368 à 374) |
| Camembert | 5 | 32.5\* (23.8 à 35.2) | 549 (541 à 551) | 154 (150 à 159) | 307 (305 à 309) |
| Camembert | 20 | 35.6\* (29.0 à 37.1) | 617 (615 à 622) | 154 (153 à 157) | 314 (312 à 318) |
| Camembert | 100 | 43.4\* (41.2 à 47.2) | 759 (745 à 769) | 173 (167 à 183) | 340 (334 à 344) |
| Histogramme | 100 | 35.2\* (29.5 à 36.8) | 515 (502 à 518) | 164 (149 à 166) | 294 (292 à 300) |
| Histogramme | 10,000 | 37.6 (31.4 à 39.5) | 505 (504 à 520) | 203 (189 à 206) | 298 (294 à 299) |
| Histogramme | 100,000 | 46.2\* (43.6 à 56.6) | 563 (557 à 573) | 538 (530 à 543) | 294 (292 à 300) |
| Courbe | 100 | 31.9\* (22.0 à 32.8) | 512 (500 à 516) | 156 (155 à 174) | 284 (280 à 292) |
| Courbe | 10,000 | 55.9 (48.7 à 57.0) | 797 (792 à 804) | 268 (266 à 269) | 311 (305 à 315) |
| Courbe | 100,000 | 175 (173 à 176) | 1,609 (1,598 à 1,615) | 1,150 (1,136 à 1,159) | 402 (397 à 409) |
| Nuage de points | 100 | 38.7\* (30.3 à 40.6) | 513 (502 à 516) | 158 (156 à 174) | 294 (291 à 296) |
| Nuage de points | 10,000 | 49.0 (46.4 à 54.5) | 698 (691 à 703) | 401 (388 à 408) | 393 (389 à 395) |
| Nuage de points | 100,000 | 190 (189 à 197) | 907 (899 à 915) | 2,544 (2,509 à 2,585) | 873 (870 à 880) |

<!-- /benchmark -->

**Là où SeraPlot est plus lent ou à égalité, en ms :**

<!-- benchmark losses fr -->

| Comparaison | Graphique | Éléments | SeraPlot | Plus rapides que SeraPlot | À égalité avec SeraPlot |
| --- | --- | ---: | ---: | ---: | ---: |
| texte HTML en mémoire | Courbe | 100,000 | 101 | Plotly 44.7, Bokeh 63.4 | – |
| texte HTML en mémoire | Nuage de points | 100,000 | 100 | Plotly 45.5, Bokeh 85.4 | – |
| animation d'entrée terminée | Barres | 10 | 701 | Plotly 515, Altair 171, Bokeh 318 | – |
| animation d'entrée terminée | Barres | 100 | 1,205 | Plotly 545, Altair 186, Bokeh 318 | – |
| animation d'entrée terminée | Camembert | 5 | 604 | Plotly 563, Altair 169, Bokeh 319 | – |
| animation d'entrée terminée | Camembert | 20 | 871 | Plotly 631, Altair 171, Bokeh 320 | – |
| animation d'entrée terminée | Camembert | 100 | 1,190 | Plotly 772, Altair 188, Bokeh 351 | – |
| animation d'entrée terminée | Histogramme | 100 | 1,072 | Plotly 529, Altair 177, Bokeh 309 | – |
| animation d'entrée terminée | Histogramme | 10,000 | 1,072 | Plotly 522, Altair 216, Bokeh 315 | – |
| animation d'entrée terminée | Histogramme | 100,000 | 1,093 | Plotly 573, Altair 550, Bokeh 300 | – |
| animation d'entrée terminée | Nuage de points | 100 | 1,105 | Plotly 528, Altair 174, Bokeh 302 | – |
| en PNG | Courbe | 10,000 | indisponible | Plotly 482, Matplotlib 72.0, Altair 294, Bokeh 413 | – |
| en PNG | Courbe | 100,000 | indisponible | Plotly 1,304, Matplotlib 78.1, Altair 1,607, Bokeh 510 | – |
| en PNG | Nuage de points | 10,000 | indisponible | Plotly 369, Matplotlib 72.1, Altair 565, Bokeh 527 | – |
| en PNG | Nuage de points | 100,000 | indisponible | Plotly 623, Matplotlib 133, Altair 4,542, Bokeh 1,063 | – |

<!-- /benchmark -->

Les temps du HTML, du PNG, de l'import, du moteur et de chaque langage sont dans le [README des benchmarks](https://github.com/SeraWorkspace/Sera-workspace/blob/main/tools/benchmarks/README.md).

---

## Taille des fichiers de sortie

Plotly embarque toute sa bibliothèque JavaScript dans chaque fichier HTML autonome. Un fichier SeraPlot contient le graphique terminé et un petit script intégré pour les info-bulles, le zoom et la légende. Taille médiane des fichiers à 100 points, d'après le benchmark à froid de [`tools/benchmarks/`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks) :

| Graphique | SeraPlot | Plotly | Matplotlib (PNG) |
|---|---:|---:|---:|
| Barres | 70,5 Ko | 4 462 Ko | 21,7 Ko |
| Courbe | 34,6 Ko | 4 462 Ko | 33,3 Ko |
| Nuage de points | 38,4 Ko | 4 462 Ko | 13,5 Ko |
| Histogramme | 29,9 Ko | 4 461 Ko | 9,9 Ko |
| Boîte à moustaches | 36,2 Ko | 4 462 Ko | 12,7 Ko |
| Camembert | 70,0 Ko | 4 462 Ko | 141,6 Ko |

Matplotlib produit des images PNG, SVG ou PDF statiques : en général plus légères qu'un fichier HTML interactif, mais sans rien à survoler, zoomer ou cliquer.

---

## Ce qu'est réellement SeraPlot

SeraPlot n'est pas un wrapper autour de Plotly, Chart.js ou D3.

C'est un **moteur de rendu natif Rust** : il écrit le graphique terminé en SVG ou en canvas, avec un petit script intégré pour l'interaction. Aucune bibliothèque de graphiques n'est embarquée dans le fichier.

C'est pour ça qu'un graphique pèse quelques dizaines de Ko au lieu de 4,4 Mo.

---

## Déployer depuis une API

<div class="sp-tabs" id="g2fr">
<div class="sp-tab-btns">
<button class="sp-tb sp-act" onclick="spTab('g2fr','g2fra',this)">SeraPlot — 7 lignes</button>
<button class="sp-tb" onclick="spTab('g2fr','g2frb',this)">Plotly — 8 lignes</button>
<button class="sp-tb" onclick="spTab('g2fr','g2frc',this)">Matplotlib — 16 lignes</button>
</div>
<div id="g2fra" class="sp-tc sp-on"><pre><code class="language-python">from fastapi import FastAPI
from fastapi.responses import HTMLResponse
import seraplot as sp
app = FastAPI()
@app.get("/chart", response_class=HTMLResponse)
def revenue_chart():
    return sp.bar("Chiffre d'affaires", labels=labels, values=values).html</code></pre></div>
<div id="g2frb" class="sp-tc"><pre><code class="language-python">from fastapi import FastAPI
from fastapi.responses import HTMLResponse
import plotly.express as px
app = FastAPI()
@app.get("/chart", response_class=HTMLResponse)
def revenue_chart():
    fig = px.bar(x=labels, y=values, title="Chiffre d'affaires")
    return fig.to_html(full_html=True)</code></pre></div>
<div id="g2frc" class="sp-tc"><pre><code class="language-python">from fastapi import FastAPI
from fastapi.responses import FileResponse
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import tempfile
app = FastAPI()
@app.get("/chart")
def revenue_chart():
    fig, ax = plt.subplots(figsize=(9, 5))
    ax.bar(labels, values)
    ax.set_title("Chiffre d'affaires")
    path = tempfile.mktemp(suffix=".png")
    plt.savefig(path)
    plt.close()
    return FileResponse(path, media_type="image/png")</code></pre></div>
</div>

Plotly retourne environ 4,4 Mo par requête, bibliothèque comprise. Matplotlib retourne un PNG statique.
SeraPlot retourne environ 35 Ko de HTML interactif, construit en mémoire.

---

## Tout ce que SeraPlot fait

- **109 types de graphiques** — 47 familles 2D, 55 graphiques 3D et 7 types de cartes, la plupart des familles 2D avec une version 3D
- **Pandas & NumPy natifs** — passez directement des Series et des tableaux comme labels et valeurs
- **7 thèmes intégrés** — dark, light, scientific, apple, notion, minimal, neon
- **Configuration globale** — `sp.config()` définit la police, le zoom, le réticule, l'animation pour tous les graphiques
- **Une seule dépendance** — NumPy ; le moteur de rendu est en Rust pur
- **Fichiers 63× à 149× plus légers que ceux de Plotly** — aucune bibliothèque de graphiques embarquée
- **Multi-langage** — Python, JavaScript/TypeScript (npm), C# (NuGet), Java (Maven Central), C++ et Rust
- **DBSCAN jusqu'à 600× plus rapide** que scikit-learn
- **Machine learning natif** — plusieurs méthodes de ML sont incluses par défaut
- **Fonctionne partout** — Python 3.9+, wheels pré-compilés pour Windows, macOS et Linux

---

## À voir en action

<figure class="sp-video-embed">

<video controls preload="metadata" poster="../media/video/tuto_doc_poster.jpg" playsinline>
<source src="../media/video/tuto_doc.mp4" type="video/mp4">
</video>

<figcaption>Une visite guidée du site de documentation SeraPlot</figcaption>

</figure>

## Navigation

- **[Installation](installation.md)** — `pip install seraplot`
- **[Showcase](../showcase.md)** — tous les types de graphiques dans une galerie
- **[Méthodes des graphiques](chart-methods.md)** — toutes les méthodes universelles Chart
- **[Graphiques 2D](../charts/2d/index.md)** — 47 familles
- **[Graphiques 3D](../charts/3d/index.md)** — 55 graphiques 3D interactifs

</div>
