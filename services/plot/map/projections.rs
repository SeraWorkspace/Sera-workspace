use crate::plot::map::svg_parser::CountryShape;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Projection {
    Orthographic,
    Polar,
    Equirectangular,
    Mercator,
    NaturalEarth,
    Robinson,
    EqualEarth,
    Albers,
}

const MERCATOR_LAT_LIMIT: f64 = 85.0;
const ALBERS_PARALLELS: (f64, f64) = (29.5, 45.5);
const ALBERS_CENTER: (f64, f64) = (37.5, -96.0);
const ROBINSON: [(f64, f64); 19] = [
    (1.0000, 0.0000), (0.9986, 0.0620), (0.9954, 0.1240), (0.9900, 0.1860), (0.9822, 0.2480),
    (0.9730, 0.3100), (0.9600, 0.3720), (0.9427, 0.4340), (0.9216, 0.4958), (0.8962, 0.5571),
    (0.8679, 0.6176), (0.8350, 0.6769), (0.7986, 0.7346), (0.7597, 0.7903), (0.7186, 0.8435),
    (0.6732, 0.8936), (0.6213, 0.9394), (0.5722, 0.9761), (0.5322, 1.0000),
];

pub struct Named(
    pub &'static str,
    pub &'static [&'static str],
    pub Projection,
);

pub const PROJECTIONS: [Named; 8] = [
    Named("orthographic", &["globe", "sphere"], Projection::Orthographic),
    Named("polar", &["azimuthal", "pole"], Projection::Polar),
    Named(
        "equirectangular",
        &["plate_carree", "flat", "latlon"],
        Projection::Equirectangular,
    ),
    Named("mercator", &["web_mercator"], Projection::Mercator),
    Named("natural_earth", &["naturalearth"], Projection::NaturalEarth),
    Named("robinson", &[], Projection::Robinson),
    Named("equal_earth", &["equalearth"], Projection::EqualEarth),
    Named(
        "albers",
        &["albers_usa", "conic", "conic_equal_area"],
        Projection::Albers,
    ),
];

impl Projection {
    pub fn from_key(key: &str) -> Option<Self> {
        let key = key.trim().to_lowercase();

        PROJECTIONS
            .iter()
            .find(|Named(name, aliases, _)| *name == key || aliases.contains(&key.as_str()))
            .map(|Named(_, _, projection)| *projection)
    }

    pub fn project(&self, lat: f64, lon: f64, center_lat: f64, center_lon: f64) -> Option<(f64, f64)> {
        match self {
            Projection::Orthographic => orthographic(lat, lon, center_lat, center_lon),
            Projection::Polar => polar(lat, lon, center_lat, center_lon),
            Projection::Albers => Some(albers(lat, lon, center_lat, center_lon)),
            flat => {
                let (phi, lam) = (lat.to_radians(), wrap_lon(lon - center_lon).to_radians());
                Some(match flat {
                    Projection::Mercator => (lam, phi.clamp(-MERCATOR_LAT_LIMIT.to_radians(), MERCATOR_LAT_LIMIT.to_radians()).tan().asinh()),
                    Projection::NaturalEarth => natural_earth(phi, lam),
                    Projection::Robinson => robinson(phi, lam),
                    Projection::EqualEarth => equal_earth(phi, lam),
                    _ => (lam, phi),
                })
            }
        }
    }

    pub fn draws_disc(&self) -> bool {
        matches!(self, Projection::Orthographic)
    }

    pub fn default_center(&self) -> (f64, f64) {
        match self {
            Projection::Albers => ALBERS_CENTER,
            _ => (0.0, 0.0),
        }
    }

    fn seam(&self) -> bool {
        !matches!(self, Projection::Orthographic | Projection::Polar | Projection::Albers)
    }
}

fn wrap_lon(lon: f64) -> f64 {
    (lon + 180.0).rem_euclid(360.0) - 180.0
}

const SEAM_EDGE: f64 = 179.999;

fn seamless(ring: &[(f64, f64)], center_lon: f64) -> Vec<(f64, f64)> {
    let mut unwrapped: Vec<f64> = Vec::with_capacity(ring.len());
    for &(_, lon) in ring {
        let rel = lon - center_lon;
        let next = match unwrapped.last() {
            Some(&prev) => prev + wrap_lon(rel - prev),
            None => wrap_lon(rel),
        };
        unwrapped.push(next);
    }
    let mean = unwrapped.iter().sum::<f64>() / unwrapped.len().max(1) as f64;
    let shift = mean - wrap_lon(mean);
    ring.iter().zip(unwrapped).map(|(&(lat, _), rel)| (lat, center_lon + (rel - shift).clamp(-SEAM_EDGE, SEAM_EDGE))).collect()
}

