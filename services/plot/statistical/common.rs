pub const PALETTE: &[u32] = &[
    0x636EFA, 0xEF553B, 0x00CC96, 0xAB63FA, 0xFFA15A, 0x19D3F3, 0xFF6692, 0xB6E880, 0xFF97FF,
    0xFECB52,
];

pub const PALETTE_ACCESSIBLE: &[u32] = &[
    0x0072B2, 0xD55E00, 0x009E73, 0xCC79A7, 0xB8720A, 0x6A3D9A, 0x666666, 0x8B4513, 0x9A8B00,
    0xA6183D,
];

#[inline(always)]
pub fn palette_color(custom: &[u32], i: usize) -> u32 {
    let p = if custom.is_empty() { PALETTE } else { custom };
    p[i % p.len()]
}

pub fn lerp_rgb(a: u32, b: u32, t: f64) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ar = ((a >> 16) & 0xFF) as f64;
    let ag = ((a >> 8) & 0xFF) as f64;
    let ab = (a & 0xFF) as f64;
    let br = ((b >> 16) & 0xFF) as f64;
    let bg = ((b >> 8) & 0xFF) as f64;
    let bb = (b & 0xFF) as f64;
    let r = (ar + (br - ar) * t).round() as u32;
    let g = (ag + (bg - ag) * t).round() as u32;
    let bl = (ab + (bb - ab) * t).round() as u32;
    (r << 16) | (g << 8) | bl
}

const MIN_RIGHT_PAD: i32 = 24;

const VIRIDIS_STOPS: &[u32] = &[0x440154, 0x3B528B, 0x21908C, 0x5DC863, 0xFDE725];
const PLASMA_STOPS: &[u32] = &[0x0D0887, 0x6A00A8, 0xB12A90, 0xE16462, 0xFCA636, 0xF0F921];
const INFERNO_STOPS: &[u32] = &[0x000004, 0x420A68, 0x932667, 0xDD513A, 0xFCA50A, 0xFCFFA4];
const MAGMA_STOPS: &[u32] = &[0x000004, 0x3B0F70, 0x8C2981, 0xDE4968, 0xFE9F6D, 0xFCFDBF];
const CIVIDIS_STOPS: &[u32] = &[0x00224E, 0x35446B, 0x666970, 0x958F78, 0xCAB969, 0xFEE838];
const TURBO_STOPS: &[u32] = &[
    0x30123B, 0x4145AB, 0x4675ED, 0x39A2FC, 0x1BCFD4, 0x24EC9F, 0x61FC6C, 0xA4FC3D, 0xD1E834,
    0xF3C63A, 0xFE9B2D, 0xF36315, 0xC92903, 0x7A0403,
];
const RDBU_STOPS: &[u32] = &[
    0x053061, 0x2166AC, 0x4393C3, 0x92C5DE, 0xD1E5F0, 0xF7F7F7, 0xFDDBC7, 0xF4A582, 0xD6604D,
    0xB2182B, 0x67001F,
];
const BLUES_STOPS: &[u32] = &[
    0xF7FBFF, 0xDEEBF7, 0xC6DBEF, 0x9ECAE1, 0x6BAED6, 0x4292C6, 0x2171B5, 0x08519C, 0x08306B,
];
const REDS_STOPS: &[u32] = &[
    0xFFF5F0, 0xFEE0D2, 0xFCBBA1, 0xFC9272, 0xFB6A4A, 0xEF3B2C, 0xCB181D, 0xA50F15, 0x67000D,
];
const GREENS_STOPS: &[u32] = &[
    0xF7FCF5, 0xE5F5E0, 0xC7E9C0, 0xA1D99B, 0x74C476, 0x41AB5D, 0x238B45, 0x006D2C, 0x00441B,
];

const PALETTE_TABLE: &[(&str, &[u32])] = &[
    ("viridis", VIRIDIS_STOPS),
    ("plasma", PLASMA_STOPS),
    ("inferno", INFERNO_STOPS),
    ("magma", MAGMA_STOPS),
    ("cividis", CIVIDIS_STOPS),
    ("turbo", TURBO_STOPS),
    ("rdbu_r", RDBU_STOPS),
    ("rdbu", RDBU_STOPS),
    ("blues", BLUES_STOPS),
    ("reds", REDS_STOPS),
    ("greens", GREENS_STOPS),
];

pub fn colorscale_color(name: &str, t: f64) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let lower = name.to_ascii_lowercase();
    let stops = PALETTE_TABLE
        .iter()
        .find(|(key, _)| *key == lower)
        .map(|(_, stops)| *stops)
        .unwrap_or(VIRIDIS_STOPS);
    if lower == "rdbu_r" {
        return interp_stops(stops, 1.0 - t);
    }
    interp_stops(stops, t)
}

fn interp_stops(stops: &[u32], t: f64) -> u32 {
    let n = stops.len() - 1;
    let p = t * n as f64;
    let i0 = (p.floor() as usize).min(n);
    let i1 = (i0 + 1).min(n);
    let f = p - i0 as f64;
    lerp_rgb(stops[i0], stops[i1], f)
}

pub fn angle_at(index: f64, count: f64, start: f64) -> f64 {
    start + index * 2.0 * std::f64::consts::PI / count
}

pub fn polar_point(cx: f64, cy: f64, angle: f64, r: f64) -> (f64, f64) {
    (cx + r * angle.cos(), cy + r * angle.sin())
}

pub fn wedge_quad(cx: f64, cy: f64, a0: f64, a1: f64, r0: f64, r1: f64) -> [(f64, f64); 4] {
    [
        polar_point(cx, cy, a0, r0),
        polar_point(cx, cy, a0, r1),
        polar_point(cx, cy, a1, r1),
        polar_point(cx, cy, a1, r0),
    ]
}

pub fn oblique_quad(base: (f64, f64), dir: (f64, f64), length: f64, width: f64) -> [(f64, f64); 4] {
    let perp = (-dir.1 * width / 2.0, dir.0 * width / 2.0);
    let tip = (base.0 + dir.0 * length, base.1 + dir.1 * length);
    [
        (base.0 - perp.0, base.1 - perp.1),
        (tip.0 - perp.0, tip.1 - perp.1),
        (tip.0 + perp.0, tip.1 + perp.1),
        (base.0 + perp.0, base.1 + perp.1),
    ]
}

