use crate::core::audit::equivalence::setting;

setting!(r#"{"despine":true}"# => "despine", "{}");
setting!(r#"{"no_value":true}"# => "no_value", "{}");
setting!(r#"{"log_scale":true}"# => "log_scale", "{}");
setting!(r#"{"zscore_heat":true}"# => "zscore_heat", "{}");
setting!(r#"{"caption":"Source"}"# => "caption", r#"{"text":"Source"}"#);
setting!(r#"{"subtitle":"By year"}"# => "subtitle", r#"{"text":"By year"}"#);
setting!(r#"{"watermark_text":"DRAFT","watermark_opacity":0.2}"# => "watermark",
    r#"{"text":"DRAFT","opacity":0.2}"#);
setting!(r##"{"glow_color":"#22c55e"}"## => "glow", r##"{"color":"#22c55e"}"##);
setting!(r##"{"highlight_at":1,"highlight_color":"#22c55e"}"## => "highlight",
    r##"{"index":1,"color":"#22c55e"}"##);
setting!(r##"{"hline_value":5,"hline_color":"#22c55e","hline_label":"goal"}"## => "hline",
    r##"{"value":5,"color":"#22c55e","label":"goal"}"##);
setting!(r##"{"shadow_blur":12,"shadow_color":"#22c55e"}"## => "shadow",
    r##"{"blur":12,"color":"#22c55e"}"##);
setting!(r##"{"pulse_duration":1.5,"pulse_color":"#22c55e"}"## => "pulse",
    r##"{"duration":1.5,"color":"#22c55e"}"##);
setting!(r##"{"outline_color":"#22c55e","outline_width":3}"## => "outline",
    r##"{"color":"#22c55e","width":3}"##);
setting!(r##"{"value_labels_decimals":1,"value_labels_color":"#22c55e"}"## => "value_labels",
    r##"{"decimals":1,"color":"#22c55e"}"##);
setting!(r##"{"error_bars_margin":1,"error_bars_color":"#22c55e"}"## => "error_bars",
    r##"{"margin":1,"color":"#22c55e"}"##);
setting!(r##"{"cumulative_line_color":"#22c55e"}"## => "cumulative_line",
    r##"{"color":"#22c55e"}"##);
setting!(r##"{"rank_badges_top_n":2,"rank_badges_color":"#22c55e"}"## => "rank_badges",
    r##"{"top_n":2,"color":"#22c55e"}"##);
setting!(r##"{"moving_average_window":2,"moving_average_color":"#22c55e"}"## => "moving_average",
    r##"{"window":2,"color":"#22c55e"}"##);
setting!(r##"{"outliers_threshold":1.5,"outliers_color":"#22c55e"}"## => "outliers",
    r##"{"threshold_std":1.5,"color":"#22c55e"}"##);
setting!(r##"{"fill_between_color":"#22c55e","fill_between_opacity":0.3}"## => "fill_between",
    r##"{"color":"#22c55e","opacity":0.3}"##);
setting!(r##"{"box_annotate_color":"#22c55e"}"## => "box_annotate", r##"{"color":"#22c55e"}"##);
setting!(r##"{"pct_of_total_decimals":2,"pct_of_total_color":"#22c55e"}"## => "pct_of_total",
    r##"{"decimals":2,"color":"#22c55e"}"##);
setting!(r##"{"correlation_badge_color":"#22c55e"}"## => "correlation_badge",
    r##"{"color":"#22c55e"}"##);
setting!(r##"{"highlight_range_low":0,"highlight_range_high":1}"## => "highlight_range",
    r##"{"low":0,"high":1}"##);
setting!(r##"{"iqr_band_color":"#22c55e"}"## => "iqr_band", r##"{"color":"#22c55e"}"##);
setting!(r##"{"growth_badge_color":"#22c55e"}"## => "growth_badge", r##"{"color":"#22c55e"}"##);
setting!(r##"{"pareto_marker_threshold":70}"## => "pareto_marker", r##"{"threshold_pct":70}"##);
setting!(r##"{"scatter_regression_color":"#22c55e"}"## => "scatter_regression",
    r##"{"color":"#22c55e"}"##);
setting!(r##"{"cluster_eps":1.5,"cluster_min_samples":2}"## => "cluster",
    r##"{"eps":1.5,"min_samples":2}"##);
setting!(r##"{"rolling_std_band_window":2}"## => "rolling_std_band", r##"{"window":2}"##);
setting!(r##"{"forecast_line_periods":2}"## => "forecast_line", r##"{"periods":2}"##);
setting!(r##"{"percentile_band_low":10,"percentile_band_high":90}"## => "percentile_band",
    r##"{"low_pct":10,"high_pct":90}"##);
setting!(r##"{"title_color":"#22c55e"}"## => "title_color", r##"{"color":"#22c55e"}"##);
setting!(r##"{"colorbar_position":"left"}"## => "colorbar", r##"{"position":"left"}"##);
setting!(r##"{"legend_position":"top"}"## => "legend", r##"{"position":"top"}"##);
setting!(r##"{"orientation3d":"front"}"## => "orient3d", r##"{"mode":"front"}"##, on = ["3d"]);

setting!(visual r#"{"title":"Renamed"}"# => "title", r#"{"text":"Renamed"}"#);
setting!(visual r#"{"x_label":"Month"}"# => "x_label", r#"{"text":"Month"}"#);
setting!(visual r#"{"y_label":"Revenue"}"# => "y_label", r#"{"text":"Revenue"}"#);
setting!(visual r#"{"no_x_axis":true}"# => "no_x_axis", "{}");
setting!(visual r#"{"no_y_axis":true}"# => "no_y_axis", "{}");
setting!(visual r#"{"gridlines":true}"# => "gridlines", r#"{"on":true}"#);
setting!(visual r##"{"background":"#fef3c7"}"## => "set_bg", r##"{"color":"#fef3c7"}"##);
setting!(visual r#"{"width":640,"height":420}"# => "size", r#"{"width":640,"height":420}"#);
setting!(visual r#"{"palette":[15680580,2278750]}"# => "palette", r#"{"colors":[15680580,2278750]}"#);
