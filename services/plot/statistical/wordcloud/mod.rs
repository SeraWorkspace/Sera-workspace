use crate::plot::{apply_bg3d, parse_all};
pub mod basic;
pub mod bubble;
pub mod common;
pub mod config;
pub mod context;
pub mod cosmos;
pub mod image;
pub mod labelmap;
pub mod layout3d;
pub mod network;
pub mod neuron;
pub mod settle;
pub mod shape;
pub mod variant;

pub use config::WordCloudConfig;
pub use shape::WordCloudShape;
pub use variant::WordCloudVariant;

pub fn render_wordcloud_html(cfg: &WordCloudConfig) -> String {
    use variant::WordCloudVariant::*;
    match cfg.variant {
        Basic => basic::render(cfg),
        Image => image::render(cfg),
        LabelMap => labelmap::render(cfg),
        Network => network::render(cfg),
        Bubble => bubble::render(cfg),
        Context => context::render(cfg),
        Neuron => neuron::render(cfg),
        Cosmos => cosmos::render(cfg),
    }
}

pub use build as build_wordcloud;

#[crate::sera_alias(
    "wordcloud",
    "word_cloud",
    "wordCloud",
    "tag_cloud",
    "tagcloud",
    "cloud",
    "token_cloud",
    "text_cloud"
)]
#[crate::sera_builder("build_wordcloud")]
pub fn build(input: &str) -> String {
    let (title_s, a, o) = parse_all(input);
    let title = title_s.as_str();
    let words = a.words.unwrap_or_default();
    let frequencies = a
        .frequencies
        .unwrap_or_else(|| a.values.unwrap_or_default());
    let pal = o.pal();
    let hover = o.hj();
    let bg_str = o.bg_str();
    use crate::plot::statistical::wordcloud::{
        render_wordcloud_html, WordCloudConfig, WordCloudShape, WordCloudVariant,
    };
    let variant = WordCloudVariant::from_str(o.variant.as_deref().unwrap_or("basic"));
    let shape = WordCloudShape::from_str(o.shape.as_deref().unwrap_or("rect"));
    let mask = o.mask.clone().unwrap_or_default();
    let points_x = o.points_x.clone().unwrap_or_default();
    let points_y = o.points_y.clone().unwrap_or_default();
    let point_clusters = o.category_indices.clone().unwrap_or_default();
    let cluster_labels = o.cluster_labels.clone().unwrap_or_default();
    let edges_i = o.edges_i.clone().unwrap_or_default();
    let edges_j = o.edges_j.clone().unwrap_or_default();
    let edges_w = o.edges_w.clone().unwrap_or_default();
    let (min_font, max_font) = common::font_bounds(o.min_font, o.max_font);
    let html = render_wordcloud_html(&WordCloudConfig {
        variant,
        shape,
        title,
        words: &words,
        frequencies: &frequencies,
        palette: &pal,
        width: o.w(900),
        height: o.h(500),
        min_font,
        max_font,
        bg_color: bg_str.as_deref(),
        sort_order: &o.srt(),
        hover: &hover,
        mask: &mask,
        mask_width: o.mask_width.unwrap_or(0),
        mask_height: o.mask_height.unwrap_or(0),
        points_x: &points_x,
        points_y: &points_y,
        point_clusters: &point_clusters,
        cluster_labels: &cluster_labels,
        edges_i: &edges_i,
        edges_j: &edges_j,
        edges_w: &edges_w,
        ..WordCloudConfig::default()
    });
    apply_bg3d(html, &o)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const VARIANTS: [&str; 8] = [
        "basic", "image", "labelmap", "network", "bubble", "context", "neuron", "cosmos",
    ];

    fn draw(variant: &str, min_font: Option<f64>, max_font: Option<f64>) -> String {
        let mut input = json!({
            "title": "t",
            "variant": variant,
            "words": ["rust", "python", "plot", "data"],
            "values": [10, 8, 6, 4],
        });

        if let Some(size) = min_font {
            input["min_font"] = json!(size);
        }

        if let Some(size) = max_font {
            input["max_font"] = json!(size);
        }

        build(&input.to_string())
    }

    #[test]
    fn small_large_or_inverted_font_limits_never_panic() {
        let limits = [
            (None, Some(5.0)),
            (None, Some(1.0)),
            (Some(90.0), None),
            (Some(40.0), Some(10.0)),
        ];

        for variant in VARIANTS {
            for (min_font, max_font) in limits {
                let html = draw(variant, min_font, max_font);

                assert!(html.contains("<svg"), "{variant} with {min_font:?}..{max_font:?}");
            }
        }
    }

    #[test]
    fn max_font_wins_over_the_default_min_font() {
        assert_eq!(common::font_bounds(None, Some(5.0)), (5.0, 5.0));
        assert_eq!(common::font_within(20.0, 12.0, 3.25), 3.25);
    }
}
