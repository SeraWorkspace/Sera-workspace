use super::config::ChoroplethConfig;
use crate::plot::map::layers::{self, FlatPlace, ProjectedPlace};
use crate::plot::map::projections::{self, Projection};
use crate::plot::map::regions;

fn rgb(c: u32) -> (u8, u8, u8) {
    (((c >> 16) & 0xFF) as u8, ((c >> 8) & 0xFF) as u8, (c & 0xFF) as u8)
}

pub fn shade(cfg: &ChoroplethConfig, t: f64, fallback: (u8, u8, u8)) -> (u8, u8, u8) {
    let t = if t.is_finite() { t.clamp(0.0, 1.0) } else { 0.0 };
    match (cfg.palette, cfg.colorscale) {
        ([only], _) => rgb(*only),
        (p, _) if p.len() >= 2 => {
            let at = t * (p.len() - 1) as f64;
            let i = (at.floor() as usize).min(p.len() - 2);
            let (a, b, f) = (rgb(p[i]), rgb(p[i + 1]), at - i as f64);
            let mix = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * f).round() as u8;
            (mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2))
        }
        (_, Some(name)) if !name.is_empty() => rgb(crate::plot::statistical::common::colorscale_color(name, t)),
        _ => fallback,
    }
}

pub fn render_svg(cfg: &ChoroplethConfig, color_for: impl Fn(f64, f64, f64) -> (u8, u8, u8)) -> String {
    let n = cfg.values.len().min(cfg.labels.len());
    if n == 0 {
        return String::new();
    }

    let visible = regions::shapes_in_group(cfg.region, cfg.group);
    let visible_ids: std::collections::HashSet<&str> = visible.iter().map(|s| s.id.as_str()).collect();

    let mut matched: Vec<(usize, f64)> = Vec::with_capacity(n);
    for i in 0..n {
        if let Some(shape) = (cfg.region.lookup)(&cfg.labels[i]) {
            if visible_ids.contains(shape.id.as_str()) {
                matched.push((i, cfg.values[i]));
            }
        }
    }
    let min_val = matched.iter().map(|(_, v)| *v).fold(f64::INFINITY, f64::min);
    let max_val = matched.iter().map(|(_, v)| *v).fold(f64::NEG_INFINITY, f64::max);
    let (min_val, max_val) = if min_val.is_finite() && max_val.is_finite() {
        (min_val, max_val)
    } else {
        (0.0, 1.0)
    };

    let width = cfg.width;
    let height = cfg.height;
    let mut svg = String::with_capacity(n * 2000 + 4096);
    svg.push_str(&crate::plot::map::inset::svg_open(width, height, 0));

    for shape in &visible {
        let polys = (cfg.region.normalize)(shape);
        for poly in &polys {
            if poly.len() < 3 {
                continue;
            }
            svg.push_str("<path d=\"M");
            for (j, pt) in poly.iter().enumerate() {
                let px = pt[0] * width as f32;
                let py = pt[1] * height as f32;
                if j > 0 {
                    svg.push_str(" L");
                }
                svg.push_str(&format!("{:.1},{:.1}", px, py));
            }
            svg.push_str(crate::plot::map::inset::LAND_CLOSE);
        }
    }

    for &(i, value) in &matched {
        let Some(shape) = (cfg.region.lookup)(&cfg.labels[i]) else {
            continue;
        };
        let (r, g, b) = color_for(value, min_val, max_val);
        let polys = (cfg.region.normalize)(shape);
        for poly in &polys {
            if poly.len() < 3 {
                continue;
            }
            svg.push_str("<path d=\"M");
            for (j, pt) in poly.iter().enumerate() {
                let px = pt[0] * width as f32;
                let py = pt[1] * height as f32;
                if j > 0 {
                    svg.push_str(" L");
                }
                svg.push_str(&format!("{:.1},{:.1}", px, py));
            }
            svg.push_str(&format!(
                " Z\" fill=\"rgb({r},{g},{b})\" fill-opacity=\"0.85\" stroke=\"rgba(255,255,255,0.3)\" stroke-width=\"0.5\" data-index=\"{i}\"/>"
            ));
        }
    }

    if cfg.region.to_latlon.is_some() {
        layers::push_layers(&mut svg, cfg.layers, &FlatPlace { width: width as f32, height: height as f32 });
    }
    svg.push_str("</g></svg>");
    svg
}

