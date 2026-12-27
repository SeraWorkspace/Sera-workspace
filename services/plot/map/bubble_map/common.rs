use super::config::BubbleMapConfig;
use crate::plot::map::outline;
use crate::plot::map::regions;

pub const PALETTE: &[(u8, u8, u8)] = &[
    (99, 102, 241),
    (244, 63, 94),
    (16, 185, 129),
    (245, 158, 11),
    (139, 92, 246),
    (6, 182, 212),
    (236, 72, 153),
    (132, 204, 22),
    (239, 68, 68),
    (20, 184, 166),
    (129, 140, 248),
    (251, 113, 133),
];

pub fn svg_open(width: i32, height: i32) -> String {
    crate::plot::map::inset::svg_open(width, height, 4096)
}

pub fn push_outlines(svg: &mut String, cfg: &BubbleMapConfig, shapes: &[&'static crate::plot::map::svg_parser::CountryShape]) {
    outline::push_land(svg, outline::rings(cfg.region, shapes), (cfg.width, cfg.height));
}

pub fn visible_shapes(cfg: &BubbleMapConfig) -> Vec<&'static crate::plot::map::svg_parser::CountryShape> {
    regions::shapes_in_group(cfg.region, cfg.group)
}

pub fn push_projected_outlines(svg: &mut String, projected: &[(usize, Vec<Vec<[f32; 2]>>)]) {
    let rings = projected.iter().flat_map(|(_, polys)| polys.iter().cloned());

    outline::push_land(svg, rings, outline::PIXELS);
}

pub fn to_html(cfg: &BubbleMapConfig, mut svg: String) -> String {
    use crate::html::hover::{build_chart_html, slots_to_json, HoverSlot};
    let n = cfg.values.len().min(cfg.labels.len());
    let auto = cfg.hover.is_empty();
    let mut auto_slots: Vec<HoverSlot> = if auto { Vec::with_capacity(n) } else { Vec::new() };
    if auto {
        for i in 0..n {
            auto_slots.push(HoverSlot::new(cfg.labels[i].clone()).kv("Valeur", format!("{:.2}", cfg.values[i])));
        }
    }
    crate::plot::map::inset::svg_close(&mut svg, cfg.width, cfg.title);
    let svg = svg.replace("data-index=\"", "data-idx=\"");
    let slots = if auto { &auto_slots } else { cfg.hover };
    build_chart_html(cfg.title, &svg, &slots_to_json(slots))
}