pub fn push_quad_path(buf: &mut Vec<u8>, quad: [(f64, f64); 4]) {
    push_b(buf, b"M");
    push_f2(buf, quad[0].0);
    push_b(buf, b",");
    push_f2(buf, quad[0].1);
    for &(x, y) in &quad[1..] {
        push_b(buf, b" L");
        push_f2(buf, x);
        push_b(buf, b",");
        push_f2(buf, y);
    }
    push_b(buf, b" Z");
}

pub fn push_wedge_path(buf: &mut Vec<u8>, cx: f64, cy: f64, a0: f64, a1: f64, r0: f64, r1: f64) {
    let [(x00, y00), (x01, y01), (x11, y11), (x10, y10)] = wedge_quad(cx, cy, a0, a1, r0, r1);
    push_b(buf, b"M");
    push_f2(buf, x00);
    push_b(buf, b",");
    push_f2(buf, y00);
    push_b(buf, b" L");
    push_f2(buf, x01);
    push_b(buf, b",");
    push_f2(buf, y01);
    push_b(buf, b" L");
    push_f2(buf, x11);
    push_b(buf, b",");
    push_f2(buf, y11);
    push_b(buf, b" L");
    push_f2(buf, x10);
    push_b(buf, b",");
    push_f2(buf, y10);
    push_b(buf, b" Z");
}

pub fn hash01(seed: usize) -> f64 {
    let mut x = seed as u64 ^ 0x9E3779B97F4A7C15;
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58476D1CE4E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D049BB133111EB);
    x ^= x >> 31;
    (x % 1_000_000) as f64 / 1_000_000.0
}

#[macro_export]
macro_rules! chart_config {
    ($name:ident, $dw:expr, $dh:expr;
     struct { $($s:tt)* }
     defaults { $($d:tt)* }) => {
        pub struct $name<'a> {
            pub title: &'a str,
            pub x_label: &'a str,
            pub y_label: &'a str,
            pub gridlines: bool,
            pub sort_order: &'a str,
            pub hover: &'a [crate::html::hover::HoverSlot],
            pub legend_position: &'a str,
            pub width: i32,
            pub height: i32,
            $($s)*
        }
        impl<'a> Default for $name<'a> {
            fn default() -> Self {
                Self {
                    title: "",
                    x_label: "",
                    y_label: "",
                    gridlines: false,
                    sort_order: "none",
                    hover: &[],
                    legend_position: "none",
                    width: $dw,
                    height: $dh,
                    $($d)*
                }
            }
        }
    };
}

pub fn apply_sort(labels: &[String], values: &[f64], order: &str) -> (Vec<String>, Vec<f64>) {
    if order.is_empty() || order == "none" {
        return (labels.to_vec(), values.to_vec());
    }
    let n = labels.len().min(values.len());
    let idx = sort_indices(n, values, labels, order);
    (sorted(&idx, labels), sorted(&idx, values))
}

pub fn apply_sort_groups(
    labels: &[String],
    values: &[f64],
    groups: &[String],
    order: &str,
) -> (Vec<String>, Vec<f64>, Vec<String>) {
    if order.is_empty() || order == "none" {
        return (labels.to_vec(), values.to_vec(), groups.to_vec());
    }
    let n = labels.len().min(values.len()).min(groups.len());
    let idx = sort_indices(n, values, labels, order);
    (
        sorted(&idx, labels),
        sorted(&idx, values),
        sorted(&idx, groups),
    )
}

pub fn sort_indices<L: Ord>(n: usize, vals: &[f64], labels: &[L], order: &str) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..n).collect();
    match order {
        "asc" | "ascending" => idx.sort_by(|&a, &b| {
            vals[a]
                .partial_cmp(&vals[b])
                .unwrap_or(std::cmp::Ordering::Equal)
        }),
        "desc" | "descending" => idx.sort_by(|&a, &b| {
            vals[b]
                .partial_cmp(&vals[a])
                .unwrap_or(std::cmp::Ordering::Equal)
        }),
        "alpha" | "alphabetical" => idx.sort_by(|&a, &b| labels[a].cmp(&labels[b])),
        "alpha_desc" => idx.sort_by(|&a, &b| labels[b].cmp(&labels[a])),
        _ => {}
    }
    idx
}

pub fn sorted<T: Clone>(idx: &[usize], data: &[T]) -> Vec<T> {
    idx.iter().map(|&i| data[i].clone()).collect()
}

pub fn svg_open(buf: &mut Vec<u8>, w: i32, h: i32) {
    push_b(buf, b"<svg xmlns=\"http://www.w3.org/2000/svg\" role=\"group\" width=\"");
    push_i(buf, w);
    push_b(buf, b"\" height=\"");
    push_i(buf, h);
    push_b(buf, b"\" viewBox=\"0 0 ");
    push_i(buf, w);
    push_b(buf, b" ");
    push_i(buf, h);
    push_b(buf, b"\">");
    push_b(
        buf,
        b"<rect class=\"sp-bg\" width=\"100%\" height=\"100%\"/>",
    );
}

pub fn svg_open_rescalable(
    buf: &mut Vec<u8>,
    w: i32,
    h: i32,
    pad_l: i32,
    pad_t: i32,
    plot_w: i32,
    plot_h: i32,
) {
    svg_open_marked(buf, (w, h), (pad_l, pad_t, plot_w, plot_h), "");
}

