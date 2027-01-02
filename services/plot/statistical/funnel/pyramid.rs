use super::common::{
    finalize, label_inside, label_left_pct, label_right_val, open_svg, prepare, step_color,
};
use super::config::FunnelConfig;
use crate::plot::statistical::common::{escape_xml, push_b, push_i};

#[crate::chart_demo(
    "labels=[\"Visits\",\"Signups\",\"Trial\",\"Paid\",\"Renewed\"], values=[1000,520,210,85,40]"
)]

pub fn render(cfg: &FunnelConfig) -> String {
    let p = match prepare(cfg) {
        Some(v) => v,
        None => return String::new(),
    };
    let l = &p.layout;
    let mut b = Vec::<u8>::with_capacity(p.n * 260 + 1024);
    open_svg(&mut b, cfg);
    let mut prev_ratio = 1.0_f64;
    let n_i = p.n as i32;
    for i in 0..p.n {
        let next_ratio = if i + 1 == p.n {
            0.0
        } else {
            (n_i - 1 - i as i32) as f64 / n_i as f64
        };
        let ratio = next_ratio.max(p.values[i] / p.max_val * (n_i - i as i32) as f64 / n_i as f64);
        let row = l.rows.at(i);
        let top_w = (prev_ratio * l.plot_w as f64) as i32;
        let bot_w = (ratio * l.plot_w as f64) as i32;
        let xt0 = l.cx - top_w / 2;
        let xt1 = l.cx + top_w / 2;
        let xb0 = l.cx - bot_w / 2;
        let xb1 = l.cx + bot_w / 2;
        let hx = step_color(cfg.palette, i);
        push_b(&mut b, b"<path data-idx=\"");
        push_i(&mut b, i as i32);
        push_b(&mut b, b"\" data-lbl=\"");
        escape_xml(&mut b, &p.labels[i]);
        push_b(&mut b, b"\" d=\"M ");
        push_i(&mut b, xt0);
        b.push(b' ');
        push_i(&mut b, row.y);
        push_b(&mut b, b" L ");
        push_i(&mut b, xt1);
        b.push(b' ');
        push_i(&mut b, row.y);
        push_b(&mut b, b" L ");
        push_i(&mut b, xb1);
        b.push(b' ');
        push_i(&mut b, row.bottom());
        if bot_w > 2 {
            push_b(&mut b, b" L ");
            push_i(&mut b, xb0);
            b.push(b' ');
            push_i(&mut b, row.bottom());
        }
        push_b(&mut b, b" Z\" fill=\"#");
        b.extend_from_slice(&hx);
        push_b(&mut b, b"\" opacity=\"0.92\"/>");
        if cfg.show_text && !l.rows.crowded() && top_w > 60 {
            label_inside(
                &mut b,
                l.cx,
                row.middle(),
                &p.labels[i],
                (top_w + bot_w) / 2,
            );
        }
        if cfg.show_text && !l.rows.crowded() {
            label_left_pct(
                &mut b,
                l.pad_l - 8,
                row.middle(),
                p.values[i],
                p.max_val,
            );
            label_right_val(
                &mut b,
                cfg.width - l.pad_r + 8,
                row.middle(),
                p.values[i],
            );
        }
        prev_ratio = ratio;
    }
    finalize(b, cfg)
}
