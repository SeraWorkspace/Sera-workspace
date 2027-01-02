use super::common::{
    finalize, label_inside, label_left_pct, label_right_val, open_svg, prepare, step_color, Prepared,
};
use super::config::FunnelConfig;
use crate::plot::statistical::common::{escape_xml, push_b, push_f2, push_i};

const RATE_ROOM: i32 = 24;

const RATE_STYLE: &str = concat!(
    "\" text-anchor=\"middle\" font-family=\"Arial,sans-serif\" font-size=\"9\" ",
    "font-weight=\"700\" fill=\"#dc2626\" stroke=\"#ffffff\" stroke-width=\"3\" ",
    "paint-order=\"stroke\">&#8595; "
);

#[crate::chart_demo(
    "labels=[\"Visits\",\"Signups\",\"Trial\",\"Paid\",\"Renewed\"], values=[1000,520,210,85,40]"
)]

pub fn render(cfg: &FunnelConfig) -> String {
    let p = match prepare(cfg) {
        Some(v) => v,
        None => return String::new(),
    };
    let l = &p.layout;
    let mut b = Vec::<u8>::with_capacity(p.n * 320 + 1024);
    open_svg(&mut b, cfg);
    let mut prev_ratio = 1.0_f64;
    for i in 0..p.n {
        let ratio = p.values[i] / p.max_val;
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
        push_b(&mut b, b" L ");
        push_i(&mut b, xb0);
        b.push(b' ');
        push_i(&mut b, row.bottom());
        push_b(&mut b, b" Z\" fill=\"#");
        b.extend_from_slice(&hx);
        push_b(&mut b, b"\" opacity=\"0.9\"/>");
        if cfg.show_text && !l.rows.crowded() {
            label_inside(
                &mut b,
                l.cx,
                row.middle(),
                &p.labels[i],
                (top_w + bot_w) / 2,
            );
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

    if cfg.show_text && !l.rows.crowded() && l.rows.at(0).height >= RATE_ROOM {
        draw_rates(&mut b, &p);
    }

    finalize(b, cfg)
}

fn draw_rates(buf: &mut Vec<u8>, p: &Prepared) {
    for (i, pair) in p.values.windows(2).enumerate() {
        if pair[0] <= 0.0 {
            continue;
        }

        let seam = p.layout.rows.at(i).bottom() + p.layout.rows.gap / 2;

        push_b(buf, b"<text class=\"sp-val\" x=\"");
        push_i(buf, p.layout.cx);
        push_b(buf, b"\" y=\"");
        push_i(buf, seam + 4);
        push_b(buf, RATE_STYLE.as_bytes());
        push_f2(buf, (1.0 - pair[1] / pair[0]) * 100.0);
        push_b(buf, b"%</text>");
    }
}
