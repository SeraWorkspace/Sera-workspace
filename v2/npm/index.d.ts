export * from './pkg/seraplot';

export interface ChartArgs<V extends string = string> {
  title?: string;
  variant?: V;
  [key: string]: unknown;
}

export type ChartFamily =
  | "arc_diagram"
  | "arc_diagram3d"
  | "area"
  | "area3d"
  | "bar"
  | "bar_3d"
  | "boxplot"
  | "boxplot3d"
  | "bubble"
  | "bubble3d"
  | "bubble_map"
  | "bubble_map3d"
  | "bullet"
  | "bullet3d"
  | "candlestick"
  | "candlestick3d"
  | "cartogram"
  | "cartogram3d"
  | "chord"
  | "chord3d"
  | "choropleth"
  | "choropleth3d"
  | "circle_pack"
  | "circle_pack3d"
  | "circos"
  | "contour_map"
  | "contour_map3d"
  | "correlogram"
  | "correlogram3d"
  | "dendrogram"
  | "dendrogram3d"
  | "dumbbell"
  | "dumbbell3d"
  | "eventplot"
  | "eventplot3d"
  | "flow_map"
  | "flow_map3d"
  | "funnel"
  | "funnel3d"
  | "gantt"
  | "gantt3d"
  | "gauge"
  | "gauge3d"
  | "globe"
  | "graticule_map"
  | "graticule_map3d"
  | "heatmap"
  | "heatmap3d"
  | "hexbin"
  | "hexbin3d"
  | "histogram"
  | "histogram3d"
  | "hive"
  | "hive3d"
  | "icicle"
  | "icicle3d"
  | "joint"
  | "kde"
  | "kde3d"
  | "line"
  | "line_3d"
  | "lollipop"
  | "lollipop3d"
  | "orbita"
  | "orbita3d"
  | "parallel"
  | "parallel3d"
  | "parcats"
  | "parcats3d"
  | "pie"
  | "pie3d"
  | "plot_web"
  | "plot_web3d"
  | "pulse"
  | "pulse3d"
  | "radar"
  | "radar3d"
  | "ridgeline"
  | "ridgeline3d"
  | "sankey"
  | "sankey3d"
  | "scatter"
  | "scatter3d"
  | "scatter_3d"
  | "scatterternary"
  | "scatterternary3d"
  | "slope"
  | "slope3d"
  | "splom"
  | "splom3d"
  | "stacked_bar3d"
  | "stackplot"
  | "stackplot3d"
  | "sunburst"
  | "sunburst3d"
  | "treemap"
  | "treemap3d"
  | "vector_field_map"
  | "vector_field_map3d"
  | "venn"
  | "venn3d"
  | "violin"
  | "violin3d"
  | "waterfall"
  | "waterfall3d"
  | "wordcloud"
  | "wordcloud3d"
  ;

