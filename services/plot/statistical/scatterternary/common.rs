use super::config::ScatterTernaryConfig;
use crate::html::hover::{build_chart_html, slots_to_json};
use crate::plot::statistical::common::{escape_xml, push_b, push_f2, push_i};

const TICKS: [f64; 4] = [0.2, 0.4, 0.6, 0.8];
const TICK_GAP: f64 = 6.0;
const H: f64 = 0.866_025_403_784_438_6;

pub struct Layout {
    pub ox: f64,
    pub oy: f64,
    pub side: f64,
    pub mins: [f64; 3],
}

impl Layout {
    fn span(&self) -> f64 {
        1.0 - self.mins.iter().sum::<f64>()
    }

    pub fn fractions(&self, a: f64, b: f64, c: f64) -> [f64; 3] {
        let total = (a + b + c).max(1e-12);
        let span = self.span();
        [(a / total - self.mins[0]) / span, (b / total - self.mins[1]) / span, (c / total - self.mins[2]) / span]
    }

    pub fn inside(&self, a: f64, b: f64, c: f64) -> bool {
        self.fractions(a, b, c).iter().all(|f| *f >= -1e-9)
    }

    pub fn display(&self, fa: f64, fb: f64) -> (f64, f64) {
        (self.ox + (0.5 * fa + fb) * self.side, self.oy - fa * H * self.side)
    }

    pub fn tick(&self, axis: usize, k: f64) -> String {
        let pct = (self.mins[axis] + k * self.span()) * 100.0;
        if (pct - pct.round()).abs() < 0.05 { format!("{pct:.0}%") } else { format!("{pct:.1}%") }
    }
}

fn axis_mins(cfg: &ScatterTernaryConfig) -> [f64; 3] {
    let mins = [cfg.a_min, cfg.b_min, cfg.c_min].map(|m| if m.is_finite() { m.max(0.0) } else { 0.0 });
    if mins.iter().sum::<f64>() < 0.95 { mins } else { [0.0; 3] }
}

pub struct Prepared {
    pub n: usize,
    pub layout: Layout,
}

pub fn prepare(cfg: &ScatterTernaryConfig) -> Option<Prepared> {
    let n = cfg.a_values.len().min(cfg.b_values.len()).min(cfg.c_values.len());
    if n == 0 {
        return None;
    }
    let title_h = if cfg.title.is_empty() { 10.0 } else { 40.0 };
    let pad = 64.0;
    let avail_w = cfg.width as f64 - pad * 2.0;
    let avail_h = cfg.height as f64 - title_h - pad;
    let side = avail_w.min(avail_h / H);
    let ox = (cfg.width as f64 - side) / 2.0;
    let oy = title_h + side * H;
    Some(Prepared {
        n,
        layout: Layout { ox, oy, side, mins: axis_mins(cfg) },
    })
}

pub fn tri_point(l: &Layout, a: f64, b: f64, c: f64) -> (f64, f64) {
    let [fa, fb, _] = l.fractions(a, b, c);
    l.display(fa, fb)
}

pub fn open_svg(buf: &mut Vec<u8>, cfg: &ScatterTernaryConfig) {
    push_b(buf, b"<svg xmlns=\"http://www.w3.org/2000/svg\" role=\"group\" width=\"");
    push_i(buf, cfg.width);
    push_b(buf, b"\" height=\"");
    push_i(buf, cfg.height);
    push_b(buf, b"\" viewBox=\"0 0 ");
    push_i(buf, cfg.width);
    push_b(buf, b" ");
    push_i(buf, cfg.height);
    push_b(buf, b"\">");
    push_b(buf, b"<rect class=\"sp-bg\" width=\"100%\" height=\"100%\"/>");
    if !cfg.title.is_empty() {
        push_b(buf, b"<text x=\"");
        push_i(buf, cfg.width / 2);
        push_b(buf, b"\" y=\"22\" text-anchor=\"middle\" font-family=\"-apple-system,Arial,sans-serif\" font-size=\"15\" font-weight=\"700\" fill=\"#1a202c\">");
        escape_xml(buf, cfg.title);
        push_b(buf, b"</text>");
    }
}

pub fn triangle_outline(buf: &mut Vec<u8>, l: &Layout) {
    let (tx, ty) = l.display(1.0, 0.0);
    push_b(buf, b"<polygon points=\"");
    push_f2(buf, tx);
    push_b(buf, b",");
    push_f2(buf, ty);
    push_b(buf, b" ");
    push_f2(buf, l.ox + l.side);
    push_b(buf, b",");
    push_f2(buf, l.oy);
    push_b(buf, b" ");
    push_f2(buf, l.ox);
    push_b(buf, b",");
    push_f2(buf, l.oy);
    push_b(buf, b"\" fill=\"none\" stroke=\"#334155\" stroke-width=\"1.4\"/>");
}

pub fn gridlines(buf: &mut Vec<u8>, l: &Layout) {
    for &k in &TICKS {
        let segs = [
            (l.display(k, 0.0), l.display(k, 1.0 - k)),
            (l.display(1.0 - k, k), l.display(0.0, k)),
            (l.display(1.0 - k, 0.0), l.display(0.0, 1.0 - k)),
        ];
        for ((x1, y1), (x2, y2)) in segs {
            push_b(buf, b"<line x1=\"");
            push_f2(buf, x1);
            push_b(buf, b"\" y1=\"");
            push_f2(buf, y1);
            push_b(buf, b"\" x2=\"");
            push_f2(buf, x2);
            push_b(buf, b"\" y2=\"");
            push_f2(buf, y2);
            push_b(buf, b"\" stroke=\"#e2e8f0\" stroke-width=\"0.6\"/>");
        }
    }
}