pub fn svg_open_marked(
    buf: &mut Vec<u8>,
    (w, h): (i32, i32),
    (pad_l, pad_t, plot_w, plot_h): (i32, i32, i32, i32),
    marks: &str,
) {
    push_b(buf, b"<svg xmlns=\"http://www.w3.org/2000/svg\" role=\"group\" width=\"");
    push_i(buf, w);
    push_b(buf, b"\" height=\"");
    push_i(buf, h);
    push_b(buf, b"\" viewBox=\"0 0 ");
    push_i(buf, w);
    push_b(buf, b" ");
    push_i(buf, h);
    push_b(buf, b"\" data-sp=\"");
    push_i(buf, pad_l);
    push_b(buf, b",");
    push_i(buf, pad_t);
    push_b(buf, b",");
    push_i(buf, plot_w);
    push_b(buf, b",");
    push_i(buf, plot_h);
    push_b(buf, b"\"");
    push_b(buf, marks.as_bytes());
    push_b(buf, b">");
    push_b(
        buf,
        b"<rect class=\"sp-bg\" width=\"100%\" height=\"100%\"/>",
    );
}

pub fn svg_title(buf: &mut Vec<u8>, title: &str, cx: i32, y: i32) {
    push_b(buf, b"<title>");
    escape_xml(buf, if title.is_empty() { "Chart" } else { title });
    push_b(buf, b"</title>");
    if title.is_empty() {
        return;
    }
    push_b(buf, b"<text x=\"");
    push_i(buf, cx);
    push_b(buf, b"\" y=\"");
    push_i(buf, y);
    push_b(buf, b"\" text-anchor=\"middle\" font-family=\"-apple-system,Arial,sans-serif\" font-size=\"15\" font-weight=\"700\" fill=\"#1a202c\" class=\"sp-ttl\">");
    escape_xml(buf, title);
    push_b(buf, b"</text>");
}

pub fn svg_axis_lines(buf: &mut Vec<u8>, pad_l: i32, pad_t: i32, plot_w: i32, plot_h: i32) {
    push_b(buf, b"<line x1=\"");
    push_i(buf, pad_l);
    push_b(buf, b"\" y1=\"");
    push_i(buf, pad_t);
    push_b(buf, b"\" x2=\"");
    push_i(buf, pad_l);
    push_b(buf, b"\" y2=\"");
    push_i(buf, pad_t + plot_h);
    push_b(
        buf,
        b"\" stroke=\"#6b7280\" stroke-width=\"1\" class=\"sp-ax-y\"/>",
    );
    push_b(buf, b"<line x1=\"");
    push_i(buf, pad_l);
    push_b(buf, b"\" y1=\"");
    push_i(buf, pad_t + plot_h);
    push_b(buf, b"\" x2=\"");
    push_i(buf, pad_l + plot_w);
    push_b(buf, b"\" y2=\"");
    push_i(buf, pad_t + plot_h);
    push_b(
        buf,
        b"\" stroke=\"#6b7280\" stroke-width=\"1\" class=\"sp-ax-x\"/>",
    );
}

pub fn svg_x_label(buf: &mut Vec<u8>, label: &str, cx: i32, y: i32) {
    if label.is_empty() {
        return;
    }
    push_b(buf, b"<text x=\"");
    push_i(buf, cx);
    push_b(buf, b"\" y=\"");
    push_i(buf, y);
    push_b(buf, b"\" text-anchor=\"middle\" font-family=\"Arial,sans-serif\" font-size=\"10\" fill=\"#6b7280\" class=\"sp-xl\">");
    escape_xml(buf, label);
    push_b(buf, b"</text>");
}

pub fn svg_y_label(buf: &mut Vec<u8>, label: &str, x: i32, pad_t: i32, plot_h: i32) {
    if label.is_empty() {
        return;
    }
    let ym = pad_t + plot_h / 2;
    push_b(buf, b"<text x=\"");
    push_i(buf, x);
    push_b(buf, b"\" y=\"");
    push_i(buf, ym);
    push_b(buf, b"\" text-anchor=\"middle\" font-family=\"Arial,sans-serif\" font-size=\"10\" fill=\"#6b7280\" transform=\"rotate(-90,");
    push_i(buf, x);
    push_b(buf, b",");
    push_i(buf, ym);
    push_b(buf, b")\" class=\"sp-yl\">");
    escape_xml(buf, label);
    push_b(buf, b"</text>");
}

pub fn svg_legend_item(
    buf: &mut Vec<u8>,
    si: i32,
    name: &str,
    color: u32,
    x: i32,
    y: i32,
    max_len: usize,
) {
    if name.is_empty() {
        return;
    }
    let hx = hex6(color);
    push_b(buf, b"<g data-legend=\"1\" tabindex=\"0\" role=\"button\" aria-label=\"");
    escape_xml(buf, truncate(name, max_len));
    push_b(buf, b"\" data-series=\"");
    push_i(buf, si);
    push_b(buf, b"\">");
    push_b(buf, b"<rect x=\"");
    push_i(buf, x);
    push_b(buf, b"\" y=\"");
    push_i(buf, y);
    push_b(buf, b"\" width=\"12\" height=\"12\" rx=\"2\" fill=\"#");
    buf.extend_from_slice(&hx);
    push_b(buf, b"\"/>");
    push_b(buf, b"<text x=\"");
    push_i(buf, x + 16);
    push_b(buf, b"\" y=\"");
    push_i(buf, y + 10);
    push_b(
        buf,
        b"\" font-family=\"Arial,sans-serif\" font-size=\"10\" fill=\"#374151\" data-ink=\"2\">",
    );
    escape_xml(buf, truncate(name, max_len));
    push_b(buf, b"</text></g>");
}

pub fn svg_hgrid(buf: &mut Vec<u8>, x1: i32, x2: i32, y: i32) {
    svg_hgrid_vis(buf, x1, x2, y, true);
}

pub fn svg_hgrid_vis(buf: &mut Vec<u8>, x1: i32, x2: i32, y: i32, visible: bool) {
    push_b(buf, b"<line x1=\"");
    push_i(buf, x1);
    push_b(buf, b"\" y1=\"");
    push_i(buf, y);
    push_b(buf, b"\" x2=\"");
    push_i(buf, x2);
    push_b(buf, b"\" y2=\"");
    push_i(buf, y);
    push_b(
        buf,
        b"\" stroke=\"#6b7280\" stroke-width=\"0.8\" stroke-opacity=\"0.65\" class=\"sp-gl\"",
    );
    if !visible {
        push_b(buf, b" style=\"display:none\"");
    }
    push_b(buf, b"/>");
}

