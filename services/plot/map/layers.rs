use serde::Deserialize;

use crate::plot::map::projections::{Projection, ProjectionTransform};
use crate::plot::map::world_data::latlon_to_normalized;

const PALETTE: &[&str] = &["#f43f5e", "#22d3ee", "#facc15", "#a78bfa", "#34d399", "#fb923c"];
const ARC_STEPS: usize = 48;
const POINT_RADIUS: (f64, f64) = (3.0, 14.0);
const LINE_WIDTH: (f64, f64) = (1.0, 6.0);

#[derive(Deserialize, Clone, Debug)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum GeoLayer {
    Points(PointLayer),
    Lines(LineLayer),
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct PointLayer {
    pub name: Option<String>,
    pub lat: Vec<f64>,
    pub lon: Vec<f64>,
    pub size: Vec<f64>,
    pub labels: Vec<String>,
    pub color: Option<String>,
    pub opacity: Option<f64>,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct LineLayer {
    pub name: Option<String>,
    pub from_lat: Vec<f64>,
    pub from_lon: Vec<f64>,
    pub to_lat: Vec<f64>,
    pub to_lon: Vec<f64>,
    pub width: Vec<f64>,
    pub labels: Vec<String>,
    pub color: Option<String>,
    pub opacity: Option<f64>,
}

pub trait GeoPlace {
    fn place(&self, lat: f64, lon: f64) -> Option<[f32; 2]>;
    fn jump(&self) -> f32;
}

pub struct FlatPlace {
    pub width: f32,
    pub height: f32,
}

impl GeoPlace for FlatPlace {
    fn place(&self, lat: f64, lon: f64) -> Option<[f32; 2]> {
        let (nx, ny) = latlon_to_normalized(lat, lon);
        Some([nx * self.width, ny * self.height])
    }

    fn jump(&self) -> f32 {
        self.width * 0.5
    }
}

pub struct ProjectedPlace<'a> {
    pub projection: Projection,
    pub center_lat: f64,
    pub center_lon: f64,
    pub transform: &'a ProjectionTransform,
    pub width: f32,
}

impl GeoPlace for ProjectedPlace<'_> {
    fn place(&self, lat: f64, lon: f64) -> Option<[f32; 2]> {
        self.projection.project(lat, lon, self.center_lat, self.center_lon).map(|(x, y)| self.transform.apply(x, y))
    }

    fn jump(&self) -> f32 {
        self.width * 0.5
    }
}

fn scaled(values: &[f64], i: usize, (lo, hi): (f64, f64)) -> f64 {
    let peak = values.iter().filter(|v| v.is_finite()).fold(0.0_f64, |m, v| m.max(v.abs()));
    match values.get(i) {
        Some(v) if v.is_finite() && peak > 0.0 => lo + (v.abs() / peak).sqrt() * (hi - lo),
        _ => lo + (hi - lo) * 0.25,
    }
}

fn unit(lat: f64, lon: f64) -> [f64; 3] {
    let (la, lo) = (lat.to_radians(), lon.to_radians());
    [la.cos() * lo.cos(), la.cos() * lo.sin(), la.sin()]
}

fn great_circle(a: (f64, f64), b: (f64, f64)) -> Vec<(f64, f64)> {
    let (p, q) = (unit(a.0, a.1), unit(b.0, b.1));
    let omega = (p[0] * q[0] + p[1] * q[1] + p[2] * q[2]).clamp(-1.0, 1.0).acos();
    (0..=ARC_STEPS)
        .map(|s| {
            let t = s as f64 / ARC_STEPS as f64;
            let (wa, wb) = if omega < 1e-9 { (1.0 - t, t) } else { (((1.0 - t) * omega).sin() / omega.sin(), (t * omega).sin() / omega.sin()) };
            let v = [wa * p[0] + wb * q[0], wa * p[1] + wb * q[1], wa * p[2] + wb * q[2]];
            (v[2].atan2((v[0] * v[0] + v[1] * v[1]).sqrt()).to_degrees(), v[1].atan2(v[0]).to_degrees())
        })
        .collect()
}

fn arc_path(points: &[(f64, f64)], place: &impl GeoPlace) -> String {
    let mut d = String::new();
    let mut last: Option<[f32; 2]> = None;
    for &(lat, lon) in points {
        let next = place.place(lat, lon);
        let joined = last.zip(next).is_some_and(|(a, b)| (a[0] - b[0]).abs() < place.jump());
        if let Some([x, y]) = next {
            d.push_str(&format!("{}{x:.1},{y:.1}", if joined { " L" } else { " M" }));
        }
        last = next;
    }
    d
}

fn title(labels: &[String], i: usize, fallback: impl FnOnce() -> String) -> String {
    let text = labels.get(i).cloned().unwrap_or_else(fallback);
    format!("<title>{}</title>", crate::plot::statistical::common::escape_xml_s(&text))
}