pub fn ticks(buf: &mut Vec<u8>, l: &Layout) {
    for &k in &TICKS {
        let marks = [
            (l.display(k, 1.0 - k), TICK_GAP, 3.5, "start", l.tick(0, k)),
            (l.display(0.0, k), 0.0, 14.0, "middle", l.tick(1, k)),
            (l.display(1.0 - k, 0.0), -TICK_GAP, 3.5, "end", l.tick(2, k)),
        ];
        for ((x, y), dx, dy, anchor, text) in marks {
            push_b(buf, b"<text class=\"sp-tick\" x=\"");
            push_f2(buf, x + dx);
            push_b(buf, b"\" y=\"");
            push_f2(buf, y + dy);
            push_b(buf, b"\" text-anchor=\"");
            push_b(buf, anchor.as_bytes());
            push_b(buf, b"\" font-family=\"Arial,sans-serif\" font-size=\"9.5\" fill=\"#64748b\">");
            push_b(buf, text.as_bytes());
            push_b(buf, b"</text>");
        }
    }
}

pub fn axis_labels(buf: &mut Vec<u8>, l: &Layout, cfg: &ScatterTernaryConfig) {
    ticks(buf, l);
    let (tx, ty) = l.display(1.0, 0.0);
    let ty = ty - 10.0;
    push_b(buf, b"<text x=\"");
    push_f2(buf, tx);
    push_b(buf, b"\" y=\"");
    push_f2(buf, ty);
    push_b(
        buf,
        b"\" text-anchor=\"middle\" font-family=\"Arial,sans-serif\" font-size=\"12\" font-weight=\"600\" fill=\"#334155\">",
    );
    escape_xml(buf, cfg.a_label);
    push_b(buf, b"</text>");

    push_b(buf, b"<text x=\"");
    push_f2(buf, l.ox + l.side + 8.0);
    push_b(buf, b"\" y=\"");
    push_f2(buf, l.oy + 18.0);
    push_b(
        buf,
        b"\" text-anchor=\"start\" font-family=\"Arial,sans-serif\" font-size=\"12\" font-weight=\"600\" fill=\"#334155\">",
    );
    escape_xml(buf, cfg.b_label);
    push_b(buf, b"</text>");

    push_b(buf, b"<text x=\"");
    push_f2(buf, l.ox - 8.0);
    push_b(buf, b"\" y=\"");
    push_f2(buf, l.oy + 18.0);
    push_b(
        buf,
        b"\" text-anchor=\"end\" font-family=\"Arial,sans-serif\" font-size=\"12\" font-weight=\"600\" fill=\"#334155\">",
    );
    escape_xml(buf, cfg.c_label);
    push_b(buf, b"</text>");
}

pub fn finalize(mut buf: Vec<u8>, cfg: &ScatterTernaryConfig) -> String {
    push_b(&mut buf, b"</svg>");
    let svg = unsafe { String::from_utf8_unchecked(buf) };
    build_chart_html(cfg.title, &svg, &slots_to_json(cfg.hover))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(mins: [f64; 3]) -> Layout {
        Layout { ox: 0.0, oy: 100.0, side: 100.0, mins }
    }

    #[test]
    fn axis_minimums_stretch_the_remaining_span_onto_the_full_triangle() {
        let l = layout([0.2, 0.1, 0.1]);
        let [fa, fb, fc] = l.fractions(0.8, 0.1, 0.1);
        assert!((fa - 1.0).abs() < 1e-9 && fb.abs() < 1e-9 && fc.abs() < 1e-9);
        assert!(!l.inside(0.1, 0.45, 0.45));
    }

    #[test]
    fn ticks_read_in_percent_of_the_original_composition() {
        assert_eq!(layout([0.0; 3]).tick(0, 0.4), "40%");
        assert_eq!(layout([0.2, 0.1, 0.1]).tick(0, 0.5), "50%");
        assert_eq!(layout([0.25, 0.0, 0.0]).tick(0, 0.2), "40%");
    }

    #[test]
    fn minimums_that_leave_no_span_are_ignored() {
        let cfg = ScatterTernaryConfig { a_min: 0.6, b_min: 0.5, a_values: &[1.0], b_values: &[1.0], c_values: &[1.0], ..ScatterTernaryConfig::default() };
        assert_eq!(prepare(&cfg).unwrap().layout.mins, [0.0; 3]);
    }

    #[test]
    fn every_variant_prints_twelve_tick_labels() {
        use super::super::{render_scatter_ternary_html, ScatterTernaryVariant};
        for &variant in ScatterTernaryVariant::all() {
            let cfg = ScatterTernaryConfig { variant, a_values: &[0.6, 0.2, 0.2], b_values: &[0.2, 0.6, 0.2], c_values: &[0.2, 0.2, 0.6], ..ScatterTernaryConfig::default() };
            assert_eq!(render_scatter_ternary_html(&cfg).matches("sp-tick").count(), 12, "{variant:?}");
        }
    }
}
