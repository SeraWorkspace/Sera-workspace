use super::common::{axes_grid, finalize, open, prepare, write_dots, write_polyline};
use super::config::ParallelConfig;
use crate::plot::interaction::drawn;
use crate::plot::statistical::common::{palette_color, push_b, svg_legend_item};

#[crate::chart_demo("axes=[\"Speed\",\"Power\",\"Range\",\"Cost\"], series=[[80,65,70,40],[60,80,55,60],[40,70,90,75]], series_names=[\"A\",\"B\",\"C\"]")]

pub fn render(cfg: &ParallelConfig) -> String {
    let p = match prepare(cfg) {
        Some(v) => v,
        None => return String::new(),
    };
    let mut b = open(cfg, &p);
    axes_grid(&mut b, cfg, &p);
    let n_cat = if cfg.categories.len() == p.n_series {
        let mut m = 0i32;
        for &c in cfg.categories.iter() {
            if c > m {
                m = c;
            }
        }
        (m + 1) as usize
    } else {
        0
    };
    for si in 0..p.n_series {
        let v = &cfg.series_values[si];
        let col = if n_cat > 0 {
            let cidx = cfg.categories[si].max(0) as usize;
            palette_color(cfg.palette, cidx)
        } else {
            palette_color(cfg.palette, si)
        };

        let group = match n_cat {
            0 => si,
            _ => cfg.categories[si].max(0) as usize,
        };

        push_b(&mut b, b"<g");
        drawn::item(&mut b, group);
        push_b(&mut b, b">");
        write_polyline(&mut b, &p, v, col, 4.0, 0.10, si, &cfg.series_names[si]);
        write_polyline(&mut b, &p, v, col, 1.6, 0.55, si, &cfg.series_names[si]);
        write_dots(&mut b, &p, v, col, 2.6, 0.85, si);
        push_b(&mut b, b"</g>");
    }
    if n_cat > 0 {
        for c in 0..n_cat {
            let col = palette_color(cfg.palette, c);
            let nm = format!("group {}", c);
            svg_legend_item(
                &mut b,
                c as i32,
                &nm,
                col,
                cfg.width - p.pad_r + 14,
                p.pad_t + 4 + (c as i32) * 20,
                20,
            );
        }
    } else {
        for (li, name) in cfg.series_names.iter().enumerate() {
            let col = palette_color(cfg.palette, li);
            svg_legend_item(
                &mut b,
                li as i32,
                name,
                col,
                cfg.width - p.pad_r + 14,
                p.pad_t + 4 + (li as i32) * 20,
                20,
            );
        }
    }
    finalize(b, cfg)
}