impl GeoLayer {
    fn paint(&self, layer: usize) -> (String, f64) {
        let (color, opacity) = match self {
            GeoLayer::Points(p) => (&p.color, p.opacity),
            GeoLayer::Lines(l) => (&l.color, l.opacity),
        };
        (color.clone().unwrap_or_else(|| PALETTE[layer % PALETTE.len()].to_string()), opacity.unwrap_or(0.85))
    }

    fn render(&self, layer: usize, place: &impl GeoPlace, svg: &mut String) {
        let (color, opacity) = self.paint(layer);
        let color = crate::plot::statistical::common::escape_xml_s(&color);
        svg.push_str(&format!("<g class=\"sp-geo-layer\" data-layer=\"{layer}\">"));
        match self {
            GeoLayer::Points(p) => {
                for i in 0..p.lat.len().min(p.lon.len()) {
                    let Some([x, y]) = place.place(p.lat[i], p.lon[i]) else { continue };
                    let r = scaled(&p.size, i, POINT_RADIUS);
                    let tip = title(&p.labels, i, || format!("{:.2}, {:.2}", p.lat[i], p.lon[i]));
                    svg.push_str(&format!(
                        "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{r:.1}\" fill=\"{color}\" fill-opacity=\"{opacity}\" stroke=\"#fff\" stroke-width=\"0.8\">{tip}</circle>"
                    ));
                }
            }
            GeoLayer::Lines(l) => {
                let n = l.from_lat.len().min(l.from_lon.len()).min(l.to_lat.len()).min(l.to_lon.len());
                for i in 0..n {
                    let d = arc_path(&great_circle((l.from_lat[i], l.from_lon[i]), (l.to_lat[i], l.to_lon[i])), place);
                    if d.is_empty() {
                        continue;
                    }
                    let w = scaled(&l.width, i, LINE_WIDTH);
                    let tip = title(&l.labels, i, || format!("{:.1},{:.1} \u{2192} {:.1},{:.1}", l.from_lat[i], l.from_lon[i], l.to_lat[i], l.to_lon[i]));
                    svg.push_str(&format!(
                        "<path d=\"{}\" fill=\"none\" stroke=\"{color}\" stroke-opacity=\"{opacity}\" stroke-width=\"{w:.1}\" stroke-linecap=\"round\">{tip}</path>",
                        d.trim_start()
                    ));
                }
            }
        }
        svg.push_str("</g>");
    }
}

pub fn push_layers(svg: &mut String, layers: &[GeoLayer], place: &impl GeoPlace) {
    for (layer, geo) in layers.iter().enumerate() {
        geo.render(layer, place, svg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layers(json: &str) -> Vec<GeoLayer> {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn layers_deserialize_by_kind() {
        let ls = layers(r#"[{"kind":"points","lat":[48.8],"lon":[2.3]},{"kind":"lines","from_lat":[48.8],"from_lon":[2.3],"to_lat":[40.7],"to_lon":[-74.0]}]"#);
        assert!(matches!(ls[0], GeoLayer::Points(_)));
        assert!(matches!(ls[1], GeoLayer::Lines(_)));
    }

    #[test]
    fn a_great_circle_starts_and_ends_on_its_endpoints() {
        let arc = great_circle((48.8, 2.3), (40.7, -74.0));
        assert_eq!(arc.len(), ARC_STEPS + 1);
        assert!((arc[0].0 - 48.8).abs() < 1e-6 && (arc[0].1 - 2.3).abs() < 1e-6);
        let end = arc[ARC_STEPS];
        assert!((end.0 - 40.7).abs() < 1e-6 && (end.1 + 74.0).abs() < 1e-6);
        assert!(arc[ARC_STEPS / 2].0 > 48.8);
    }

    #[test]
    fn push_layers_emits_one_group_per_layer_with_titles() {
        let ls = layers(r#"[{"kind":"points","lat":[48.8,35.7],"lon":[2.3,139.7],"labels":["Paris","Tokyo"]},{"kind":"lines","from_lat":[48.8],"from_lon":[2.3],"to_lat":[35.7],"to_lon":[139.7]}]"#);
        let mut svg = String::new();
        push_layers(&mut svg, &ls, &FlatPlace { width: 1000.0, height: 500.0 });
        assert_eq!(svg.matches("<g class=\"sp-geo-layer\"").count(), 2);
        assert_eq!(svg.matches("<circle").count(), 2);
        assert!(svg.contains("<title>Tokyo</title>"));
        assert_eq!(svg.matches("<path").count(), 1);
    }

    #[test]
    fn a_line_crossing_the_antimeridian_breaks_instead_of_spanning_the_map() {
        let ls = layers(r#"[{"kind":"lines","from_lat":[35.7],"from_lon":[139.7],"to_lat":[37.8],"to_lon":[-122.4]}]"#);
        let mut svg = String::new();
        push_layers(&mut svg, &ls, &FlatPlace { width: 1000.0, height: 500.0 });
        let d = &svg[svg.find("d=\"").unwrap() + 3..];
        assert_eq!(d[..d.find('"').unwrap()].matches('M').count(), 2);
    }
}
