use super::common::{
    arc_path, color_for, comparison_tick, finalize, label_text, open_svg, prepare_with, value_text,
};
use super::config::GaugeConfig;
use crate::plot::statistical::common::{push_b, push_f2};

#[crate::chart_demo("value=72, min_val=0, max_val=100, label=\"Score\"")]

pub fn render(cfg: &GaugeConfig) -> String {
    let p = prepare_with(cfg, 0.55, 0.36);
    let mut b = Vec::<u8>::with_capacity(4096);
    open_svg(&mut b, cfg);
    draw(&mut b, cfg, &p);
    finalize(b, cfg)
}

pub fn draw(b: &mut Vec<u8>, cfg: &GaugeConfig, p: &super::common::Prepared) {
    let start_a: f64 = std::f64::consts::PI + std::f64::consts::PI / 4.0;
    let total = std::f64::consts::PI * 1.5;
    for i in 0..p.thresholds.len() {
        let f0 = p.thresholds[i].0;
        let f1 = if i + 1 < p.thresholds.len() {
            p.thresholds[i + 1].0
        } else {
            1.0
        };
        let a0 = start_a - f0 * total;
        let a1 = start_a - f1 * total;
        arc_path(
            b,
            p.cx,
            p.cy,
            p.radius,
            a0,
            a1,
            p.thresholds[i].1,
            p.arc_w,
            0.22,
        );
    }
    if p.frac > 0.001 {
        let a_end = start_a - p.frac * total;
        let col = color_for(&p, p.frac);
        arc_path(
            b,
            p.cx,
            p.cy,
            p.radius,
            start_a,
            a_end,
            col,
            p.arc_w + 2.0,
            1.0,
        );
    }
    comparison_tick(b, cfg, p, start_a, total);
    value_text(b, cfg, p.cx, p.cy + 8.0, 30);
    label_text(b, cfg, p.cx, p.cy + 30.0);
    push_b(b, b"<text x=\"");
    push_f2(b, p.cx - p.radius * 0.78);
    push_b(b, b"\" y=\"");
    push_f2(b, p.cy + p.radius * 0.85);
    push_b(b, b"\" text-anchor=\"middle\" font-family=\"Arial,sans-serif\" font-size=\"10\" fill=\"#94a3b8\">");
    let s = format!("{:.0}", cfg.min_val);
    b.extend_from_slice(s.as_bytes());
    push_b(b, b"</text>");
    push_b(b, b"<text x=\"");
    push_f2(b, p.cx + p.radius * 0.78);
    push_b(b, b"\" y=\"");
    push_f2(b, p.cy + p.radius * 0.85);
    push_b(b, b"\" text-anchor=\"middle\" font-family=\"Arial,sans-serif\" font-size=\"10\" fill=\"#94a3b8\">");
    let s = format!("{:.0}", cfg.max_val);
    b.extend_from_slice(s.as_bytes());
    push_b(b, b"</text>");
}