pub fn svg_vgrid(buf: &mut Vec<u8>, x: i32, y1: i32, y2: i32) {
    svg_vgrid_vis(buf, x, y1, y2, true);
}

pub fn svg_vgrid_vis(buf: &mut Vec<u8>, x: i32, y1: i32, y2: i32, visible: bool) {
    push_b(buf, b"<line x1=\"");
    push_i(buf, x);
    push_b(buf, b"\" y1=\"");
    push_i(buf, y1);
    push_b(buf, b"\" x2=\"");
    push_i(buf, x);
    push_b(buf, b"\" y2=\"");
    push_i(buf, y2);
    push_b(
        buf,
        b"\" stroke=\"#6b7280\" stroke-width=\"0.8\" stroke-opacity=\"0.65\" class=\"sp-gl\"",
    );
    if !visible {
        push_b(buf, b" style=\"display:none\"");
    }
    push_b(buf, b"/>");
}

pub fn svg_tick_y(buf: &mut Vec<u8>, x: i32, y: i32, val: f64) {
    push_b(buf, b"<text x=\"");
    push_i(buf, x);
    push_b(buf, b"\" y=\"");
    push_i(buf, y);
    push_b(buf, b"\" text-anchor=\"end\" font-family=\"Arial,sans-serif\" font-size=\"9\" fill=\"#6b7280\" class=\"sp-yt\">");
    if val.abs() >= 1000.0 {
        push_i(buf, val as i32);
    } else {
        push_f2(buf, val);
    }
    push_b(buf, b"</text>");
}

pub fn svg_tick_x(buf: &mut Vec<u8>, x: i32, y: i32, val: f64) {
    push_b(buf, b"<text x=\"");
    push_i(buf, x);
    push_b(buf, b"\" y=\"");
    push_i(buf, y);
    push_b(buf, b"\" text-anchor=\"middle\" font-family=\"Arial,sans-serif\" font-size=\"9\" fill=\"#6b7280\" class=\"sp-xt\">");
    if val >= 10000.0 {
        push_i(buf, (val / 1000.0) as i32);
        push_b(buf, b"k");
    } else if val >= 1000.0 {
        push_i(buf, val as i32);
    } else {
        push_f2(buf, val);
    }
    push_b(buf, b"</text>");
}

#[inline(always)]
pub fn push(buf: &mut Vec<u8>, s: &str) {
    buf.extend_from_slice(s.as_bytes());
}

#[inline(always)]
pub fn push_b(buf: &mut Vec<u8>, b: &[u8]) {
    buf.extend_from_slice(b);
}

pub fn heat_color(t: f64) -> u32 {
    const STOPS: [(f64, f64, f64); 5] = [
        (99.0, 102.0, 241.0),
        (6.0, 182.0, 212.0),
        (34.0, 197.0, 94.0),
        (251.0, 191.0, 36.0),
        (239.0, 68.0, 68.0),
    ];
    let n = STOPS.len() - 1;
    let s = t.clamp(0.0, 1.0) * n as f64;
    let i = (s.floor() as usize).min(n - 1);
    let f = s - i as f64;
    let (r0, g0, b0) = STOPS[i];
    let (r1, g1, b1) = STOPS[i + 1];
    let r = (r0 + (r1 - r0) * f).round() as u32;
    let g = (g0 + (g1 - g0) * f).round() as u32;
    let b = (b0 + (b1 - b0) * f).round() as u32;
    (r << 16) | (g << 8) | b
}

pub fn push_arrowhead(buf: &mut Vec<u8>, tip_x: f64, tip_y: f64, angle: f64, size: f64, color: &[u8]) {
    let spread = 0.5_f64;
    let back = angle + std::f64::consts::PI;
    let (x1, y1) = (tip_x + size * (back - spread).cos(), tip_y + size * (back - spread).sin());
    let (x2, y2) = (tip_x + size * (back + spread).cos(), tip_y + size * (back + spread).sin());
    push_b(buf, b"<polygon points=\"");
    push_f2(buf, tip_x);
    push_b(buf, b",");
    push_f2(buf, tip_y);
    push_b(buf, b" ");
    push_f2(buf, x1);
    push_b(buf, b",");
    push_f2(buf, y1);
    push_b(buf, b" ");
    push_f2(buf, x2);
    push_b(buf, b",");
    push_f2(buf, y2);
    push_b(buf, b"\" fill=\"");
    buf.extend_from_slice(color);
    push_b(buf, b"\"/>");
}

pub fn hex6(c: u32) -> [u8; 6] {
    let h = b"0123456789abcdef";
    [
        h[((c >> 20) & 0xF) as usize],
        h[((c >> 16) & 0xF) as usize],
        h[((c >> 12) & 0xF) as usize],
        h[((c >> 8) & 0xF) as usize],
        h[((c >> 4) & 0xF) as usize],
        h[(c & 0xF) as usize],
    ]
}

#[inline]
pub fn push_hex(buf: &mut Vec<u8>, c: u32) {
    buf.push(b'#');
    buf.extend_from_slice(&hex6(c));
}

pub fn escape_xml(buf: &mut Vec<u8>, s: &str) {
    if !s
        .bytes()
        .any(|b| b == b'&' || b == b'<' || b == b'>' || b == b'"' || b == b'\'')
    {
        buf.extend_from_slice(s.as_bytes());
        return;
    }
    for ch in s.chars() {
        match ch {
            '&' => buf.extend_from_slice(b"&amp;"),
            '<' => buf.extend_from_slice(b"&lt;"),
            '>' => buf.extend_from_slice(b"&gt;"),
            '"' => buf.extend_from_slice(b"&quot;"),
            '\'' => buf.extend_from_slice(b"&#39;"),
            c => {
                let mut tmp = [0u8; 4];
                buf.extend_from_slice(c.encode_utf8(&mut tmp).as_bytes());
            }
        }
    }
}

pub fn escape_xml_s(s: &str) -> String {
    let mut buf = Vec::with_capacity(s.len() + 8);
    escape_xml(&mut buf, s);
    unsafe { String::from_utf8_unchecked(buf) }
}

