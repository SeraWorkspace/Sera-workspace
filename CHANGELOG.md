# Changelog

All notable changes to SeraPlot are listed here. Versions follow the
packages published on PyPI, npm, NuGet and Maven Central.

## 2.9.0 - 2026-12-25

### Breaking

- **`.Ns` number formats now count significant digits**, as in d3.
  Before, `N` was the number of decimals, so `.3s` printed `880.000`.
  Now `.2s` prints `1.6K`, `870K` and `5M`.
  Charts that relied on `.Ns` for a fixed number of decimals should
  switch to a `.Nf` format.

### Added

- `ledger` theme: white background, an eight-colour palette, grid lines
  on, and a skin with hairline grids, muted axes, system sans-serif text
  and a light tooltip. Works with `sp.theme("ledger")`, the registry
  `set_theme` and the FFI `sera_set_theme`.
- `hover_unified` chart method (aliases `unified_hover`, `x_unified`,
  `hover_x_unified`): one tooltip per x that lists every series, sorted,
  with the total and optional notes. Arrow keys move along the x axis.
- `nice_y_axis` chart method (aliases `round_y_ticks`, `y_ticks_nice`,
  `format_y_axis`): round 1-2-5 y ticks at their true position, with
  the grid lines moved to match.
- `add_media()` anchors overlays to chart elements (a label, an index
  or range, a series, `max`, `min`, `first`, `last`), with `position`,
  `dx` / `dy` offsets and `draggable=True`.
- `Chart.diff(other)` (alias `svg_diff`) and the documented
  `export_png` aliases (`save_png`, `png_export`, `write_png`,
  `to_png`) are now callable from Python.
- `config(tooltip=..., locale=..., thousands_sep=...)` now take effect:
  compact or hidden tooltips, locale decimal marks and grouped
  thousands in ticks, value labels and tooltips.
- Chart audit (`--features audit`): a zero-cost probe on every chart
  family and variant, measured against SeraPlot's published claims.

### Fixed

- **Linux wheels and the native library load again.** The 2.8.9 Linux
  wheel failed to import on stock glibc with
  `cannot allocate memory in static TLS block`. The allocator is now
  built for dynamic loading, so Python, JNA (Java) and P/Invoke (C#)
  load the library without `GLIBC_TUNABLES`. Every wheel is now
  installed and smoke-tested on Linux glibc and musl, macOS and
  Windows before it is published.
- Chart methods called by name (npm/WASM `applyChartMethod`, C#, C++,
  the dispatcher) keep the defaults of their signature instead of
  `""` or `0`.
- Entrance animations settle before chart methods measure marks, so
  value labels and overlays no longer sit on the baseline in
  throttled pages.
- `flip` / `horizontal` work on every chart, including lollipop,
  histogram and waterfall.
- Line chart grids shown by `grid_x`, `grid_y`, `show_grid`,
  `sparse_grid` and `gridlines` are readable.
- `color_hex` on treemaps, pies and sunbursts shades each tile instead
  of painting one flat block.
- `uniform_text(min_size)` draws labels at least at `min_size`.
- `nice_x_axis` keeps category ticks and places round ticks at their
  true position.
- Overlays keep clear of the title and of each other, forecasts extend
  the axis, and frames fit their content.
- `secondary_y`, `annotate_gap`, `box_annotate`, model-based overlays,
  forecasts, rolling std, error bars, crossings and label fitting
  follow the chart model.
- `change_points`, outliers and highlight marks stay visible on lines
  and areas; `change_points` arrows render.
- Value label methods show their labels and keep off the built-in pie
  and treemap labels.
- `colorbar` and `heatify` get their own room, with density colours and
  uncut labels.
- Badges use sans-serif, and rank badges stay inside the chart.
- The subtitle makes room in the header instead of covering the
  tallest marks.
- `pulse(above=...)` also pulses scatter and line points.
- `bar_scale` stretches horizontal bars along their length.
- `cadrage` shows its zoom panel and the framed heatmap in notebooks.
- `set_frame` repaints the background of 3D charts.
- Card methods apply again, in notebooks too.
- `show_labels` works on pages without a chart container.
- `reset_config()` also resets the background, palette and grid used by
  the renderers; single-series lines follow the palette and themes.
- Global `config(border_radius=..., margin=...)` reach the chart card
  and the notebook frame.
- Maps: light land and ocean on every map family, well-formed
  choropleth markup, `palette` and `colorscale` ramp the fill, hex
  palettes no longer drop the other kwargs, and `bubble_map` places
  bubbles by `lats` / `lons`.
- Heatmap custom colours, `zmin` / `zmax`, value decimals, border
  colour and palette ramps reach the renderer.
- Pie and donut variants render a single full slice.
- Named `joint` presets render as their preset.
- Every `bullet` variant follows the `palette` kwarg.
- Chord, sankey and funnel draw every label; sankey's last column stays
  inside the chart.
- Well-formed markup for pulse and flat treemaps, and no panic on the
  lollipop duel variant.

### Changed

- The project moved to the SeraWorkspace organisation. Package pages,
  READMEs and registry metadata point to
  https://seraworkspace.github.io/Sera-workspace/ and
  https://github.com/SeraWorkspace/Sera-workspace.
- The release pipeline publishes PyPI, npm, NuGet and Maven Central
  from version tags only, and skips versions that are already
  published.
- Documentation: crawlable chart pages, a notebook for every chart
  method, the Sera Desktop page, and corrected install instructions.
