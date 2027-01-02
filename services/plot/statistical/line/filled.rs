use super::config::LineConfig;
use crate::plot::interaction::{drawn, Drawn, Flow, Pile, Scale};
use crate::plot::statistical::common::{
    escape_xml, finite_runs, hex6, palette_color, push_b, push_f2, push_i, push_lone_point, truncate,
    Frame, PointScale,
};

#[crate::chart_demo(
    "x_labels=[\"Jan\",\"Feb\",\"Mar\",\"Apr\",\"May\",\"Jun\"], values=[12,19,15,22,28,24]"
)]

pub fn render(cfg: &LineConfig) -> String {
    let multi = !cfg.series.is_empty();
    let (n, max_val, min_val) = if multi {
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
    let range = (max_val - min_val).max(1e-12);

    let legend_w = if multi { 160 } else { 0 };
    let mut f = Frame::new_html(
        cfg.title,
        cfg.width,
        cfg.height,
        56,
        42,
        52,
        legend_w,
        n * 120 + 2048,
    );
    f.open(cfg.title, true);
    f.y_grid(6, min_val, max_val, cfg.gridlines);
    f.axes(cfg.x_label, cfg.y_label);

    if multi && cfg.stack_fill {
        Flow::new(Pile::Stack)
            .rows(6)
            .within(&f)
            .declare(&mut f.buf);
    } else if multi {
        Drawn::scaled(Scale::Up)
            .within(&f)
            .declare(&mut f.buf);
    }

    let scale = PointScale::new(f.pl, f.pw, n);
    let baseline_y = f.pt + ((1.0 - (0.0 - min_val) / range) * f.ph as f64) as i32;
    let opa = (cfg.fill_opacity.clamp(0.0, 1.0) * 100.0) as i32;

    let series_iter: Vec<(String, Vec<f64>)> = if multi {
        cfg.series.to_vec()
    } else {
        let color = cfg.solo_color();
        let _ = color;
        vec![(String::new(), cfg.values.to_vec())]
    };

    let mut prev_top: Vec<i32> = vec![baseline_y; n];

    for (si, (_, vals)) in series_iter.iter().enumerate() {
        let color = if multi {
            palette_color(cfg.palette, si)
        } else {
            cfg.solo_color()
        };
        let hx = hex6(color);

        let tops: Vec<i32> = (0..n)
            .map(|i| {
                let v = vals.get(i).copied().filter(|v| v.is_finite()).unwrap_or(0.0);

                if cfg.stack_fill {
                    return prev_top[i] - ((v / range) * f.ph as f64) as i32;
                }

                f.pt + ((1.0 - (v - min_val) / range) * f.ph as f64) as i32
            })
            .collect();
        let base_at = |i: usize| if cfg.stack_fill { prev_top[i] } else { baseline_y };
        let runs = if cfg.stack_fill {
            vec![0..n]
        } else {
            finite_runs(vals, n)
        };

        if cfg.stack_fill {
            Flow::trace(&mut f.buf, si, (0..n).map(|i| vals.get(i).copied().unwrap_or(0.0)));
        }

        for run in runs {
            if run.len() == 1 {
                push_lone_point(&mut f.buf, si, scale.at(run.start), tops[run.start], &hx);
                continue;
            }

            push_b(&mut f.buf, b"<path");
            drawn::item(&mut f.buf, si);
            push_b(&mut f.buf, b" fill=\"#");
            f.buf.extend_from_slice(&hx);
            push_b(&mut f.buf, b"\" fill-opacity=\"0.");
            push_i(&mut f.buf, opa);
            push_b(&mut f.buf, b"\" stroke=\"none\" d=\"M ");
            push_i(&mut f.buf, scale.at(run.start));
            f.buf.push(b' ');
            push_i(&mut f.buf, base_at(run.start));

            for i in run.clone() {
                push_b(&mut f.buf, b" L ");
                push_i(&mut f.buf, scale.at(i));
                f.buf.push(b' ');
                push_i(&mut f.buf, tops[i]);
            }

            for i in run.clone().rev() {
                push_b(&mut f.buf, b" L ");
                push_i(&mut f.buf, scale.at(i));
                f.buf.push(b' ');
                push_i(&mut f.buf, base_at(i));
            }

            push_b(&mut f.buf, b" Z\"/>");

            push_b(&mut f.buf, b"<polyline");
            drawn::item(&mut f.buf, si);
            push_b(&mut f.buf, b" data-idx=\"");
            push_i(&mut f.buf, si as i32);
            push_b(&mut f.buf, b"\" fill=\"none\" stroke=\"#");
            f.buf.extend_from_slice(&hx);
            push_b(&mut f.buf, b"\" stroke-width=\"");
            push_f2(&mut f.buf, cfg.stroke_width);
            push_b(
                &mut f.buf,
                b"\" stroke-linecap=\"round\" stroke-linejoin=\"round\" points=\"",
            );

            for i in run.clone() {
                if i > run.start {
                    f.buf.push(b' ');
                }

                push_i(&mut f.buf, scale.at(i));
                f.buf.push(b',');
                push_i(&mut f.buf, tops[i]);
            }

            push_b(&mut f.buf, b"\"/>");
        }

        prev_top = tops;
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