fn natural_earth(phi: f64, lam: f64) -> (f64, f64) {
    let p2 = phi * phi;
    let p4 = p2 * p2;
    let x = lam * (0.870700 - 0.131979 * p2 + p4 * (-0.013791 + p4 * p2 * (0.003971 - 0.001529 * p2)));
    let y = phi * (1.007226 + p2 * (0.015085 + p4 * (-0.044475 + 0.028874 * p2 - 0.005916 * p4)));
    (x, y)
}

fn robinson(phi: f64, lam: f64) -> (f64, f64) {
    let deg = phi.to_degrees().abs().min(90.0);
    let i = ((deg / 5.0).floor() as usize).min(ROBINSON.len() - 2);
    let t = (deg - i as f64 * 5.0) / 5.0;
    let (x0, y0) = ROBINSON[i];
    let (x1, y1) = ROBINSON[i + 1];
    let (px, py) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
    (0.8487 * px * lam, 1.3523 * py * phi.signum())
}

fn equal_earth(phi: f64, lam: f64) -> (f64, f64) {
    let (a1, a2, a3, a4) = (1.340264, -0.081106, 0.000893, 0.003796);
    let m = 3f64.sqrt() / 2.0;
    let th = (m * phi.sin()).asin();
    let (t2, t6) = (th * th, th.powi(6));
    let x = 2.0 * 3f64.sqrt() * lam * th.cos() / (3.0 * (9.0 * a4 * t6 * t2 + 7.0 * a3 * t6 + 3.0 * a2 * t2 + a1));
    let y = th * (a1 + a2 * t2 + t6 * (a3 + a4 * t2));
    (x, y)
}

fn albers(lat: f64, lon: f64, center_lat: f64, center_lon: f64) -> (f64, f64) {
    let (p1, p2) = (ALBERS_PARALLELS.0.to_radians(), ALBERS_PARALLELS.1.to_radians());
    let n = (p1.sin() + p2.sin()) / 2.0;
    let c = p1.cos().powi(2) + 2.0 * n * p1.sin();
    let rho = |phi: f64| (c - 2.0 * n * phi.sin()).max(0.0).sqrt() / n;
    let rho0 = rho(center_lat.to_radians());
    let r = rho(lat.to_radians());
    let theta = n * wrap_lon(lon - center_lon).to_radians();
    (r * theta.sin(), rho0 - r * theta.cos())
}

fn orthographic(lat: f64, lon: f64, center_lat: f64, center_lon: f64) -> Option<(f64, f64)> {
    let lat = lat.to_radians();
    let lon = lon.to_radians();
    let lat0 = center_lat.to_radians();
    let lon0 = center_lon.to_radians();
    let cos_c = lat0.sin() * lat.sin() + lat0.cos() * lat.cos() * (lon - lon0).cos();
    if cos_c < 0.0 {
        return None;
    }
    let x = lat.cos() * (lon - lon0).sin();
    let y = lat0.cos() * lat.sin() - lat0.sin() * lat.cos() * (lon - lon0).cos();
    Some((x, y))
}

fn polar(lat: f64, lon: f64, center_lat: f64, center_lon: f64) -> Option<(f64, f64)> {
    let lat = lat.to_radians();
    let lon = lon.to_radians();
    let lat0 = center_lat.to_radians();
    let lon0 = center_lon.to_radians();
    let cos_c = (lat0.sin() * lat.sin() + lat0.cos() * lat.cos() * (lon - lon0).cos()).clamp(-1.0, 1.0);
    let c = cos_c.acos();
    if c > 155f64.to_radians() {
        return None;
    }
    let k = if c < 1e-9 { 0.0 } else { c / c.sin() };
    let x = k * lat.cos() * (lon - lon0).sin();
    let y = k * (lat0.cos() * lat.sin() - lat0.sin() * lat.cos() * (lon - lon0).cos());
    Some((x, y))
}