pub fn truncate(s: &str, max: usize) -> &str {
    if s.len() <= max {
        s
    } else {
        let mut end = max;
        while end > 0 && !s.is_char_boundary(end) {
            end -= 1;
        }
        &s[..end]
    }
}

pub fn format_axis_label(v: f64) -> String {
    if v.is_finite() && v.fract().abs() < 1e-9 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v:.2}")
    }
}

pub fn catmull_rom_path(buf: &mut Vec<u8>, pts: &[(i32, i32)], tension: f64) {
    if pts.len() < 2 {
        return;
    }
    push_b(buf, b"M ");
    push_i(buf, pts[0].0);
    buf.push(b' ');
    push_i(buf, pts[0].1);
    let n = pts.len();
    for i in 0..(n - 1) {
        let p0 = if i == 0 { pts[0] } else { pts[i - 1] };
        let p1 = pts[i];
        let p2 = pts[i + 1];
        let p3 = if i + 2 < n { pts[i + 2] } else { pts[i + 1] };
        let t = tension.clamp(0.0, 1.0) / 6.0;
        let c1x = p1.0 as f64 + (p2.0 - p0.0) as f64 * t;
        let c1y = p1.1 as f64 + (p2.1 - p0.1) as f64 * t;
        let c2x = p2.0 as f64 - (p3.0 - p1.0) as f64 * t;
        let c2y = p2.1 as f64 - (p3.1 - p1.1) as f64 * t;
        push_b(buf, b" C ");
        push_i(buf, c1x as i32);
        buf.push(b' ');
        push_i(buf, c1y as i32);
        buf.push(b' ');
        push_i(buf, c2x as i32);
        buf.push(b' ');
        push_i(buf, c2y as i32);
        buf.push(b' ');
        push_i(buf, p2.0);
        buf.push(b' ');
        push_i(buf, p2.1);
    }
}

pub fn moving_average(values: &[f64], period: usize) -> Vec<f64> {
    let period = period.max(1);
    let n = values.len();
    let mut out = Vec::with_capacity(n);
    let mut sum = 0.0f64;
    for i in 0..n {
        sum += values[i];
        let window = (i + 1).min(period);
        if i >= period {
            sum -= values[i - period];
        }
        out.push(sum / window as f64);
    }
    out
}

pub fn local_maxima_indices(values: &[f64], top_n: usize, min_gap: usize) -> Vec<usize> {
    let n = values.len();
    if n < 3 || top_n == 0 {
        return Vec::new();
    }
    let mut candidates: Vec<usize> = (1..n - 1)
        .filter(|&i| values[i] >= values[i - 1] && values[i] >= values[i + 1])
        .collect();
    candidates.sort_by(|&a, &b| values[b].partial_cmp(&values[a]).unwrap_or(std::cmp::Ordering::Equal));
    let mut picked: Vec<usize> = Vec::with_capacity(top_n);
    for c in candidates {
        if picked.iter().all(|&p| c.abs_diff(p) >= min_gap) {
            picked.push(c);
        }
        if picked.len() >= top_n {
            break;
        }
    }
    picked.sort_unstable();
    picked
}

pub fn draw_point_callout(buf: &mut Vec<u8>, x: i32, y: i32, label: &str, color: u32, dir_up: bool) {
    let hx = hex6(color);
    let leader = 34i32;
    let ly = if dir_up { y - leader } else { y + leader };
    push_b(buf, b"<g class=\"sp-val\">");
    push_b(buf, b"<circle cx=\"");
    push_i(buf, x);
    push_b(buf, b"\" cy=\"");
    push_i(buf, y);
    push_b(buf, b"\" r=\"5\" fill=\"none\" stroke=\"#");
    buf.extend_from_slice(&hx);
    push_b(buf, b"\" stroke-width=\"2\"/>");
    push_b(buf, b"<line x1=\"");
    push_i(buf, x);
    push_b(buf, b"\" y1=\"");
    push_i(buf, y);
    push_b(buf, b"\" x2=\"");
    push_i(buf, x);
    push_b(buf, b"\" y2=\"");
    push_i(buf, ly);
    push_b(buf, b"\" stroke=\"#");
    buf.extend_from_slice(&hx);
    push_b(buf, b"\" stroke-width=\"1.4\"/>");
    let text_y = if dir_up { ly - 8 } else { ly + 16 };
    push_b(buf, b"<text x=\"");
    push_i(buf, x);
    push_b(buf, b"\" y=\"");
    push_i(buf, text_y);
    push_b(buf, b"\" text-anchor=\"middle\" font-family=\"Arial,sans-serif\" font-weight=\"700\" font-size=\"11\" fill=\"#");
    buf.extend_from_slice(&hx);
    push_b(buf, b"\">");
    escape_xml(buf, label);
    push_b(buf, b"</text>");
    push_b(buf, b"</g>");
}

pub fn share_weights(values: &[f64]) -> Vec<f64> {
    if values.iter().any(|v| *v > 0.0) {
        return values.to_vec();
    }

    vec![1.0; values.len()]
}

pub fn widen_lone_point(x_labels: &mut Vec<String>, series: &mut [(String, Vec<f64>)]) {
    if x_labels.len() != 1 {
        return;
    }

    x_labels.push(String::new());

    for (_, values) in series.iter_mut() {
        values.truncate(1);
        values.extend_from_within(..);
    }
}

pub fn widen_axes<T: Clone>(axes: &mut Vec<String>, rows: &mut [Vec<T>], fewest: usize) {
    let own = axes.len();

    if own == 0 || own >= fewest {
        return;
    }

    let copies = fewest.div_ceil(own);

    axes.resize(own * copies, String::new());

    for row in rows.iter_mut().filter(|row| row.len() >= own) {
        row.truncate(own);

        let shown = row.clone();

        for _ in 1..copies {
            row.extend_from_slice(&shown);
        }
    }
}

pub fn pair_lone_series(series: &mut Vec<(String, Vec<f64>)>) {
    if series.len() == 1 {
        series.extend_from_within(..);
    }
}

