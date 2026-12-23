use super::common::{push_outlines, svg_open, to_html, visible_shapes, PALETTE};
use super::config::BubbleMapConfig;
use crate::plot::map::layers::{FlatPlace, GeoPlace};

#[crate::chart_demo(
    "labels=[\"AL\",\"AK\",\"AZ\",\"AR\",\"CA\",\"CO\",\"CT\",\"DE\",\"FL\",\"GA\",\"HI\",\"ID\",\"IL\",\"IN\",\"IA\",\"KS\",\"KY\",\"LA\",\"ME\",\"MD\",\"MA\",\"MI\",\"MN\",\"MS\",\"MO\",\"MT\",\"NE\",\"NV\",\"NH\",\"NJ\",\"NM\",\"NY\",\"NC\",\"ND\",\"OH\",\"OK\",\"OR\",\"PA\",\"RI\",\"SC\",\"SD\",\"TN\",\"TX\",\"UT\",\"VT\",\"VA\",\"WA\",\"WV\",\"WI\",\"WY\",\"DC\"], values=[5.1,0.73,7.4,3.0,38.9,5.9,3.6,1.0,22.6,11.0,1.4,2.0,12.6,6.8,3.2,2.9,4.5,4.6,1.4,6.2,7.0,10.0,5.7,2.9,6.2,1.1,2.0,3.2,1.4,9.3,2.1,19.6,10.8,0.78,11.8,4.0,4.2,12.9,1.1,5.4,0.92,7.1,30.5,3.4,0.65,8.7,7.8,1.8,5.9,0.58,0.68], title=\"Population by State (millions)\", map=\"usa_states\", variant=\"proportional\""
)]

pub fn render(cfg: &BubbleMapConfig) -> String {
    let n = cfg.values.len();
    if n == 0 {
        return String::new();
    }
    let shapes = visible_shapes(cfg);
    let visible_ids: std::collections::HashSet<&str> = shapes.iter().map(|s| s.id.as_str()).collect();
    let flat = FlatPlace { width: cfg.width as f32, height: cfg.height as f32 };

    let anchor = |i: usize| -> Option<([f32; 2], String)> {
        let geo = cfg.region.to_latlon.and(cfg.lats.get(i).zip(cfg.lons.get(i)));
        match geo {
            Some((&lat, &lon)) => flat.place(lat, lon).map(|p| (p, cfg.labels.get(i).cloned().unwrap_or_default())),
            None => cfg
                .labels
                .get(i)
                .and_then(|l| (cfg.region.lookup)(l))
                .filter(|shape| visible_ids.contains(shape.id.as_str()))
                .map(|shape| {
                    let c = crate::plot::map::world_data::shape_centroid(shape);
                    (
                        [c[0] / cfg.region.svg_width * cfg.width as f32, c[1] / cfg.region.svg_height * cfg.height as f32],
                        shape.id.clone(),
                    )
                }),
        }
    };
    let matched: Vec<(usize, f64, [f32; 2], String)> =
        (0..n).filter_map(|i| anchor(i).map(|(p, tag)| (i, cfg.values[i], p, tag))).collect();
    let max_val = matched.iter().map(|(_, v, _, _)| v.abs()).fold(0.0_f64, f64::max).max(1e-9);

    let mut svg = svg_open(cfg.width, cfg.height);
    push_outlines(&mut svg, cfg, &shapes);

    for (i, value, [cx, cy], tag) in &matched {
        let t = (value.abs() / max_val).sqrt();
        let radius = cfg.min_bubble_size + t * (cfg.max_bubble_size - cfg.min_bubble_size);
        let (r, g, b) = PALETTE[i % PALETTE.len()];
        svg.push_str(&format!(
            "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{radius:.1}\" fill=\"rgb({r},{g},{b})\" fill-opacity=\"0.55\" stroke=\"rgb({r},{g},{b})\" stroke-width=\"1.4\" data-index=\"{i}\"/>"
        ));
        svg.push_str(&format!(
            "<text x=\"{cx:.0}\" y=\"{cy:.0}\" fill=\"white\" font-size=\"8\" font-weight=\"700\" text-anchor=\"middle\" dominant-baseline=\"middle\">{}</text>",
            crate::plot::statistical::common::escape_xml_s(tag)
        ));
    }

    to_html(cfg, svg)
}

#[cfg(test)]
mod tests {
    #[test]
    fn bubbles_follow_lats_and_lons_when_the_labels_are_not_region_codes() {
        let html = super::super::build_bubble_map(
            r#"{"labels":["Paris","Tokyo"],"values":[10,30],"lats":[48.85,35.68],"lons":[2.35,139.69],"variant":"proportional"}"#,
        );
        assert_eq!(html.matches("<circle").count(), 2);
        assert!(html.contains(">Tokyo</text>"));
    }

    #[test]
    fn region_codes_still_anchor_on_their_centroid_without_coordinates() {
        let html = super::super::build_bubble_map(r#"{"labels":["FR","DE"],"values":[1,2],"variant":"proportional"}"#);
        assert_eq!(html.matches("<circle").count(), 2);
    }
}