export interface ChartVariants {
  "arc_diagram": "arrows" | "basic" | "bilateral" | "both" | "classic" | "clean" | "default" | "dependency" | "directed" | "dual" | "flow" | "minimal" | "thin" | "value" | "weighted" | "width";
  "arc_diagram3d": "arrows" | "basic" | "bilateral" | "both" | "classic" | "clean" | "default" | "dependency" | "directed" | "dual" | "flow" | "minimal" | "thin" | "value" | "weighted" | "width";
  "area": "basic" | "bordered" | "curved" | "default" | "fade" | "frontrunner" | "ggplot" | "glow" | "gradient" | "lead_race" | "leader" | "leaderboard" | "normalized" | "oscillating" | "outlined" | "overlay" | "percent" | "percent_stacked" | "ribbon" | "signed" | "simple" | "smooth" | "spline" | "stack" | "stacked" | "stackplot" | "stairs" | "step" | "stepped" | "stream100" | "wave";
  "area3d": "basic" | "bordered" | "curved" | "default" | "fade" | "frontrunner" | "ggplot" | "glow" | "gradient" | "lead_race" | "leader" | "leaderboard" | "normalized" | "oscillating" | "outlined" | "overlay" | "percent" | "percent_stacked" | "ribbon" | "signed" | "simple" | "smooth" | "spline" | "stack" | "stacked" | "stackplot" | "stairs" | "step" | "stepped" | "stream100" | "wave";
  "bar": "age_pyramid" | "bar_box" | "bar_boxplot" | "basic" | "bidirectional" | "boxbar" | "capital_flow" | "circular" | "circular_basic" | "circular_grouped" | "circular_groups" | "delta" | "distribution" | "diverging" | "flow_arc" | "flow_fan" | "group" | "grouped" | "grouped-stacked" | "grouped_stacked" | "groupstack" | "growth_spiral" | "h" | "hbar" | "hedgehog" | "hierarchical" | "hierarchical_radial" | "horizontal" | "icon" | "marimekko" | "mekko" | "mosaic" | "multi" | "multicategory" | "nautilus" | "pictogram" | "polar_bar" | "population_pyramid" | "pyramid" | "quill" | "radial_bar" | "radial_flow" | "radial_grouped" | "radial_spiral" | "rel" | "relative" | "relocation_fan" | "sankey_radial" | "signed" | "spike_flow" | "spiral" | "spiral_bar" | "stack" | "stacked";
  "bar_3d": "age_pyramid" | "bar_box" | "bar_boxplot" | "basic" | "bidirectional" | "boxbar" | "capital_flow" | "circular" | "circular_basic" | "circular_grouped" | "circular_groups" | "delta" | "distribution" | "diverging" | "flow_arc" | "flow_fan" | "group" | "grouped" | "grouped-stacked" | "grouped_stacked" | "groupstack" | "growth_spiral" | "h" | "hbar" | "hedgehog" | "hierarchical" | "hierarchical_radial" | "horizontal" | "icon" | "marimekko" | "mekko" | "mosaic" | "multi" | "multicategory" | "nautilus" | "pictogram" | "polar_bar" | "population_pyramid" | "pyramid" | "quill" | "radial_bar" | "radial_flow" | "radial_grouped" | "radial_spiral" | "rel" | "relative" | "relocation_fan" | "sankey_radial" | "signed" | "spike_flow" | "spiral" | "spiral_bar" | "stack" | "stacked";
  "boxplot": "all_points" | "anomalies" | "basic" | "beeswarm" | "boxen" | "ci" | "confidence" | "density" | "fliers" | "group" | "grouped" | "h" | "hbox" | "horiz" | "horizontal" | "jitter" | "kde_overlay" | "letter_value" | "lv" | "multi" | "notch" | "notched" | "outlier" | "outliers" | "points" | "raw" | "scatter" | "side_by_side" | "simple" | "strip" | "stripplot" | "swarm" | "swarmplot" | "tukey" | "vertical" | "violin";
  "boxplot3d": "all_points" | "anomalies" | "basic" | "beeswarm" | "boxen" | "ci" | "confidence" | "density" | "fliers" | "group" | "grouped" | "h" | "hbox" | "horiz" | "horizontal" | "jitter" | "kde_overlay" | "letter_value" | "lv" | "multi" | "notch" | "notched" | "outlier" | "outliers" | "points" | "raw" | "scatter" | "side_by_side" | "simple" | "strip" | "stripplot" | "swarm" | "swarmplot" | "tukey" | "vertical" | "violin";
  "bubble": "annotated" | "basic" | "binary" | "burst" | "categorical" | "categorical_split" | "category" | "circular_timeline" | "diverging" | "fastest" | "grouped" | "groups" | "half" | "hollow" | "labeled" | "labels" | "negative" | "open" | "outlined" | "polar_rows" | "radial_burst" | "radial_rows" | "record_wheel" | "ring" | "signed" | "simple" | "spiral" | "split" | "text" | "topic_burst" | "transition";
  "bubble3d": "annotated" | "basic" | "binary" | "burst" | "categorical" | "categorical_split" | "category" | "circular_timeline" | "diverging" | "fastest" | "grouped" | "groups" | "half" | "hollow" | "labeled" | "labels" | "negative" | "open" | "outlined" | "polar_rows" | "radial_burst" | "radial_rows" | "record_wheel" | "ring" | "signed" | "simple" | "spiral" | "split" | "text" | "topic_burst" | "transition";
  "bubble_map": "basic" | "bubble" | "category_pie" | "default" | "density" | "donut" | "filled" | "globe" | "graduated" | "hex" | "hexbin" | "hollow" | "honeycomb" | "mini_pie" | "orthographic" | "outline" | "pie_map" | "pie_markers" | "ping" | "proportional" | "pulse" | "radar" | "regions" | "ring" | "ripple" | "sized" | "space" | "sphere";
  "bubble_map3d": "basic" | "bubble" | "category_pie" | "default" | "density" | "donut" | "filled" | "globe" | "graduated" | "hex" | "hexbin" | "hollow" | "honeycomb" | "mini_pie" | "orthographic" | "outline" | "pie_map" | "pie_markers" | "ping" | "proportional" | "pulse" | "radar" | "regions" | "ring" | "ripple" | "sized" | "space" | "sphere";
  "bullet": "bar" | "basic" | "classic" | "clean" | "column" | "compare" | "default" | "dot" | "ghost" | "marker" | "minimal" | "naked" | "percent" | "pill" | "pip" | "point" | "prior" | "progress" | "qualitative" | "rag" | "segmented" | "sparkline" | "stacked" | "stacked_ranges" | "standard" | "thermo" | "thermometer" | "traffic" | "vertical" | "vs" | "zones" | "zones_color";
  "bullet3d": "bar" | "basic" | "classic" | "clean" | "column" | "compare" | "default" | "dot" | "ghost" | "marker" | "minimal" | "naked" | "percent" | "pill" | "pip" | "point" | "prior" | "progress" | "qualitative" | "rag" | "segmented" | "sparkline" | "stacked" | "stacked_ranges" | "standard" | "thermo" | "thermometer" | "traffic" | "vertical" | "vs" | "zones" | "zones_color";
  "candlestick": "area" | "bar" | "basic" | "classic" | "close" | "crypto" | "default" | "empty" | "filled" | "filled_area" | "grafana" | "ha" | "heikin" | "heikin_ashi" | "highlight_reel" | "highlow" | "hl" | "hollow" | "indicators" | "japanese" | "line" | "lineplot" | "milestone" | "milestones" | "mountain" | "moving_averages" | "multi_ma" | "narrative" | "ohlc" | "outline" | "outlined" | "range" | "shade" | "smoothed" | "spread" | "story" | "stroke" | "technical" | "tick" | "trading" | "trend" | "volume" | "western" | "white_up" | "wireframe" | "with_volume";
  "candlestick3d": "area" | "bar" | "basic" | "classic" | "close" | "crypto" | "default" | "empty" | "filled" | "filled_area" | "grafana" | "ha" | "heikin" | "heikin_ashi" | "highlight_reel" | "highlow" | "hl" | "hollow" | "indicators" | "japanese" | "line" | "lineplot" | "milestone" | "milestones" | "mountain" | "moving_averages" | "multi_ma" | "narrative" | "ohlc" | "outline" | "outlined" | "range" | "shade" | "smoothed" | "spread" | "story" | "stroke" | "technical" | "tick" | "trading" | "trend" | "volume" | "western" | "white_up" | "wireframe" | "with_volume";
  "cartogram": "basic" | "boxes" | "bubble_relax" | "circles" | "default" | "demers" | "dorling" | "grid_relax" | "squares";
  "cartogram3d": "basic" | "boxes" | "bubble_relax" | "circles" | "default" | "demers" | "dorling" | "grid_relax" | "squares";
  "chord": "arc" | "arrows" | "asymmetric" | "attribute_flow" | "basic" | "bipartite" | "classic" | "default" | "directed" | "flow_direction" | "grouped_chord" | "impact_map" | "influence_map" | "mono" | "monochrome" | "outer" | "ribbon" | "ring" | "single" | "thick" | "wide";
  "chord3d": "arc" | "arrows" | "asymmetric" | "attribute_flow" | "basic" | "bipartite" | "classic" | "default" | "directed" | "flow_direction" | "grouped_chord" | "impact_map" | "influence_map" | "mono" | "monochrome" | "outer" | "ribbon" | "ring" | "single" | "thick" | "wide";
  "choropleth": "azimuthal" | "basic" | "binned" | "bivariate" | "change" | "classed" | "cross" | "day_night" | "daynight" | "default" | "delta" | "diverging" | "dot_density" | "dots" | "dual" | "globe" | "heat" | "orthographic" | "polar" | "pole" | "quantile" | "rdbu" | "scatter_fill" | "sequential" | "solar" | "space" | "sphere" | "steps" | "stipple" | "terminator" | "two_variable";
  "choropleth3d": "azimuthal" | "basic" | "binned" | "bivariate" | "change" | "classed" | "cross" | "day_night" | "daynight" | "default" | "delta" | "diverging" | "dot_density" | "dots" | "dual" | "globe" | "heat" | "orthographic" | "polar" | "pole" | "quantile" | "rdbu" | "scatter_fill" | "sequential" | "solar" | "space" | "sphere" | "steps" | "stipple" | "terminator" | "two_variable";
  "circle_pack": "basic" | "bubble" | "bubbles" | "category_grid" | "classic" | "commit_history" | "commit_swarm" | "default" | "dev_swarm" | "flat" | "focus" | "grid" | "leaf_focus" | "leaves" | "leaves_only" | "matrix" | "orca" | "outline" | "outlined" | "packed" | "plain" | "single" | "space_wars" | "stroke" | "swarm" | "swarm_matrix";
  "circle_pack3d": "basic" | "bubble" | "bubbles" | "category_grid" | "classic" | "commit_history" | "commit_swarm" | "default" | "dev_swarm" | "flat" | "focus" | "grid" | "leaf_focus" | "leaves" | "leaves_only" | "matrix" | "orca" | "outline" | "outlined" | "packed" | "plain" | "single" | "space_wars" | "stroke" | "swarm" | "swarm_matrix";
  "circos": "basic" | "circular_tracks" | "classic" | "default" | "genome_browser" | "multitrack";
  "contour_map": "bands" | "basic" | "contour_lines" | "default" | "extrema" | "filled" | "heat" | "highs_lows" | "hl" | "iso" | "isolines" | "lines" | "pressure_centers";
  "contour_map3d": "bands" | "basic" | "contour_lines" | "default" | "extrema" | "filled" | "heat" | "highs_lows" | "hl" | "iso" | "isolines" | "lines" | "pressure_centers";
  "correlogram": "both" | "circle" | "circle_legend" | "classic" | "combo" | "default" | "ellipse" | "heat" | "heatmap" | "legend" | "mixed" | "mixed_pie" | "number" | "oval" | "pie" | "pie_square" | "scale" | "square" | "text" | "value";
  "correlogram3d": "both" | "circle" | "circle_legend" | "classic" | "combo" | "default" | "ellipse" | "heat" | "heatmap" | "legend" | "mixed" | "mixed_pie" | "number" | "oval" | "pie" | "pie_square" | "scale" | "square" | "text" | "value";
  "dendrogram": "angular" | "bloom" | "circular" | "classic" | "cluster_bloom" | "compact" | "constellation" | "default" | "dense" | "design_space" | "diagonal" | "elegant" | "emotion_map" | "evolution" | "genealogy" | "generative" | "h" | "horizontal" | "left" | "petal" | "polar" | "radial" | "rounded" | "smooth" | "spiral_tree" | "straight" | "tight" | "top" | "triangular" | "vertical";
  "dendrogram3d": "angular" | "bloom" | "circular" | "classic" | "cluster_bloom" | "compact" | "constellation" | "default" | "dense" | "design_space" | "diagonal" | "elegant" | "emotion_map" | "evolution" | "genealogy" | "generative" | "h" | "horizontal" | "left" | "petal" | "polar" | "radial" | "rounded" | "smooth" | "spiral_tree" | "straight" | "tight" | "top" | "triangular" | "vertical";
  "dumbbell": "arrow" | "barbell" | "basic" | "change" | "classic" | "dashed" | "default" | "delta" | "delta_arrow" | "diff" | "directional" | "dot" | "dotted" | "editorial" | "flow" | "glow" | "halo" | "minimal" | "neon" | "numbered" | "ordered" | "ranked" | "ranking" | "signed" | "soft" | "thick" | "thin" | "weighted";
  "dumbbell3d": "arrow" | "barbell" | "basic" | "change" | "classic" | "dashed" | "default" | "delta" | "delta_arrow" | "diff" | "directional" | "dot" | "dotted" | "editorial" | "flow" | "glow" | "halo" | "minimal" | "neon" | "numbered" | "ordered" | "ranked" | "ranking" | "signed" | "soft" | "thick" | "thin" | "weighted";
  "eventplot": "basic" | "classic" | "connected" | "default" | "density" | "kde" | "path" | "rug" | "sequence" | "smoothed" | "ticks" | "trajectory";
  "eventplot3d": "basic" | "classic" | "connected" | "default" | "density" | "kde" | "path" | "rug" | "sequence" | "smoothed" | "ticks" | "trajectory";
  "flow_map": "animated" | "arc" | "band" | "basic" | "buffer_rings" | "curved" | "dashed" | "default" | "direct" | "distance_rings" | "flow_dash" | "great_circle" | "hurricane" | "line" | "moving" | "path_track" | "radar_rings" | "range_rings" | "ribbon" | "river" | "storm_track" | "straight" | "tapered" | "track";
  "flow_map3d": "animated" | "arc" | "band" | "basic" | "buffer_rings" | "curved" | "dashed" | "default" | "direct" | "distance_rings" | "flow_dash" | "great_circle" | "hurricane" | "line" | "moving" | "path_track" | "radar_rings" | "range_rings" | "ribbon" | "river" | "storm_track" | "straight" | "tapered" | "track";
  "funnel": "arrow" | "bar" | "basic" | "by_color" | "chevron" | "classic" | "colored" | "compare" | "cone" | "conversion" | "default" | "dropoff" | "funnels" | "grouped" | "inverse" | "inverted" | "multi" | "pill" | "pipeline" | "point" | "pointer" | "pyramid" | "rate" | "rect" | "rectangle" | "reverse" | "round" | "rounded" | "shared_stages" | "side_by_side" | "smooth" | "stepped" | "steps" | "trapezoid" | "triangle" | "upside_down";
  "funnel3d": "arrow" | "bar" | "basic" | "by_color" | "chevron" | "classic" | "colored" | "compare" | "cone" | "conversion" | "default" | "dropoff" | "funnels" | "grouped" | "inverse" | "inverted" | "multi" | "pill" | "pipeline" | "point" | "pointer" | "pyramid" | "rate" | "rect" | "rectangle" | "reverse" | "round" | "rounded" | "shared_stages" | "side_by_side" | "smooth" | "stepped" | "steps" | "trapezoid" | "triangle" | "upside_down";
  "gantt": "basic" | "checkpoints" | "classic" | "completion" | "default" | "diamonds" | "filled" | "flat" | "markers" | "milestone" | "percent" | "progress";
  "gantt3d": "basic" | "checkpoints" | "classic" | "completion" | "default" | "diamonds" | "filled" | "flat" | "markers" | "milestone" | "percent" | "progress";
  "gauge": "arc" | "arc270" | "basic" | "battery" | "chunked" | "classic" | "clean" | "concentric" | "default" | "donut" | "dual" | "flat" | "full" | "glow" | "half" | "halo" | "history" | "luminous" | "minimal" | "neon" | "radial" | "ring" | "rings" | "ruler" | "scaled" | "segmented" | "signal" | "sleek" | "sparkline" | "target" | "three_quarter" | "tick" | "tickmarks" | "trend" | "wide" | "with_trend";
  "gauge3d": "arc" | "arc270" | "basic" | "battery" | "chunked" | "classic" | "clean" | "concentric" | "default" | "donut" | "dual" | "flat" | "full" | "glow" | "half" | "halo" | "history" | "luminous" | "minimal" | "neon" | "radial" | "ring" | "rings" | "ruler" | "scaled" | "segmented" | "signal" | "sleek" | "sparkline" | "target" | "three_quarter" | "tick" | "tickmarks" | "trend" | "wide" | "with_trend";
  "globe": "categorical" | "classic" | "default";
  "graticule_map": "basic" | "default" | "distortion" | "globe" | "grid" | "indicatrix" | "lines" | "meridians" | "orthographic" | "space" | "sphere" | "tissot";
  "graticule_map3d": "basic" | "default" | "distortion" | "globe" | "grid" | "indicatrix" | "lines" | "meridians" | "orthographic" | "space" | "sphere" | "tissot";
  "heatmap": "annotate" | "annotated" | "banded_horizon" | "bands" | "basic" | "binned" | "bubble" | "calendar" | "carbon_wheel" | "cat" | "categorical" | "category" | "circle_heatmap" | "circos" | "circular_cluster" | "circular_dendrogram" | "classifier" | "clock" | "cluster" | "clustermap" | "cm" | "confusion" | "confusion_matrix" | "contour" | "corr" | "correlation" | "date" | "default" | "dendrogram" | "density" | "discrete" | "discrete_labels" | "diverging" | "hex_calendar" | "hex_grid" | "hex_matrix" | "hexbin_grid" | "histograms" | "honeycomb" | "horizon" | "horizon_chart" | "imshow" | "irregular" | "iso" | "isolines" | "labeled" | "level" | "library" | "log" | "log10" | "log_scale" | "logarithmic" | "marginal" | "matrix" | "mood_matrix" | "moods" | "pearson" | "pivot" | "pivot_table" | "polar" | "punchcard" | "punchcard_grouped" | "radial_cluster" | "radial_dendrogram" | "radial_heat" | "reorder" | "sentiment_bands" | "sentiment_grid" | "side_bars" | "simple" | "size_scaled" | "smooth" | "stepped" | "stock_ridge" | "summary" | "temporal" | "time" | "timeseries" | "totals" | "unequal" | "uneven" | "values" | "viridis" | "weighted" | "wheel" | "with_marginals";
  "heatmap3d": "annotate" | "annotated" | "banded_horizon" | "bands" | "basic" | "binned" | "bubble" | "calendar" | "carbon_wheel" | "cat" | "categorical" | "category" | "circle_heatmap" | "circos" | "circular_cluster" | "circular_dendrogram" | "classifier" | "clock" | "cluster" | "clustermap" | "cm" | "confusion" | "confusion_matrix" | "contour" | "corr" | "correlation" | "date" | "default" | "dendrogram" | "density" | "discrete" | "discrete_labels" | "diverging" | "hex_calendar" | "hex_grid" | "hex_matrix" | "hexbin_grid" | "histograms" | "honeycomb" | "horizon" | "horizon_chart" | "imshow" | "irregular" | "iso" | "isolines" | "labeled" | "level" | "library" | "log" | "log10" | "log_scale" | "logarithmic" | "marginal" | "matrix" | "mood_matrix" | "moods" | "pearson" | "pivot" | "pivot_table" | "polar" | "punchcard" | "punchcard_grouped" | "radial_cluster" | "radial_dendrogram" | "radial_heat" | "reorder" | "sentiment_bands" | "sentiment_grid" | "side_bars" | "simple" | "size_scaled" | "smooth" | "stepped" | "stock_ridge" | "summary" | "temporal" | "time" | "timeseries" | "totals" | "unequal" | "uneven" | "values" | "viridis" | "weighted" | "wheel" | "with_marginals";
  "hexbin": "aggregate" | "basic" | "bloom" | "cells" | "centroids" | "classic" | "confetti" | "contour" | "dashed" | "default" | "density_bloom" | "density_marginals" | "density_voronoi" | "dotted" | "filled" | "gapped" | "highlight" | "hotspot" | "iso_contour" | "joint" | "labeled" | "log" | "log_counts" | "log_scale" | "logarithmic" | "magma" | "magnitude" | "marginals" | "mean" | "mesh" | "mincnt" | "nested" | "neural" | "neural_mesh" | "organic_contour" | "outline" | "outlined" | "particle_density" | "particle_mesh" | "peak" | "reduce_mean" | "rings" | "spaced" | "sparse" | "stroke" | "styled" | "tessellation" | "threshold" | "top" | "turbidity" | "voronoi" | "weighted" | "with_histograms";
  "hexbin3d": "aggregate" | "basic" | "bloom" | "cells" | "centroids" | "classic" | "confetti" | "contour" | "dashed" | "default" | "density_bloom" | "density_marginals" | "density_voronoi" | "dotted" | "filled" | "gapped" | "highlight" | "hotspot" | "iso_contour" | "joint" | "labeled" | "log" | "log_counts" | "log_scale" | "logarithmic" | "magma" | "magnitude" | "marginals" | "mean" | "mesh" | "mincnt" | "nested" | "neural" | "neural_mesh" | "organic_contour" | "outline" | "outlined" | "particle_density" | "particle_mesh" | "peak" | "reduce_mean" | "rings" | "spaced" | "sparse" | "stroke" | "styled" | "tessellation" | "threshold" | "top" | "turbidity" | "voronoi" | "weighted" | "with_histograms";
  "histogram": "ab" | "barh" | "basic" | "cdf" | "compare" | "cum" | "cumulative" | "default" | "density" | "h" | "hbar" | "horizontal" | "norm" | "normalized" | "outline" | "overlapping" | "overlay" | "pdf" | "probability" | "simple" | "stack" | "stack_by" | "stacked" | "stair" | "step" | "vertical";
  "histogram3d": "ab" | "barh" | "basic" | "cdf" | "compare" | "cum" | "cumulative" | "default" | "density" | "h" | "hbar" | "horizontal" | "norm" | "normalized" | "outline" | "overlapping" | "overlay" | "pdf" | "probability" | "simple" | "stack" | "stack_by" | "stacked" | "stair" | "step" | "vertical";
  "hive": "arrows" | "basic" | "bezier" | "classic" | "clean" | "curved" | "default" | "dependency" | "directed" | "flow" | "minimal" | "smooth" | "thin" | "value" | "weighted" | "width";
  "hive3d": "arrows" | "basic" | "bezier" | "classic" | "clean" | "curved" | "default" | "dependency" | "directed" | "flow" | "minimal" | "smooth" | "thin" | "value" | "weighted" | "width";
  "icicle": "basic" | "classic" | "default" | "gapped" | "h" | "horizontal" | "isolated" | "layers" | "left_to_right" | "mandala" | "padded" | "peer_rank" | "percentile" | "polar" | "radial" | "rank" | "sideways" | "spaced" | "standing" | "sunburst";
  "icicle3d": "basic" | "classic" | "default" | "gapped" | "h" | "horizontal" | "isolated" | "layers" | "left_to_right" | "mandala" | "padded" | "peer_rank" | "percentile" | "polar" | "radial" | "rank" | "sideways" | "spaced" | "standing" | "sunburst";
  "joint": "basic" | "hexbin_kde" | "hexbin_outlined_kde" | "kde_histogram" | "layered_bivariate" | "scatter_bar";
  "kde": "banded" | "bands" | "basic" | "bivariate" | "carpet" | "cdf" | "compare" | "contour" | "cum" | "cumulative" | "default" | "density" | "distplot" | "fill" | "filled" | "filled_stack" | "hist" | "histogram" | "iso_bands" | "joint_density" | "kde2d" | "kdehist" | "layered_stack" | "levels" | "line" | "multi" | "no_fill" | "norm" | "normalized" | "outline" | "pdf" | "percent_stack" | "ring_contour" | "rug" | "rugplot" | "single" | "smooth" | "stack" | "stack100" | "stacked" | "stair" | "stairs" | "step" | "stepped" | "stroke" | "ticks" | "with_hist";
  "kde3d": "banded" | "bands" | "basic" | "bivariate" | "carpet" | "cdf" | "compare" | "contour" | "cum" | "cumulative" | "default" | "density" | "distplot" | "fill" | "filled" | "filled_stack" | "hist" | "histogram" | "iso_bands" | "joint_density" | "kde2d" | "kdehist" | "layered_stack" | "levels" | "line" | "multi" | "no_fill" | "norm" | "normalized" | "outline" | "pdf" | "percent_stack" | "ring_contour" | "rug" | "rugplot" | "single" | "smooth" | "stack" | "stack100" | "stacked" | "stair" | "stairs" | "step" | "stepped" | "stroke" | "ticks" | "with_hist";
  "line": "area" | "band" | "basic" | "chapters" | "confidence_band" | "connected_scatter" | "curved" | "dashed" | "dotted" | "epoch" | "fill" | "filled" | "forecast" | "gapped" | "gaps" | "glidepath" | "hv" | "hvh" | "lines+markers" | "markers" | "missing" | "momentum" | "multi" | "multiline" | "multiple" | "pace" | "pacing" | "range_band" | "regime_bands" | "runway" | "slope_glow" | "smooth" | "spark" | "sparkline" | "spline" | "step" | "stepped" | "styled" | "tiny" | "trend_pulse" | "vh" | "vhv";
  "line_3d": "area" | "band" | "basic" | "chapters" | "confidence_band" | "connected_scatter" | "curved" | "dashed" | "dotted" | "epoch" | "fill" | "filled" | "forecast" | "gapped" | "gaps" | "glidepath" | "hv" | "hvh" | "lines+markers" | "markers" | "missing" | "momentum" | "multi" | "multiline" | "multiple" | "pace" | "pacing" | "range_band" | "regime_bands" | "runway" | "slope_glow" | "smooth" | "spark" | "sparkline" | "spline" | "step" | "stepped" | "styled" | "tiny" | "trend_pulse" | "vh" | "vhv";
  "lollipop": "annotated" | "arrow" | "basic" | "circular" | "classic" | "cleveland" | "colormap" | "conditional" | "conditional_color" | "custom" | "default" | "delta" | "diamond" | "div" | "diverging" | "duel" | "grouped" | "h" | "head_to_head" | "horizontal" | "office" | "panel" | "polar" | "radial" | "radial_diverging" | "rivalry" | "round" | "row" | "season" | "signed" | "styled" | "threshold_color" | "trend" | "versus" | "vertical";
  "lollipop3d": "annotated" | "arrow" | "basic" | "circular" | "classic" | "cleveland" | "colormap" | "conditional" | "conditional_color" | "custom" | "default" | "delta" | "diamond" | "div" | "diverging" | "duel" | "grouped" | "h" | "head_to_head" | "horizontal" | "office" | "panel" | "polar" | "radial" | "radial_diverging" | "rivalry" | "round" | "row" | "season" | "signed" | "styled" | "threshold_color" | "trend" | "versus" | "vertical";
  "orbita": "area" | "basic" | "bubble" | "change" | "classic" | "clean" | "connected" | "default" | "delta" | "glow" | "light" | "line" | "minimal" | "momentum" | "neon" | "sized" | "thin" | "trail" | "trend";
  "orbita3d": "area" | "basic" | "bubble" | "change" | "classic" | "clean" | "connected" | "default" | "delta" | "glow" | "light" | "line" | "minimal" | "momentum" | "neon" | "sized" | "thin" | "trail" | "trend";
  "parallel": "alpha" | "annual_flow" | "arc" | "band" | "basic" | "bezier" | "bezier_color" | "categorical" | "category" | "category_flow" | "chronicle" | "classic" | "colored" | "colored_bezier" | "curved" | "decade_in_review" | "default" | "density" | "dim" | "fade" | "filled_bezier" | "flow" | "focus" | "genealogy" | "groups" | "highlight" | "influence" | "lineage" | "lines" | "movements" | "ribbon" | "smooth" | "smooth_color" | "spline" | "spotlight" | "timeline_flow" | "translucent" | "year_bundle";
  "parallel3d": "alpha" | "annual_flow" | "arc" | "band" | "basic" | "bezier" | "bezier_color" | "categorical" | "category" | "category_flow" | "chronicle" | "classic" | "colored" | "colored_bezier" | "curved" | "decade_in_review" | "default" | "density" | "dim" | "fade" | "filled_bezier" | "flow" | "focus" | "genealogy" | "groups" | "highlight" | "influence" | "lineage" | "lines" | "movements" | "ribbon" | "smooth" | "smooth_color" | "spline" | "spotlight" | "timeline_flow" | "translucent" | "year_bundle";
  "parcats": "basic" | "classic" | "default" | "dominant" | "flat" | "focus_flow" | "highlight" | "spotlight";
  "parcats3d": "basic" | "classic" | "default" | "dominant" | "flat" | "focus_flow" | "highlight" | "spotlight";
  "pie": "area_proportional" | "basic" | "center" | "centered" | "concentric" | "coxcomb" | "donut" | "donut_kpi" | "double_ring" | "explode" | "exploded" | "facet" | "grid" | "grid_pie" | "half" | "half_pie" | "halfpie" | "hatched" | "hole" | "indicator" | "kpi" | "metric" | "multi" | "multi_ring" | "nested" | "nightingale" | "pattern" | "patterned" | "pie" | "pie_square" | "polar_area" | "proportional" | "pull" | "pulled" | "ring" | "rings" | "rose" | "scaled" | "scalegroup" | "semi" | "semicircle" | "square" | "squarepie" | "subplots" | "textured" | "waffle";
  "pie3d": "area_proportional" | "basic" | "center" | "centered" | "concentric" | "coxcomb" | "donut" | "donut_kpi" | "double_ring" | "explode" | "exploded" | "facet" | "grid" | "grid_pie" | "half" | "half_pie" | "halfpie" | "hatched" | "hole" | "indicator" | "kpi" | "metric" | "multi" | "multi_ring" | "nested" | "nightingale" | "pattern" | "patterned" | "pie" | "pie_square" | "polar_area" | "proportional" | "pull" | "pulled" | "ring" | "rings" | "rose" | "scaled" | "scalegroup" | "semi" | "semicircle" | "square" | "squarepie" | "subplots" | "textured" | "waffle";
  "plot_web": "connected" | "default" | "flow" | "mandala" | "radial" | "scatter" | "solar" | "spider" | "stellar" | "web";
  "plot_web3d": "connected" | "default" | "flow" | "mandala" | "radial" | "scatter" | "solar" | "spider" | "stellar" | "web";
  "pulse": "area" | "bubble" | "classic" | "clean" | "default" | "dot" | "filled" | "outline" | "outlined" | "radial" | "scatter" | "sine" | "smooth" | "solid" | "stroke" | "wave";
  "pulse3d": "area" | "bubble" | "classic" | "clean" | "default" | "dot" | "filled" | "outline" | "outlined" | "radial" | "scatter" | "sine" | "smooth" | "solid" | "stroke" | "wave";
  "radar": "area" | "band" | "bar" | "basic" | "bloom" | "classic" | "cumulative" | "dash" | "dashed" | "default" | "dots" | "dotted" | "fill" | "filled" | "flower" | "lines" | "marker" | "markers" | "minmax" | "nightingale_petal" | "no_fill" | "outline" | "petal" | "petal_diagram" | "points" | "polar" | "polar_bar" | "radial_bar" | "range" | "solid" | "stack" | "stacked" | "stroke" | "uncertainty";
  "radar3d": "area" | "band" | "bar" | "basic" | "bloom" | "classic" | "cumulative" | "dash" | "dashed" | "default" | "dots" | "dotted" | "fill" | "filled" | "flower" | "lines" | "marker" | "markers" | "minmax" | "nightingale_petal" | "no_fill" | "outline" | "petal" | "petal_diagram" | "points" | "polar" | "polar_bar" | "radial_bar" | "range" | "solid" | "stack" | "stacked" | "stroke" | "uncertainty";
  "ridgeline": "average" | "avg" | "basic" | "carpet" | "colored" | "default" | "filled" | "heat" | "heatmap" | "iqr" | "lines" | "mean" | "mean_dot" | "multi" | "no_fill" | "no_overlap" | "outline" | "q" | "qrt" | "quartiles" | "rainbow" | "rug" | "rugplot" | "separated" | "single" | "spaced" | "split" | "stroke" | "ticks";
  "ridgeline3d": "average" | "avg" | "basic" | "carpet" | "colored" | "default" | "filled" | "heat" | "heatmap" | "iqr" | "lines" | "mean" | "mean_dot" | "multi" | "no_fill" | "no_overlap" | "outline" | "q" | "qrt" | "quartiles" | "rainbow" | "rug" | "rugplot" | "separated" | "single" | "spaced" | "split" | "stroke" | "ticks";
  "sankey": "basic" | "beacon" | "big_data" | "braided" | "by_flow" | "classic" | "default" | "departure_board" | "dot_matrix" | "flight_radar" | "flow_bloom" | "gapped" | "grid_flow" | "hourglass" | "hub_wheel" | "matrix" | "minimal" | "mosaic" | "nutrient_flow" | "outline" | "radiant_flow" | "ranked" | "reordered" | "ribbon" | "route_wheel" | "separated" | "sorted" | "spaced" | "thick" | "thin" | "wide";
  "sankey3d": "basic" | "beacon" | "big_data" | "braided" | "by_flow" | "classic" | "default" | "departure_board" | "dot_matrix" | "flight_radar" | "flow_bloom" | "gapped" | "grid_flow" | "hourglass" | "hub_wheel" | "matrix" | "minimal" | "mosaic" | "nutrient_flow" | "outline" | "radiant_flow" | "ranked" | "reordered" | "ribbon" | "route_wheel" | "separated" | "sorted" | "spaced" | "thick" | "thin" | "wide";
  "scatter": "annotated" | "basic" | "bubble_scatter" | "carpet_ticks" | "categorical" | "category" | "colormap" | "columns" | "continuous_hue" | "default" | "dual_style" | "facet" | "facets" | "fit" | "grouped" | "groups" | "hue_style" | "labeled" | "labels" | "magnitude_size" | "marginal_ticks" | "marker" | "markers" | "multi_series" | "numeric_hue" | "ols" | "regression" | "relplot" | "residplot" | "residual" | "residuals" | "rug" | "rugplot" | "shape" | "shapes" | "simple" | "size_scale" | "sized" | "small_multiples" | "symbols" | "text" | "trendline" | "two_way" | "wide" | "wide_form";
  "scatter3d": "annotated" | "basic" | "bubble_scatter" | "carpet_ticks" | "categorical" | "category" | "colormap" | "columns" | "continuous_hue" | "default" | "dual_style" | "facet" | "facets" | "fit" | "grouped" | "groups" | "hue_style" | "labeled" | "labels" | "magnitude_size" | "marginal_ticks" | "marker" | "markers" | "multi_series" | "numeric_hue" | "ols" | "regression" | "relplot" | "residplot" | "residual" | "residuals" | "rug" | "rugplot" | "shape" | "shapes" | "simple" | "size_scale" | "sized" | "small_multiples" | "symbols" | "text" | "trendline" | "two_way" | "wide" | "wide_form";
  "scatter_3d": "amphitheater" | "categorical" | "circular" | "classic" | "cylinder" | "default" | "dense" | "mountain" | "podium" | "polar" | "radial" | "skyline" | "stepped" | "terrain" | "tower";
  "scatterternary": "annotated" | "area" | "basic" | "bubble" | "classic" | "contour" | "default" | "density" | "dots" | "fill" | "filled" | "isolines" | "kde" | "labeled" | "labelled" | "line" | "lines" | "named" | "path" | "proportional" | "region" | "sized" | "trajectory" | "weighted";
  "scatterternary3d": "annotated" | "area" | "basic" | "bubble" | "classic" | "contour" | "default" | "density" | "dots" | "fill" | "filled" | "isolines" | "kde" | "labeled" | "labelled" | "line" | "lines" | "named" | "path" | "proportional" | "region" | "sized" | "trajectory" | "weighted";
  "slope": "basic" | "bezier" | "bumpchart" | "bumps" | "centered" | "change" | "classic" | "curve" | "curved" | "default" | "delta" | "direction" | "diverging" | "elbow" | "highlight" | "highlighted" | "magnitude" | "mono" | "monochrome" | "movers" | "rank" | "ranking" | "rectilinear" | "single_color" | "smooth" | "step" | "stepped" | "thick" | "top" | "uniform" | "weight" | "weighted";
  "slope3d": "basic" | "bezier" | "bumpchart" | "bumps" | "centered" | "change" | "classic" | "curve" | "curved" | "default" | "delta" | "direction" | "diverging" | "elbow" | "highlight" | "highlighted" | "magnitude" | "mono" | "monochrome" | "movers" | "rank" | "ranking" | "rectilinear" | "single_color" | "smooth" | "step" | "stepped" | "thick" | "top" | "uniform" | "weight" | "weighted";
  "splom": "alpha" | "basic" | "classic" | "cloud" | "corr" | "correlation" | "default" | "density" | "dots" | "fit" | "heat" | "lm" | "overplot" | "regression" | "shaded" | "trend";
  "splom3d": "alpha" | "basic" | "classic" | "cloud" | "corr" | "correlation" | "default" | "density" | "dots" | "fit" | "heat" | "lm" | "overplot" | "regression" | "shaded" | "trend";
  "stacked_bar3d": "amphitheater" | "categorical" | "circular" | "classic" | "cylinder" | "default" | "dense" | "mountain" | "podium" | "polar" | "radial" | "skyline" | "stepped" | "terrain" | "tower";
  "stackplot": "basic" | "circular" | "classic" | "default" | "flow" | "glow" | "hundred_percent" | "normalized" | "percent" | "polar" | "radar_stack" | "radial" | "ribbon" | "share" | "silhouette" | "smooth" | "stacked" | "stream" | "streamgraph" | "themeriver";
  "stackplot3d": "basic" | "circular" | "classic" | "default" | "flow" | "glow" | "hundred_percent" | "normalized" | "percent" | "polar" | "radar_stack" | "radial" | "ribbon" | "share" | "silhouette" | "smooth" | "stacked" | "stream" | "streamgraph" | "themeriver";
  "sunburst": "animated" | "basic" | "classic" | "default" | "depth" | "depth_fade" | "donut" | "donut_ring" | "drill" | "fade" | "fading" | "gapped" | "hole" | "interactive" | "isolated" | "mono" | "monochrome" | "outline" | "outlined" | "petals" | "ring" | "ring_hole" | "single" | "spaced" | "stroke" | "uniform" | "wireframe" | "zoom" | "zoomable";
  "sunburst3d": "animated" | "basic" | "classic" | "default" | "depth" | "depth_fade" | "donut" | "donut_ring" | "drill" | "fade" | "fading" | "gapped" | "hole" | "interactive" | "isolated" | "mono" | "monochrome" | "outline" | "outlined" | "petals" | "ring" | "ring_hole" | "single" | "spaced" | "stroke" | "uniform" | "wireframe" | "zoom" | "zoomable";
  "treemap": "basic" | "change" | "classic" | "default" | "delta" | "edge" | "flat" | "framed" | "gapped" | "grouped" | "heat" | "intensity" | "isolated" | "magnitude" | "mono" | "monochrome" | "mosaic" | "nested" | "organic" | "outline" | "outlined" | "padded" | "parent" | "polygon_treemap" | "power_diagram" | "ramp" | "rounded" | "single" | "spaced" | "stroke" | "tiled" | "trend" | "uniform" | "voronoi" | "voronoi_treemap" | "wireframe" | "yoy";
  "treemap3d": "basic" | "change" | "classic" | "default" | "delta" | "edge" | "flat" | "framed" | "gapped" | "grouped" | "heat" | "intensity" | "isolated" | "magnitude" | "mono" | "monochrome" | "mosaic" | "nested" | "organic" | "outline" | "outlined" | "padded" | "parent" | "polygon_treemap" | "power_diagram" | "ramp" | "rounded" | "single" | "spaced" | "stroke" | "tiled" | "trend" | "uniform" | "voronoi" | "voronoi_treemap" | "wireframe" | "yoy";
  "vector_field_map": "arrows" | "barbs" | "basic" | "default" | "flow" | "meteorological" | "particles" | "quiver" | "station_model" | "streamline" | "streamlines" | "wind" | "wind_barbs";
  "vector_field_map3d": "arrows" | "barbs" | "basic" | "default" | "flow" | "meteorological" | "particles" | "quiver" | "station_model" | "streamline" | "streamlines" | "wind" | "wind_barbs";
  "venn": "area" | "basic" | "classic" | "default" | "distinct" | "euler" | "exclusive" | "filled" | "minimal" | "opaque" | "outline" | "proportional" | "solid" | "thin" | "unique";
  "venn3d": "area" | "basic" | "classic" | "default" | "distinct" | "euler" | "exclusive" | "filled" | "minimal" | "opaque" | "outline" | "proportional" | "solid" | "thin" | "unique";
  "violin": "all_points" | "asymmetric" | "average" | "back_to_back" | "basic" | "box" | "default" | "density" | "h" | "half" | "horiz" | "horizontal" | "iqr" | "jitter" | "kde" | "lines" | "mean" | "meanline" | "mirror" | "one_sided" | "paired" | "points" | "quartile" | "quartiles" | "raw" | "rotated" | "simple" | "single" | "split" | "strip" | "stripplot" | "swarm" | "vertical" | "with_box" | "with_mean" | "with_points";
  "violin3d": "all_points" | "asymmetric" | "average" | "back_to_back" | "basic" | "box" | "default" | "density" | "h" | "half" | "horiz" | "horizontal" | "iqr" | "jitter" | "kde" | "lines" | "mean" | "meanline" | "mirror" | "one_sided" | "paired" | "points" | "quartile" | "quartiles" | "raw" | "rotated" | "simple" | "single" | "split" | "strip" | "stripplot" | "swarm" | "vertical" | "with_box" | "with_mean" | "with_points";
  "waterfall": "annotated" | "arrow" | "arrowed" | "bars" | "basic" | "classic" | "cumulative_line" | "default" | "delta" | "directional" | "h" | "horizontal" | "lollipop" | "lolly" | "pct" | "percent" | "popsicle" | "rows" | "running_total" | "sideways" | "staircase" | "stairs" | "step" | "stepped" | "stick" | "tipped" | "trend" | "with_trend";
  "waterfall3d": "annotated" | "arrow" | "arrowed" | "bars" | "basic" | "classic" | "cumulative_line" | "default" | "delta" | "directional" | "h" | "horizontal" | "lollipop" | "lolly" | "pct" | "percent" | "popsicle" | "rows" | "running_total" | "sideways" | "staircase" | "stairs" | "step" | "stepped" | "stick" | "tipped" | "trend" | "with_trend";
  "wordcloud": "basic" | "brain" | "bubble" | "bubbles" | "circles" | "co_occurrence" | "constellation" | "context" | "cooccurrence" | "cosmos" | "datamap" | "datamapplot" | "default" | "force" | "force_directed" | "galaxy" | "graph" | "image" | "img" | "infranodus" | "keywords" | "knowledge_graph" | "label_map" | "labelmap" | "mask" | "nebula" | "network" | "network_glow" | "neural" | "neuron" | "nodes" | "pack" | "packed" | "packing" | "photo" | "phyllotaxis" | "picture" | "rect" | "scatter_labels" | "semantic" | "shape" | "shaped" | "silhouette" | "space" | "spiral" | "stars" | "synapse" | "text_network" | "textnetwork" | "topic_map";
  "wordcloud3d": "basic" | "brain" | "bubble" | "bubbles" | "circles" | "co_occurrence" | "constellation" | "context" | "cooccurrence" | "cosmos" | "datamap" | "datamapplot" | "default" | "force" | "force_directed" | "galaxy" | "graph" | "image" | "img" | "infranodus" | "keywords" | "knowledge_graph" | "label_map" | "labelmap" | "mask" | "nebula" | "network" | "network_glow" | "neural" | "neuron" | "nodes" | "pack" | "packed" | "packing" | "photo" | "phyllotaxis" | "picture" | "rect" | "scatter_labels" | "semantic" | "shape" | "shaped" | "silhouette" | "space" | "spiral" | "stars" | "synapse" | "text_network" | "textnetwork" | "topic_map";
}