pub fn project_shapes<'a>(
    shapes: &[&'a CountryShape],
    to_latlon: fn(f32, f32) -> (f64, f64),
    projection: Projection,
    center_lat: f64,
    center_lon: f64,
) -> Vec<(usize, Vec<Vec<[f64; 2]>>)> {
    let mut out: Vec<(usize, Vec<Vec<[f64; 2]>>)> = Vec::with_capacity(shapes.len());
    for (i, shape) in shapes.iter().enumerate() {
        let mut shape_polys: Vec<Vec<[f64; 2]>> = Vec::with_capacity(shape.polygons.len());
        for poly in &shape.polygons {
            let ring: Vec<(f64, f64)> = poly.iter().map(|&[x, y]| to_latlon(x, y)).collect();
            let ring = if projection.seam() { seamless(&ring, center_lon) } else { ring };
            let projected: Option<Vec<[f64; 2]>> = ring.iter().map(|&(lat, lon)| projection.project(lat, lon, center_lat, center_lon).map(|(px, py)| [px, py])).collect();
            if let Some(projected) = projected.filter(|p| p.len() >= 3) {
                shape_polys.push(projected);
            }
        }
        if !shape_polys.is_empty() {
            out.push((i, shape_polys));
        }
    }
    out
}

pub struct DiscBounds {
    pub cx: f64,
    pub cy: f64,
    pub radius: f64,
}

pub struct ProjectionTransform {
    dcx: f64,
    dcy: f64,
    scale: f64,
    ox: f64,
    oy: f64,
}

impl ProjectionTransform {
    pub fn apply(&self, x: f64, y: f64) -> [f32; 2] {
        [(self.ox + (x - self.dcx) * self.scale) as f32, (self.oy - (y - self.dcy) * self.scale) as f32]
    }

    pub fn disc(&self) -> DiscBounds {
        DiscBounds { cx: self.ox, cy: self.oy, radius: self.scale }
    }
}

pub fn normalize_projected(
    raw: &[(usize, Vec<Vec<[f64; 2]>>)],
    width: i32,
    height: i32,
    margin: f64,
) -> (Vec<(usize, Vec<Vec<[f32; 2]>>)>, DiscBounds) {
    let (transform, out) = fit_and_apply(raw, width, height, margin);
    (out, transform.disc())
}

pub fn project_and_fit(
    raw: &[(usize, Vec<Vec<[f64; 2]>>)],
    width: i32,
    height: i32,
    margin: f64,
) -> (ProjectionTransform, Vec<(usize, Vec<Vec<[f32; 2]>>)>) {
    fit_and_apply(raw, width, height, margin)
}

