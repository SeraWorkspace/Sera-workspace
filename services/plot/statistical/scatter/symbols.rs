use super::common::{compute_layout, cycle_symbol, draw_marker, make_frame, point_px};
use super::config::ScatterConfig;
use crate::html::hover::slots_to_json;
use crate::plot::statistical::common::{
    escape_xml, hex6, palette_color, push_b, push_b as pb, push_f2, push_i,
};

#[crate::chart_demo("x=[1,2,3,4,5,6,7,8,9,10], y=[2,5,3,8,7,9,6,11,9,13]")]

pub fn render(cfg: &ScatterConfig) -> String {
    let layout = match compute_layout(cfg) {
        Some(l) => l,
        None => return String::new(),
    };

    let mut cat_order: Vec<String> = Vec::new();
    for i in 0..layout.n {
        let c = if i < cfg.categories.len() {
            &cfg.categories[i]
        } else {
            ""
        };
        if !c.is_empty() && !cat_order.iter().any(|x| x == c) {
            cat_order.push(c.to_string());
        }
    }
    let has_legend = !cat_order.is_empty();
    let legend_w: i32 = if has_legend { 160 } else { 20 };

    let mut f = make_frame(cfg, layout.n, legend_w);
    f.open(cfg.title, true);
    f.x_grid(6, layout.xmin2, layout.xmax2, cfg.gridlines);
    f.y_grid(5, layout.ymin2, layout.ymax2, cfg.gridlines);
    f.axes(cfg.x_label, cfg.y_label);

    let fixed_hex = if cfg.color_hex != 0 {
        cfg.color_hex
    } else {
        0x636EFA
    };

    for i in 0..layout.n {
        let (cx, cy) = point_px(&layout, &f, cfg.x_values[i], cfg.y_values[i]);
        let (col, sym) = if has_legend && i < cfg.categories.len() {
            let ci = cat_order
                .iter()
                .position(|c| c == &cfg.categories[i])
                .unwrap_or(0);
            let s = if i < cfg.symbols.len() && !cfg.symbols[i].is_empty() {
                cfg.symbols[i].as_str()
            } else {
                cycle_symbol(ci)
            };
            (palette_color(cfg.palette, ci), s)
        } else {
            let s = if i < cfg.symbols.len() && !cfg.symbols[i].is_empty() {
                cfg.symbols[i].as_str()
            } else {
                cycle_symbol(i)
            };
            (fixed_hex, s)
        };
        let hx = hex6(col);

        push_b(&mut f.buf, b"<g data-idx=\"");
        push_i(&mut f.buf, i as i32);
        push_b(&mut f.buf, b"\" data-x=\"");
        push_f2(&mut f.buf, cfg.x_values[i]);
        push_b(&mut f.buf, b"\" data-y=\"");
        push_f2(&mut f.buf, cfg.y_values[i]);
        if i < cfg.categories.len() {
            push_b(&mut f.buf, b"\" data-lbl=\"");
            escape_xml(&mut f.buf, &cfg.categories[i]);
        }
        push_b(&mut f.buf, b"\">");
        draw_marker(
            &mut f.buf,
            sym,
            cx,
            cy,
            cfg.point_size,
            &hx,
            &hx,
            cfg.stroke_width.max(1.2),
            0.78,
        );
        push_b(&mut f.buf, b"</g>");
    }

    if has_legend {
        let lx = cfg.width - legend_w + 10;
        for (li, name) in cat_order.iter().enumerate() {
            let col = palette_color(cfg.palette, li);
            let hx = hex6(col);
            let sym = cycle_symbol(li);
            let ly = f.pt + 10 + (li as i32) * 22;
            draw_marker(&mut f.buf, sym, lx + 8, ly, 6.0, &hx, &hx, 1.2, 0.85);
            pb(&mut f.buf, b"<text x=\"");
            push_i(&mut f.buf, lx + 22);
            pb(&mut f.buf, b"\" y=\"");
            push_i(&mut f.buf, ly + 4);
            pb(
                &mut f.buf,
                b"\" font-family=\"Arial,sans-serif\" font-size=\"11\" fill=\"#374151\" data-ink=\"2\">",
            );
            escape_xml(&mut f.buf, name);
            pb(&mut f.buf, b"</text>");
        }
    }

    let slots_json;
    let json: &str = if cfg.hover.is_empty() {
        "[]"
    } else {
        slots_json = slots_to_json(cfg.hover);
        &slots_json
    };
    f.html(json)
}
