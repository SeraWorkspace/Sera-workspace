use super::config::LineConfig;
use crate::plot::statistical::common::{
    catmull_rom_path, escape_xml, finite_runs, hex6, push_b, push_f2, push_i, push_lone_point, truncate,
    Frame, PointScale,
};

#[crate::chart_demo(
    "x_labels=[\"Jan\",\"Feb\",\"Mar\",\"Apr\",\"May\",\"Jun\"], values=[12,19,15,22,28,24]"
)]

pub fn render(cfg: &LineConfig) -> String {
    let n = cfg.values.len().min(cfg.labels.len());
    if n == 0 {
        return String::new();
    }
    let max_val = cfg
        .values
        .iter()
        .cloned()
        .filter(|v| v.is_finite())
        .fold(0.0f64, f64::max)
        .max(1.0);
    let min_val = cfg
        .values
        .iter()
        .cloned()
        .filter(|v| v.is_finite())
        .fold(f64::INFINITY, f64::min)
        .min(0.0);
    let range = (max_val - min_val).max(1e-12);

    let mut f = Frame::new_html(
        cfg.title,
        cfg.width,
        cfg.height,
        56,
        42,
        52,
        0,
        n * 100 + 2048,
    );
    f.open(cfg.title, true);
    f.y_grid(6, min_val, max_val, cfg.gridlines);
    f.axes(cfg.x_label, cfg.y_label);

    let scale = PointScale::new(f.pl, f.pw, n);
    let color = cfg.solo_color();
    let hx = hex6(color);
    let runs: Vec<Vec<(i32, i32)>> = finite_runs(cfg.values, n)
        .into_iter()
        .map(|run| {
            run.map(|i| {
                let frac = (cfg.values[i] - min_val) / range;

                (scale.at(i), f.pt + ((1.0 - frac) * f.ph as f64) as i32)
            })
            .collect()
        })
        .collect();

    for pts in &runs {
        if let [(x, y)] = pts[..] {
            push_lone_point(&mut f.buf, 0, x, y, &hx);
            continue;
        }

        push_b(&mut f.buf, b"<path data-idx=\"0\" fill=\"none\" stroke=\"#");
        f.buf.extend_from_slice(&hx);
        push_b(&mut f.buf, b"\" stroke-width=\"");
        push_f2(&mut f.buf, cfg.stroke_width);
        push_b(
            &mut f.buf,
            b"\" stroke-linecap=\"round\" stroke-linejoin=\"round\" d=\"",
        );
        catmull_rom_path(&mut f.buf, pts, cfg.spline_tension);
        push_b(&mut f.buf, b"\"/>");
    }

    if cfg.show_points {
        for &(xi, yi) in runs.iter().flatten() {
            push_b(&mut f.buf, b"<circle cx=\"");
            push_i(&mut f.buf, xi);
            push_b(&mut f.buf, b"\" cy=\"");
            push_i(&mut f.buf, yi);
            push_b(&mut f.buf, b"\" r=\"");
            push_i(&mut f.buf, cfg.marker_size);
            push_b(&mut f.buf, b"\" fill=\"#");
            f.buf.extend_from_slice(&hx);
            push_b(&mut f.buf, b"\" stroke=\"#fff\" stroke-width=\"1\"/>");
        }
    }

    let tick_step = ((n as f64 / 12.0).ceil() as usize).max(1);
    for i in (0..n).step_by(tick_step) {
        let xi = scale.at(i);
        push_b(&mut f.buf, b"<text x=\"");
        push_i(&mut f.buf, xi);
        push_b(&mut f.buf, b"\" y=\"");
        push_i(&mut f.buf, f.pt + f.ph + 14);
        push_b(&mut f.buf, b"\" text-anchor=\"middle\" font-family=\"Arial,sans-serif\" font-size=\"9\" fill=\"#6b7280\" class=\"sp-xt\">");
        escape_xml(&mut f.buf, truncate(&cfg.labels[i], 10));
        push_b(&mut f.buf, b"</text>");
    }

    f.html("[]")
}