pub fn finite_runs(values: &[f64], n: usize) -> Vec<std::ops::Range<usize>> {
    let shown = &values[..n.min(values.len())];
    let mut runs = Vec::new();
    let mut start = None;

    for (i, v) in shown.iter().enumerate() {
        match (v.is_finite(), start) {
            (true, None) => start = Some(i),
            (false, Some(first)) => {
                runs.push(first..i);
                start = None;
            }
            _ => {}
        }
    }

    if let Some(first) = start {
        runs.push(first..shown.len());
    }

    runs
}

#[derive(Clone, Copy)]
pub struct PointScale {
    left: i32,
    step: f64,
}

impl PointScale {
    pub fn new(left: i32, width: i32, n: usize) -> Self {
        let inset = if n == 1 { width / 2 } else { 0 };

        Self {
            left: left + inset,
            step: width as f64 / n.saturating_sub(1).max(1) as f64,
        }
    }

    pub fn at(&self, i: usize) -> i32 {
        self.left + (i as f64 * self.step) as i32
    }
}

const LONE_POINT_RADIUS: i32 = 4;

pub fn push_lone_point(buf: &mut Vec<u8>, series: usize, x: i32, y: i32, color: &[u8; 6]) {
    push_b(buf, b"<circle data-series=\"");
    push_i(buf, series as i32);
    push_b(buf, b"\" cx=\"");
    push_i(buf, x);
    push_b(buf, b"\" cy=\"");
    push_i(buf, y);
    push_b(buf, b"\" r=\"");
    push_i(buf, LONE_POINT_RADIUS);
    push_b(buf, b"\" fill=\"#");
    buf.extend_from_slice(color);
    push_b(buf, b"\"/>");
}

pub struct LineStroke<'a> {
    pub series: usize,
    pub color: &'a [u8; 6],
    pub open: &'a [u8],
}

pub fn push_line_runs(
    buf: &mut Vec<u8>,
    stroke: &LineStroke,
    values: &[f64],
    n: usize,
    at: impl Fn(usize, f64) -> (i32, i32),
) {
    for run in finite_runs(values, n) {
        if run.len() == 1 {
            let (x, y) = at(run.start, values[run.start]);

            push_lone_point(buf, stroke.series, x, y, stroke.color);
            continue;
        }

        buf.extend_from_slice(stroke.open);

        for i in run.clone() {
            let (x, y) = at(i, values[i]);

            if i > run.start {
                buf.push(b' ');
            }

            push_i(buf, x);
            buf.push(b',');
            push_i(buf, y);
        }

        push_b(buf, b"\"/>");
    }
}

pub fn write_f2(buf: &mut Vec<u8>, v: f64) {
    let s = format!("{:.2}", v);
    buf.extend_from_slice(s.as_bytes());
}

pub fn write_f1(buf: &mut Vec<u8>, v: f64) {
    let s = format!("{:.1}", v);
    buf.extend_from_slice(s.as_bytes());
}

#[inline]
pub fn write_i(buf: &mut Vec<u8>, v: i32) {
    let s = itoa_i32(v);
    buf.extend_from_slice(s.as_bytes());
}

#[inline(always)]
pub fn push_i(buf: &mut Vec<u8>, mut n: i32) {
    if n < 0 {
        buf.push(b'-');
        n = -n;
    }
    if n == 0 {
        buf.push(b'0');
        return;
    }
    let mut d = [0u8; 10];
    let mut len = 0;
    while n > 0 {
        d[len] = (n % 10) as u8 + b'0';
        n /= 10;
        len += 1;
    }
    for &b in d[..len].iter().rev() {
        buf.push(b);
    }
}

#[inline(always)]
pub fn hundredths(v: f64) -> (bool, u64) {
    (v < 0.0, (v.abs() * 100.0 + 0.5) as u64)
}

#[inline(always)]
pub fn push_f2(buf: &mut Vec<u8>, v: f64) {
    let (neg, vi) = hundredths(v);
    let whole = vi / 100;
    let frac = vi % 100;
    if neg {
        buf.push(b'-');
    }
    let mut d = [0u8; 20];
    let mut len = 0;
    let mut w = whole;
    if w == 0 {
        d[0] = b'0';
        len = 1;
    } else {
        while w > 0 {
            d[len] = (w % 10) as u8 + b'0';
            w /= 10;
            len += 1;
        }
    }
    for &b in d[..len].iter().rev() {
        buf.push(b);
    }
    buf.push(b'.');
    buf.push((frac / 10) as u8 + b'0');
    buf.push((frac % 10) as u8 + b'0');
}

pub fn push_f2_trim(buf: &mut Vec<u8>, v: f64) {
    let start = buf.len();

    push_f2(buf, v);

    while buf.len() > start && buf.last() == Some(&b'0') {
        buf.pop();
    }

    if buf.last() == Some(&b'.') {
        buf.pop();
    }

    if &buf[start..] == b"-0" {
        buf.remove(start);
    }
}

pub fn push_value_label(buf: &mut Vec<u8>, v: f64) {
    let thousands = v / 1000.0;

    if v < 1000.0 {
        push_f2_trim(buf, v);
    } else if thousands >= 10.0 {
        push_i(buf, thousands as i32);
        push_b(buf, b"k");
    } else {
        push_f2_trim(buf, thousands);
        push_b(buf, b"k");
    }
}

fn itoa_i32(mut n: i32) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let neg = n < 0;
    if neg {
        n = -n;
    }
    let mut digits = [0u8; 11];
    let mut pos = 11;
    while n > 0 {
        pos -= 1;
        digits[pos] = (n % 10) as u8 + b'0';
        n /= 10;
    }
    if neg {
        pos -= 1;
        digits[pos] = b'-';
    }
    String::from_utf8_lossy(&digits[pos..]).to_string()
}

pub fn lerp_color(t: f64, low: u32, mid: u32, high: u32) -> u32 {
    let (ca, cb, u) = if t <= 0.5 {
        (low, mid, t * 2.0)
    } else {
        (mid, high, (t - 0.5) * 2.0)
    };
    let lerp_ch = |shift: u32| -> u32 {
        let a = (ca >> shift) & 0xFF;
        let b = (cb >> shift) & 0xFF;
        (a as f64 + (b as f64 - a as f64) * u) as u32
    };
    (lerp_ch(16) << 16) | (lerp_ch(8) << 8) | lerp_ch(0)
}

