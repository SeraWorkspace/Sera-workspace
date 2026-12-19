use super::common::{compute_layout, compute_layout_sorted, link_slots, sankey_link_path, Pins};
use super::common::SANKEY_FOCUS_JS;
use super::config::SankeyConfig;
use crate::html::hover::{html_id, html_prefix, html_suffix, slots_to_json};
use crate::plot::statistical::common::{
    escape_xml, hex6, palette_color, push_b, push_f2, push_i, svg_title,
};

#[crate::chart_demo("labels=[\"A\",\"B\",\"C\",\"D\",\"E\"], edges_i=[0,0,1,2], edges_j=[2,3,4,4], edges_w=[10,5,8,7]")]
pub fn render(cfg: &SankeyConfig) -> String {
    render_impl(cfg, false, false)
}

pub fn render_minimal(cfg: &SankeyConfig) -> String {
    render_impl(cfg, true, false)
}

pub fn render_sorted(cfg: &SankeyConfig) -> String {
    render_impl(cfg, false, true)
}

fn render_impl(cfg: &SankeyConfig, minimal: bool, sorted: bool) -> String {
    let n = cfg.labels.len();
    let e = cfg.sources.len().min(cfg.targets.len()).min(cfg.weights.len());
    if n == 0 || e == 0 {
        return String::new();
    }

    let pad_l = 8i32;
    let pad_t = 40i32;
    let pad_b = 12i32;
    let pad_r = 8i32;
    let plot_w = cfg.width - pad_l - pad_r;
    let plot_h = cfg.height - pad_t - pad_b;

    let layout_fn = if sorted { compute_layout_sorted } else { compute_layout };
    let mut layout = layout_fn(
        n,
        cfg.sources,
        cfg.targets,
        cfg.weights,
        pad_l,
        pad_t,
        plot_w,
        plot_h,
        cfg.node_width,
        cfg.node_gap,
    );
    layout.pin(&Pins {
        node_x: cfg.node_x,
        node_y: cfg.node_y,
        pad_l: pad_l as f64,
        pad_t: pad_t as f64,
        plot_w: plot_w as f64,
        plot_h: plot_h as f64,
        node_width: cfg.node_width as f64,
    });

    let hid = html_id();
    let mut buf = Vec::<u8>::with_capacity(n * 200 + e * 400 + 8192);
    html_prefix(&mut buf, cfg.title, hid);

    push_b(&mut buf, b"<svg xmlns=\"http://www.w3.org/2000/svg\" role=\"group\" width=\"");
    push_i(&mut buf, cfg.width);
    push_b(&mut buf, b"\" height=\"");
    push_i(&mut buf, cfg.height);
    push_b(&mut buf, b"\" viewBox=\"0 0 ");
    push_i(&mut buf, cfg.width);
    push_b(&mut buf, b" ");
    push_i(&mut buf, cfg.height);
    push_b(&mut buf, b"\"><rect class=\"sp-bg\" width=\"100%\" height=\"100%\"/>");

    svg_title(&mut buf, cfg.title, cfg.width / 2, 24);

    let node_color = |i: usize| -> String {
        cfg.node_colors
            .get(i)
            .filter(|c| !c.is_empty())
            .cloned()
            .unwrap_or_else(|| format!("#{}", std::str::from_utf8(&hex6(palette_color(cfg.palette, i))).unwrap_or("636efa")))
    };

    for (k, slot) in link_slots(&layout, cfg.sources, cfg.targets, cfg.weights).into_iter().enumerate() {
        let Some(slot) = slot else { continue };
        let (s, t) = (cfg.sources[k] as usize, cfg.targets[k] as usize);
        let color = cfg.link_colors.get(k).filter(|c| !c.is_empty()).cloned().unwrap_or_else(|| node_color(s));

        push_b(&mut buf, b"<path class=\"sp-link\" fill=\"");
        escape_xml(&mut buf, &color);
        if minimal {
            push_b(&mut buf, b"\" fill-opacity=\"0.2\" stroke=\"");
            escape_xml(&mut buf, &color);
            push_b(&mut buf, b"\" stroke-width=\"1.5\" d=\"");
        } else {
            push_b(&mut buf, b"\" fill-opacity=\"0.45\" d=\"");
        }
        sankey_link_path(&mut buf, layout.x[s], slot.y0, layout.x[t], slot.y1, slot.h0, slot.h1, cfg.node_width);
        push_b(&mut buf, b"\" data-src=\"");
        push_i(&mut buf, s as i32);
        push_b(&mut buf, b"\" data-tgt=\"");
        push_i(&mut buf, t as i32);
        push_b(&mut buf, b"\"><title>");
        escape_xml(&mut buf, &cfg.labels[s]);
        push_b(&mut buf, " \u{2192} ".as_bytes());
        escape_xml(&mut buf, &cfg.labels[t]);
        push_b(&mut buf, b": ");
        push_f2(&mut buf, cfg.weights[k]);
        if let Some(label) = cfg.link_labels.get(k).filter(|l| !l.is_empty()) {
            push_b(&mut buf, b" \xc2\xb7 ");
            escape_xml(&mut buf, label);
        }
        push_b(&mut buf, b"</title></path>");
    }

    for i in 0..n {
        let c = node_color(i);
        push_b(&mut buf, b"<rect x=\"");
        push_f2(&mut buf, layout.x[i]);
        push_b(&mut buf, b"\" y=\"");
        push_f2(&mut buf, layout.y[i]);
        push_b(&mut buf, b"\" width=\"");
        push_i(&mut buf, cfg.node_width);
        push_b(&mut buf, b"\" height=\"");
        push_f2(&mut buf, layout.h[i].max(4.0));
        push_b(&mut buf, b"\" fill=\"");
        escape_xml(&mut buf, &c);
        push_b(&mut buf, b"\" rx=\"2\" class=\"sp-node\" data-idx=\"");
        push_i(&mut buf, i as i32);
        push_b(&mut buf, b"\"/>");

        let right_half = layout.x[i] + cfg.node_width as f64 / 2.0 > cfg.width as f64 / 2.0;
        let (lx, anchor): (f64, &[u8]) = if right_half {
            (layout.x[i] - 4.0, b"end")
        } else {
            (layout.x[i] + cfg.node_width as f64 + 4.0, b"start")
        };
        let ly = layout.y[i] + layout.h[i] / 2.0 + 4.0;
        push_b(&mut buf, b"<text x=\"");
        push_f2(&mut buf, lx);
        push_b(&mut buf, b"\" y=\"");
        push_f2(&mut buf, ly);
        push_b(&mut buf, b"\" text-anchor=\"");
        push_b(&mut buf, anchor);
        push_b(&mut buf, b"\" font-family=\"Arial,sans-serif\" font-size=\"10\" fill=\"#374151\">");
        escape_xml(&mut buf, &cfg.labels[i]);
        push_b(&mut buf, b"</text>");
    }

    push_b(&mut buf, b"</svg>");
    push_b(&mut buf, SANKEY_FOCUS_JS.as_bytes());
    html_suffix(&mut buf, hid, &slots_to_json(cfg.hover));
    unsafe { String::from_utf8_unchecked(buf) }
}