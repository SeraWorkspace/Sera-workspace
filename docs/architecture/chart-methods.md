# Chart methods: how each one edits a chart

A `Chart` is its HTML string. Every chart method takes that string and returns a new one, and the
dispatcher (`bindings/method_registry.rs`) hands the same string across the Python, WASM, C, C++,
C# and Java bindings. This note measures how each method edits the string today, so the methods
that rely on fragile text surgery can move to a structured model first.

## How the table is measured

The census is a test, `bindings/chart_methods/census.rs`. It builds twelve sample charts from
their registered demo data, calls every chart method on each through the same dispatcher the
bindings use, and compares the output with the input:

| Mark | Meaning |
|---|---|
| `css` | a `<style>` block inserted before `</head>` |
| `js` | a `<script>` block inserted before `</body>` |
| `3d-cfg` | that script calls the 3D runtime hook `window.__sp3dCfg_<id>` |
| `markup` | other markup inserted before `</head>` or `</body>` |
| `surgery` | bytes changed anywhere else: a search for an anchor, then an insert or a rewrite |
| `-` | the output is unchanged on that sample |

Edits inside an `iframe srcdoc` page (joint plots, facets) are classified by what they do inside
the nested page. Ids handed out by global counters (`spp`, `c3d`, `spmc`, `sp-media-`, `sp-csp-`)
are normalised before any comparison, so two runs of the census give the same result.

The sample charts, grouped as the columns of the table:

| Column | Families |
|---|---|
| 2D | `bar`, `line`, `scatter`, `pie`, `heatmap`, `boxplot` |
| 3D | `scatter_3d`, `bar_3d` |
| Maps | `choropleth` (SVG), `globe` (3D) |
| Pages | `joint`, `facet` (nested `srcdoc` documents) |

Run it again with:

```bash
SERA_CENSUS_OUT=target/census cargo test --lib --no-default-features \
  --features ffi,sysmon,telemetry-http chart_methods::census -- --include-ignored
```

It writes `census.json` (mechanism and output fingerprint for every method on every sample),
`summary.md` and `table.md`. With `SERA_CENSUS_BASELINE=<census.json>` it also fails on every
output that changed against an earlier census, which is how a refactor proves it kept every byte.

## Summary

| Mechanism | Before | Now |
|---|---:|---:|
| structured model or kwargs | 0 | 25 |
| injected JS/CSS | 129 | 111 |
| string search/replace on the output | 26 | 19 |
| no visible effect on the sample charts | 2 | 2 |

Before the layout model no method used the structured mechanism: the kwargs passed to a builder
(`x_label=`, `width=`, ...) were rendered natively by each renderer, but once the chart existed
every method edited the text. "Now" counts the methods that fill `ChartLayout` instead.

## What the census shows

- 26 methods edit the markup in place. The most used ones, `title`, `x_label`, `y_label`,
  `size`, `width_px`, `height_px` and `set_bg`, carry a different fallback chain for each output
  shape: the 2D SVG, the 3D canvas and the joint grid.
- The output shape is detected again inside each method with `html.contains("class=\"c3w\"")` or
  `html.contains("class=\"sp-joint-grid\"")`. That check was repeated 14 times across `apply.rs`,
  `methods.rs` and `compose.rs`; with the layout model it is 8, plus one `claims` per surface.
- 129 methods only inject CSS or JS. They are robust against renderer changes, but they cannot be
  read back: nothing in the chart says which title or margin it carries, apart from the
  injected text.
- `title` does nothing on `joint` and `facet` pages that were built without a title: there is no
  title node to rewrite and no top-level SVG to insert one into.
- `palette` rewrites every colour it finds in the SVG and does nothing on the 3D samples;
  `color_hex` takes the 3D runtime hook there.

## The layout model

