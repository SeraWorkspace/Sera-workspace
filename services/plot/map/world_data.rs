use super::svg_parser::{parse_world_svg, CountryShape};
use std::sync::OnceLock;

const SVG_WIDTH: f32 = 1009.6727;
const SVG_HEIGHT: f32 = 665.96301;
pub const GEO_MIN_LON: f64 = -169.110266;
pub const GEO_MAX_LAT: f64 = 83.600842;
pub const GEO_MAX_LON: f64 = 190.486279;
pub const GEO_MIN_LAT: f64 = -58.508473;

static COUNTRIES: OnceLock<Vec<CountryShape>> = OnceLock::new();

fn get_countries() -> &'static Vec<CountryShape> {
    COUNTRIES.get_or_init(|| {
        let svg = crate::plot::map::regions::pack::map_asset("world/world");
        parse_world_svg(&svg)
    })
}

pub fn lookup_country(key: &str) -> Option<&'static CountryShape> {
    let countries = get_countries();
    let key_upper = key.to_uppercase();
    countries
        .iter()
        .find(|c| c.id == key_upper || c.name.eq_ignore_ascii_case(key))
}

pub fn all_countries() -> &'static [CountryShape] {
    get_countries()
}

pub fn normalized_polygons(shape: &CountryShape) -> Vec<Vec<[f32; 2]>> {
    shape
        .polygons
        .iter()
        .map(|poly| {
            poly.iter()
                .map(|[x, y]| [x / SVG_WIDTH, y / SVG_HEIGHT])
                .collect()
        })
        .collect()
}

fn mercator_y(lat: f64) -> f64 {
    (std::f64::consts::FRAC_PI_4 + lat.clamp(-85.0, 85.0).to_radians() / 2.0).tan().ln()
}

pub fn svg_to_latlon(sx: f32, sy: f32) -> (f64, f64) {
    let nx = sx as f64 / SVG_WIDTH as f64;
    let ny = sy as f64 / SVG_HEIGHT as f64;
    let lon = GEO_MIN_LON + nx * (GEO_MAX_LON - GEO_MIN_LON);
    let (top, bottom) = (mercator_y(GEO_MAX_LAT), mercator_y(GEO_MIN_LAT));
    let lat = (top - ny * (top - bottom)).sinh().atan().to_degrees();
    (lat, lon)
}

pub fn latlon_to_normalized(lat: f64, lon: f64) -> (f32, f32) {
    let nx = (lon - GEO_MIN_LON) / (GEO_MAX_LON - GEO_MIN_LON);
    let (top, bottom) = (mercator_y(GEO_MAX_LAT), mercator_y(GEO_MIN_LAT));
    let ny = (top - mercator_y(lat)) / (top - bottom);
    (nx as f32, ny as f32)
}

pub fn polygon_centroid(poly: &[[f32; 2]]) -> [f32; 2] {
    if poly.is_empty() {
        return [0.0, 0.0];
    }
    let mut sx: f64 = 0.0;
    let mut sy: f64 = 0.0;
    for p in poly {
        sx += p[0] as f64;
        sy += p[1] as f64;
    }
    let n = poly.len() as f64;
    [(sx / n) as f32, (sy / n) as f32]
}

pub fn shape_centroid(shape: &CountryShape) -> [f32; 2] {
    let mut best_poly: Option<&Vec<[f32; 2]>> = None;
    let mut best_len = 0;
    for poly in &shape.polygons {
        if poly.len() > best_len {
            best_len = poly.len();
            best_poly = Some(poly);
        }
    }
    match best_poly {
        Some(poly) => polygon_centroid(poly),
        None => [0.0, 0.0],
    }
}