pub fn fit_transform(raw: &[(usize, Vec<Vec<[f64; 2]>>)], width: i32, height: i32, margin: f64) -> ProjectionTransform {
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for (_, polys) in raw {
        for poly in polys {
            for &[x, y] in poly {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
        }
    }
    if !min_x.is_finite() {
        return ProjectionTransform { dcx: 0.0, dcy: 0.0, scale: 0.0, ox: width as f64 / 2.0, oy: height as f64 / 2.0 };
    }
    let scale = (width as f64 * margin / (max_x - min_x).max(1e-9)).min(height as f64 * margin / (max_y - min_y).max(1e-9));
    ProjectionTransform {
        dcx: (min_x + max_x) / 2.0,
        dcy: (min_y + max_y) / 2.0,
        scale,
        ox: width as f64 / 2.0,
        oy: height as f64 / 2.0,
    }
}

fn fit_and_apply(
    raw: &[(usize, Vec<Vec<[f64; 2]>>)],
    width: i32,
    height: i32,
    margin: f64,
) -> (ProjectionTransform, Vec<(usize, Vec<Vec<[f32; 2]>>)>) {
    let transform = fit_transform(raw, width, height, margin);
    let out = raw
        .iter()
        .map(|(i, polys)| {
            let out_polys = polys.iter().map(|poly| poly.iter().map(|&[x, y]| transform.apply(x, y)).collect()).collect();
            (*i, out_polys)
        })
        .collect();
    (transform, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orthographic_centered_on_a_point_maps_it_to_the_origin() {
        let (x, y) = orthographic(10.0, 20.0, 10.0, 20.0).expect("center point must be visible");
        assert!(x.abs() < 1e-9, "x={x}");
        assert!(y.abs() < 1e-9, "y={y}");
    }

    #[test]
    fn orthographic_hides_the_antipodal_point() {
        assert!(orthographic(0.0, 180.0, 0.0, 0.0).is_none());
    }

    #[test]
    fn orthographic_keeps_a_point_ninety_degrees_away() {
        assert!(orthographic(0.0, 90.0, 0.0, 0.0).is_some());
    }

    #[test]
    fn polar_centered_on_the_pole_maps_it_to_the_origin() {
        let (x, y) = polar(90.0, 0.0, 90.0, 0.0).expect("pole must project");
        assert!(x.abs() < 1e-6 && y.abs() < 1e-6, "x={x} y={y}");
    }

    #[test]
    fn polar_excludes_points_near_the_antipode() {
        assert!(polar(-89.0, 0.0, 90.0, 0.0).is_none());
    }

    #[test]
    fn projection_from_key_resolves_known_aliases() {
        assert!(Projection::from_key("globe") == Some(Projection::Orthographic));
        assert!(Projection::from_key("pole") == Some(Projection::Polar));
        assert!(Projection::from_key("mercator") == Some(Projection::Mercator));
        assert!(Projection::from_key("albers_usa") == Some(Projection::Albers));
        assert!(Projection::from_key("nope").is_none());
    }

    #[test]
    fn normalize_projected_centers_a_single_point_on_the_canvas_middle() {
        let raw = vec![(0usize, vec![vec![[1.0, 1.0], [1.0, 1.0], [1.0, 1.0]]])];
        let (out, disc) = normalize_projected(&raw, 400, 300, 0.9);
        let poly = &out[0].1[0];
        assert!((poly[0][0] - 200.0).abs() < 1.0);
        assert!((poly[0][1] - 150.0).abs() < 1.0);
        assert!(disc.radius >= 0.0);
    }

    #[test]
    fn flat_projections_keep_the_equator_and_prime_meridian_at_the_origin() {
        for p in [Projection::Equirectangular, Projection::Mercator, Projection::NaturalEarth, Projection::Robinson, Projection::EqualEarth] {
            let (x, y) = p.project(0.0, 0.0, 0.0, 0.0).unwrap();
            assert!(x.abs() < 1e-9 && y.abs() < 1e-9);
            let (xe, _) = p.project(0.0, 90.0, 0.0, 0.0).unwrap();
            let (xw, _) = p.project(0.0, -90.0, 0.0, 0.0).unwrap();
            assert!(xe > 0.0 && (xe + xw).abs() < 1e-9);
            let (_, yn) = p.project(60.0, 0.0, 0.0, 0.0).unwrap();
            assert!(yn > 0.0);
        }
    }

    #[test]
    fn pseudo_cylindrical_meridians_converge_towards_the_poles() {
        for p in [Projection::NaturalEarth, Projection::Robinson, Projection::EqualEarth] {
            let (x_eq, _) = p.project(0.0, 170.0, 0.0, 0.0).unwrap();
            let (x_hi, _) = p.project(80.0, 170.0, 0.0, 0.0).unwrap();
            assert!(x_hi < x_eq);
        }
    }

    #[test]
    fn mercator_stretches_high_latitudes_and_stays_finite_at_the_pole() {
        let (_, y45) = Projection::Mercator.project(45.0, 0.0, 0.0, 0.0).unwrap();
        let (_, y90) = Projection::Mercator.project(90.0, 0.0, 0.0, 0.0).unwrap();
        assert!(y45 > 45f64.to_radians() && y90.is_finite());
    }

    #[test]
    fn albers_puts_its_center_at_the_origin_and_north_up() {
        let (lat, lon) = Projection::Albers.default_center();
        let (x, y) = Projection::Albers.project(lat, lon, lat, lon).unwrap();
        assert!(x.abs() < 1e-9 && y.abs() < 1e-9);
        let (_, yn) = Projection::Albers.project(lat + 5.0, lon, lat, lon).unwrap();
        assert!(yn > 0.0);
    }

    #[test]
    fn a_ring_crossing_the_seam_stays_whole_and_is_pressed_onto_the_edge() {
        assert_eq!(wrap_lon(190.0), -170.0);
        let ring = seamless(&[(60.0, 170.0), (60.0, 190.0), (70.0, -170.0), (70.0, 160.0)], 0.0);
        assert_eq!(ring.len(), 4);
        assert!(ring.iter().all(|&(_, lon)| (150.0..=SEAM_EDGE).contains(&lon)));
        let xs: Vec<f64> = ring.iter().map(|&(lat, lon)| Projection::Equirectangular.project(lat, lon, 0.0, 0.0).unwrap().0).collect();
        assert!(xs.windows(2).all(|w| (w[0] - w[1]).abs() < 0.5));
    }

    #[test]
    fn russia_survives_every_seam_projection() {
        let russia = crate::plot::map::world_data::lookup_country("RU").unwrap();
        for p in [Projection::Equirectangular, Projection::Mercator, Projection::NaturalEarth, Projection::Robinson, Projection::EqualEarth] {
            let raw = project_shapes(&[russia], crate::plot::map::world_data::svg_to_latlon, p, 0.0, 0.0);
            let points: usize = raw.iter().flat_map(|(_, ps)| ps.iter().map(Vec::len)).sum();
            let total: usize = russia.polygons.iter().map(Vec::len).sum();
            assert_eq!(points, total, "{p:?}");
        }
    }
}
