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
    let mut b = Vec::<u8>::with_capacity(p.n * 220 + 1024);
    open_svg(&mut b, cfg);
    for i in 0..p.n {
        let ratio = p.values[i] / p.max_val;
        let w = (ratio * l.plot_w as f64) as i32;
        let x = l.cx - w / 2;
        let row = l.rows.at(i);
        let hx = step_color(cfg.palette, i);
        push_b(&mut b, b"<rect data-idx=\"");
        push_i(&mut b, i as i32);
        push_b(&mut b, b"\" data-lbl=\"");
        escape_xml(&mut b, &p.labels[i]);
        push_b(&mut b, b"\" x=\"");
        push_i(&mut b, x);
        push_b(&mut b, b"\" y=\"");
        push_i(&mut b, row.y);
        push_b(&mut b, b"\" width=\"");
        push_i(&mut b, w.max(2));
        push_b(&mut b, b"\" height=\"");
        push_i(&mut b, row.height);
        push_b(&mut b, b"\" rx=\"3\" fill=\"#");
        b.extend_from_slice(&hx);
        push_b(&mut b, b"\" opacity=\"0.92\"/>");
        if cfg.show_text && !l.rows.crowded() {
            label_inside(
                &mut b,
                l.cx,
                row.middle(),
                &p.labels[i],
                w,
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
    }
    finalize(b, cfg)
}
