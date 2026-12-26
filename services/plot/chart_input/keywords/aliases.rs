pub struct Alias(pub &'static str, pub &'static str);

pub const ALIASES: &[Alias] = &[
    Alias("w", "width"),
    Alias("h", "height"),
    Alias("pal", "palette"),
    Alias("hj", "hover_json"),
    Alias("srt", "sort_order"),
    Alias("xl", "x_label"),
    Alias("yl", "y_label"),
    Alias("zl", "z_label"),
    Alias("lp", "legend_position"),
    Alias("bg_str", "background"),
];

pub fn canonical(name: &str) -> Option<&'static str> {
    ALIASES
        .iter()
        .find(|Alias(short, _)| *short == name)
        .map(|Alias(_, full)| *full)
}