25 methods now fill a typed `ChartLayout` (`services/plot/chart_input/layout/`) and let the
renderer of each output shape draw it, through the `Surface` registry described in
[ARCHITECTURE.md § 6](../../ARCHITECTURE.md#6-three-different-rendering-architectures--know-which-one-youre-editing):

| Field | Methods |
|---|---|
| `title`, `subtitle`, `x_label`, `y_label` | `title`, `subtitle`, `x_label`, `y_label` |
| `title_style` | `no_title`, `show_title`, `title_color`, `title_size` |
| `size` | `size`, `width_px`, `height_px` |
| `margin`, `padding`, `frame` | `set_margin`, `set_padding`, `set_frame` |
| `font` | `font`, `set_font_size` |
| `axes`, `tick_angle` | `no_x_axis`, `no_y_axis`, `no_axes`, `despine`, `axis_label_angle` |
| `background` | `set_bg`, `no_background` |
| `notes` | `caption`, `watermark` |

The output did not change by a single byte:

- the census compared the 1,884 outputs of every method on every sample chart with the census
  taken just before the migration: no difference;
- `layout/golden.json` records the edit each of the 25 methods makes on each sample chart (300
  edits) before the migration, and the unit test checks them after it: no difference.

No intentional diff. The 7 methods that move from "search/replace" to the model still edit the
markup inside their surface (`Flat` rewrites the `sp-ttl` node, `Scene` calls the 3D hook), but
the anchors live in one module, `layout/markup.rs`, instead of one copy per method.

## Every method

| Method | Aliases | Before | Now | 2D | 3D | Maps | Pages |
|---|---:|---|---|---|---|---|---|
| `a11y` | 2 | string search/replace on the output | string search/replace on the output | surgery | js+3d-cfg | js+3d-cfg+surgery | surgery |
| `add_media` | 4 | string search/replace on the output | string search/replace on the output | surgery | surgery | surgery | js+surgery |
| `animate` | 1 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `annotate_gap` | 4 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `annotate_max` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `annotate_min` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `apply_color_bindings` | 2 | no visible effect on the sample charts | no visible effect on the sample charts | - | - | - | - |
| `axis_label_angle` | 2 | injected JS/CSS | structured model or kwargs | css | css | css | css |
| `bar_gap` | 1 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `bar_scale` | 3 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `border_radius` | 2 | injected JS/CSS | injected JS/CSS | css+markup | css+markup | css+markup | css+markup |
| `box_annotate` | 1 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `cadrage` | 3 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `callout` | 4 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `caption` | 1 | injected JS/CSS | structured model or kwargs | css+js | css+js | css+js | css+js |
| `change_points` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `cluster` | 1 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `color_density` | 2 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `color_hex` | 0 | string search/replace on the output | string search/replace on the output | js+surgery | js+3d-cfg | js+3d-cfg | - |
| `colorbar` | 3 | string search/replace on the output | string search/replace on the output | js | surgery | js+surgery | js |
| `compare_ticker` | 1 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `corner_radius_bars` | 1 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `correlation_badge` | 1 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `crosshair` | 1 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `csp_safe` | 1 | string search/replace on the output | string search/replace on the output | surgery | surgery | surgery | - |
| `cumulative_line` | 1 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `cut_bars` | 3 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `delta_labels` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `desaturate` | 2 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `despine` | 1 | injected JS/CSS | structured model or kwargs | css | css | css | css |
| `dev` | 3 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `diff_from_mean` | 1 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `dim_above` | 7 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `dim_below` | 7 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `downsample` | 2 | injected JS/CSS | injected JS/CSS | js | - | - | - |
| `draw_tool` | 5 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `error_bars` | 1 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `export_button` | 3 | injected JS/CSS | injected JS/CSS | js | js+3d-cfg | js+3d-cfg | js |
| `fill_between` | 2 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `flip` | 2 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `flourish` | 4 | string search/replace on the output | string search/replace on the output | surgery | surgery | surgery | surgery |
| `focus_mode` | 5 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `font` | 2 | injected JS/CSS | structured model or kwargs | css | css | css | css |
| `forecast_line` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `glow` | 1 | string search/replace on the output | string search/replace on the output | surgery | css | css+surgery | css |
| `gradient` | 3 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `grid_at` | 4 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `grid_x` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `grid_y` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `gridlines` | 0 | injected JS/CSS | injected JS/CSS | css | css | css | css |
| `group` | 1 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `group_hover_opacity` | 2 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `growth_badge` | 1 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `heatify` | 2 | string search/replace on the output | string search/replace on the output | js | surgery | js+surgery | js |
| `height_px` | 1 | string search/replace on the output | structured model or kwargs | surgery | js+3d-cfg | js+3d-cfg+surgery | css |
| `hide_grid` | 1 | injected JS/CSS | injected JS/CSS | css | css | css | css |
| `highlight` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `highlight_group` | 2 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `highlight_range` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `hline` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `horizontal` | 2 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `hover` | 0 | no visible effect on the sample charts | no visible effect on the sample charts | - | - | - | - |
| `hover_family` | 5 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `hover_slots` | 5 | string search/replace on the output | string search/replace on the output | - | js+3d-cfg | js+3d-cfg+surgery | - |
| `image_bg` | 2 | string search/replace on the output | string search/replace on the output | surgery | css | css+surgery | css+surgery |
| `inject_css` | 2 | injected JS/CSS | injected JS/CSS | css | css | css | css |
| `inject_js` | 2 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `iqr_band` | 1 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `label_position` | 1 | injected JS/CSS | injected JS/CSS | js | js+3d-cfg | js+3d-cfg | js |
| `lasso` | 3 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `legend` | 1 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `legend_offset` | 2 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `legend_position` | 1 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `log_scale` | 1 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `mask_circle` | 3 | string search/replace on the output | string search/replace on the output | surgery | css | css+surgery | css |
| `mask_poly` | 3 | string search/replace on the output | string search/replace on the output | surgery | css | css+surgery | css |
| `mean` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `median` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `morph_bg` | 3 | string search/replace on the output | string search/replace on the output | surgery | css | css+surgery | css |
| `moving_average` | 1 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `neon_bloom` | 3 | string search/replace on the output | string search/replace on the output | surgery | css | css+surgery | css |
| `nice_x_axis` | 3 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `no_axes` | 5 | injected JS/CSS | structured model or kwargs | css+js+3d-cfg | css+js+3d-cfg | css+js+3d-cfg | css+js+3d-cfg |
| `no_background` | 2 | injected JS/CSS | structured model or kwargs | css+js | css+js | css+js | css+js |
| `no_hover` | 1 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `no_legend` | 1 | injected JS/CSS | injected JS/CSS | css+js+3d-cfg | css+js+3d-cfg | css+js+3d-cfg | css+js+3d-cfg |
| `no_ring_gap` | 3 | injected JS/CSS | injected JS/CSS | css | css | css | css |
| `no_select` | 4 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `no_title` | 1 | injected JS/CSS | structured model or kwargs | css+js+3d-cfg | css+js+3d-cfg | css+js+3d-cfg | css+js+3d-cfg |
| `no_value` | 4 | injected JS/CSS | injected JS/CSS | css | css | css | css |
| `no_x_axis` | 5 | injected JS/CSS | structured model or kwargs | css | css | css | css |
| `no_y_axis` | 5 | injected JS/CSS | structured model or kwargs | css | css | css | css |
| `orient3d` | 3 | string search/replace on the output | string search/replace on the output | - | surgery | surgery | - |
| `outliers` | 3 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `outline` | 2 | injected JS/CSS | injected JS/CSS | css | css | css | css |
| `palette` | 0 | string search/replace on the output | string search/replace on the output | surgery | - | - | - |
| `pareto_marker` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `pattern_overlay` | 5 | string search/replace on the output | string search/replace on the output | surgery | js | js+surgery | js |
| `pct_of_total` | 1 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `percentile_band` | 1 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `pick` | 2 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `png_button` | 3 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `pulse` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `range_buttons` | 4 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `range_slider` | 4 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `rank_badges` | 1 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `rank_labels` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `reference_band` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `responsive` | 2 | injected JS/CSS | injected JS/CSS | css | css | css | css |
| `rolling_median` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `rolling_std_band` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `rotate` | 1 | string search/replace on the output | string search/replace on the output | surgery | css | css+surgery | css |
| `rotate_labels` | 1 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `scale` | 1 | injected JS/CSS | injected JS/CSS | css | css | css | css |
| `scatter_regression` | 2 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `secondary_y` | 5 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `segment_bars` | 0 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `set_bg` | 2 | string search/replace on the output | structured model or kwargs | surgery | css | css+surgery | css+surgery |
| `set_font_size` | 1 | injected JS/CSS | structured model or kwargs | css | css | css | css |
| `set_frame` | 1 | injected JS/CSS | structured model or kwargs | css | css+js+3d-cfg | css+js+3d-cfg | css |
| `set_margin` | 1 | injected JS/CSS | structured model or kwargs | css+js | css+js | css+js | css+js |
| `set_opacity` | 2 | injected JS/CSS | injected JS/CSS | css | css | css | css |
| `set_padding` | 1 | injected JS/CSS | structured model or kwargs | css | css | css | css |
| `shadow` | 1 | injected JS/CSS | injected JS/CSS | css+markup | css+markup | css+markup | css+markup |
| `show_grid` | 1 | injected JS/CSS | injected JS/CSS | css | css | css | css |
| `show_labels` | 2 | injected JS/CSS | injected JS/CSS | js | js+3d-cfg | js+3d-cfg | js |
| `show_legend` | 1 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `show_title` | 1 | injected JS/CSS | structured model or kwargs | css | css | css | css |
| `sigma_bands` | 3 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `size` | 0 | string search/replace on the output | structured model or kwargs | surgery | js+3d-cfg | js+3d-cfg+surgery | css |
| `sort_by` | 3 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `sparse_grid` | 2 | injected JS/CSS | injected JS/CSS | css | css | css | css |
| `stamp` | 3 | string search/replace on the output | string search/replace on the output | surgery | surgery | surgery | surgery |
| `stats_badge` | 4 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `subtitle` | 1 | injected JS/CSS | structured model or kwargs | js | js | js | js |
| `text_angle` | 1 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `text_auto` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `text_font` | 1 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `text_position` | 1 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `threshold_crossings` | 3 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `title` | 0 | string search/replace on the output | structured model or kwargs | surgery | js+3d-cfg | js+3d-cfg+surgery | - |
| `title_color` | 2 | injected JS/CSS | structured model or kwargs | css | js+3d-cfg | css+js+3d-cfg | css |
| `title_offset` | 2 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `title_size` | 1 | injected JS/CSS | structured model or kwargs | css | css | css | css |
| `trendline` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `turning_points` | 4 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `uniform_text` | 1 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `value_labels` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `void_bg` | 4 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
| `watermark` | 1 | injected JS/CSS | structured model or kwargs | css+markup | css+markup | css+markup | css+markup |
| `width_px` | 1 | string search/replace on the output | structured model or kwargs | surgery | js+3d-cfg | js+3d-cfg+surgery | css |
| `x_label` | 0 | string search/replace on the output | structured model or kwargs | surgery | js+3d-cfg | js+3d-cfg+surgery | surgery |
| `x_labels_rotation` | 3 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `y_label` | 0 | string search/replace on the output | structured model or kwargs | surgery | js+3d-cfg | js+3d-cfg+surgery | surgery |
| `y_labels_rotation` | 3 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `zoom` | 1 | injected JS/CSS | injected JS/CSS | js | js | js | js |
| `zscore_heat` | 2 | injected JS/CSS | injected JS/CSS | css+js | css+js | css+js | css+js |
