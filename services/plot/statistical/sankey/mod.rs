use crate::plot::{apply, parse_all};

pub mod basic;
pub mod beacon;
pub mod common;
pub mod config;
pub mod gapped;
pub mod hourglass;
pub mod layout3d;
pub mod matrix;
pub mod ribbon;
pub mod sorted;
pub mod variant;

pub use config::SankeyConfig;
pub use variant::SankeyVariant;

pub fn render_sankey_html(cfg: &SankeyConfig) -> String {
    use SankeyVariant::*;
    match cfg.variant {
        Basic    => basic::render(cfg),
        Gapped   => gapped::render(cfg),
        Ribbon   => ribbon::render(cfg),
        Minimal  => basic::render_minimal(cfg),
        Sorted   => sorted::render(cfg),
        Hourglass => hourglass::render(cfg),
        Matrix    => matrix::render(cfg),
        Beacon    => beacon::render(cfg),
    }
}

fn node_hover(labels: &[String], sources: &[i32], targets: &[i32], weights: &[f64]) -> Vec<crate::html::hover::HoverSlot> {
    let n = labels.len();
    let mut flow = vec![(0.0f64, 0.0f64); n];
    for ((&s, &t), &w) in sources.iter().zip(targets).zip(weights) {
        if let Some(f) = usize::try_from(s).ok().and_then(|s| flow.get_mut(s)) {
            f.1 += w;
        }
        if let Some(f) = usize::try_from(t).ok().and_then(|t| flow.get_mut(t)) {
            f.0 += w;
        }
    }
    labels
        .iter()
        .zip(flow)
        .map(|(label, (inflow, outflow))| {
            crate::html::hover::HoverSlot::new(label.clone())
                .kv("In", crate::plot::statistical::common::format_axis_label(inflow))
                .kv("Out", crate::plot::statistical::common::format_axis_label(outflow))
        })
        .collect()
}

pub use build as build_sankey;

#[crate::sera_alias("sankey", "sankeys", "sankey_chart", "sankey_diagram", "flow_chart")]
#[crate::sera_builder("build_sankey")]
pub fn build(input: &str) -> String {
    let (title_s, a, o) = parse_all(input);
    let title = title_s.as_str();
    let labels  = a.labels.unwrap_or_default();
    let sources = o.edges_i.clone().unwrap_or_default();
    let targets = o.edges_j.clone().unwrap_or_default();
    let weights = o.edges_w.clone().unwrap_or_else(|| vec![1.0; sources.len()]);
    let hover   = Some(o.hj()).filter(|h| !h.is_empty()).unwrap_or_else(|| node_hover(&labels, &sources, &targets, &weights));
    let variant = SankeyVariant::from_str(o.variant.as_deref().unwrap_or("basic"));
    let palette = o.pal();
    let node_x = o.node_x.clone().unwrap_or_default();
    let node_y = o.node_y.clone().unwrap_or_default();
    let node_colors = o.node_colors.clone().unwrap_or_default();
    let link_colors = o.link_colors.clone().unwrap_or_default();
    let link_labels = o.link_labels.clone().unwrap_or_default();

    let html = render_sankey_html(&SankeyConfig {
        variant,
        title,
        labels:     &labels,
        sources:    &sources,
        targets:    &targets,
        weights:    &weights,
        palette:    &palette,
        hover:      &hover,
        width:      o.w(900),
        height:     o.h(520),
        node_width: 18,
        node_gap:   10,
        node_x:      &node_x,
        node_y:      &node_y,
        node_colors: &node_colors,
        link_colors: &link_colors,
        link_labels: &link_labels,
        ..SankeyConfig::default()
    });
    apply(html, &o)
}
#[cfg(test)]
mod tests {
    use super::build;

    #[test]
    fn styling_and_gappy_pins_reach_the_rendered_chart() {
        let html = build(r##"{"title":"t","labels":["A","B","C"],"edges_i":[0,0],"edges_j":[1,2],"edges_w":[3,4],"node_y":[null,0.0,1.0],"node_colors":["#111111"],"link_colors":["#abcdef"],"link_labels":["",  "spill"]}"##);
        assert!(html.contains("fill=\"#abcdef\""));
        assert!(html.contains("fill=\"#111111\""));
        assert!(html.contains("spill</title>"));
        assert!(html.contains("\"In\""));
    }

    #[test]
    fn every_node_label_is_drawn_and_the_last_column_ends_at_its_node() {
        let html = build(r#"{"title":"t","labels":["Source A","Source B","Middle C","Sink D","Renewable energy storage"],"edges_i":[0,0,1,2],"edges_j":[2,3,4,4],"edges_w":[10,5,8,7]}"#);
        for label in ["Source A", "Source B", "Middle C", "Sink D", "Renewable energy storage"] {
            assert!(html.contains(&format!(">{label}</text>")), "{label} has no text");
        }
        let at = html.find(">Renewable energy storage</text>").unwrap();
        let tag = &html[html[..at].rfind("<text").unwrap()..at];
        assert!(tag.contains("text-anchor=\"end\""), "the last column must not run past the right edge: {tag}");
        assert!(html[..html.find(">Source A</text>").unwrap()].rfind("text-anchor=\"start\"").is_some());
    }
}
