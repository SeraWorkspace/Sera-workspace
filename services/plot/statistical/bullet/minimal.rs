use super::common::{
    data_value_rect, comparison_mark, finalize, label_left, max_for, open_svg, prepare, value_text,
};
use super::config::BulletConfig;
use crate::plot::statistical::common::{palette_color, push_b, push_i};

#[crate::chart_demo("labels=[\"Revenue\",\"Profit\",\"Satisfaction\",\"NPS\",\"Speed\",\"Quality\"], values=[71,42,80,65,33,71], targets=[75,55,85,70,50,80], max_vals=[100,100,100,100,100,100]")]

pub fn render(cfg: &BulletConfig) -> String {
    let p = match prepare(cfg) {
        Some(v) => v,
        None => return String::new(),
    };
    let mut b = Vec::<u8>::with_capacity(p.n * 240 + 1024);
    open_svg(&mut b, cfg, &p);
    let bar_h = (p.row_h as f64 * 0.18).max(4.0) as i32;
    for i in 0..p.n {
        let max_v = max_for(&p, i);
        let by = p.pad_t + i as i32 * p.row_h + (p.row_h - bar_h) / 2;
        let value_w = ((p.values[i] / max_v).min(1.0) * p.plot_w as f64) as i32;
        push_b(&mut b, b"<line x1=\"");
        push_i(&mut b, p.pad_l);
        push_b(&mut b, b"\" y1=\"");
        push_i(&mut b, by + bar_h / 2);
        push_b(&mut b, b"\" x2=\"");
        push_i(&mut b, p.pad_l + p.plot_w);
        push_b(&mut b, b"\" y2=\"");
        push_i(&mut b, by + bar_h / 2);
        push_b(&mut b, b"\" stroke=\"#94a3b8\" stroke-opacity=\"0.4\" stroke-width=\"1\"/>");
        data_value_rect(
            &mut b,
            &p,
            i,
            p.pad_l,
            by,
            value_w,
            bar_h,
            palette_color(cfg.palette, 0),
            bar_h / 2,
            1.0,
        );
        comparison_mark(&mut b, &p, i, by, bar_h);
        if p.targets[i] > 0.0 {
            let tx = p.pad_l + ((p.targets[i] / max_v).min(1.0) * p.plot_w as f64) as i32;
            push_b(&mut b, b"<line x1=\"");
            push_i(&mut b, tx);
            push_b(&mut b, b"\" y1=\"");
            push_i(&mut b, by - 6);
            push_b(&mut b, b"\" x2=\"");
            push_i(&mut b, tx);
            push_b(&mut b, b"\" y2=\"");
            push_i(&mut b, by + bar_h + 6);
            push_b(&mut b, b"\" stroke=\"#0f172a\" stroke-width=\"2\"/>");
        }
        label_left(&mut b, &p, i, by, bar_h);
        if cfg.show_text {
            value_text(
                &mut b,
                p.values[i],
                p.pad_l + value_w + 5,
                by + bar_h / 2 + 4,
            );
        }
    }
    finalize(b, cfg)
}

#[cfg(test)]
mod tests {
    #[test]
    fn minimal_takes_its_value_color_from_the_palette_and_keeps_a_theme_neutral_track() {
        let html = super::super::build(r#"{"labels":["A"],"values":[40],"targets":[50],"max_vals":[100],"variant":"minimal","palette":[16711680]}"#);
        assert!(html.contains("fill=\"#ff0000\""));
        assert!(!html.contains("stroke=\"#e2e8f0\""));
    }
}