export declare class Chart {
  html: string;
  constructor(html: string);
  call(name: string, argsJson?: string): Chart;
  toSvg(): string;
  save(path: string): Chart;
  toString(): string;
  a11y(title?: string, desc?: string): Chart;
  accessibility(title?: string, desc?: string): Chart;
  aria(title?: string, desc?: string): Chart;
  addMedia(kind: string, src: string, x?: number, y?: number, width?: number, height?: number, shape?: string, opacity?: number, anchor?: string | null, position?: string, dx?: number, dy?: number, draggable?: boolean): Chart;
  add_media(kind: string, src: string, x?: number, y?: number, width?: number, height?: number, shape?: string, opacity?: number, anchor?: string | null, position?: string, dx?: number, dy?: number, draggable?: boolean): Chart;
  addImage(kind: string, src: string, x?: number, y?: number, width?: number, height?: number, shape?: string, opacity?: number, anchor?: string | null, position?: string, dx?: number, dy?: number, draggable?: boolean): Chart;
  add_image(kind: string, src: string, x?: number, y?: number, width?: number, height?: number, shape?: string, opacity?: number, anchor?: string | null, position?: string, dx?: number, dy?: number, draggable?: boolean): Chart;
  attachMedia(kind: string, src: string, x?: number, y?: number, width?: number, height?: number, shape?: string, opacity?: number, anchor?: string | null, position?: string, dx?: number, dy?: number, draggable?: boolean): Chart;
  attach_media(kind: string, src: string, x?: number, y?: number, width?: number, height?: number, shape?: string, opacity?: number, anchor?: string | null, position?: string, dx?: number, dy?: number, draggable?: boolean): Chart;
  media(kind: string, src: string, x?: number, y?: number, width?: number, height?: number, shape?: string, opacity?: number, anchor?: string | null, position?: string, dx?: number, dy?: number, draggable?: boolean): Chart;
  overlayMedia(kind: string, src: string, x?: number, y?: number, width?: number, height?: number, shape?: string, opacity?: number, anchor?: string | null, position?: string, dx?: number, dy?: number, draggable?: boolean): Chart;
  overlay_media(kind: string, src: string, x?: number, y?: number, width?: number, height?: number, shape?: string, opacity?: number, anchor?: string | null, position?: string, dx?: number, dy?: number, draggable?: boolean): Chart;
  animate(duration?: number): Chart;
  animation(duration?: number): Chart;
  annotateGap(idx1: number, idx2: number, color?: string): Chart;
  annotate_gap(idx1: number, idx2: number, color?: string): Chart;
  bracketDiff(idx1: number, idx2: number, color?: string): Chart;
  bracket_diff(idx1: number, idx2: number, color?: string): Chart;
  compareBars(idx1: number, idx2: number, color?: string): Chart;
  compare_bars(idx1: number, idx2: number, color?: string): Chart;
  deltaBracket(idx1: number, idx2: number, color?: string): Chart;
  delta_bracket(idx1: number, idx2: number, color?: string): Chart;
  gapAnnotation(idx1: number, idx2: number, color?: string): Chart;
  gap_annotation(idx1: number, idx2: number, color?: string): Chart;
  annotateMax(label?: string | null, color?: string): Chart;
  annotate_max(label?: string | null, color?: string): Chart;
  annMax(label?: string | null, color?: string): Chart;
  ann_max(label?: string | null, color?: string): Chart;
  markMax(label?: string | null, color?: string): Chart;
  mark_max(label?: string | null, color?: string): Chart;
  annotateMin(label?: string | null, color?: string): Chart;
  annotate_min(label?: string | null, color?: string): Chart;
  annMin(label?: string | null, color?: string): Chart;
  ann_min(label?: string | null, color?: string): Chart;
  markMin(label?: string | null, color?: string): Chart;
  mark_min(label?: string | null, color?: string): Chart;
  applyColorBindings(): Chart;
  apply_color_bindings(): Chart;
  applyBindings(): Chart;
  apply_bindings(): Chart;
  colorFromBindings(): Chart;
  color_from_bindings(): Chart;
  axisLabelAngle(x_angle?: number | null, y_angle?: number | null): Chart;
  axis_label_angle(x_angle?: number | null, y_angle?: number | null): Chart;
  labelAngle(x_angle?: number | null, y_angle?: number | null): Chart;
  label_angle(x_angle?: number | null, y_angle?: number | null): Chart;
  tickAngle(x_angle?: number | null, y_angle?: number | null): Chart;
  tick_angle(x_angle?: number | null, y_angle?: number | null): Chart;
  barGap(ratio?: number): Chart;
  bar_gap(ratio?: number): Chart;
  gap(ratio?: number): Chart;
  barScale(factors: number[]): Chart;
  bar_scale(factors: number[]): Chart;
  barHeights(factors: number[]): Chart;
  bar_heights(factors: number[]): Chart;
  scaleBars(factors: number[]): Chart;
  scale_bars(factors: number[]): Chart;
  visualScale(factors: number[]): Chart;
  visual_scale(factors: number[]): Chart;
  borderRadius(px: number): Chart;
  border_radius(px: number): Chart;
  corners(px: number): Chart;
  radius(px: number): Chart;
  boxAnnotate(color?: string): Chart;
  box_annotate(color?: string): Chart;
  boxplot(color?: string): Chart;
  cadrage(cols: string[], rows?: string[] | null, color?: string | null): Chart;
  clusterFrame(cols: string[], rows?: string[] | null, color?: string | null): Chart;
  cluster_frame(cols: string[], rows?: string[] | null, color?: string | null): Chart;
  frameCols(cols: string[], rows?: string[] | null, color?: string | null): Chart;
  frame_cols(cols: string[], rows?: string[] | null, color?: string | null): Chart;
  highlightCols(cols: string[], rows?: string[] | null, color?: string | null): Chart;
  highlight_cols(cols: string[], rows?: string[] | null, color?: string | null): Chart;
  callout(index: number, text: string, color?: string): Chart;
  annotate(index: number, text: string, color?: string): Chart;
  flagPoint(index: number, text: string, color?: string): Chart;
  flag_point(index: number, text: string, color?: string): Chart;
  pointOut(index: number, text: string, color?: string): Chart;
  point_out(index: number, text: string, color?: string): Chart;
  speechBubble(index: number, text: string, color?: string): Chart;
  speech_bubble(index: number, text: string, color?: string): Chart;
  caption(text: string): Chart;
  footnote(text: string): Chart;
  changePoints(threshold_std?: number, color?: string): Chart;
  change_points(threshold_std?: number, color?: string): Chart;
  regimeChange(threshold_std?: number, color?: string): Chart;
  regime_change(threshold_std?: number, color?: string): Chart;
  spikeDetector(threshold_std?: number, color?: string): Chart;
  spike_detector(threshold_std?: number, color?: string): Chart;
  cluster(eps: number, min_samples?: number): Chart;
  dbscan(eps: number, min_samples?: number): Chart;
  colorDensity(): Chart;
  color_density(): Chart;
  densityColor(): Chart;
  density_color(): Chart;
  gradientByValue(): Chart;
  gradient_by_value(): Chart;
  colorHex(color: string): Chart;
  color_hex(color: string): Chart;
  colorbar(position?: string): Chart;
  colorLegend(position?: string): Chart;
  color_legend(position?: string): Chart;
  colorScale(position?: string): Chart;
  color_scale(position?: string): Chart;
  heatLegend(position?: string): Chart;
  heat_legend(position?: string): Chart;
  compareTicker(): Chart;
  compare_ticker(): Chart;
  cmpTicker(): Chart;
  cmp_ticker(): Chart;
  compose(other: Chart | string, blend?: string | null): Chart;
  blend(other: Chart | string, blend?: string | null): Chart;
  layerOn(other: Chart | string, blend?: string | null): Chart;
  layer_on(other: Chart | string, blend?: string | null): Chart;
  overlay(other: Chart | string, blend?: string | null): Chart;
  cornerRadiusBars(radius: string): Chart;
  corner_radius_bars(radius: string): Chart;
  barRadius(radius: string): Chart;
  bar_radius(radius: string): Chart;
  correlationBadge(color?: string): Chart;
  correlation_badge(color?: string): Chart;
  corr(color?: string): Chart;
  crosshair(): Chart;
  xhair(): Chart;
  cspSafe(): Chart;
  csp_safe(): Chart;
  safeCsp(): Chart;
  safe_csp(): Chart;
  cumulativeLine(color?: string): Chart;
  cumulative_line(color?: string): Chart;
  cumline(color?: string): Chart;
  cutBars(step?: number | null, gap?: number, color?: string | null): Chart;
  cut_bars(step?: number | null, gap?: number, color?: string | null): Chart;
  barsCut(step?: number | null, gap?: number, color?: string | null): Chart;
  bars_cut(step?: number | null, gap?: number, color?: string | null): Chart;
  tufteBars(step?: number | null, gap?: number, color?: string | null): Chart;
  tufte_bars(step?: number | null, gap?: number, color?: string | null): Chart;
  unitBars(step?: number | null, gap?: number, color?: string | null): Chart;
  unit_bars(step?: number | null, gap?: number, color?: string | null): Chart;
  deltaLabels(pos_color?: string, neg_color?: string): Chart;
  delta_labels(pos_color?: string, neg_color?: string): Chart;
  deltas(pos_color?: string, neg_color?: string): Chart;
  pctChange(pos_color?: string, neg_color?: string): Chart;
  pct_change(pos_color?: string, neg_color?: string): Chart;
  desaturate(indices?: number[] | null, factor?: number): Chart;
  desat(indices?: number[] | null, factor?: number): Chart;
  grayscaleElements(indices?: number[] | null, factor?: number): Chart;
  grayscale_elements(indices?: number[] | null, factor?: number): Chart;
  despine(): Chart;
  noSpines(): Chart;
  no_spines(): Chart;
  dev(): Chart;
  devmode(): Chart;
  inspector(): Chart;
  layoutInspector(): Chart;
  layout_inspector(): Chart;
  diffFromMean(pos_color?: string, neg_color?: string): Chart;
  diff_from_mean(pos_color?: string, neg_color?: string): Chart;
  meanDiff(pos_color?: string, neg_color?: string): Chart;
  mean_diff(pos_color?: string, neg_color?: string): Chart;
  dimAbove(threshold: number, opacity?: number | null): Chart;
  dim_above(threshold: number, opacity?: number | null): Chart;
  aboveThreshold(threshold: number, opacity?: number | null): Chart;
  above_threshold(threshold: number, opacity?: number | null): Chart;
  dimHigh(threshold: number, opacity?: number | null): Chart;
  dim_high(threshold: number, opacity?: number | null): Chart;
  dimOver(threshold: number, opacity?: number | null): Chart;
  dim_over(threshold: number, opacity?: number | null): Chart;
  fadeAbove(threshold: number, opacity?: number | null): Chart;
  fade_above(threshold: number, opacity?: number | null): Chart;
  fadeOver(threshold: number, opacity?: number | null): Chart;
  fade_over(threshold: number, opacity?: number | null): Chart;
  focusBelow(threshold: number, opacity?: number | null): Chart;
  focus_below(threshold: number, opacity?: number | null): Chart;
  highlightBelow(threshold: number, opacity?: number | null): Chart;
  highlight_below(threshold: number, opacity?: number | null): Chart;
  dimBelow(threshold: number, opacity?: number | null): Chart;
  dim_below(threshold: number, opacity?: number | null): Chart;
  belowThreshold(threshold: number, opacity?: number | null): Chart;
  below_threshold(threshold: number, opacity?: number | null): Chart;
  dimLow(threshold: number, opacity?: number | null): Chart;
  dim_low(threshold: number, opacity?: number | null): Chart;
  dimUnder(threshold: number, opacity?: number | null): Chart;
  dim_under(threshold: number, opacity?: number | null): Chart;
  fadeBelow(threshold: number, opacity?: number | null): Chart;
  fade_below(threshold: number, opacity?: number | null): Chart;
  fadeUnder(threshold: number, opacity?: number | null): Chart;
  fade_under(threshold: number, opacity?: number | null): Chart;
  focusAbove(threshold: number, opacity?: number | null): Chart;
  focus_above(threshold: number, opacity?: number | null): Chart;
  highlightAbove(threshold: number, opacity?: number | null): Chart;
  highlight_above(threshold: number, opacity?: number | null): Chart;
  dimOthers(keep: number[], opacity?: number | null): Chart;
  dim_others(keep: number[], opacity?: number | null): Chart;
  dimRest(keep: number[], opacity?: number | null): Chart;
  dim_rest(keep: number[], opacity?: number | null): Chart;
  downscale(keep: number[], opacity?: number | null): Chart;
  fadeOthers(keep: number[], opacity?: number | null): Chart;
  fade_others(keep: number[], opacity?: number | null): Chart;
  focus(keep: number[], opacity?: number | null): Chart;
  highlightTop(keep: number[], opacity?: number | null): Chart;
  highlight_top(keep: number[], opacity?: number | null): Chart;
  isolate(keep: number[], opacity?: number | null): Chart;
  keepOnly(keep: number[], opacity?: number | null): Chart;
  keep_only(keep: number[], opacity?: number | null): Chart;
  showOnly(keep: number[], opacity?: number | null): Chart;
  show_only(keep: number[], opacity?: number | null): Chart;
  downsample(n?: number, method?: string): Chart;
  decimate(n?: number, method?: string): Chart;
  lod(n?: number, method?: string): Chart;
  drawTool(color?: string): Chart;
  draw_tool(color?: string): Chart;
  annotateTool(color?: string): Chart;
  annotate_tool(color?: string): Chart;
  paintbrush(color?: string): Chart;
  pen(color?: string): Chart;
  sketch(color?: string): Chart;
  whiteboard(color?: string): Chart;
  errorBars(margin: number, color?: string): Chart;
  error_bars(margin: number, color?: string): Chart;
  errorbar(margin: number, color?: string): Chart;
  eventMarkers(indices: number[], labels: string[], color?: string): Chart;
  event_markers(indices: number[], labels: string[], color?: string): Chart;
  annotateEvents(indices: number[], labels: string[], color?: string): Chart;
  annotate_events(indices: number[], labels: string[], color?: string): Chart;
  eventLines(indices: number[], labels: string[], color?: string): Chart;
  event_lines(indices: number[], labels: string[], color?: string): Chart;
  markEvents(indices: number[], labels: string[], color?: string): Chart;
  mark_events(indices: number[], labels: string[], color?: string): Chart;
  milestones(indices: number[], labels: string[], color?: string): Chart;
  exportButton(): Chart;
  export_button(): Chart;
  downloadButton(): Chart;
  download_button(): Chart;
  exportBtn(): Chart;
  export_btn(): Chart;
  withExportButton(): Chart;
  with_export_button(): Chart;
  fillBetween(color?: string, opacity?: number): Chart;
  fill_between(color?: string, opacity?: number): Chart;
  areaFill(color?: string, opacity?: number): Chart;
  area_fill(color?: string, opacity?: number): Chart;
  fillArea(color?: string, opacity?: number): Chart;
  fill_area(color?: string, opacity?: number): Chart;
  flip(): Chart;
  swapAxes(): Chart;
  swap_axes(): Chart;
  transpose(): Chart;
  flourish(density?: number, seed?: number, color?: string | null): Chart;
  dots(density?: number, seed?: number, color?: string | null): Chart;
  grain(density?: number, seed?: number, color?: string | null): Chart;
  particles(density?: number, seed?: number, color?: string | null): Chart;
  texture(density?: number, seed?: number, color?: string | null): Chart;
  focusMode(): Chart;
  focus_mode(): Chart;
  hoverDimSlices(): Chart;
  hover_dim_slices(): Chart;
  layerFocus(): Chart;
  layer_focus(): Chart;
  plotlyFocus(): Chart;
  plotly_focus(): Chart;
  sliceFocus(): Chart;
  slice_focus(): Chart;
  sunburstFocus(): Chart;
  sunburst_focus(): Chart;
  font(name: string): Chart;
  fontFamily(name: string): Chart;
  font_family(name: string): Chart;
  setFont(name: string): Chart;
  set_font(name: string): Chart;
  forecastLine(periods?: number, color?: string): Chart;
  forecast_line(periods?: number, color?: string): Chart;
  extrapolate(periods?: number, color?: string): Chart;
  forecast(periods?: number, color?: string): Chart;
  frames(frames: number[][], speed_ms?: number, labels?: string[] | null): Chart;
  animateFrames(frames: number[][], speed_ms?: number, labels?: string[] | null): Chart;
  animate_frames(frames: number[][], speed_ms?: number, labels?: string[] | null): Chart;
  frameAnimation(frames: number[][], speed_ms?: number, labels?: string[] | null): Chart;
  frame_animation(frames: number[][], speed_ms?: number, labels?: string[] | null): Chart;
  play(frames: number[][], speed_ms?: number, labels?: string[] | null): Chart;
  sliderAnimation(frames: number[][], speed_ms?: number, labels?: string[] | null): Chart;
  slider_animation(frames: number[][], speed_ms?: number, labels?: string[] | null): Chart;
  glow(color?: string | null): Chart;
  neon(color?: string | null): Chart;
  gradient(colorscale?: string | null): Chart;
  colorize(colorscale?: string | null): Chart;
  recolorByValue(colorscale?: string | null): Chart;
  recolor_by_value(colorscale?: string | null): Chart;
  valueGradient(colorscale?: string | null): Chart;
  value_gradient(colorscale?: string | null): Chart;
  gridAt(value: number, color?: string, label?: string | null): Chart;
  grid_at(value: number, color?: string, label?: string | null): Chart;
  baseline(value: number, color?: string, label?: string | null): Chart;
  refLine(value: number, color?: string, label?: string | null): Chart;
  ref_line(value: number, color?: string, label?: string | null): Chart;
  thresholdLine(value: number, color?: string, label?: string | null): Chart;
  threshold_line(value: number, color?: string, label?: string | null): Chart;
  valueLine(value: number, color?: string, label?: string | null): Chart;
  value_line(value: number, color?: string, label?: string | null): Chart;
  gridX(): Chart;
  grid_x(): Chart;
  gridHorizontal(): Chart;
  grid_horizontal(): Chart;
  xGrid(): Chart;
  x_grid(): Chart;
  gridY(): Chart;
  grid_y(): Chart;
  gridVertical(): Chart;
  grid_vertical(): Chart;
  yGrid(): Chart;
  y_grid(): Chart;
  gridlines(on?: boolean): Chart;
  group(name: string, position?: string): Chart;
  tabGroup(name: string, position?: string): Chart;
  tab_group(name: string, position?: string): Chart;
  groupHoverOpacity(dim?: number): Chart;
  group_hover_opacity(dim?: number): Chart;
  groupHover(dim?: number): Chart;
  group_hover(dim?: number): Chart;
  hoverDim(dim?: number): Chart;
  hover_dim(dim?: number): Chart;
  growthBadge(color?: string): Chart;
  growth_badge(color?: string): Chart;
  growth(color?: string): Chart;
  heatify(position?: string): Chart;
  heatGauge(position?: string): Chart;
  heat_gauge(position?: string): Chart;
  valueHeatmap(position?: string): Chart;
  value_heatmap(position?: string): Chart;
  heightPx(px: number): Chart;
  height_px(px: number): Chart;
  height(px: number): Chart;
  hideGrid(): Chart;
  hide_grid(): Chart;
  noGrid(): Chart;
  no_grid(): Chart;
  highlight(index: number, color?: string | null): Chart;
  mark(index: number, color?: string | null): Chart;
  spotlight(index: number, color?: string | null): Chart;
  highlightGroup(labels: string[], dim?: number): Chart;
  highlight_group(labels: string[], dim?: number): Chart;
  focusGroup(labels: string[], dim?: number): Chart;
  focus_group(labels: string[], dim?: number): Chart;
  highlightLabels(labels: string[], dim?: number): Chart;
  highlight_labels(labels: string[], dim?: number): Chart;
  highlightRange(low: number, high: number, color?: string, opacity?: number): Chart;
  highlight_range(low: number, high: number, color?: string, opacity?: number): Chart;
  hlRange(low: number, high: number, color?: string, opacity?: number): Chart;
  hl_range(low: number, high: number, color?: string, opacity?: number): Chart;
  idxBand(low: number, high: number, color?: string, opacity?: number): Chart;
  idx_band(low: number, high: number, color?: string, opacity?: number): Chart;
  hline(value: number, color?: string, label?: string | null): Chart;
  hrule(value: number, color?: string, label?: string | null): Chart;
  targetLine(value: number, color?: string, label?: string | null): Chart;
  target_line(value: number, color?: string, label?: string | null): Chart;
  horizontal(): Chart;
  flipH(): Chart;
  flip_h(): Chart;
  hbar(): Chart;
  hover(on?: boolean): Chart;
  hoverFamily(): Chart;
  hover_family(): Chart;
  familyHover(): Chart;
  family_hover(): Chart;
  highlightFamily(): Chart;
  highlight_family(): Chart;
  highlightLineage(): Chart;
  highlight_lineage(): Chart;
  hoverGroup(): Chart;
  hover_group(): Chart;
  hoverLineage(): Chart;
  hover_lineage(): Chart;
  hoverSlots(slots_json: string): Chart;
  hover_slots(slots_json: string): Chart;
  hoverData(slots_json: string): Chart;
  hover_data(slots_json: string): Chart;
  hoverJson(slots_json: string): Chart;
  hover_json(slots_json: string): Chart;
  setHover(slots_json: string): Chart;
  set_hover(slots_json: string): Chart;
  tooltipSlots(slots_json: string): Chart;
  tooltip_slots(slots_json: string): Chart;
  withHover(slots_json: string): Chart;
  with_hover(slots_json: string): Chart;
  hstack(other: Chart | string, gap?: number): Chart;
  columns(other: Chart | string, gap?: number): Chart;
  sideBySide(other: Chart | string, gap?: number): Chart;
  side_by_side(other: Chart | string, gap?: number): Chart;
  twoCol(other: Chart | string, gap?: number): Chart;
  two_col(other: Chart | string, gap?: number): Chart;
  imageBg(url: string, opacity?: number): Chart;
  image_bg(url: string, opacity?: number): Chart;
  backgroundImage(url: string, opacity?: number): Chart;
  background_image(url: string, opacity?: number): Chart;
  bgImage(url: string, opacity?: number): Chart;
  bg_image(url: string, opacity?: number): Chart;
  injectCss(css: string): Chart;
  inject_css(css: string): Chart;
  css(css: string): Chart;
  customCss(css: string): Chart;
  custom_css(css: string): Chart;
  injectJs(js: string): Chart;
  inject_js(js: string): Chart;
  customJs(js: string): Chart;
  custom_js(js: string): Chart;
  js(js: string): Chart;
  iqrBand(color?: string, opacity?: number): Chart;
  iqr_band(color?: string, opacity?: number): Chart;
  iqr(color?: string, opacity?: number): Chart;
  labelPosition(position?: string): Chart;
  label_position(position?: string): Chart;
  labelsAt(position?: string): Chart;
  labels_at(position?: string): Chart;
  lasso(): Chart;
  boxSelect(): Chart;
  box_select(): Chart;
  rectSelect(): Chart;
  rect_select(): Chart;
  rubberBand(): Chart;
  rubber_band(): Chart;
  legend(position?: string): Chart;
  showLeg(position?: string): Chart;
  show_leg(position?: string): Chart;
  legendOffset(dx?: number, dy?: number): Chart;
  legend_offset(dx?: number, dy?: number): Chart;
  moveLegend(dx?: number, dy?: number): Chart;
  move_legend(dx?: number, dy?: number): Chart;
  shiftLegend(dx?: number, dy?: number): Chart;
  shift_legend(dx?: number, dy?: number): Chart;
  legendPosition(position?: string): Chart;
  legend_position(position?: string): Chart;
  legPos(position?: string): Chart;
  leg_pos(position?: string): Chart;
  logScale(): Chart;
  log_scale(): Chart;
  logy(): Chart;
  maskCircle(cx?: number | null, cy?: number | null, r?: number | null): Chart;
  mask_circle(cx?: number | null, cy?: number | null, r?: number | null): Chart;
  circleMask(cx?: number | null, cy?: number | null, r?: number | null): Chart;
  circle_mask(cx?: number | null, cy?: number | null, r?: number | null): Chart;
  clipCircle(cx?: number | null, cy?: number | null, r?: number | null): Chart;
  clip_circle(cx?: number | null, cy?: number | null, r?: number | null): Chart;
  roundMask(cx?: number | null, cy?: number | null, r?: number | null): Chart;
  round_mask(cx?: number | null, cy?: number | null, r?: number | null): Chart;
  maskPoly(sides?: number, rotation?: number): Chart;
  mask_poly(sides?: number, rotation?: number): Chart;
  hexMask(sides?: number, rotation?: number): Chart;
  hex_mask(sides?: number, rotation?: number): Chart;
  polygonMask(sides?: number, rotation?: number): Chart;
  polygon_mask(sides?: number, rotation?: number): Chart;
  shapeMask(sides?: number, rotation?: number): Chart;
  shape_mask(sides?: number, rotation?: number): Chart;
  mean(color?: string | null): Chart;
  avgLine(color?: string | null): Chart;
  avg_line(color?: string | null): Chart;
  meanLine(color?: string | null): Chart;
  mean_line(color?: string | null): Chart;
  median(color?: string | null): Chart;
  medLine(color?: string | null): Chart;
  med_line(color?: string | null): Chart;
  medianLine(color?: string | null): Chart;
  median_line(color?: string | null): Chart;
  morphBg(from_color?: string, to_color?: string, duration?: number): Chart;
  morph_bg(from_color?: string, to_color?: string, duration?: number): Chart;
  animatedBg(from_color?: string, to_color?: string, duration?: number): Chart;
  animated_bg(from_color?: string, to_color?: string, duration?: number): Chart;
  gradientBg(from_color?: string, to_color?: string, duration?: number): Chart;
  gradient_bg(from_color?: string, to_color?: string, duration?: number): Chart;
  morphGradient(from_color?: string, to_color?: string, duration?: number): Chart;
  morph_gradient(from_color?: string, to_color?: string, duration?: number): Chart;
  movingAverage(window?: number, color?: string): Chart;
  moving_average(window?: number, color?: string): Chart;
  rollingMean(window?: number, color?: string): Chart;
  rolling_mean(window?: number, color?: string): Chart;
  neonBloom(color?: string | null): Chart;
  neon_bloom(color?: string | null): Chart;
  bloom(color?: string | null): Chart;
  neonGlow(color?: string | null): Chart;
  neon_glow(color?: string | null): Chart;
  plasma(color?: string | null): Chart;
  niceXAxis(step?: number | null): Chart;
  nice_x_axis(step?: number | null): Chart;
  formatXAxis(step?: number | null): Chart;
  format_x_axis(step?: number | null): Chart;
  roundXTicks(step?: number | null): Chart;
  round_x_ticks(step?: number | null): Chart;
  xTicksNice(step?: number | null): Chart;
  x_ticks_nice(step?: number | null): Chart;
  noAxes(): Chart;
  no_axes(): Chart;
  dropAxes(): Chart;
  drop_axes(): Chart;
  hideAxes(): Chart;
  hide_axes(): Chart;
  hideAxis(): Chart;
  hide_axis(): Chart;
  noAxis(): Chart;
  no_axis(): Chart;
  removeAxes(): Chart;
  remove_axes(): Chart;
  noBackground(): Chart;
  no_background(): Chart;
  noBg(): Chart;
  no_bg(): Chart;
  transparentBg(): Chart;
  transparent_bg(): Chart;
  noHover(): Chart;
  no_hover(): Chart;
  noTooltip(): Chart;
  no_tooltip(): Chart;
  noLegend(): Chart;
  no_legend(): Chart;
  hideLegend(): Chart;
  hide_legend(): Chart;
  noRingGap(): Chart;
  no_ring_gap(): Chart;
  disableRingGap(): Chart;
  disable_ring_gap(): Chart;
  hideRingGap(): Chart;
  hide_ring_gap(): Chart;
  noRingGapControl(): Chart;
  no_ring_gap_control(): Chart;
  noSelect(): Chart;
  no_select(): Chart;
  disableSelect(): Chart;
  disable_select(): Chart;
  noTextSelect(): Chart;
  no_text_select(): Chart;
  preventSelect(): Chart;
  prevent_select(): Chart;
  unselectable(): Chart;
  noTitle(): Chart;
  no_title(): Chart;
  hideTitle(): Chart;
  hide_title(): Chart;
  noValue(): Chart;
  no_value(): Chart;
  hideValue(): Chart;
  hide_value(): Chart;
  hideValues(): Chart;
  hide_values(): Chart;
  noDataLabels(): Chart;
  no_data_labels(): Chart;
  noValues(): Chart;
  no_values(): Chart;
  noXAxis(): Chart;
  no_x_axis(): Chart;
  dropX(): Chart;
  drop_x(): Chart;
  hideX(): Chart;
  hide_x(): Chart;
  hideXAxis(): Chart;
  hide_x_axis(): Chart;
  noX(): Chart;
  no_x(): Chart;
  removeX(): Chart;
  remove_x(): Chart;
  noYAxis(): Chart;
  no_y_axis(): Chart;
  dropY(): Chart;
  drop_y(): Chart;
  hideY(): Chart;
  hide_y(): Chart;
  hideYAxis(): Chart;
  hide_y_axis(): Chart;
  noY(): Chart;
  no_y(): Chart;
  removeY(): Chart;
  remove_y(): Chart;
  orient3d(mode?: string): Chart;
  orientation3d(mode?: string): Chart;
  rotate3d(mode?: string): Chart;
  tilt3d(mode?: string): Chart;
  outliers(threshold_std?: number, color?: string): Chart;
  anomalies(threshold_std?: number, color?: string): Chart;
  flagOutliers(threshold_std?: number, color?: string): Chart;
  flag_outliers(threshold_std?: number, color?: string): Chart;
  scatterOutliers(threshold_std?: number, color?: string): Chart;
  scatter_outliers(threshold_std?: number, color?: string): Chart;
  outline(color?: string | null, width?: number): Chart;
  border(color?: string | null, width?: number): Chart;
  stroke(color?: string | null, width?: number): Chart;
  palette(colors: number[]): Chart;
  paretoMarker(threshold_pct?: number, color?: string): Chart;
  pareto_marker(threshold_pct?: number, color?: string): Chart;
  eightyTwenty(threshold_pct?: number, color?: string): Chart;
  eighty_twenty(threshold_pct?: number, color?: string): Chart;
  pareto(threshold_pct?: number, color?: string): Chart;
  patternOverlay(pattern?: string, opacity?: number): Chart;
  pattern_overlay(pattern?: string, opacity?: number): Chart;
  fillPattern(pattern?: string, opacity?: number): Chart;
  fill_pattern(pattern?: string, opacity?: number): Chart;
  hatch(pattern?: string, opacity?: number): Chart;
  hatching(pattern?: string, opacity?: number): Chart;
  patternFill(pattern?: string, opacity?: number): Chart;
  pattern_fill(pattern?: string, opacity?: number): Chart;
  shapeTexture(pattern?: string, opacity?: number): Chart;
  shape_texture(pattern?: string, opacity?: number): Chart;
  pctOfTotal(decimals?: number, color?: string): Chart;
  pct_of_total(decimals?: number, color?: string): Chart;
  pct(decimals?: number, color?: string): Chart;
  percentileBand(low_pct: number, high_pct: number, color?: string, opacity?: number): Chart;
  percentile_band(low_pct: number, high_pct: number, color?: string, opacity?: number): Chart;
  pctBand(low_pct: number, high_pct: number, color?: string, opacity?: number): Chart;
  pct_band(low_pct: number, high_pct: number, color?: string, opacity?: number): Chart;
  pick(): Chart;
  elementCompare(): Chart;
  element_compare(): Chart;
  selectCompare(): Chart;
  select_compare(): Chart;
  pngButton(): Chart;
  png_button(): Chart;
  downloadPng(): Chart;
  download_png(): Chart;
  exportPngButton(): Chart;
  export_png_button(): Chart;
  pngDownload(): Chart;
  png_download(): Chart;
  pulse(duration?: number, index?: number[] | null, above?: number | null, color?: string | null): Chart;
  beacon(duration?: number, index?: number[] | null, above?: number | null, color?: string | null): Chart;
  blink(duration?: number, index?: number[] | null, above?: number | null, color?: string | null): Chart;
  rangeButtons(): Chart;
  range_buttons(): Chart;
  dateButtons(): Chart;
  date_buttons(): Chart;
  quickRange(): Chart;
  quick_range(): Chart;
  rangeSelector(): Chart;
  range_selector(): Chart;
  timeRangeButtons(): Chart;
  time_range_buttons(): Chart;
  rangeSlider(): Chart;
  range_slider(): Chart;
  dateRange(): Chart;
  date_range(): Chart;
  filterRange(): Chart;
  filter_range(): Chart;
  slider(): Chart;
  timeSlider(): Chart;
  time_slider(): Chart;
  rankBadges(top_n?: number, color?: string): Chart;
  rank_badges(top_n?: number, color?: string): Chart;
  ranks(top_n?: number, color?: string): Chart;
  rankLabels(ascending?: boolean): Chart;
  rank_labels(ascending?: boolean): Chart;
  fullRanks(ascending?: boolean): Chart;
  full_ranks(ascending?: boolean): Chart;
  rankAll(ascending?: boolean): Chart;
  rank_all(ascending?: boolean): Chart;
  referenceBand(low: number, high: number, color?: string, opacity?: number): Chart;
  reference_band(low: number, high: number, color?: string, opacity?: number): Chart;
  refBand(low: number, high: number, color?: string, opacity?: number): Chart;
  ref_band(low: number, high: number, color?: string, opacity?: number): Chart;
  targetZone(low: number, high: number, color?: string, opacity?: number): Chart;
  target_zone(low: number, high: number, color?: string, opacity?: number): Chart;
  responsive(): Chart;
  autoSize(): Chart;
  auto_size(): Chart;
  fluid(): Chart;
  rollingMedian(window?: number, color?: string): Chart;
  rolling_median(window?: number, color?: string): Chart;
  medianTrend(window?: number, color?: string): Chart;
  median_trend(window?: number, color?: string): Chart;
  robustAverage(window?: number, color?: string): Chart;
  robust_average(window?: number, color?: string): Chart;
  rollingStdBand(window?: number, color?: string, opacity?: number): Chart;
  rolling_std_band(window?: number, color?: string, opacity?: number): Chart;
  bollingerBand(window?: number, color?: string, opacity?: number): Chart;
  bollinger_band(window?: number, color?: string, opacity?: number): Chart;
  volatilityBand(window?: number, color?: string, opacity?: number): Chart;
  volatility_band(window?: number, color?: string, opacity?: number): Chart;
  rotate(deg?: number): Chart;
  spin(deg?: number): Chart;
  rotateLabels(angle: number): Chart;
  rotate_labels(angle: number): Chart;
  tiltLabels(angle: number): Chart;
  tilt_labels(angle: number): Chart;
  scale(factor: number): Chart;
  resize(factor: number): Chart;
  scatterRegression(color?: string, width?: number): Chart;
  scatter_regression(color?: string, width?: number): Chart;
  lmplot(color?: string, width?: number): Chart;
  regressionLine(color?: string, width?: number): Chart;
  regression_line(color?: string, width?: number): Chart;
  secondaryY(values: number[], color?: string | null, label?: string | null): Chart;
  secondary_y(values: number[], color?: string | null, label?: string | null): Chart;
  dualAxis(values: number[], color?: string | null, label?: string | null): Chart;
  dual_axis(values: number[], color?: string | null, label?: string | null): Chart;
  rightAxis(values: number[], color?: string | null, label?: string | null): Chart;
  right_axis(values: number[], color?: string | null, label?: string | null): Chart;
  secondAxis(values: number[], color?: string | null, label?: string | null): Chart;
  second_axis(values: number[], color?: string | null, label?: string | null): Chart;
  twinAxis(values: number[], color?: string | null, label?: string | null): Chart;
  twin_axis(values: number[], color?: string | null, label?: string | null): Chart;
  y2(values: number[], color?: string | null, label?: string | null): Chart;
  segmentBars(): Chart;
  segment_bars(): Chart;
  setBg(color?: string | null): Chart;
  set_bg(color?: string | null): Chart;
  background(color?: string | null): Chart;
  bg(color?: string | null): Chart;
  setFontSize(px: number): Chart;
  set_font_size(px: number): Chart;
  fontSize(px: number): Chart;
  font_size(px: number): Chart;
  setFrame(color?: string | null): Chart;
  set_frame(color?: string | null): Chart;
  frame(color?: string | null): Chart;
  setMargin(px: number): Chart;
  set_margin(px: number): Chart;
  margin(px: number): Chart;
  setOpacity(value: number): Chart;
  set_opacity(value: number): Chart;
  alpha(value: number): Chart;
  opacity(value: number): Chart;
  setPadding(px: number): Chart;
  set_padding(px: number): Chart;
  padding(px: number): Chart;
  shadow(blur?: number, color?: string | null): Chart;
  dropShadow(blur?: number, color?: string | null): Chart;
  drop_shadow(blur?: number, color?: string | null): Chart;
  showGrid(): Chart;
  show_grid(): Chart;
  grid(): Chart;
  showLabels(position?: string, labels?: string[] | null, colors?: string[] | null): Chart;
  show_labels(position?: string, labels?: string[] | null, colors?: string[] | null): Chart;
  labels(position?: string, labels?: string[] | null, colors?: string[] | null): Chart;
  legendLabels(position?: string, labels?: string[] | null, colors?: string[] | null): Chart;
  legend_labels(position?: string, labels?: string[] | null, colors?: string[] | null): Chart;
  showLegend(): Chart;
  show_legend(): Chart;
  leg(): Chart;
  showTitle(): Chart;
  show_title(): Chart;
  titleOn(): Chart;
  title_on(): Chart;
  sigmaBands(n?: number, color?: string, opacity?: number): Chart;
  sigma_bands(n?: number, color?: string, opacity?: number): Chart;
  controlBand(n?: number, color?: string, opacity?: number): Chart;
  control_band(n?: number, color?: string, opacity?: number): Chart;
  processBand(n?: number, color?: string, opacity?: number): Chart;
  process_band(n?: number, color?: string, opacity?: number): Chart;
  stdEnvelope(n?: number, color?: string, opacity?: number): Chart;
  std_envelope(n?: number, color?: string, opacity?: number): Chart;
  size(width?: number | null, height?: number | null): Chart;
  sortBy(order?: string): Chart;
  sort_by(order?: string): Chart;
  orderBy(order?: string): Chart;
  order_by(order?: string): Chart;
  sort(order?: string): Chart;
  sortOrder(order?: string): Chart;
  sort_order(order?: string): Chart;
  sparseGrid(): Chart;
  sparse_grid(): Chart;
  dashedGrid(): Chart;
  dashed_grid(): Chart;
  dottedGrid(): Chart;
  dotted_grid(): Chart;
  stamp(text: string, x?: number, y?: number, size?: number, color?: string, opacity?: number): Chart;
  bigText(text: string, x?: number, y?: number, size?: number, color?: string, opacity?: number): Chart;
  big_text(text: string, x?: number, y?: number, size?: number, color?: string, opacity?: number): Chart;
  labelStamp(text: string, x?: number, y?: number, size?: number, color?: string, opacity?: number): Chart;
  label_stamp(text: string, x?: number, y?: number, size?: number, color?: string, opacity?: number): Chart;
  watermarkText(text: string, x?: number, y?: number, size?: number, color?: string, opacity?: number): Chart;
  watermark_text(text: string, x?: number, y?: number, size?: number, color?: string, opacity?: number): Chart;
  statsBadge(color?: string): Chart;
  stats_badge(color?: string): Chart;
  describeBadge(color?: string): Chart;
  describe_badge(color?: string): Chart;
  kpiStats(color?: string): Chart;
  kpi_stats(color?: string): Chart;
  statsPanel(color?: string): Chart;
  stats_panel(color?: string): Chart;
  summaryBadge(color?: string): Chart;
  summary_badge(color?: string): Chart;
  subtitle(text: string): Chart;
  sub(text: string): Chart;
  textAngle(degrees: number): Chart;
  text_angle(degrees: number): Chart;
  rotateText(degrees: number): Chart;
  rotate_text(degrees: number): Chart;
  textAuto(format?: string | null, position?: string | null, angle?: number | null, font_size?: number | null, color?: string | null): Chart;
  text_auto(format?: string | null, position?: string | null, angle?: number | null, font_size?: number | null, color?: string | null): Chart;
  autoText(format?: string | null, position?: string | null, angle?: number | null, font_size?: number | null, color?: string | null): Chart;
  auto_text(format?: string | null, position?: string | null, angle?: number | null, font_size?: number | null, color?: string | null): Chart;
  dataLabels(format?: string | null, position?: string | null, angle?: number | null, font_size?: number | null, color?: string | null): Chart;
  data_labels(format?: string | null, position?: string | null, angle?: number | null, font_size?: number | null, color?: string | null): Chart;
  textFont(family?: string | null, size?: number | null, color?: string | null): Chart;
  text_font(family?: string | null, size?: number | null, color?: string | null): Chart;
  fontText(family?: string | null, size?: number | null, color?: string | null): Chart;
  font_text(family?: string | null, size?: number | null, color?: string | null): Chart;
  textPosition(position: string): Chart;
  text_position(position: string): Chart;
  textPos(position: string): Chart;
  text_pos(position: string): Chart;
  thresholdCrossings(threshold: number, up_color?: string, down_color?: string): Chart;
  threshold_crossings(threshold: number, up_color?: string, down_color?: string): Chart;
  crossPoints(threshold: number, up_color?: string, down_color?: string): Chart;
  cross_points(threshold: number, up_color?: string, down_color?: string): Chart;
  crossingMarkers(threshold: number, up_color?: string, down_color?: string): Chart;
  crossing_markers(threshold: number, up_color?: string, down_color?: string): Chart;
  thresholdMarkers(threshold: number, up_color?: string, down_color?: string): Chart;
  threshold_markers(threshold: number, up_color?: string, down_color?: string): Chart;
  title(text: string): Chart;
  titleColor(color?: string): Chart;
  title_color(color?: string): Chart;
  tc(color?: string): Chart;
  ttlColor(color?: string): Chart;
  ttl_color(color?: string): Chart;
  titleOffset(dx?: number, dy?: number): Chart;
  title_offset(dx?: number, dy?: number): Chart;
  moveTitle(dx?: number, dy?: number): Chart;
  move_title(dx?: number, dy?: number): Chart;
  shiftTitle(dx?: number, dy?: number): Chart;
  shift_title(dx?: number, dy?: number): Chart;
  titleSize(px: number): Chart;
  title_size(px: number): Chart;
  ttlSize(px: number): Chart;
  ttl_size(px: number): Chart;
  trace(x1?: number, y1?: number, x2?: number, y2?: number, color?: string | null, dash?: string | null, width?: number | null, vertical?: boolean | null, values?: number[] | null): Chart;
  addLine(x1?: number, y1?: number, x2?: number, y2?: number, color?: string | null, dash?: string | null, width?: number | null, vertical?: boolean | null, values?: number[] | null): Chart;
  add_line(x1?: number, y1?: number, x2?: number, y2?: number, color?: string | null, dash?: string | null, width?: number | null, vertical?: boolean | null, values?: number[] | null): Chart;
  annotateLine(x1?: number, y1?: number, x2?: number, y2?: number, color?: string | null, dash?: string | null, width?: number | null, vertical?: boolean | null, values?: number[] | null): Chart;
  annotate_line(x1?: number, y1?: number, x2?: number, y2?: number, color?: string | null, dash?: string | null, width?: number | null, vertical?: boolean | null, values?: number[] | null): Chart;
  draw(x1?: number, y1?: number, x2?: number, y2?: number, color?: string | null, dash?: string | null, width?: number | null, vertical?: boolean | null, values?: number[] | null): Chart;
  drawLine(x1?: number, y1?: number, x2?: number, y2?: number, color?: string | null, dash?: string | null, width?: number | null, vertical?: boolean | null, values?: number[] | null): Chart;
  draw_line(x1?: number, y1?: number, x2?: number, y2?: number, color?: string | null, dash?: string | null, width?: number | null, vertical?: boolean | null, values?: number[] | null): Chart;
  guideline(x1?: number, y1?: number, x2?: number, y2?: number, color?: string | null, dash?: string | null, width?: number | null, vertical?: boolean | null, values?: number[] | null): Chart;
  line(x1?: number, y1?: number, x2?: number, y2?: number, color?: string | null, dash?: string | null, width?: number | null, vertical?: boolean | null, values?: number[] | null): Chart;
  markerLine(x1?: number, y1?: number, x2?: number, y2?: number, color?: string | null, dash?: string | null, width?: number | null, vertical?: boolean | null, values?: number[] | null): Chart;
  marker_line(x1?: number, y1?: number, x2?: number, y2?: number, color?: string | null, dash?: string | null, width?: number | null, vertical?: boolean | null, values?: number[] | null): Chart;
  overlayLine(x1?: number, y1?: number, x2?: number, y2?: number, color?: string | null, dash?: string | null, width?: number | null, vertical?: boolean | null, values?: number[] | null): Chart;
  overlay_line(x1?: number, y1?: number, x2?: number, y2?: number, color?: string | null, dash?: string | null, width?: number | null, vertical?: boolean | null, values?: number[] | null): Chart;
  rule(x1?: number, y1?: number, x2?: number, y2?: number, color?: string | null, dash?: string | null, width?: number | null, vertical?: boolean | null, values?: number[] | null): Chart;
  trendline(color?: string, width?: number): Chart;
  regline(color?: string, width?: number): Chart;
  trend(color?: string, width?: number): Chart;
  turningPoints(peak_color?: string, trough_color?: string): Chart;
  turning_points(peak_color?: string, trough_color?: string): Chart;
  localExtrema(peak_color?: string, trough_color?: string): Chart;
  local_extrema(peak_color?: string, trough_color?: string): Chart;
  peakFinder(peak_color?: string, trough_color?: string): Chart;
  peak_finder(peak_color?: string, trough_color?: string): Chart;
  peaksTroughs(peak_color?: string, trough_color?: string): Chart;
  peaks_troughs(peak_color?: string, trough_color?: string): Chart;
  swingPoints(peak_color?: string, trough_color?: string): Chart;
  swing_points(peak_color?: string, trough_color?: string): Chart;
  uniformText(min_size?: number, mode?: string): Chart;
  uniform_text(min_size?: number, mode?: string): Chart;
  uniform(min_size?: number, mode?: string): Chart;
  valueLabels(decimals?: number, color?: string): Chart;
  value_labels(decimals?: number, color?: string): Chart;
  barLabels(decimals?: number, color?: string): Chart;
  bar_labels(decimals?: number, color?: string): Chart;
  vlabels(decimals?: number, color?: string): Chart;
  voidBg(color?: string | null): Chart;
  void_bg(color?: string | null): Chart;
  cosmosBg(color?: string | null): Chart;
  cosmos_bg(color?: string | null): Chart;
  darkBg(color?: string | null): Chart;
  dark_bg(color?: string | null): Chart;
  nightBg(color?: string | null): Chart;
  night_bg(color?: string | null): Chart;
  spaceBg(color?: string | null): Chart;
  space_bg(color?: string | null): Chart;
  vstack(other: Chart | string, gap?: number): Chart;
  rows(other: Chart | string, gap?: number): Chart;
  stack(other: Chart | string, gap?: number): Chart;
  twoRow(other: Chart | string, gap?: number): Chart;
  two_row(other: Chart | string, gap?: number): Chart;
  watermark(text: string, opacity?: number): Chart;
  wm(text: string, opacity?: number): Chart;
  widthPx(px: number): Chart;
  width_px(px: number): Chart;
  width(px: number): Chart;
  xLabel(text: string): Chart;
  x_label(text: string): Chart;
  xLabelsRotation(degrees?: number): Chart;
  x_labels_rotation(degrees?: number): Chart;
  rotateXLabels(degrees?: number): Chart;
  rotate_x_labels(degrees?: number): Chart;
  tiltX(degrees?: number): Chart;
  tilt_x(degrees?: number): Chart;
  xLabelAngle(degrees?: number): Chart;
  x_label_angle(degrees?: number): Chart;
  yLabel(text: string): Chart;
  y_label(text: string): Chart;
  yLabelsRotation(degrees?: number): Chart;
  y_labels_rotation(degrees?: number): Chart;
  rotateYLabels(degrees?: number): Chart;
  rotate_y_labels(degrees?: number): Chart;
  tiltY(degrees?: number): Chart;
  tilt_y(degrees?: number): Chart;
  yLabelAngle(degrees?: number): Chart;
  y_label_angle(degrees?: number): Chart;
  zoom(): Chart;
  magnify(): Chart;
  zscoreHeat(): Chart;
  zscore_heat(): Chart;
  heatbars(): Chart;
  zheat(): Chart;
}

export declare function call(name: ChartFamily | string, json: string): Chart;

export declare const charts: {
  [F in ChartFamily]: (args?: ChartArgs<ChartVariants[F]>) => Chart;
};
