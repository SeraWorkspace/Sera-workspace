# Sera Desktop

<div id="sp-pip-wrap">
  <img id="sp-pip-img" src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/00-hero.png" alt="Sera Desktop in the dark theme showing retail revenue by region as a 3D bar chart" decoding="async" fetchpriority="high">
</div>

<div id="sp-pip-float">
  <img data-src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/charts.gif" alt="" decoding="async">
  <div class="sp-pip-bar">
    <span class="sp-pip-lbl">Sera Desktop</span>
    <button class="sp-pip-x" id="sp-pip-close" title="Close">×</button>
  </div>
</div>

<div class="lang-en">

**Sera Desktop** is the SeraPlot data studio: open a data file, look at its columns, clean it, chart it and share it, offline, with no account, on Windows, macOS and Linux. Every chart it draws is SeraPlot, and the catalog comes from the SeraPlot installed with your own Python.

**Release**: [v0.1.0 pre-release](https://github.com/SeraWorkspace/sera-desktop/releases/tag/v0.1.0) · **Source**: <https://github.com/SeraWorkspace/sera-desktop>

---

## Install

<div class="sp-isw">
<div class="sp-isw-hdr">
<button class="sp-isw-tab on" onclick="spIsw('en','win',this)">Windows</button>
<button class="sp-isw-tab" onclick="spIsw('en','linux',this)">Linux</button>
<button class="sp-isw-tab" onclick="spIsw('en','mac',this)">macOS</button>
<button class="sp-isw-tab" onclick="spIsw('en','src',this)">From source</button>
</div>
<div class="sp-isw-body">

<div id="sp-isw-en-win" class="sp-isw-pane on">
<p class="sp-isw-desc">Windows 10 and 11, x64. Pick the installer, or the MSI for managed deployments:</p>
<div class="sp-dk-dl">
<a class="sp-mkt-btn" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/Sera.Desktop_0.1.0_x64-setup.exe">Download the installer (.exe) →</a>
<a class="sp-dk-dl-alt" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/Sera.Desktop_0.1.0_x64_en-US.msi">.msi</a>
<a class="sp-dk-dl-alt" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/sera-desktop-v0.1.0-x86_64-pc-windows-msvc.zip">portable .zip</a>
</div>
<div class="sp-isw-note">
<span class="sp-isw-note-ico">💡</span>
<span>The WebView2 runtime is already part of Windows. The installers are not code-signed yet, so SmartScreen asks for confirmation the first time: <strong>More info › Run anyway</strong>.</span>
</div>
</div>

<div id="sp-isw-en-linux" class="sp-isw-pane">
<p class="sp-isw-desc">x64 and ARM64. An AppImage runs anywhere; the packages install system-wide:</p>
<pre><code class="language-bash">chmod +x Sera.Desktop_0.1.0_amd64.AppImage && ./Sera.Desktop_0.1.0_amd64.AppImage
sudo apt install ./Sera.Desktop_0.1.0_amd64.deb
sudo dnf install ./Sera.Desktop-0.1.0-1.x86_64.rpm</code></pre>
<div class="sp-dk-dl">
<a class="sp-mkt-btn" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/Sera.Desktop_0.1.0_amd64.AppImage">AppImage x64 →</a>
<a class="sp-dk-dl-alt" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/Sera.Desktop_0.1.0_amd64.deb">.deb x64</a>
<a class="sp-dk-dl-alt" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/Sera.Desktop-0.1.0-1.x86_64.rpm">.rpm x64</a>
<a class="sp-dk-dl-alt" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/Sera.Desktop_0.1.0_aarch64.AppImage">AppImage ARM64</a>
<a class="sp-dk-dl-alt" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/Sera.Desktop_0.1.0_arm64.deb">.deb ARM64</a>
<a class="sp-dk-dl-alt" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/Sera.Desktop-0.1.0-1.aarch64.rpm">.rpm ARM64</a>
</div>
<div class="sp-isw-note">
<span class="sp-isw-note-ico">📦</span>
<span>The portable <code>.tar.gz</code> archives need <code>libwebkit2gtk-4.1</code> on the system.</span>
</div>
</div>

<div id="sp-isw-en-mac" class="sp-isw-pane">
<p class="sp-isw-desc">macOS 11 or later. The <code>.dmg</code> installer is not part of v0.1.0 yet; until it lands, the Apple silicon build ships as a portable archive:</p>
<div class="sp-dk-dl">
<a class="sp-mkt-btn" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/sera-desktop-v0.1.0-aarch64-apple-darwin.tar.gz">Apple silicon archive (.tar.gz) →</a>
</div>
<div class="sp-isw-note">
<span class="sp-isw-note-ico">💡</span>
<span>Not notarized yet: Gatekeeper asks for confirmation the first time. Right-click the app and choose <strong>Open</strong>.</span>
</div>
</div>

<div id="sp-isw-en-src" class="sp-isw-pane">
<p class="sp-isw-desc">Rust and Node.js, then:</p>
<pre><code class="language-bash">git clone https://github.com/SeraWorkspace/sera-desktop
git clone --depth 1 https://github.com/SeraWorkspace/Sera-workspace
cd sera-desktop
node scripts/sync-wasm.mjs ../Sera-workspace
cargo run --release -p sera-desktop-studio</code></pre>
<div class="sp-isw-note">
<span class="sp-isw-note-ico">💡</span>
<span><code>sync-wasm</code> copies the SeraPlot WebAssembly engine into the app. Linux also needs <code>libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev</code>.</span>
</div>
</div>

</div>
</div>

---

## At a glance

<div class="sp-dk-grid">
<a class="sp-dk-card" href="#catalog"><span class="sp-dk-card-t">Chart catalog</span><span class="sp-dk-card-d">Every family and variant of your SeraPlot, pictured by SeraPlot.</span></a>
<a class="sp-dk-card" href="#studio"><span class="sp-dk-card-t">Chart studio</span><span class="sp-dk-card-d">Drag columns onto roles, set parameters, chain chart methods.</span></a>
<a class="sp-dk-card" href="#themes"><span class="sp-dk-card-t">Themes and appearance</span><span class="sp-dk-card-d">Theme studio, brand kits, app presets, fonts and backgrounds.</span></a>
<a class="sp-dk-card" href="#data"><span class="sp-dk-card-t">Data sources</span><span class="sp-dk-card-d">Files, URLs, the clipboard, databases and live streams.</span></a>
<a class="sp-dk-card" href="#explorer"><span class="sp-dk-card-t">Grid and inspector</span><span class="sp-dk-card-d">Column profiles, missing values, duplicates, correlations.</span></a>
<a class="sp-dk-card" href="#pipelines"><span class="sp-dk-card-t">Processes and pipelines</span><span class="sp-dk-card-d">Filters, sandboxed scripts and a pipeline debugger.</span></a>
<a class="sp-dk-card" href="#notebooks"><span class="sp-dk-card-t">Notebooks and the live link</span><span class="sp-dk-card-d">Jupyter notebooks that trade data with the app both ways.</span></a>
<a class="sp-dk-card" href="#dashboards"><span class="sp-dk-card-t">Dashboards and exports</span><span class="sp-dk-card-d">Linked dashboards, presentation, PNG to MP4 and code.</span></a>
<a class="sp-dk-card" href="#maps"><span class="sp-dk-card-t">Maps and plugins</span><span class="sp-dk-card-d">GeoJSON on SeraPlot maps, plugins in Rhai or Python.</span></a>
</div>

---

## Chart catalog {#catalog}

The catalog is never a fixed list. Sera Desktop asks the `seraplot` package of your Python for its chart registry, its variants, parameters, chart methods and map regions, and builds the gallery from it. Upgrade SeraPlot and its new charts appear in the app without an app update. Without SeraPlot in your Python, the app fetches the wheel of the latest [Sera-workspace release](https://github.com/SeraWorkspace/Sera-workspace/releases/latest) once; without Python at all, it uses the engine bundled with the app.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/48-catalog-2d.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/chart-catalog.gif" alt="The chart catalog with every 2D chart family and the bar variants pictured by SeraPlot" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Still image">Play</button></figure>

- Every family and every variant is a card pictured by SeraPlot from its own demo data, in 2D, 3D and on maps.
- Search by name, variant or alias; the search narrows the variants too.
- Pictures are drawn as their cards scroll into view and cached per SeraPlot version and theme, so the next visit is instant.

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/chart-catalog.md" target="_blank" rel="noopener">Full guide →</a>

---

## Chart studio {#studio}

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/04-chart-builder.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/charts.gif" alt="A bar chart of revenue by region with the inspector showing the chart types and the bar variants" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Still image">Play</button></figure>

| Step | What you do |
|------|-------------|
| **Pick** | Take a suggested chart, or pick any type and variant in the inspector on the right |
| **Bind** | Drag columns onto the chart's roles: labels, values, x, y, color, group |
| **Shape** | Aggregate with sum, mean, median, percentiles, counts or share of total; group dates by hour, week, month, quarter or fiscal year |
| **Tune** | Set each variant's own parameters with typed inputs, starting from SeraPlot's example values |
| **Explore** | Zoom, select and annotate on the preview; plot millions of points on lines and areas |

Every chart has a real [3D twin](https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/3d-charts.md) you rotate, zoom and pan with the mouse or a camera pad.

### Chart methods

Below the style, **Chart methods** lists every method of your SeraPlot, grouped like the [Chart Methods](../getting-started/chart-methods.md) page. **Only what changes this chart** hides the methods that leave the current chart untouched, measured on the variant's demo chart. Each method gets a form generated from its documented parameters; applied methods run in order, can be dragged, switched off or reset, and are kept in tabs, projects and every export.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/30-chart-methods.png" alt="A bar chart with a subtitle, value labels and a dashed target line, and the chart methods applied to it in the inspector" loading="lazy" decoding="async"></figure>

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/charts.md" target="_blank" rel="noopener">Full guide →</a>

---

## Themes and appearance {#themes}

Two layers, kept apart on purpose:

- **Chart themes** — a theme studio with live preview for the palette, fonts, sizes, title color, background, gridlines and entrance animation. Save themes for yourself or inside a project, share them as files, and turn one into a **brand kit** that stamps your logo on every chart, tab and export.
- **App appearance** — presets (Graphite, Paper, Harbor, Terminal, Atelier), light or dark, accent, surface colors, density, fonts, a background picture or GIF, and shared app themes.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/31-theme-studio.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/themes-and-brand-kits.gif" alt="The theme studio with a live preview" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Still image">Play</button></figure>

Exports keep SeraPlot's own colors by default; making them follow the app look is an opt-in. Chart methods you set explicitly always win over the app look.

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/themes-and-brand-kits.md" target="_blank" rel="noopener">Themes and brand kits →</a> <a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/appearance.md" target="_blank" rel="noopener">Appearance →</a>

---

## Data sources and databases {#data}

| Kind | Formats |
|------|---------|
| Delimited text | `.csv` `.tsv` `.txt` `.psv` … with delimiter, encoding and header detected |
| JSON and GeoJSON | `.json` `.ndjson` `.jsonl` `.geojson`, nested objects as dotted columns |
| Columnar | `.parquet` `.arrow` `.feather` `.ipc` |
| Spreadsheets | `.xlsx` `.xlsm` `.xlsb` `.xls` `.ods`, one dataset per sheet |
| SQLite | tables, views or a read-only SQL query |
| Database servers | PostgreSQL, MySQL, MariaDB and SQL Server, password kept in the system keychain |
| Elsewhere | a URL over HTTPS, a range pasted from Excel or Sheets, live streams from a file, a TCP/UDP socket or a serial port |

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/10-sqlite-query.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/opening-data.gif" alt="Picking the tables of a SQLite database and typing a SQL query" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Still image">Play</button></figure>

Large files load in the background and reopen instantly from the disk cache: 2 million rows parse in about 150 ms.

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/opening-data.md" target="_blank" rel="noopener">Full guide →</a>

---

## Grid, inspector and Data Explorer {#explorer}

The grid is virtualized and stays smooth on any file size, with sorting, search and cells copied straight into Excel. Every column gets a profile: its type, nulls, distribution and memory. The **Data Explorer** adds missing values, duplicates and a correlation matrix at a glance; right-click a column for its statistics, outliers, a chart or the pandas code that reproduces it, then export the cleaned rows to CSV, JSON, Parquet or Excel.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/31-explorer.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/data-explorer.gif" alt="The Data Explorer with missing values, duplicates and a correlation matrix" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Still image">Play</button></figure>

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/grid-and-profiles.md" target="_blank" rel="noopener">Grid and column profiles →</a> <a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/data-explorer.md" target="_blank" rel="noopener">Data Explorer →</a>

---

## Processes, scripts and pipelines {#pipelines}

- **Processes** filter rows and columns without touching the file, in steps you switch off, reorder and undo.
- **Scripts** rename, group, pivot, melt and join in a sandbox, rerun when the file changes, with unchanged steps cached. They are plain `.rhai` files.
- **Pipeline visualizer** draws every pandas, Polars or NumPy operation of a script or notebook as a live block graph. The **data debugger** pauses before any step and points at the one that dropped rows, brought `NaN` or retyped a column.
- **Versions, diff and replay** save versions of a dataset, compare any two, and record a run to replay it later.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/37-pipeline-flow.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/pipelines.gif" alt="A Python treatment drawn as a graph of blocks" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Still image">Play</button></figure>

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/pipelines.md" target="_blank" rel="noopener">Pipeline visualizer →</a> <a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/scripts.md" target="_blank" rel="noopener">Scripts →</a> <a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/processes.md" target="_blank" rel="noopener">Processes →</a>

---

## Notebooks and the live link {#notebooks}

Open any `.ipynb`, run cells and see rich outputs: tables, images, matplotlib figures and live SeraPlot charts. The notebook and the app share their data both ways:

1. **Send a dataset** from the *Datasets* panel to the notebook as a pandas or Polars variable, as shown in the app (filters, processes and scripts applied) or raw. It travels as Apache Arrow, never JSON.
2. The data arrives in a **linked cell** that holds the pandas or Polars code rebuilding it, so the notebook still runs anywhere. **Follow the app** re-runs it, and the cells that read it, whenever the app's filters change.
3. Every data frame the kernel creates comes back as a **live dataset** in the app, ready for the grid, the chart studio or a diff.
4. Open a cell's chart in the studio, edit it visually and **write it back** into the cell.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/71-notebook-round-trip.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/notebooks.gif" alt="A notebook with a linked cell at the top and the resulting data frame listed as a live dataset" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Still image">Play</button></figure>

Smart re-runs flag stale cells, a variable inspector and run history let you go back in time, a memory profiler catches leaks, and a notebook becomes an HTML or PDF report. Notebooks also work in [live sessions](https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/live-sessions.md) with others on your network.

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/notebooks.md" target="_blank" rel="noopener">Full guide →</a>

---

## Dashboards, presentation and exports {#dashboards}

Pin any chart, or a notebook cell's output, to a twelve-column dashboard with snapping, then link the charts of a dataset: one click highlights or filters them all. Press <kbd>F5</kbd> to present the charts and the dashboard full screen, slide by slide.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/33-linked-selection.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/dashboards.gif" alt="A dashboard where clicking East on the bar chart highlights it on the pie chart" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Still image">Play</button></figure>

| Export | What you get |
|--------|--------------|
| PNG | Any size, up to 4× for print |
| SVG / PDF | Vector, with selectable text in PDF |
| HTML | A self-contained interactive page |
| GIF / MP4 | The entrance animation, a Pulse chart running or a 3D chart turning |
| Code | The SeraPlot call in Python, JavaScript, C#, C++ or Java, methods included |

Python code opens back as a chart, so a chart can make the round trip between code and the studio.

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/dashboards.md" target="_blank" rel="noopener">Dashboards →</a> <a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/export.md" target="_blank" rel="noopener">Export →</a>

---

## Maps, GeoJSON and plugins {#maps}

Open a `.geojson` and draw its points at their own coordinates and its polygons with their own outlines, coloured or sized by a value, or colour SeraPlot's built-in countries and regions by name or code. Map land and borders follow the app's light or dark colors.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/53-geojson.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/geojson.gif" alt="A GeoJSON file of cities placed on a choropleth and sized by population" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Still image">Play</button></figure>

**Plugins** add file formats, script verbs, export formats, commands, column actions, notebook snippets, chart presets and themes. Install them from the community catalog, write your own in Rhai or Python, and reload them without restarting.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/47-plugin-catalog.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/plugins.gif" alt="The plugin catalog in the plugin manager" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Still image">Play</button></figure>

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/geojson.md" target="_blank" rel="noopener">GeoJSON and maps →</a> <a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/plugins.md" target="_blank" rel="noopener">Plugins →</a>

---

## Keyboard shortcuts

| Keys | Command |
|------|---------|
| <kbd>Ctrl</kbd> <kbd>O</kbd> | Open a dataset or a project |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>O</kbd> | Open from a URL |
| <kbd>Ctrl</kbd> <kbd>S</kbd> | Save the project |
| <kbd>Ctrl</kbd> <kbd>E</kbd> | Export the chart |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>C</kbd> | Copy the chart as an image |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>G</kbd> | Chart as Python code |
| <kbd>Ctrl</kbd> <kbd>N</kbd> | New chart |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>D</kbd> | Pin the chart to the dashboard |
| <kbd>Ctrl</kbd> <kbd>1</kbd> / <kbd>Ctrl</kbd> <kbd>2</kbd> / <kbd>Ctrl</kbd> <kbd>3</kbd> | Data, chart and dashboard views |
| <kbd>Ctrl</kbd> <kbd>F</kbd> | Find in the table |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>R</kbd> | Run the scripts |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>Enter</kbd> | Run every notebook cell |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>L</kbd> | Logs and run metrics |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>P</kbd> | Command palette |
| <kbd>F5</kbd> | Present |
| <kbd>F6</kbd> / <kbd>Shift</kbd> <kbd>F6</kbd> | Next / previous area |
| <kbd>F1</kbd> | SeraPlot documentation |

On macOS use <kbd>Cmd</kbd> instead of <kbd>Ctrl</kbd>. Every command can be rebound in **View › Keyboard shortcuts…**, and the whole app is usable from the keyboard and by screen readers.

---

## Command line

The same engine ships as a small CLI for scripts and quick checks:

```console
$ sera-desktop sales.csv
sales.csv — 2 rows × 3 columns, 165 B in memory
  region  categorical  0 nulls  100 B
  sales   numeric      0 nulls  24 B
  margin  numeric      0 nulls  24 B
```

`sera-desktop help` lists the other verbs: `describe`, `stats`, `bench`, `formats`, `commands`, `engine`.

---

## Feature guide

Each area has its own page in the app's repository, with steps, screenshots and shortcuts:

<div class="sp-dk-links">
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/opening-data.md" target="_blank" rel="noopener">Opening data</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/grid-and-profiles.md" target="_blank" rel="noopener">Grid and column profiles</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/data-explorer.md" target="_blank" rel="noopener">Data Explorer</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/processes.md" target="_blank" rel="noopener">Processes</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/scripts.md" target="_blank" rel="noopener">Scripts and pipelines</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/versions-and-diff.md" target="_blank" rel="noopener">Versions and data diff</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/reproducibility.md" target="_blank" rel="noopener">Reproducible runs</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/charts.md" target="_blank" rel="noopener">Charts</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/chart-catalog.md" target="_blank" rel="noopener">Chart catalog</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/3d-charts.md" target="_blank" rel="noopener">3D charts</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/geojson.md" target="_blank" rel="noopener">GeoJSON and maps</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/themes-and-brand-kits.md" target="_blank" rel="noopener">Themes and brand kits</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/dashboards.md" target="_blank" rel="noopener">Dashboards</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/presentation.md" target="_blank" rel="noopener">Presentation</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/export.md" target="_blank" rel="noopener">Export and copy</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/notebooks.md" target="_blank" rel="noopener">Notebooks</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/python.md" target="_blank" rel="noopener">Python</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/pipelines.md" target="_blank" rel="noopener">Pipeline visualizer and data debugger</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/plugins.md" target="_blank" rel="noopener">Plugins</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/tabs-and-windows.md" target="_blank" rel="noopener">Tabs and windows</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/projects-and-recovery.md" target="_blank" rel="noopener">Projects and recovery</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/live-sessions.md" target="_blank" rel="noopener">Live sessions</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/activity-journal.md" target="_blank" rel="noopener">Activity journal</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/run-logs.md" target="_blank" rel="noopener">Logs and run metrics</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/updates.md" target="_blank" rel="noopener">Updates</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/workspace.md" target="_blank" rel="noopener">Workspace</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/appearance.md" target="_blank" rel="noopener">Appearance</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/languages.md" target="_blank" rel="noopener">Languages</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/shortcuts.md" target="_blank" rel="noopener">Keyboard shortcuts</a>
</div>

---

## Source

Repository: <https://github.com/SeraWorkspace/sera-desktop> · Releases: <https://github.com/SeraWorkspace/sera-desktop/releases>

License: MIT. Writing in your editor instead? See the [VS Code extension](vscode.md).

</div>

<div class="lang-fr">

**Sera Desktop** est le studio de données de SeraPlot : ouvrez un fichier, regardez ses colonnes, nettoyez-le, faites-en un graphique et partagez-le, hors ligne, sans compte, sous Windows, macOS et Linux. Chaque graphique est dessiné par SeraPlot, et le catalogue vient du SeraPlot installé dans votre propre Python.

**Version** : [pré-version v0.1.0](https://github.com/SeraWorkspace/sera-desktop/releases/tag/v0.1.0) · **Code source** : <https://github.com/SeraWorkspace/sera-desktop>

---

## Installation

<div class="sp-isw">
<div class="sp-isw-hdr">
<button class="sp-isw-tab on" onclick="spIsw('fr','win',this)">Windows</button>
<button class="sp-isw-tab" onclick="spIsw('fr','linux',this)">Linux</button>
<button class="sp-isw-tab" onclick="spIsw('fr','mac',this)">macOS</button>
<button class="sp-isw-tab" onclick="spIsw('fr','src',this)">Depuis les sources</button>
</div>
<div class="sp-isw-body">

<div id="sp-isw-fr-win" class="sp-isw-pane on">
<p class="sp-isw-desc">Windows 10 et 11, x64. Prenez l'installeur, ou le MSI pour un déploiement géré :</p>
<div class="sp-dk-dl">
<a class="sp-mkt-btn" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/Sera.Desktop_0.1.0_x64-setup.exe">Télécharger l'installeur (.exe) →</a>
<a class="sp-dk-dl-alt" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/Sera.Desktop_0.1.0_x64_en-US.msi">.msi</a>
<a class="sp-dk-dl-alt" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/sera-desktop-v0.1.0-x86_64-pc-windows-msvc.zip">.zip portable</a>
</div>
<div class="sp-isw-note">
<span class="sp-isw-note-ico">💡</span>
<span>Le runtime WebView2 fait déjà partie de Windows. Les installeurs ne sont pas encore signés : SmartScreen demande une confirmation la première fois, <strong>Informations complémentaires › Exécuter quand même</strong>.</span>
</div>
</div>

<div id="sp-isw-fr-linux" class="sp-isw-pane">
<p class="sp-isw-desc">x64 et ARM64. L'AppImage se lance partout ; les paquets s'installent pour tout le système :</p>
<pre><code class="language-bash">chmod +x Sera.Desktop_0.1.0_amd64.AppImage && ./Sera.Desktop_0.1.0_amd64.AppImage
sudo apt install ./Sera.Desktop_0.1.0_amd64.deb
sudo dnf install ./Sera.Desktop-0.1.0-1.x86_64.rpm</code></pre>
<div class="sp-dk-dl">
<a class="sp-mkt-btn" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/Sera.Desktop_0.1.0_amd64.AppImage">AppImage x64 →</a>
<a class="sp-dk-dl-alt" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/Sera.Desktop_0.1.0_amd64.deb">.deb x64</a>
<a class="sp-dk-dl-alt" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/Sera.Desktop-0.1.0-1.x86_64.rpm">.rpm x64</a>
<a class="sp-dk-dl-alt" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/Sera.Desktop_0.1.0_aarch64.AppImage">AppImage ARM64</a>
<a class="sp-dk-dl-alt" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/Sera.Desktop_0.1.0_arm64.deb">.deb ARM64</a>
<a class="sp-dk-dl-alt" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/Sera.Desktop-0.1.0-1.aarch64.rpm">.rpm ARM64</a>
</div>
<div class="sp-isw-note">
<span class="sp-isw-note-ico">📦</span>
<span>Les archives portables <code>.tar.gz</code> ont besoin de <code>libwebkit2gtk-4.1</code> sur le système.</span>
</div>
</div>

<div id="sp-isw-fr-mac" class="sp-isw-pane">
<p class="sp-isw-desc">macOS 11 ou plus récent. L'installeur <code>.dmg</code> n'est pas encore dans la v0.1.0 ; en attendant, la version Apple silicon est fournie en archive portable :</p>
<div class="sp-dk-dl">
<a class="sp-mkt-btn" href="https://github.com/SeraWorkspace/sera-desktop/releases/download/v0.1.0/sera-desktop-v0.1.0-aarch64-apple-darwin.tar.gz">Archive Apple silicon (.tar.gz) →</a>
</div>
<div class="sp-isw-note">
<span class="sp-isw-note-ico">💡</span>
<span>Pas encore notarisée : Gatekeeper demande une confirmation la première fois. Clic droit sur l'application, puis <strong>Ouvrir</strong>.</span>
</div>
</div>

<div id="sp-isw-fr-src" class="sp-isw-pane">
<p class="sp-isw-desc">Rust et Node.js, puis :</p>
<pre><code class="language-bash">git clone https://github.com/SeraWorkspace/sera-desktop
git clone --depth 1 https://github.com/SeraWorkspace/Sera-workspace
cd sera-desktop
node scripts/sync-wasm.mjs ../Sera-workspace
cargo run --release -p sera-desktop-studio</code></pre>
<div class="sp-isw-note">
<span class="sp-isw-note-ico">💡</span>
<span><code>sync-wasm</code> copie le moteur WebAssembly de SeraPlot dans l'application. Sous Linux, installez aussi <code>libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev</code>.</span>
</div>
</div>

</div>
</div>

---

## En un coup d'œil

<div class="sp-dk-grid">
<a class="sp-dk-card" href="#catalogue"><span class="sp-dk-card-t">Catalogue de graphiques</span><span class="sp-dk-card-d">Chaque famille et variante de votre SeraPlot, dessinée par SeraPlot.</span></a>
<a class="sp-dk-card" href="#studio-fr"><span class="sp-dk-card-t">Studio de graphiques</span><span class="sp-dk-card-d">Glissez les colonnes sur les rôles, réglez les paramètres, enchaînez les méthodes.</span></a>
<a class="sp-dk-card" href="#themes-fr"><span class="sp-dk-card-t">Thèmes et apparence</span><span class="sp-dk-card-d">Studio de thèmes, kits de marque, préréglages, polices et fonds.</span></a>
<a class="sp-dk-card" href="#donnees"><span class="sp-dk-card-t">Sources de données</span><span class="sp-dk-card-d">Fichiers, URL, presse-papiers, bases de données et flux en direct.</span></a>
<a class="sp-dk-card" href="#explorateur"><span class="sp-dk-card-t">Grille et inspecteur</span><span class="sp-dk-card-d">Profils de colonnes, valeurs manquantes, doublons, corrélations.</span></a>
<a class="sp-dk-card" href="#pipelines-fr"><span class="sp-dk-card-t">Processus et pipelines</span><span class="sp-dk-card-d">Filtres, scripts isolés et débogueur de pipeline.</span></a>
<a class="sp-dk-card" href="#notebooks-fr"><span class="sp-dk-card-t">Notebooks et lien direct</span><span class="sp-dk-card-d">Des notebooks Jupyter qui échangent les données avec l'application.</span></a>
<a class="sp-dk-card" href="#tableaux"><span class="sp-dk-card-t">Tableaux de bord et exports</span><span class="sp-dk-card-d">Tableaux liés, présentation, du PNG au MP4 et code.</span></a>
<a class="sp-dk-card" href="#cartes"><span class="sp-dk-card-t">Cartes et plugins</span><span class="sp-dk-card-d">GeoJSON sur les cartes SeraPlot, plugins en Rhai ou Python.</span></a>
</div>

---

## Catalogue de graphiques {#catalogue}

Le catalogue n'est jamais une liste figée. Sera Desktop interroge le paquet `seraplot` de votre Python pour obtenir son registre de graphiques, ses variantes, paramètres, méthodes et régions de cartes, et construit la galerie à partir de là. Mettez SeraPlot à jour : ses nouveaux graphiques apparaissent sans mettre à jour l'application. Sans SeraPlot dans votre Python, l'application télécharge une fois la wheel de la dernière [release Sera-workspace](https://github.com/SeraWorkspace/Sera-workspace/releases/latest) ; sans Python du tout, elle utilise le moteur embarqué.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/48-catalog-2d.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/chart-catalog.gif" alt="Le catalogue avec toutes les familles 2D et les variantes du bar chart dessinées par SeraPlot" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Image fixe">Lire l'animation</button></figure>

- Chaque famille et chaque variante est une carte dessinée par SeraPlot à partir de ses propres données de démo, en 2D, en 3D et sur carte.
- Recherche par nom, variante ou alias ; la recherche filtre aussi les variantes.
- Les images sont dessinées quand leur carte apparaît à l'écran, puis gardées en cache par version de SeraPlot et par thème : la visite suivante est instantanée.

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/chart-catalog.md" target="_blank" rel="noopener">Guide complet (en anglais) →</a>

---

## Studio de graphiques {#studio-fr}

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/04-chart-builder.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/charts.gif" alt="Un bar chart du chiffre d'affaires par région, avec l'inspecteur listant les types et les variantes" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Image fixe">Lire l'animation</button></figure>

| Étape | Ce que vous faites |
|-------|--------------------|
| **Choisir** | Prenez un graphique suggéré, ou n'importe quel type et variante dans l'inspecteur à droite |
| **Lier** | Glissez les colonnes sur les rôles du graphique : labels, valeurs, x, y, couleur, groupe |
| **Agréger** | Somme, moyenne, médiane, percentiles, comptes ou part du total ; dates groupées par heure, semaine, mois, trimestre ou exercice fiscal |
| **Régler** | Chaque paramètre de la variante a son champ typé, pré-rempli avec l'exemple de SeraPlot |
| **Explorer** | Zoom, sélection et annotations sur l'aperçu ; des millions de points sur les courbes et aires |

Chaque graphique a un vrai [jumeau 3D](https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/3d-charts.md) qui tourne, zoome et se déplace à la souris ou avec le pavé caméra.

### Méthodes de graphique

Sous le style, **Chart methods** liste toutes les méthodes de votre SeraPlot, groupées comme la page [Méthodes de graphique](../getting-started/chart-methods.md). **Only what changes this chart** masque celles qui ne changent rien au graphique courant, mesuré sur le graphique de démo de la variante. Chaque méthode a un formulaire généré depuis ses paramètres documentés ; les méthodes appliquées s'exécutent dans l'ordre, se réordonnent, se désactivent ou se réinitialisent, et sont gardées dans les onglets, les projets et tous les exports.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/30-chart-methods.png" alt="Un bar chart avec sous-titre, étiquettes de valeurs et ligne cible en pointillés, et ses méthodes dans l'inspecteur" loading="lazy" decoding="async"></figure>

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/charts.md" target="_blank" rel="noopener">Guide complet (en anglais) →</a>

---

## Thèmes et apparence {#themes-fr}

Deux niveaux, volontairement séparés :

- **Thèmes de graphique** — un studio avec aperçu en direct pour la palette, les polices, les tailles, la couleur du titre, le fond, la grille et l'animation d'entrée. Gardez vos thèmes pour vous ou dans un projet, partagez-les en fichier, et transformez-en un en **kit de marque** qui pose votre logo sur chaque graphique, onglet et export.
- **Apparence de l'application** — préréglages (Graphite, Paper, Harbor, Terminal, Atelier), clair ou sombre, couleur d'accent, couleurs des surfaces, densité, polices, image ou GIF de fond, et thèmes d'application partageables.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/31-theme-studio.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/themes-and-brand-kits.gif" alt="Le studio de thèmes avec son aperçu en direct" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Image fixe">Lire l'animation</button></figure>

Les exports gardent par défaut les couleurs de SeraPlot ; leur faire suivre l'apparence de l'application est une option. Les méthodes que vous réglez explicitement l'emportent toujours sur l'apparence.

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/themes-and-brand-kits.md" target="_blank" rel="noopener">Thèmes et kits de marque (en anglais) →</a> <a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/appearance.md" target="_blank" rel="noopener">Apparence (en anglais) →</a>

---

## Sources de données et bases {#donnees}

| Type | Formats |
|------|---------|
| Texte délimité | `.csv` `.tsv` `.txt` `.psv` … séparateur, encodage et en-tête détectés |
| JSON et GeoJSON | `.json` `.ndjson` `.jsonl` `.geojson`, objets imbriqués en colonnes pointées |
| Colonnes | `.parquet` `.arrow` `.feather` `.ipc` |
| Tableurs | `.xlsx` `.xlsm` `.xlsb` `.xls` `.ods`, un jeu de données par feuille |
| SQLite | tables, vues ou requête SQL en lecture seule |
| Serveurs | PostgreSQL, MySQL, MariaDB et SQL Server, mot de passe dans le trousseau du système |
| Ailleurs | une URL en HTTPS, une plage collée depuis Excel ou Sheets, des flux en direct depuis un fichier, un socket TCP/UDP ou un port série |

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/10-sqlite-query.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/opening-data.gif" alt="Choix des tables d'une base SQLite et saisie d'une requête SQL" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Image fixe">Lire l'animation</button></figure>

Les gros fichiers se chargent en arrière-plan et se rouvrent instantanément grâce au cache disque : 2 millions de lignes sont lues en 150 ms environ.

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/opening-data.md" target="_blank" rel="noopener">Guide complet (en anglais) →</a>

---

## Grille, inspecteur et Data Explorer {#explorateur}

La grille est virtualisée et reste fluide quelle que soit la taille du fichier, avec tri, recherche et cellules copiées directement vers Excel. Chaque colonne a son profil : type, valeurs nulles, distribution et mémoire. Le **Data Explorer** montre d'un coup d'œil les valeurs manquantes, les doublons et une matrice de corrélation ; clic droit sur une colonne pour ses statistiques, ses valeurs aberrantes, un graphique ou le code pandas correspondant, puis exportez les lignes nettoyées en CSV, JSON, Parquet ou Excel.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/31-explorer.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/data-explorer.gif" alt="Le Data Explorer avec valeurs manquantes, doublons et matrice de corrélation" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Image fixe">Lire l'animation</button></figure>

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/grid-and-profiles.md" target="_blank" rel="noopener">Grille et profils (en anglais) →</a> <a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/data-explorer.md" target="_blank" rel="noopener">Data Explorer (en anglais) →</a>

---

## Processus, scripts et pipelines {#pipelines-fr}

- **Processus** : filtrez lignes et colonnes sans toucher au fichier, par étapes que l'on désactive, réordonne et annule.
- **Scripts** : renommez, groupez, pivotez, dépivotez et joignez dans un bac à sable, relancés quand le fichier change, avec les étapes inchangées en cache. Ce sont de simples fichiers `.rhai`.
- **Visualiseur de pipeline** : chaque opération pandas, Polars ou NumPy d'un script ou d'un notebook devient un graphe de blocs en direct. Le **débogueur de données** s'arrête avant n'importe quelle étape et désigne celle qui a perdu des lignes, introduit des `NaN` ou changé le type d'une colonne.
- **Versions, comparaison et rejeu** : enregistrez des versions d'un jeu de données, comparez-en deux, et enregistrez une exécution pour la rejouer plus tard.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/37-pipeline-flow.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/pipelines.gif" alt="Un traitement Python dessiné en graphe de blocs" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Image fixe">Lire l'animation</button></figure>

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/pipelines.md" target="_blank" rel="noopener">Visualiseur de pipeline (en anglais) →</a> <a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/scripts.md" target="_blank" rel="noopener">Scripts (en anglais) →</a> <a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/processes.md" target="_blank" rel="noopener">Processus (en anglais) →</a>

---

## Notebooks et lien direct {#notebooks-fr}

Ouvrez n'importe quel `.ipynb`, exécutez les cellules et voyez des sorties riches : tables, images, figures matplotlib et graphiques SeraPlot interactifs. Le notebook et l'application partagent leurs données dans les deux sens :

1. **Envoyez un jeu de données** depuis le panneau *Datasets* vers le notebook, en variable pandas ou Polars, tel qu'affiché dans l'application (filtres, processus et scripts appliqués) ou brut. Il voyage en Apache Arrow, jamais en JSON.
2. Les données arrivent dans une **cellule liée** qui contient le code pandas ou Polars pour les reconstruire : le notebook fonctionne partout. **Follow the app** la relance, avec les cellules qui la lisent, dès que les filtres de l'application changent.
3. Chaque data frame créé par le kernel revient dans l'application comme **jeu de données en direct**, prêt pour la grille, le studio ou une comparaison.
4. Ouvrez le graphique d'une cellule dans le studio, modifiez-le visuellement et **réécrivez-le** dans la cellule.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/71-notebook-round-trip.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/notebooks.gif" alt="Un notebook avec une cellule liée en haut et le data frame obtenu listé comme jeu de données en direct" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Image fixe">Lire l'animation</button></figure>

Les relances intelligentes signalent les cellules périmées, l'inspecteur de variables et l'historique permettent de revenir en arrière, un profileur mémoire repère les fuites, et un notebook devient un rapport HTML ou PDF. Les notebooks fonctionnent aussi en [session en direct](https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/live-sessions.md) avec d'autres personnes de votre réseau.

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/notebooks.md" target="_blank" rel="noopener">Guide complet (en anglais) →</a>

---

## Tableaux de bord, présentation et exports {#tableaux}

Épinglez n'importe quel graphique, ou la sortie d'une cellule de notebook, sur un tableau de bord de douze colonnes aimanté, puis liez les graphiques d'un même jeu de données : un clic les met tous en évidence ou les filtre. <kbd>F5</kbd> présente les graphiques et le tableau de bord en plein écran, diapositive par diapositive.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/33-linked-selection.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/dashboards.gif" alt="Un tableau de bord où un clic sur East dans le bar chart le met en évidence sur le camembert" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Image fixe">Lire l'animation</button></figure>

| Export | Résultat |
|--------|----------|
| PNG | Toute taille, jusqu'à 4× pour l'impression |
| SVG / PDF | Vectoriel, texte sélectionnable dans le PDF |
| HTML | Une page interactive autonome |
| GIF / MP4 | L'animation d'entrée, un graphique Pulse en cours ou un graphique 3D qui tourne |
| Code | L'appel SeraPlot en Python, JavaScript, C#, C++ ou Java, méthodes comprises |

Le code Python se rouvre en graphique : un graphique fait l'aller-retour entre le code et le studio.

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/dashboards.md" target="_blank" rel="noopener">Tableaux de bord (en anglais) →</a> <a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/export.md" target="_blank" rel="noopener">Export (en anglais) →</a>

---

## Cartes, GeoJSON et plugins {#cartes}

Ouvrez un `.geojson` et dessinez ses points à leurs coordonnées et ses polygones avec leurs propres contours, colorés ou dimensionnés par une valeur, ou colorez les pays et régions intégrés à SeraPlot par nom ou par code. Les terres et frontières suivent les couleurs claires ou sombres de l'application.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/53-geojson.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/geojson.gif" alt="Un fichier GeoJSON de villes placées sur une carte choroplèthe et dimensionnées par population" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Image fixe">Lire l'animation</button></figure>

Les **plugins** ajoutent des formats de fichier, des verbes de script, des formats d'export, des commandes, des actions de colonne, des extraits de notebook, des préréglages de graphique et des thèmes. Installez-les depuis le catalogue communautaire, écrivez les vôtres en Rhai ou en Python, et rechargez-les sans redémarrer.

<figure class="sp-dk-shot"><img src="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/screenshots/features/47-plugin-catalog.png" data-gif="https://raw.githubusercontent.com/SeraWorkspace/sera-desktop/main/docs/gifs/plugins.gif" alt="Le catalogue de plugins dans le gestionnaire de plugins" loading="lazy" decoding="async"><button type="button" class="sp-dk-play" data-alt="Image fixe">Lire l'animation</button></figure>

<a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/geojson.md" target="_blank" rel="noopener">GeoJSON et cartes (en anglais) →</a> <a class="sp-dk-more" href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/plugins.md" target="_blank" rel="noopener">Plugins (en anglais) →</a>

---

## Raccourcis clavier

| Touches | Commande |
|---------|----------|
| <kbd>Ctrl</kbd> <kbd>O</kbd> | Ouvrir un jeu de données ou un projet |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>O</kbd> | Ouvrir depuis une URL |
| <kbd>Ctrl</kbd> <kbd>S</kbd> | Enregistrer le projet |
| <kbd>Ctrl</kbd> <kbd>E</kbd> | Exporter le graphique |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>C</kbd> | Copier le graphique en image |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>G</kbd> | Graphique en code Python |
| <kbd>Ctrl</kbd> <kbd>N</kbd> | Nouveau graphique |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>D</kbd> | Épingler le graphique au tableau de bord |
| <kbd>Ctrl</kbd> <kbd>1</kbd> / <kbd>Ctrl</kbd> <kbd>2</kbd> / <kbd>Ctrl</kbd> <kbd>3</kbd> | Vues données, graphique et tableau de bord |
| <kbd>Ctrl</kbd> <kbd>F</kbd> | Chercher dans la table |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>R</kbd> | Lancer les scripts |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>Enter</kbd> | Exécuter toutes les cellules du notebook |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>L</kbd> | Journaux et métriques d'exécution |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>P</kbd> | Palette de commandes |
| <kbd>F5</kbd> | Présenter |
| <kbd>F6</kbd> / <kbd>Shift</kbd> <kbd>F6</kbd> | Zone suivante / précédente |
| <kbd>F1</kbd> | Documentation SeraPlot |

Sous macOS, <kbd>Cmd</kbd> remplace <kbd>Ctrl</kbd>. Chaque commande se réassigne dans **View › Keyboard shortcuts…**, et toute l'application s'utilise au clavier et avec un lecteur d'écran.

---

## Ligne de commande

Le même moteur existe en petite CLI pour les scripts et les vérifications rapides :

```console
$ sera-desktop sales.csv
sales.csv — 2 rows × 3 columns, 165 B in memory
  region  categorical  0 nulls  100 B
  sales   numeric      0 nulls  24 B
  margin  numeric      0 nulls  24 B
```

`sera-desktop help` liste les autres verbes : `describe`, `stats`, `bench`, `formats`, `commands`, `engine`.

---

## Guide des fonctionnalités

Chaque domaine a sa page (en anglais) dans le dépôt de l'application, avec les étapes, captures et raccourcis :

<div class="sp-dk-links">
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/opening-data.md" target="_blank" rel="noopener">Ouvrir des données</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/grid-and-profiles.md" target="_blank" rel="noopener">Grille et profils de colonnes</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/data-explorer.md" target="_blank" rel="noopener">Data Explorer</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/processes.md" target="_blank" rel="noopener">Processus</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/scripts.md" target="_blank" rel="noopener">Scripts et pipelines</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/versions-and-diff.md" target="_blank" rel="noopener">Versions et comparaison</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/reproducibility.md" target="_blank" rel="noopener">Exécutions reproductibles</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/charts.md" target="_blank" rel="noopener">Graphiques</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/chart-catalog.md" target="_blank" rel="noopener">Catalogue de graphiques</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/3d-charts.md" target="_blank" rel="noopener">Graphiques 3D</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/geojson.md" target="_blank" rel="noopener">GeoJSON et cartes</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/themes-and-brand-kits.md" target="_blank" rel="noopener">Thèmes et kits de marque</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/dashboards.md" target="_blank" rel="noopener">Tableaux de bord</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/presentation.md" target="_blank" rel="noopener">Présentation</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/export.md" target="_blank" rel="noopener">Export et copie</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/notebooks.md" target="_blank" rel="noopener">Notebooks</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/python.md" target="_blank" rel="noopener">Python</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/pipelines.md" target="_blank" rel="noopener">Visualiseur de pipeline et débogueur</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/plugins.md" target="_blank" rel="noopener">Plugins</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/tabs-and-windows.md" target="_blank" rel="noopener">Onglets et fenêtres</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/projects-and-recovery.md" target="_blank" rel="noopener">Projets et récupération</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/live-sessions.md" target="_blank" rel="noopener">Sessions en direct</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/activity-journal.md" target="_blank" rel="noopener">Journal d'activité</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/run-logs.md" target="_blank" rel="noopener">Journaux et métriques</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/updates.md" target="_blank" rel="noopener">Mises à jour</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/workspace.md" target="_blank" rel="noopener">Espace de travail</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/appearance.md" target="_blank" rel="noopener">Apparence</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/languages.md" target="_blank" rel="noopener">Langues</a>
<a href="https://github.com/SeraWorkspace/sera-desktop/blob/main/docs/features/shortcuts.md" target="_blank" rel="noopener">Raccourcis clavier</a>
</div>

---

## Code source

Dépôt : <https://github.com/SeraWorkspace/sera-desktop> · Versions : <https://github.com/SeraWorkspace/sera-desktop/releases>

Licence : MIT. Vous préférez coder dans votre éditeur ? Voir l'[extension VS Code](vscode.md).

</div>

<script>
function spIsw(lang, pane, btn) {
  var wrap = btn.closest('.sp-isw');
  wrap.querySelectorAll('.sp-isw-pane').forEach(function (p) { p.classList.remove('on'); });
  wrap.querySelectorAll('.sp-isw-tab').forEach(function (b) { b.classList.remove('on'); });
  document.getElementById('sp-isw-' + lang + '-' + pane).classList.add('on');
  btn.classList.add('on');
}

(function () {
  document.addEventListener('click', function (e) {
    var btn = e.target.closest ? e.target.closest('.sp-dk-play') : null;
    if (!btn) return;
    var img = btn.parentNode.querySelector('img');
    var gif = img.getAttribute('data-gif');
    var still = img.getAttribute('data-still') || img.getAttribute('src');
    var playing = btn.classList.toggle('on');
    img.setAttribute('data-still', still);
    img.setAttribute('src', playing ? gif : still);
    var alt = btn.getAttribute('data-alt');
    btn.setAttribute('data-alt', btn.textContent);
    btn.textContent = alt;
  });
}());

(function () {
  var dismissed = false;
  var dragging = false;
  var dragOX = 0, dragOY = 0;
  var wrap = document.getElementById('sp-pip-wrap');
  var pip = document.getElementById('sp-pip-float');
  var close = document.getElementById('sp-pip-close');
  if (!wrap || !pip || !close || typeof IntersectionObserver !== 'function') return;
  var media = pip.querySelector('img');

  function place(x, y) {
    pip.style.left = Math.max(0, Math.min(window.innerWidth - pip.offsetWidth, x)) + 'px';
    pip.style.right = 'auto';
    pip.style.top = Math.max(0, Math.min(window.innerHeight - pip.offsetHeight, y)) + 'px';
    pip.style.bottom = 'auto';
  }

  close.addEventListener('click', function () {
    dismissed = true;
    pip.style.display = 'none';
    pip.classList.remove('sp-pip-on');
  });

  pip.addEventListener('mousedown', function (e) {
    if (e.target === close) return;
    dragging = true;
    var r = pip.getBoundingClientRect();
    dragOX = e.clientX - r.left;
    dragOY = e.clientY - r.top;
    e.preventDefault();
  });
  document.addEventListener('mousemove', function (e) { if (dragging) place(e.clientX - dragOX, e.clientY - dragOY); });
  document.addEventListener('mouseup', function () { dragging = false; });

  new IntersectionObserver(function (entries) {
    var e = entries[0];
    if (!e.isIntersecting && e.boundingClientRect.top < 0 && !dismissed && window.innerWidth > 700) {
      if (media.getAttribute('data-src')) {
        media.setAttribute('src', media.getAttribute('data-src'));
        media.removeAttribute('data-src');
      }
      pip.style.display = 'block';
      pip.style.right = '24px';
      pip.style.left = 'auto';
      pip.style.bottom = '24px';
      pip.style.top = 'auto';
      requestAnimationFrame(function () { pip.classList.add('sp-pip-on'); });
    } else if (e.isIntersecting) {
      pip.classList.remove('sp-pip-on');
      pip.style.display = 'none';
    }
  }, { threshold: 0 }).observe(wrap);
}());
</script>