pub fn render_svg_projected(
    cfg: &ChoroplethConfig,
    color_for: impl Fn(f64, f64, f64) -> (u8, u8, u8),
    projection: Projection,
    center_lat: f64,
    center_lon: f64,
) -> String {
    let Some(to_latlon) = cfg.region.to_latlon else {
        return render_svg(cfg, color_for);
    };
    let n = cfg.values.len().min(cfg.labels.len());
    if n == 0 {
        return String::new();
    }

    let visible = regions::shapes_in_group(cfg.region, cfg.group);
    let visible_ids: std::collections::HashSet<&str> = visible.iter().map(|s| s.id.as_str()).collect();
    let raw = projections::project_shapes(&visible, to_latlon, projection, center_lat, center_lon);
    let (transform, projected) = projections::project_and_fit(&raw, cfg.width, cfg.height, 0.92);
    let disc = transform.disc();

    let mut matched: Vec<(usize, f64)> = Vec::with_capacity(n);
    for i in 0..n {
        if let Some(shape) = (cfg.region.lookup)(&cfg.labels[i]) {
            if visible_ids.contains(shape.id.as_str()) {
                matched.push((i, cfg.values[i]));
            }
        }
    }
    let min_val = matched.iter().map(|(_, v)| *v).fold(f64::INFINITY, f64::min);
    let max_val = matched.iter().map(|(_, v)| *v).fold(f64::NEG_INFINITY, f64::max);
    let (min_val, max_val) = if min_val.is_finite() && max_val.is_finite() {
        (min_val, max_val)
    } else {
        (0.0, 1.0)
    };
    let data_for_shape_id: std::collections::HashMap<&str, (usize, f64)> = matched
        .iter()
        .filter_map(|&(i, v)| (cfg.region.lookup)(&cfg.labels[i]).map(|s| (s.id.as_str(), (i, v))))
        .collect();

    let width = cfg.width;
    let height = cfg.height;
    let mut svg = String::with_capacity(projected.len() * 2000 + 4096);
    svg.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"");
    svg.push_str(&width.to_string());
    svg.push_str("\" height=\"");
    svg.push_str(&height.to_string());
    svg.push_str("\" viewBox=\"0 0 ");
    svg.push_str(&width.to_string());
    svg.push(' ');
    svg.push_str(&height.to_string());
    svg.push_str("\"><rect width=\"100%\" height=\"100%\" class=\"sp-bg\"/><g class=\"sp-map-inset\">");

    if projection.draws_disc() {
        svg.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" {} stroke-width=\"1\"/>",
            disc.cx, disc.cy, disc.radius, crate::plot::map::inset::OCEAN
        ));
    }

    for (idx, polys) in &projected {
        let shape_id = visible[*idx].id.as_str();
        let (fill, opacity, data_attr) = match data_for_shape_id.get(shape_id) {
            Some(&(i, v)) => {
                let (r, g, b) = color_for(v, min_val, max_val);
                (format!("rgb({r},{g},{b})"), 0.85, format!(" data-index=\"{i}\""))
            }
            None => ("#e2e8f0".to_string(), 1.0, " class=\"sp-land\"".to_string()),
        };
        for poly in polys {
            if poly.len() < 3 {
                continue;
            }
            svg.push_str("<path d=\"M");
            for (j, pt) in poly.iter().enumerate() {
                if j > 0 {
                    svg.push_str(" L");
                }
                svg.push_str(&format!("{:.1},{:.1}", pt[0], pt[1]));
            }
            svg.push_str(&format!(
                " Z\" fill=\"{fill}\" fill-opacity=\"{opacity}\" stroke=\"#ffffff\" stroke-width=\"0.4\"{data_attr}/>"
            ));
        }
    }

    layers::push_layers(&mut svg, cfg.layers, &ProjectedPlace { projection, center_lat, center_lon, transform: &transform, width: width as f32 });
    crate::plot::map::inset::svg_close(&mut svg, width, cfg.title);
    svg
}

pub fn render_html_projected(
    cfg: &ChoroplethConfig,
    color_for: impl Fn(f64, f64, f64) -> (u8, u8, u8),
    projection: Projection,
    center_lat: f64,
    center_lon: f64,
) -> String {
    use crate::html::hover::{build_chart_html, slots_to_json, HoverSlot};
    let n = cfg.values.len().min(cfg.labels.len());
    if n == 0 {
        return String::new();
    }
    let auto = cfg.hover.is_empty();
    let mut auto_slots: Vec<HoverSlot> = if auto { Vec::with_capacity(n) } else { Vec::new() };
    if auto {
        for i in 0..n {
            auto_slots.push(HoverSlot::new(cfg.labels[i].clone()).kv("Valeur", format!("{:.2}", cfg.values[i])));
        }
    }
    let mut svg = render_svg_projected(cfg, color_for, projection, center_lat, center_lon);
    svg = svg.replace("data-index=\"", "data-idx=\"");
    let slots = if auto { &auto_slots } else { cfg.hover };
    build_chart_html(cfg.title, &svg, &slots_to_json(slots))
}

pub fn render_html(cfg: &ChoroplethConfig, color_for: impl Fn(f64, f64, f64) -> (u8, u8, u8)) -> String {
    use crate::html::hover::{build_chart_html, slots_to_json, HoverSlot};
    if let Some(p) = cfg.projection.filter(|_| cfg.region.to_latlon.is_some()) {
        let (lat, lon) = p.default_center();
        return render_html_projected(cfg, color_for, p, cfg.center_lat.unwrap_or(lat), cfg.center_lon.unwrap_or(lon));
    }
    let n = cfg.values.len().min(cfg.labels.len());
    if n == 0 {
        return String::new();
    }
    let auto = cfg.hover.is_empty();
    let mut auto_slots: Vec<HoverSlot> = if auto { Vec::with_capacity(n) } else { Vec::new() };
    if auto {
        for i in 0..n {
            auto_slots.push(HoverSlot::new(cfg.labels[i].clone()).kv("Valeur", format!("{:.2}", cfg.values[i])));
        }
    }
    let mut svg = render_svg(cfg, color_for);
    svg = svg.replace("data-index=\"", "data-idx=\"");
    let slots = if auto { &auto_slots } else { cfg.hover };
    build_chart_html(cfg.title, &svg, &slots_to_json(slots))
}

#[cfg(test)]
mod markup_tests {
    fn balanced(variant: &str) -> (usize, usize) {
        let json = format!(r#"{{"labels":["CA","TX","NY"],"values":[3.0,2.0,1.0],"map":"usa_states","variant":"{variant}"}}"#);
        let html = super::super::build_choropleth(&json);
        let start = html.find("<svg").expect("choropleth renders an svg");
        let svg = &html[start..html.rfind("</svg>").unwrap_or(html.len())];
        (svg.matches("<g").count(), svg.matches("</g>").count())
    }

    #[test]
    fn flat_and_projected_choropleths_close_every_group_they_open() {
        for variant in ["sequential", "binned", "diverging", "orthographic", "polar"] {
            let (open, close) = balanced(variant);
            assert_eq!(open, close, "{variant} opens {open} <g> but closes {close}");
        }
    }
}
