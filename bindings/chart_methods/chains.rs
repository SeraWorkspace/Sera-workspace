use crate::core::audit::chains::chain;

chain!("report_header", on = ["title"],
    ("title", r#"{"text":"Revenue 2026"}"#),
    ("subtitle", r#"{"text":"In thousands"}"#),
    ("caption", r#"{"text":"Source: finance"}"#),
    ("title_size", r#"{"px":22}"#),
);
chain!("axis_setup", on = ["x_ticks", "y_ticks"],
    ("x_label", r#"{"text":"Month"}"#),
    ("y_label", r#"{"text":"Revenue"}"#),
    ("rotate_labels", r#"{"angle":45}"#),
    ("show_grid", "{}"),
    ("nice_y_axis", "{}"),
);
chain!("dark_card", on = ["svg"],
    ("set_bg", r##"{"color":"#0f172a"}"##),
    ("title_color", r##"{"color":"#ffffff"}"##),
    ("set_font_size", r#"{"px":14}"#),
    ("border_radius", r#"{"px":12}"#),
    ("shadow", "{}"),
);
chain!("bar_analysis", on = ["bars", "values"],
    ("value_labels", r#"{"decimals":1}"#),
    ("mean", "{}"),
    ("hline", r#"{"value":5,"label":"goal"}"#),
    ("annotate_max", "{}"),
    ("cumulative_line", "{}"),
);
chain!("scatter_analysis", on = ["points"],
    ("scatter_regression", "{}"),
    ("correlation_badge", "{}"),
    ("outliers", "{}"),
    ("set_opacity", r#"{"value":0.6}"#),
);
chain!("trend_overlay", on = ["values"],
    ("moving_average", r#"{"window":2}"#),
    ("trendline", "{}"),
    ("forecast_line", r#"{"periods":2}"#),
    ("reference_band", r#"{"low":2,"high":6}"#),
);
chain!("embed", on = ["svg|3d"],
    ("responsive", "{}"),
    ("no_background", "{}"),
    ("a11y", r#"{"title":"Chart","desc":"Revenue by month"}"#),
    ("export_button", "{}"),
);
chain!("focus", on = ["marks"],
    ("highlight", r#"{"index":1}"#),
    ("desaturate", r#"{"indices":[0]}"#),
    ("callout", r#"{"index":1,"text":"peak"}"#),
    ("no_legend", "{}"),
);
chain!("scene_setup", on = ["3d"],
    ("orient3d", r#"{"mode":"front"}"#),
    ("set_bg", r##"{"color":"#0f172a"}"##),
    ("colorbar", r#"{"position":"left"}"#),
    ("title", r#"{"text":"Scene"}"#),
);
