use super::common::{axis_labels, finalize, gridlines, open_svg, prepare, tri_point, triangle_outline, Prepared};
use super::config::ScatterTernaryConfig;
use crate::plot::statistical::common::{hex6, palette_color, push_b, push_f2, push_i};

#[crate::chart_demo(
    "x=[0.8,0.7,0.58,0.46,0.36,0.28,0.22,0.18,0.15], y=[0.1,0.16,0.22,0.27,0.3,0.31,0.3,0.27,0.22], z=[0.1,0.14,0.2,0.27,0.34,0.41,0.48,0.55,0.63], labels=[\"t0\",\"t1\",\"t2\",\"t3\",\"t4\",\"t5\",\"t6\",\"t7\",\"t8\"]"
)]

pub fn render(cfg: &ScatterTernaryConfig) -> String {
    trace(cfg, false)
}

pub fn trace(cfg: &ScatterTernaryConfig, closed: bool) -> String {
    let Some(Prepared { n, layout }) = prepare(cfg) else {
        return String::new();
    };
    let mut b = Vec::<u8>::with_capacity(n * 120 + 4096);
    open_svg(&mut b, cfg);
    gridlines(&mut b, &layout);
    triangle_outline(&mut b, &layout);
    let col = hex6(palette_color(cfg.palette, 0));
    let kept: Vec<(usize, (f64, f64))> = (0..n)
        .filter(|&i| layout.inside(cfg.a_values[i], cfg.b_values[i], cfg.c_values[i]))
        .map(|i| (i, tri_point(&layout, cfg.a_values[i], cfg.b_values[i], cfg.c_values[i])))
        .collect();
    if kept.len() >= 2 {
        push_b(&mut b, if closed { b"<polygon class=\"sp-area\" points=\"" } else { b"<polyline class=\"sp-line\" points=\"" });
        for (j, (_, (x, y))) in kept.iter().enumerate() {
            if j > 0 {
                push_b(&mut b, b" ");
            }
            push_f2(&mut b, *x);
            push_b(&mut b, b",");
            push_f2(&mut b, *y);
        }
        push_b(&mut b, b"\" fill=\"");
        if closed {
            push_b(&mut b, b"#");
            b.extend_from_slice(&col);
            push_b(&mut b, b"\" fill-opacity=\"0.22");
        } else {
            push_b(&mut b, b"none");
        }
        push_b(&mut b, b"\" stroke=\"#");
        b.extend_from_slice(&col);
        push_b(&mut b, b"\" stroke-width=\"2\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>");
    }
    for (i, (x, y)) in &kept {
        push_b(&mut b, b"<circle data-idx=\"");
        push_i(&mut b, *i as i32);
        push_b(&mut b, b"\" cx=\"");
        push_f2(&mut b, *x);
        push_b(&mut b, b"\" cy=\"");
        push_f2(&mut b, *y);
        push_b(&mut b, b"\" r=\"");
        push_f2(&mut b, cfg.point_size * 0.8);
        push_b(&mut b, b"\" fill=\"#fff\" stroke=\"#");
        b.extend_from_slice(&col);
        push_b(&mut b, b"\" stroke-width=\"1.6\"/>");
    }
    axis_labels(&mut b, &layout, cfg);
    finalize(b, cfg)
}
