use super::config::LineConfig;
use crate::plot::interaction::{drawn, Drawn, Scale};
use crate::plot::statistical::common::{
    escape_xml, hex6, palette_color, push_b, push_f2, push_i, push_line_runs, truncate, Frame,
    LineStroke, PointScale,
};

#[crate::chart_demo("x_labels=[\"Jan\",\"Feb\",\"Mar\",\"Apr\",\"May\",\"Jun\"], series=[[12,19,15,22,28,24],[8,14,18,16,22,20]], series_names=[\"A\",\"B\"]")]

pub fn render(cfg: &LineConfig) -> String {
    let multi = !cfg.series.is_empty();
    let (n, mx, mn) = if multi {
        let n = cfg.x_labels.len();
        if n == 0 {
            return String::new();
        }
        let mx = cfg
            .series
            .iter()
            .flat_map(|(_, v)| v.iter().copied())
            .filter(|v| v.is_finite())
            .fold(0.0f64, f64::max)
            .max(1.0);
        let mn = cfg
            .series
            .iter()
            .flat_map(|(_, v)| v.iter().copied())
            .filter(|v| v.is_finite())
            .fold(f64::INFINITY, f64::min)
            .min(0.0);
        (n, mx, mn)
    } else {
        let n = cfg.values.len().min(cfg.labels.len());
        if n == 0 {
            return String::new();
        }
        let mx = cfg
            .values
            .iter()
            .cloned()
            .filter(|v| v.is_finite())
            .fold(0.0f64, f64::max)
            .max(1.0);
        let mn = cfg
            .values
            .iter()
            .cloned()
            .filter(|v| v.is_finite())
            .fold(f64::INFINITY, f64::min)
            .min(0.0);
        (n, mx, mn)
    };
    let range = (mx - mn).max(1e-12);

    let legend_w = if multi { 160 } else { 0 };
    let mut f = Frame::new_html(
        cfg.title,
        cfg.width,
        cfg.height,
        56,
        42,
        52,
        legend_w,
        n * 140 + 2048,
    );
    f.open(cfg.title, true);
    f.y_grid(6, mn, mx, cfg.gridlines);
    f.axes(cfg.x_label, cfg.y_label);

    if multi {
        Drawn::scaled(Scale::Up)
            .within(&f)
            .declare(&mut f.buf);
    }

    let scale = PointScale::new(f.pl, f.pw, n);
    let (top, plot_h) = (f.pt, f.ph as f64);
    let y_at = |v: f64| top + ((1.0 - (v - mn) / range) * plot_h) as i32;
    let series_iter: Vec<(String, Vec<f64>)> = if multi {
        cfg.series.to_vec()
    } else {
        vec![(String::new(), cfg.values.to_vec())]
    };

    let r_marker = cfg.marker_size.max(5);

    for (si, (_, vals)) in series_iter.iter().enumerate() {
        let color = if multi {
            palette_color(cfg.palette, si)
        } else {
            cfg.solo_color()
        };
        let hx = hex6(color);

        let mut open = Vec::with_capacity(160);
        push_b(&mut open, b"<polyline");
        drawn::item(&mut open, si);
        push_b(&mut open, b" data-idx=\"");
        push_i(&mut open, si as i32);
        push_b(&mut open, b"\" fill=\"none\" stroke=\"#");
        open.extend_from_slice(&hx);
        push_b(&mut open, b"\" stroke-width=\"");
        push_f2(&mut open, cfg.stroke_width);
        push_b(&mut open, b"\" stroke-opacity=\"0.7\" stroke-linecap=\"round\" stroke-linejoin=\"round\" points=\"");

        push_line_runs(
            &mut f.buf,
            &LineStroke {
                series: si,
                color: &hx,
                open: &open,
            },
            vals,
            n,
            |i, v| (scale.at(i), y_at(v)),
        );

        if cfg.show_points {
            let circ_step = ((n as f64 / 400.0).ceil() as usize).max(1);
            for i in (0..n).step_by(circ_step) {
                let Some(v) = vals.get(i).copied().filter(|v| v.is_finite()) else {
                    continue;
                };

                let xi = scale.at(i);
                let yi = y_at(v);

                push_b(&mut f.buf, b"<circle");
                drawn::item(&mut f.buf, si);
                push_b(&mut f.buf, b" cx=\"");
                push_i(&mut f.buf, xi);
                push_b(&mut f.buf, b"\" cy=\"");
                push_i(&mut f.buf, yi);
                push_b(&mut f.buf, b"\" r=\"");
                push_i(&mut f.buf, r_marker);
                push_b(&mut f.buf, b"\" fill=\"#");
                f.buf.extend_from_slice(&hx);
                push_b(&mut f.buf, b"\" stroke=\"#fff\" stroke-width=\"1.5\"/>");
            }
        }
    }

    let labels_src = if multi { cfg.x_labels } else { cfg.labels };
    let tick_step = ((n as f64 / 12.0).ceil() as usize).max(1);
    for i in (0..n).step_by(tick_step) {
        let xi = scale.at(i);
        push_b(&mut f.buf, b"<text x=\"");
        push_i(&mut f.buf, xi);
        push_b(&mut f.buf, b"\" y=\"");
        push_i(&mut f.buf, f.pt + f.ph + 14);
        push_b(&mut f.buf, b"\" text-anchor=\"middle\" font-family=\"Arial,sans-serif\" font-size=\"9\" fill=\"#6b7280\" class=\"sp-xt\">");
        if let Some(l) = labels_src.get(i) {
            escape_xml(&mut f.buf, truncate(l, 10));
        }
        push_b(&mut f.buf, b"</text>");
    }

    if multi {
        let names: Vec<&str> = cfg.series.iter().map(|(n, _)| n.as_str()).collect();
        f.legend_pos(&names, cfg.palette, cfg.legend_position);
    }
    f.html("[]")
}