pub struct Frame {
    pub buf: Vec<u8>,
    pub w: i32,
    pub h: i32,
    pub pl: i32,
    pub pt: i32,
    pub pw: i32,
    pub ph: i32,
    pub hid: u64,
}

impl Frame {
    #[inline]
    pub fn new(w: i32, h: i32, pl: i32, pt: i32, pb: i32, pr: i32, cap: usize) -> Self {
        Self {
            buf: Vec::with_capacity(cap),
            w,
            h,
            pl,
            pt,
            pw: w - pl - pr.max(MIN_RIGHT_PAD),
            ph: h - pt - pb,
            hid: 0,
        }
    }

    pub fn open(&mut self, title: &str, rescalable: bool) {
        if rescalable {
            svg_open_rescalable(
                &mut self.buf,
                self.w,
                self.h,
                self.pl,
                self.pt,
                self.pw,
                self.ph,
            );
        } else {
            svg_open(&mut self.buf, self.w, self.h);
        }
        svg_title(&mut self.buf, title, self.pl + self.pw / 2, 26);
    }

    pub fn y_grid(&mut self, n: i32, y_min: f64, y_max: f64, grid: bool) {
        let rng = y_max - y_min;
        for i in 0..=n {
            let f = i as f64 / n as f64;
            let y = self.pt + ((1.0 - f) * self.ph as f64) as i32;
            let v = y_min + f * rng;
            if i > 0 {
                svg_hgrid_vis(&mut self.buf, self.pl, self.pl + self.pw, y, grid);
            }
            svg_tick_y(&mut self.buf, self.pl - 4, y + 4, v);
        }
    }

    /// Y-grid + ticks with CSS classes sp-gl / sp-yt for spRescale
    pub fn y_grid_rc(&mut self, n: i32, y_min: f64, y_max: f64, grid: bool) {
        let rng = y_max - y_min;
        for i in 0..=n {
            let f = i as f64 / n as f64;
            let y = self.pt + ((1.0 - f) * self.ph as f64) as i32;
            let v = y_min + f * rng;
            if i > 0 {
                push_b(&mut self.buf, b"<line x1=\"");
                push_i(&mut self.buf, self.pl);
                push_b(&mut self.buf, b"\" y1=\"");
                push_i(&mut self.buf, y);
                push_b(&mut self.buf, b"\" x2=\"");
                push_i(&mut self.buf, self.pl + self.pw);
                push_b(&mut self.buf, b"\" y2=\"");
                push_i(&mut self.buf, y);
                push_b(
                    &mut self.buf,
                    b"\" stroke=\"#e2e8f0\" stroke-width=\".5\" class=\"sp-gl\"",
                );
                if !grid {
                    push_b(&mut self.buf, b" style=\"display:none\"");
                }
                push_b(&mut self.buf, b"/>");
            }
            push_b(&mut self.buf, b"<text x=\"");
            push_i(&mut self.buf, self.pl - 4);
            push_b(&mut self.buf, b"\" y=\"");
            push_i(&mut self.buf, y + 3);
            push_b(&mut self.buf, b"\" text-anchor=\"end\" font-family=\"Arial,sans-serif\" font-size=\"9\" fill=\"#6b7280\" class=\"sp-yt\">");
            push_f2(&mut self.buf, v);
            push_b(&mut self.buf, b"</text>");
        }
    }

    pub fn y_grid_int(&mut self, n: i32, max_count: f64, grid: bool) {
        for i in 0..=n {
            let f = i as f64 / n as f64;
            let y = self.pt + ((1.0 - f) * self.ph as f64) as i32;
            let v = (f * max_count).round() as i32;
            if i > 0 {
                svg_hgrid_vis(&mut self.buf, self.pl, self.pl + self.pw, y, grid);
            }
            push_b(&mut self.buf, b"<text x=\"");
            push_i(&mut self.buf, self.pl - 4);
            push_b(&mut self.buf, b"\" y=\"");
            push_i(&mut self.buf, y + 3);
            push_b(&mut self.buf, b"\" text-anchor=\"end\" font-family=\"Arial,sans-serif\" font-size=\"9\" fill=\"#6b7280\" class=\"sp-yt\">");
            push_i(&mut self.buf, v);
            push_b(&mut self.buf, b"</text>");
        }
    }

    pub fn x_grid(&mut self, n: i32, x_min: f64, x_max: f64, grid: bool) {
        let rng = x_max - x_min;
        for i in 0..=n {
            let f = i as f64 / n as f64;
            let x = self.pl + (f * self.pw as f64) as i32;
            let v = x_min + f * rng;
            if i > 0 {
                svg_vgrid_vis(&mut self.buf, x, self.pt, self.pt + self.ph, grid);
            }
            svg_tick_x(&mut self.buf, x, self.pt + self.ph + 14, v);
        }
    }

    pub fn axes(&mut self, xl: &str, yl: &str) {
        svg_axis_lines(&mut self.buf, self.pl, self.pt, self.pw, self.ph);
        svg_x_label(&mut self.buf, xl, self.pl + self.pw / 2, self.h - 4);
        svg_y_label(&mut self.buf, yl, 14, self.pt, self.ph);
    }

    pub fn legend(&mut self, names: &[&str], palette: &[u32], x: i32) {
        for (i, name) in names.iter().enumerate() {
            svg_legend_item(
                &mut self.buf,
                i as i32,
                name,
                palette_color(palette, i),
                x,
                self.pt + i as i32 * 22,
                14,
            );
        }
    }

    pub fn legend_pos(&mut self, names: &[&str], palette: &[u32], pos: &str) {
        if pos.is_empty() || pos == "none" {
            return;
        }
        let n = names.len() as i32;
        let (x, y_start, anchor) = match pos {
            "left" | "top-left" => (self.pl + 8, self.pt + 4, "start"),
            "bottom-left" => (self.pl + 8, self.pt + self.ph - n * 22, "start"),
            "bottom" | "bottom-right" => (self.pl + self.pw - 4, self.pt + self.ph - n * 22, "end"),
            "top" | "top-right" => (self.pl + self.pw - 4, self.pt + 4, "end"),
            _ => (self.pl + self.pw + 14, self.pt, "start"),
        };
        let _ = anchor;
        for (i, name) in names.iter().enumerate() {
            svg_legend_item(
                &mut self.buf,
                i as i32,
                name,
                palette_color(palette, i),
                x,
                y_start + i as i32 * 22,
                14,
            );
        }
    }

