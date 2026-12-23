use std::sync::atomic::{AtomicUsize, Ordering};

static CLIP_SEQ: AtomicUsize = AtomicUsize::new(0);

const TOP: f64 = 38.0;
const SIDE: f64 = 26.0;
const BOTTOM: f64 = 18.0;

pub struct Inset {
    pub scale: f64,
    pub dx: f64,
    pub dy: f64,
}

impl Inset {
    pub fn new(width: i32, height: i32) -> Self {
        let (w, h) = (width as f64, height as f64);
        let scale = ((w - 2.0 * SIDE) / w).min((h - TOP - BOTTOM) / h).max(0.1);
        Self {
            scale,
            dx: (w - w * scale) / 2.0,
            dy: TOP + ((h - TOP - BOTTOM) - h * scale) / 2.0,
        }
    }
}

pub const LAND: &str = "fill=\"#e2e8f0\" stroke=\"#ffffff\" class=\"sp-land\"";
pub const OCEAN: &str = "fill=\"#f1f5f9\" stroke=\"#cbd5e1\" class=\"sp-ocean\"";
pub const LAND_CLOSE: &str = " Z\" fill=\"#e2e8f0\" stroke=\"#ffffff\" stroke-width=\"0.3\" class=\"sp-land\"/>";

pub fn svg_open(width: i32, height: i32, capacity: usize) -> String {
    let inset = Inset::new(width, height);
    let mut svg = String::with_capacity(capacity);
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"><rect width=\"100%\" height=\"100%\" class=\"sp-bg\"/><defs><clipPath id=\"spmc{id}\"><rect width=\"{width}\" height=\"{height}\"/></clipPath></defs><g class=\"sp-map-inset\" transform=\"translate({:.2},{:.2}) scale({:.4})\" clip-path=\"url(#spmc{id})\">",
        inset.dx,
        inset.dy,
        inset.scale,
        id = CLIP_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    svg
}

pub fn svg_close(svg: &mut String, width: i32, title: &str) {
    let mut tail = String::from("</g>");
    if !title.is_empty() {
        tail.push_str(&format!(
            "<text x=\"{}\" y=\"24\" text-anchor=\"middle\" font-family=\"-apple-system,Arial,sans-serif\" font-size=\"15\" font-weight=\"700\" fill=\"#1a202c\" class=\"sp-ttl\">{}</text>",
            width / 2,
            crate::plot::statistical::common::escape_xml_s(title)
        ));
    }
    if svg.ends_with("</svg>") {
        let at = svg.len() - "</svg>".len();
        svg.insert_str(at, &tail);
    } else {
        svg.push_str(&tail);
        svg.push_str("</svg>");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inset_keeps_the_map_inside_the_canvas_with_room_for_a_title() {
        let i = Inset::new(900, 480);
        assert!(i.dy >= TOP);
        assert!(i.dx >= 0.0);
        assert!(i.dx * 2.0 + 900.0 * i.scale <= 900.0 + 1e-9);
        assert!(i.dy + 480.0 * i.scale <= 480.0 - BOTTOM + 1e-9);
    }

    #[test]
    fn close_wraps_the_inset_group_before_the_svg_end_tag() {
        let mut a = svg_open(900, 480, 64);
        a.push_str("</svg>");
        svg_close(&mut a, 900, "");
        assert!(a.ends_with("</g></svg>"));
        let mut b = svg_open(900, 480, 64);
        svg_close(&mut b, 900, "");
        assert!(b.ends_with("</g></svg>"));
    }

    #[test]
    fn close_puts_the_title_in_the_top_margin_outside_the_scaled_group() {
        let mut a = svg_open(900, 480, 64);
        svg_close(&mut a, 900, "World & Co");
        let g = a.find("</g>").unwrap();
        let t = a.find("class=\"sp-ttl\"").unwrap();
        assert!(t > g);
        assert!(a.contains(">World &amp; Co</text>"));
    }

    #[test]
    fn maps_draw_light_land_by_default_and_turn_dark_with_a_dark_background() {
        let payload = r#"{"labels":["FR","DE"],"values":[1,2]}"#;
        for builder in ["build_choropleth", "build_bubble_map", "build_flow_map", "build_cartogram"] {
            let entry = crate::bindings::fn_registry::find(builder).expect(builder);
            let html = crate::bindings::fn_registry::invoke(entry, payload);
            assert!(!html.contains("fill=\"#151b23\"") && !html.contains("fill=\"#1a1a2e\""), "{builder} still paints black land");
        }
        let choropleth = crate::bindings::fn_registry::find("build_choropleth").expect("build_choropleth");
        let light = crate::bindings::fn_registry::invoke(choropleth, payload);
        assert!(light.contains("class=\"sp-land\""));
        let dark = crate::bindings::fn_registry::invoke(choropleth, r##"{"labels":["FR","DE"],"values":[1,2],"bg_color":"#0b0e18"}"##);
        assert!(dark.contains(".sp-land{fill:#151b23"));
    }
}