const REGION_MAP: &[(&str, &[&str])] = &[
    (
        "Africa",
        &[
            "DZ", "AO", "BJ", "BW", "BF", "BI", "CV", "CM", "CF", "TD", "KM", "CG", "CD", "CI",
            "DJ", "EG", "GQ", "ER", "SZ", "ET", "GA", "GM", "GH", "GN", "GW", "KE", "LS", "LR",
            "LY", "MG", "MW", "ML", "MR", "MU", "MA", "MZ", "NA", "NE", "NG", "RW", "ST", "SN",
            "SC", "SL", "SO", "ZA", "SS", "SD", "TZ", "TG", "TN", "UG", "ZM", "ZW",
        ],
    ),
    (
        "Europe",
        &[
            "AL", "AD", "AT", "BY", "BE", "BA", "BG", "HR", "CY", "CZ", "DK", "EE", "FI", "FR",
            "DE", "GR", "HU", "IS", "IE", "IT", "XK", "LV", "LI", "LT", "LU", "MT", "MD", "MC",
            "ME", "NL", "MK", "NO", "PL", "PT", "RO", "RU", "SM", "RS", "SK", "SI", "ES", "SE",
            "CH", "UA", "GB", "VA",
        ],
    ),
    (
        "Asia",
        &[
            "AF", "AM", "AZ", "BH", "BD", "BT", "BN", "KH", "CN", "GE", "IN", "ID", "IR", "IQ",
            "IL", "JP", "JO", "KZ", "KW", "KG", "LA", "LB", "MY", "MV", "MN", "MM", "NP", "KP",
            "OM", "PK", "PS", "PH", "QA", "SA", "SG", "KR", "LK", "SY", "TW", "TJ", "TH", "TL",
            "TR", "TM", "AE", "UZ", "VN", "YE",
        ],
    ),
    (
        "Americas",
        &[
            "AG", "AR", "BS", "BB", "BZ", "BO", "BR", "CA", "CL", "CO", "CR", "CU", "DM", "DO",
            "EC", "SV", "GD", "GT", "GY", "HT", "HN", "JM", "MX", "NI", "PA", "PY", "PE", "KN",
            "LC", "VC", "SR", "TT", "US", "UY", "VE",
        ],
    ),
    (
        "Oceania",
        &[
            "AU", "FJ", "KI", "MH", "FM", "NR", "NZ", "PW", "PG", "WS", "SB", "TO", "TV", "VU",
        ],
    ),
    (
        "European Union",
        &[
            "AT", "BE", "BG", "HR", "CY", "CZ", "DK", "EE", "FI", "FR", "DE", "GR", "HU", "IE",
            "IT", "LV", "LT", "LU", "MT", "NL", "PL", "PT", "RO", "SK", "SI", "ES", "SE",
        ],
    ),
    ("G7", &["CA", "FR", "DE", "IT", "JP", "GB", "US"]),
    (
        "G20",
        &[
            "AR", "AU", "BR", "CA", "CN", "FR", "DE", "IN", "ID", "IT", "JP", "KR", "MX", "RU",
            "SA", "ZA", "TR", "GB", "US",
        ],
    ),
    ("ASEAN", &["BN", "KH", "ID", "LA", "MY", "MM", "PH", "SG", "TH", "VN"]),
    ("BRICS", &["BR", "RU", "IN", "CN", "ZA"]),
    ("Nordic", &["DK", "FI", "IS", "NO", "SE"]),
    (
        "Middle East",
        &[
            "BH", "CY", "EG", "IR", "IQ", "IL", "JO", "KW", "LB", "OM", "PS", "QA", "SA", "SY",
            "TR", "AE", "YE",
        ],
    ),
];

pub fn region_groups() -> &'static [(&'static str, &'static [&'static str])] {
    REGION_MAP
}

pub fn countries_in_region(region: &str) -> Vec<&'static str> {
    let r = region.to_lowercase();
    for (name, codes) in REGION_MAP {
        if name.to_lowercase() == r {
            return codes.iter().map(|s| *s).collect();
        }
    }
    Vec::new()
}

pub fn point_in_polygon(px: f32, py: f32, poly: &[[f32; 2]]) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = (poly[i][0], poly[i][1]);
        let (xj, yj) = (poly[j][0], poly[j][1]);
        if ((yi > py) != (yj > py)) && (px < (xj - xi) * (py - yi) / (yj - yi) + xi) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

pub fn hit_test_country(nx: f32, ny: f32, shape: &CountryShape) -> bool {
    let polys = normalized_polygons(shape);
    for poly in &polys {
        if point_in_polygon(nx, ny, poly) {
            return true;
        }
    }
    false
}

pub fn detect_hovered_country(
    mouse_nx: f32,
    mouse_ny: f32,
    labels: &[String],
    visible_indices: &[usize],
) -> Option<usize> {
    let mut label_map: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for &idx in visible_indices {
        if idx < labels.len() {
            label_map.insert(labels[idx].to_uppercase(), idx);
        }
    }

    for shape in all_countries() {
        let entry = label_map
            .get(&shape.id)
            .or_else(|| label_map.get(&shape.name.to_uppercase()));
        if let Some(&idx) = entry {
            if hit_test_country(mouse_nx, mouse_ny, shape) {
                return Some(idx);
            }
        }
    }
    None
}

pub fn all_regions() -> Vec<&'static str> {
    vec!["Africa", "Europe", "Asia", "Americas", "Oceania"]
}

pub fn region_for_country(code: &str) -> Option<&'static str> {
    let code_upper = code.to_uppercase();
    for region in all_regions() {
        let codes = countries_in_region(region);
        if codes.iter().any(|c| c.to_uppercase() == code_upper) {
            return Some(region);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitals_land_inside_their_own_country_on_the_mercator_svg() {
        for (code, lat, lon) in [("FR", 48.85, 2.35), ("EG", 30.04, 31.24), ("AU", -33.87, 151.21), ("IS", 64.9, -18.6), ("BR", -15.79, -47.88), ("NO", 59.91, 10.75)] {
            let (nx, ny) = latlon_to_normalized(lat, lon);
            assert!(hit_test_country(nx, ny, lookup_country(code).unwrap()), "{code}");
        }
    }

    #[test]
    fn svg_to_latlon_inverts_latlon_to_normalized() {
        for (lat, lon) in [(48.85, 2.35), (-33.87, 151.21), (0.0, 0.0), (70.0, -40.0)] {
            let (nx, ny) = latlon_to_normalized(lat, lon);
            let (back_lat, back_lon) = svg_to_latlon(nx * SVG_WIDTH, ny * SVG_HEIGHT);
            assert!((back_lat - lat).abs() < 1e-3 && (back_lon - lon).abs() < 1e-3);
        }
    }
}