    pub fn svg(mut self) -> String {
        push_b(&mut self.buf, b"</svg>");
        unsafe { String::from_utf8_unchecked(self.buf) }
    }

    pub fn html(mut self, hover_json: &str) -> String {
        push_b(&mut self.buf, b"</svg>");
        crate::html::hover::html_suffix(&mut self.buf, self.hid, hover_json);
        unsafe { String::from_utf8_unchecked(self.buf) }
    }

    pub fn new_html(
        title: &str,
        w: i32,
        h: i32,
        pl: i32,
        pt: i32,
        pb: i32,
        pr: i32,
        cap: usize,
    ) -> Self {
        let hid = crate::html::hover::html_id();
        let mut buf = Vec::with_capacity(cap + 14_000);
        crate::html::hover::html_prefix(&mut buf, title, hid);
        Self {
            buf,
            w,
            h,
            pl,
            pt,
            pw: w - pl - pr.max(MIN_RIGHT_PAD),
            ph: h - pt - pb,
            hid,
        }
    }
}

#[cfg(test)]
mod accessible_palette_tests {
    use super::PALETTE_ACCESSIBLE;

    fn srgb_to_linear(c: f64) -> f64 {
        if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    }

    fn luminance(hex: u32) -> f64 {
        let r = srgb_to_linear(((hex >> 16) & 0xFF) as f64 / 255.0);
        let g = srgb_to_linear(((hex >> 8) & 0xFF) as f64 / 255.0);
        let b = srgb_to_linear((hex & 0xFF) as f64 / 255.0);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    fn contrast(a: u32, b: u32) -> f64 {
        let (la, lb) = (luminance(a), luminance(b));
        let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn every_accessible_palette_color_meets_wcag_non_text_contrast_against_white() {
        for &c in PALETTE_ACCESSIBLE {
            let ratio = contrast(c, 0xFFFFFF);
            assert!(ratio >= 3.0, "color #{c:06X} has contrast {ratio:.2}:1 against white, below WCAG 1.4.11's 3:1 minimum");
        }
    }

    #[test]
    fn accessible_palette_has_ten_distinct_colors() {
        let mut seen = std::collections::HashSet::new();
        for &c in PALETTE_ACCESSIBLE {
            assert!(seen.insert(c), "duplicate color #{c:06X} in accessible palette");
        }
        assert_eq!(PALETTE_ACCESSIBLE.len(), 10);
    }
}

#[cfg(test)]
mod svg_legend_item_tests {
    use super::svg_legend_item;

    #[test]
    fn renders_visible_by_default_so_static_exports_that_never_run_the_click_to_toggle_js_still_show_it() {
        let mut buf = Vec::new();
        svg_legend_item(&mut buf, 0, "Nord", 0x636efa, 10, 10, 18);
        let s = String::from_utf8(buf).unwrap();
        assert!(s.contains("data-legend=\"1\""));
        assert!(!s.contains("display:none"), "the legend item must not be hidden by default: a headless SVG rasterizer (used for every GIF/video export) never runs the JS that would otherwise reveal it, got: {s}");
        assert!(s.contains("Nord"));
    }

    #[test]
    fn skips_entirely_for_an_empty_name() {
        let mut buf = Vec::new();
        svg_legend_item(&mut buf, 0, "", 0x636efa, 10, 10, 18);
        assert!(buf.is_empty());
    }
}

#[cfg(test)]
mod format_axis_label_tests {
    use super::format_axis_label;

    #[test]
    fn renders_whole_numbers_without_a_decimal_point() {
        assert_eq!(format_axis_label(2010.0), "2010");
        assert_eq!(format_axis_label(-3.0), "-3");
    }

    #[test]
    fn keeps_two_decimals_for_a_fractional_value() {
        assert_eq!(format_axis_label(2010.5), "2010.50");
    }
}

#[cfg(test)]
mod truncate_tests {
    use super::truncate;

    #[test]
    fn truncate_does_not_panic_when_max_falls_inside_a_multibyte_char() {
        let s = "日本語<script>🎉&\"'";
        let out = truncate(s, 18);
        assert!(out.len() <= 18);
        assert!(s.starts_with(out));
    }

    #[test]
    fn truncate_leaves_short_strings_untouched() {
        assert_eq!(truncate("abc", 10), "abc");
    }

    #[test]
    fn truncate_cuts_ascii_at_exact_byte_offset() {
        assert_eq!(truncate("abcdefgh", 3), "abc");
    }
}

#[cfg(test)]
mod value_label_tests {
    use super::{push_f2_trim, push_value_label};

    fn render(write: fn(&mut Vec<u8>, f64), v: f64) -> String {
        let mut buf = Vec::new();

        write(&mut buf, v);

        String::from_utf8(buf).unwrap()
    }

    #[test]
    fn whole_numbers_have_no_decimals() {
        let cases = [(12.0, "12"), (0.0, "0"), (-4.0, "-4"), (-0.001, "0")];

        for (value, expected) in cases {
            assert_eq!(render(push_f2_trim, value), expected);
        }
    }

    #[test]
    fn fractions_keep_only_the_digits_they_need() {
        let cases = [(7.5, "7.5"), (3.14159, "3.14"), (0.05, "0.05"), (2.999, "3")];

        for (value, expected) in cases {
            assert_eq!(render(push_f2_trim, value), expected);
        }
    }

    #[test]
    fn value_labels_shorten_thousands() {
        let cases = [(950.0, "950"), (1500.0, "1.5k"), (2000.0, "2k"), (42_000.0, "42k")];

        for (value, expected) in cases {
            assert_eq!(render(push_value_label, value), expected);
        }
    }
}
