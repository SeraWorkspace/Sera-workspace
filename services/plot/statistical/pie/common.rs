use super::config::PieConfig;
use crate::plot::interaction::{drawn, Drawn, Slot, Slots, Wedge};
use crate::plot::statistical::common::{
    apply_sort, escape_xml, hex6, palette_color, push_b, push_f2, push_i, truncate,
};

pub struct PiePiece {
    pub area_x: f64,
    pub area_y: f64,
    pub area_w: f64,
    pub area_h: f64,
    pub donut: f64,
    pub radius_scale: f64,
    pub draw_legend: bool,
    pub title_top: bool,
    pub title: String,
    pub palette_offset: usize,
    pub arc_start: f64,
    pub arc_span: f64,
    pub pattern: String,
    pub pattern_id_offset: usize,
    pub center_text: String,
    pub center_subtext: String,
    pub floating_labels: bool,
    pub region: usize,
    pub toggles: bool,
}

impl Default for PiePiece {
    fn default() -> Self {
        Self {
            area_x: 0.0,
            area_y: 0.0,
            area_w: 0.0,
            area_h: 0.0,
            donut: 0.0,
            radius_scale: 1.0,
            draw_legend: true,
            title_top: false,
            title: String::new(),
            palette_offset: 0,
            arc_start: -std::f64::consts::PI / 2.0,
            arc_span: 2.0 * std::f64::consts::PI,
            pattern: String::new(),
            pattern_id_offset: 0,
            center_text: String::new(),
            center_subtext: String::new(),
            floating_labels: false,
            region: 0,
            toggles: true,
        }
    }
}

fn draw_floating_label(
    buf: &mut Vec<u8>,
    cx: f64,
    cy: f64,
    r_outer: f64,
    mid: f64,
    hx: &[u8; 6],
    label: &str,
    frac: f64,
) {
    let lr = r_outer + 34.0;
    let lx = cx + lr * mid.cos();
    let ly = cy + lr * mid.sin();
    let ax = cx + (r_outer + 4.0) * mid.cos();
    let ay = cy + (r_outer + 4.0) * mid.sin();
    push_b(buf, b"<line x1=\"");
    push_f2(buf, ax);
    push_b(buf, b"\" y1=\"");
    push_f2(buf, ay);
    push_b(buf, b"\" x2=\"");
    push_f2(buf, lx);
    push_b(buf, b"\" y2=\"");
    push_f2(buf, ly);
    push_b(buf, b"\" stroke=\"#");
    buf.extend_from_slice(hx);
    push_b(buf, b"\" stroke-width=\"1\" opacity=\"0.6\"/>");
    let right = mid.cos() >= 0.0;
    let anchor: &[u8] = if right { b"start" } else { b"end" };
    let tx = if right { lx + 6.0 } else { lx - 6.0 };
    push_b(buf, b"<text class=\"sp-val\" x=\"");
    push_f2(buf, tx);
    push_b(buf, b"\" y=\"");
    push_f2(buf, ly - 3.0);
    push_b(buf, b"\" text-anchor=\"");
    buf.extend_from_slice(anchor);
    push_b(buf, b"\" font-family=\"-apple-system,Arial,sans-serif\" font-size=\"12\" font-weight=\"700\" fill=\"#");
    buf.extend_from_slice(hx);
    push_b(buf, b"\">");
    push_i(buf, (frac * 100.0 + 0.5) as i32);
    push_b(buf, b"%</text>");
    push_b(buf, b"<text x=\"");
    push_f2(buf, tx);
    push_b(buf, b"\" y=\"");
    push_f2(buf, ly + 11.0);
    push_b(buf, b"\" text-anchor=\"");
    buf.extend_from_slice(anchor);
    push_b(buf, b"\" font-family=\"Arial,sans-serif\" font-size=\"10\" fill=\"#64748b\">");
    escape_xml(buf, truncate(label, 16));
    push_b(buf, b"</text>");
}

fn push_arc(buf: &mut Vec<u8>, cx: f64, cy: f64, r: f64, from: f64, to: f64, clockwise: bool) {
    let sweep = (to - from).abs();
    let flag = if clockwise { b'1' } else { b'0' };
    let mut segment = |at: f64, large: bool| {
        push_b(buf, b" A");
        push_f2(buf, r);
        push_b(buf, b",");
        push_f2(buf, r);
        push_b(buf, b" 0 ");
        buf.push(if large { b'1' } else { b'0' });
        buf.push(b',');
        buf.push(flag);
        buf.push(b' ');
        push_f2(buf, cx + r * at.cos());
        push_b(buf, b",");
        push_f2(buf, cy + r * at.sin());
    };
    if sweep >= std::f64::consts::TAU - 1e-6 {
        segment((from + to) / 2.0, false);
        segment(to, false);
    } else {
        segment(to, sweep > std::f64::consts::PI);
    }
}

pub fn render_pie_svg(
    buf: &mut Vec<u8>,
    cfg: &PieConfig,
    labels: &[String],
    values: &[f64],
    pull: &[f64],
    piece: &PiePiece,
) {
    use std::f64::consts::PI;
    let n = labels.len().min(values.len());
    if n == 0 {
        return;
    }
    let total: f64 = values[..n].iter().sum();
    if total <= 0.0 {
        return;
    }

    let chart_w = if piece.draw_legend {
        piece.area_w * 0.62
    } else {
        piece.area_w
    };
    let cx = piece.area_x + chart_w * 0.50;
    let title_pad = if piece.title_top && !piece.title.is_empty() {
        18.0
    } else {
        0.0
    };
    let span = if piece.arc_span > 0.0 && piece.arc_span <= 2.0 * PI {
        piece.arc_span
    } else {
        2.0 * PI
    };
    let is_partial = span < 2.0 * PI - 0.001;
    let (cy, r_base) = if is_partial {
        let cy_p = piece.area_y + title_pad + (piece.area_h - title_pad) * 0.82;
        let r_p = (chart_w.min((piece.area_h - title_pad) * 1.7) * 0.46).max(1.0);
        (cy_p, r_p)
    } else {
        let cy_n = piece.area_y + title_pad + (piece.area_h - title_pad) * 0.52;
        let r_n = (chart_w.min((piece.area_h - title_pad) * 0.90) * 0.42).max(1.0);
        (cy_n, r_n)
    };
    let r = r_base * piece.radius_scale.max(0.05).min(1.0);
    let r_inner = if piece.donut > 0.0 {
        r * piece.donut.clamp(0.0, 0.90)
    } else {
        0.0
    };

    if !piece.pattern.is_empty() {
        push_b(buf, b"<defs>");
        for i in 0..n {
            let c = palette_color(cfg.palette, i + piece.palette_offset);
            let hx = hex6(c);
            push_b(buf, b"<pattern id=\"sp-pat-");
            push_i(buf, (i + piece.pattern_id_offset) as i32);
            push_b(buf, b"\" patternUnits=\"userSpaceOnUse\" width=\"10\" height=\"10\"><rect width=\"10\" height=\"10\" fill=\"#");
            buf.extend_from_slice(&hx);
            push_b(buf, b"\"/>");
            match piece.pattern.as_str() {
                "dots" => {
                    push_b(
                        buf,
                        b"<circle cx=\"5\" cy=\"5\" r=\"1.6\" fill=\"#0d1117\" opacity=\"0.55\"/>",
                    );
                }
                "diagonal" => {
                    push_b(buf, b"<path d=\"M0,10 L10,0\" stroke=\"#0d1117\" stroke-width=\"1.4\" opacity=\"0.55\"/>");
                }
                "cross" => {
                    push_b(buf, b"<path d=\"M0,5 L10,5 M5,0 L5,10\" stroke=\"#0d1117\" stroke-width=\"1.2\" opacity=\"0.5\"/>");
                }
                _ => {
                    push_b(buf, b"<path d=\"M0,3 L10,3 M0,7 L10,7\" stroke=\"#0d1117\" stroke-width=\"1.4\" opacity=\"0.55\"/>");
                }
            }
            push_b(buf, b"</pattern>");
        }
        push_b(buf, b"</defs>");
    }

    if piece.title_top && !piece.title.is_empty() {
        push_b(buf, b"<text x=\"");
        push_f2(buf, cx);
        push_b(buf, b"\" y=\"");
        push_f2(buf, piece.area_y + 14.0);
        push_b(buf, b"\" text-anchor=\"middle\" font-family=\"-apple-system,Arial,sans-serif\" font-size=\"12\" font-weight=\"700\" fill=\"#374151\" data-ink=\"2\">");
        escape_xml(buf, &piece.title);
        push_b(buf, b"</text>");
    }

    let mut angle = piece.arc_start;
    for i in 0..n {
        let frac = values[i] / total;
        let sweep = frac * span;
        let end_angle = angle + sweep;
        let mid = angle + sweep / 2.0;
        let pull_v = pull.get(i).copied().unwrap_or(0.0).max(0.0).min(0.6);
        let off_x = pull_v * r * mid.cos();
        let off_y = pull_v * r * mid.sin();

        let c = palette_color(cfg.palette, i + piece.palette_offset);
        let hx = hex6(c);
        let use_pattern = !piece.pattern.is_empty();
        let cxx = cx + off_x;
        let cyy = cy + off_y;
        let x1 = cxx + r * angle.cos();
        let y1 = cyy + r * angle.sin();
        let full = sweep >= std::f64::consts::TAU - 1e-6;

        push_b(buf, b"<g");

        if piece.toggles {
            drawn::item(buf, i);
        }

        if piece.toggles && sweep > 1e-9 {
            Slot(piece.region, angle, sweep).tag(buf);
            Wedge {
                x: cx,
                y: cy,
                pull: pull_v * r,
                inner: r_inner,
                outer: r,
            }
            .tag(buf);
        }

        push_b(buf, b">");

        if sweep <= 1e-9 {
            push_b(buf, b"<path data-idx=\"");
            push_i(buf, i as i32);
            push_b(buf, b"\" d=\"M");
            push_f2(buf, x1);
            push_b(buf, b",");
            push_f2(buf, y1);
            push_b(buf, b" Z\" data-lbl=\"");
            escape_xml(buf, &labels[i]);
            push_b(buf, b"\" data-v=\"");
            push_f2(buf, values[i]);
            push_b(buf, b"\" data-kv-Part=\"0%\" fill=\"#");
            buf.extend_from_slice(&hx);
            push_b(buf, b"\" stroke=\"none\"/>");
        } else if r_inner > 0.0 {
            let xi2 = cxx + r_inner * end_angle.cos();
            let yi2 = cyy + r_inner * end_angle.sin();
            push_b(buf, b"<path data-idx=\"");
            push_i(buf, i as i32);
            push_b(buf, b"\" d=\"M");
            push_f2(buf, x1);
            push_b(buf, b",");
            push_f2(buf, y1);
            push_arc(buf, cxx, cyy, r, angle, end_angle, true);
            push_b(buf, if full { b" Z M" } else { b" L" });
            push_f2(buf, xi2);
            push_b(buf, b",");
            push_f2(buf, yi2);
            push_arc(buf, cxx, cyy, r_inner, end_angle, angle, false);
            push_b(buf, b" Z\" data-lbl=\"");
            escape_xml(buf, &labels[i]);
            push_b(buf, b"\" data-v=\"");
            push_f2(buf, values[i]);
            push_b(buf, b"\" data-kv-Part=\"");
            push_f2(buf, frac * 100.0);
            if use_pattern {
                push_b(buf, b"%\" fill=\"url(#sp-pat-");
                push_i(buf, (i + piece.pattern_id_offset) as i32);
                push_b(buf, b")\" stroke=\"#0d1117\" stroke-width=\"1.5\"/>");
            } else {
                push_b(buf, b"%\" fill=\"#");
                buf.extend_from_slice(&hx);
                push_b(buf, b"\" stroke=\"#0d1117\" stroke-width=\"1.5\"/>");
            }
        } else {
            push_b(buf, b"<path data-idx=\"");
            push_i(buf, i as i32);
            push_b(buf, b"\" d=\"M");
            if !full {
                push_f2(buf, cxx);
                push_b(buf, b",");
                push_f2(buf, cyy);
                push_b(buf, b" L");
            }
            push_f2(buf, x1);
            push_b(buf, b",");
            push_f2(buf, y1);
            push_arc(buf, cxx, cyy, r, angle, end_angle, true);
            push_b(buf, b" Z\" data-lbl=\"");
            escape_xml(buf, &labels[i]);
            push_b(buf, b"\" data-v=\"");
            push_f2(buf, values[i]);
            push_b(buf, b"\" data-kv-Part=\"");
            push_f2(buf, frac * 100.0);
            if use_pattern {
                push_b(buf, b"%\" fill=\"url(#sp-pat-");
                push_i(buf, (i + piece.pattern_id_offset) as i32);
                push_b(buf, b")\" stroke=\"#0d1117\" stroke-width=\"1.8\"/>");
            } else {
                push_b(buf, b"%\" fill=\"#");
                buf.extend_from_slice(&hx);
                push_b(buf, b"\" stroke=\"#0d1117\" stroke-width=\"1.8\"/>");
            }
        }

        if piece.floating_labels {
            draw_floating_label(buf, cxx, cyy, r, mid, &hx, &labels[i], frac);
        } else if cfg.show_pct && frac >= cfg.min_label_frac {
            let lr = if r_inner > 0.0 {
                (r + r_inner) / 2.0
            } else {
                r * 0.66
            };
            push_b(buf, b"<text class=\"sp-val\" x=\"");
            push_f2(buf, cxx + lr * mid.cos());
            push_b(buf, b"\" y=\"");
            push_f2(buf, cyy + lr * mid.sin());
            push_b(buf, b"\" text-anchor=\"middle\" dominant-baseline=\"central\" font-family=\"Arial,sans-serif\" font-size=\"11\" font-weight=\"700\" fill=\"#fff\" pointer-events=\"none\">");
            push_i(buf, (frac * 100.0 + 0.5) as i32);
            push_b(buf, b"%</text>");
        }
        push_b(buf, b"</g>");
        angle = end_angle;
    }

    if !piece.center_text.is_empty() {
        let main_size = if r_inner > 0.0 {
            (r_inner * 0.55).max(14.0).min(36.0)
        } else {
            22.0
        };
        push_b(buf, b"<text class=\"sp-val\" x=\"");
        push_f2(buf, cx);
        push_b(buf, b"\" y=\"");
        push_f2(buf, cy);
        push_b(buf, b"\" text-anchor=\"middle\" dominant-baseline=\"central\" font-family=\"-apple-system,Arial,sans-serif\" font-weight=\"800\" font-size=\"");
        push_f2(buf, main_size);
        push_b(buf, b"\" fill=\"#1a202c\" data-ink=\"0\" pointer-events=\"none\">");
        escape_xml(buf, &piece.center_text);
        push_b(buf, b"</text>");
        if !piece.center_subtext.is_empty() {
            push_b(buf, b"<text x=\"");
            push_f2(buf, cx);
            push_b(buf, b"\" y=\"");
            push_f2(buf, cy + main_size * 0.85);
            push_b(buf, b"\" text-anchor=\"middle\" dominant-baseline=\"central\" font-family=\"Arial,sans-serif\" font-weight=\"600\" font-size=\"11\" fill=\"#94a3b8\" letter-spacing=\"0.08em\" pointer-events=\"none\">");
            escape_xml(buf, &piece.center_subtext);
            push_b(buf, b"</text>");
        }
    }

    if piece.draw_legend {
        let leg_x = (piece.area_x + piece.area_w * 0.66) as i32;
        let leg_top = (piece.area_y + ((piece.area_h - n as f64 * 22.0) / 2.0).max(30.0)) as i32;
        for i in 0..n {
            let frac = values[i] / total;
            let c = palette_color(cfg.palette, i + piece.palette_offset);
            let hx = hex6(c);
            let ly = leg_top + i as i32 * 22;
            push_b(buf, b"<g data-legend=\"1\" data-series=\"");
            push_i(buf, i as i32);
            push_b(buf, b"\"><rect x=\"");
            push_i(buf, leg_x);
            push_b(buf, b"\" y=\"");
            push_i(buf, ly);
            push_b(buf, b"\" width=\"13\" height=\"13\" rx=\"3\" fill=\"#");
            buf.extend_from_slice(&hx);
            push_b(buf, b"\"/>");
            push_b(buf, b"<text x=\"");
            push_i(buf, leg_x + 17);
            push_b(buf, b"\" y=\"");
            push_i(buf, ly + 11);
            push_b(
                buf,
                b"\" font-family=\"Arial,sans-serif\" font-size=\"11\" fill=\"#374151\" data-ink=\"2\">",
            );
            escape_xml(buf, truncate(&labels[i], 22));
            push_b(buf, b" (");
            push_f2(buf, frac * 100.0);
            push_b(buf, b"%)</text></g>");
        }
    }
}

pub fn open_svg(buf: &mut Vec<u8>, w: i32, h: i32) {
    push_b(buf, b"<svg xmlns=\"http://www.w3.org/2000/svg\" role=\"group\" width=\"");
    push_i(buf, w);
    push_b(buf, b"\" height=\"");
    push_i(buf, h);
    push_b(buf, b"\" viewBox=\"0 0 ");
    push_i(buf, w);
    push_b(buf, b" ");
    push_i(buf, h);
    push_b(buf, b"\">");
    push_b(
        buf,
        b"<rect class=\"sp-bg\" width=\"100%\" height=\"100%\"/>",
    );
}

pub fn write_title(buf: &mut Vec<u8>, w: i32, title: &str) {
    if title.is_empty() {
        return;
    }
    push_b(buf, b"<text x=\"");
    push_i(buf, w / 2);
    push_b(buf, b"\" y=\"22\" text-anchor=\"middle\" font-family=\"-apple-system,Arial,sans-serif\" font-size=\"15\" font-weight=\"700\" fill=\"#1a202c\" data-ink=\"1\" class=\"sp-ttl\">");
    escape_xml(buf, title);
    push_b(buf, b"</text>");
}

pub fn render_with<F>(cfg: &PieConfig, pull: &[f64], customize: F) -> String
where
    F: FnOnce(&mut PiePiece, &PieConfig),
{
    let (sorted_labels, sorted_values) = apply_sort(cfg.labels, cfg.values, cfg.sort_order);
    let n = sorted_labels.len().min(sorted_values.len());
    if n == 0 {
        return String::new();
    }
    let total: f64 = sorted_values[..n].iter().sum();
    if total <= 0.0 {
        return String::new();
    }
    let w = cfg.width;
    let h = cfg.height;

    let mut buf = Vec::<u8>::with_capacity(n * 380 + 1024);
    open_svg(&mut buf, w, h);
    write_title(&mut buf, w, cfg.title);
    Drawn::slotted(Slots::Around).declare(&mut buf);

    let title_pad = if cfg.title.is_empty() { 0.0 } else { 30.0 };
    let mut piece = PiePiece {
        area_x: 0.0,
        area_y: title_pad,
        area_w: w as f64,
        area_h: h as f64 - title_pad,
        donut: cfg.donut,
        pattern: cfg.pattern.to_string(),
        center_text: cfg.center_text.to_string(),
        center_subtext: cfg.center_subtext.to_string(),
        floating_labels: cfg.floating_labels,
        ..PiePiece::default()
    };
    customize(&mut piece, cfg);
    render_pie_svg(&mut buf, cfg, &sorted_labels, &sorted_values, pull, &piece);

    push_b(&mut buf, b"</svg>");
    unsafe { String::from_utf8_unchecked(buf) }
}

#[cfg(test)]
mod light_background_ink_tests {
    fn render(variant: &str) -> String {
        let entry = crate::bindings::fn_registry::find("build_pie").expect("build_pie is registered");
        let payload = serde_json::json!({ "title": "Share", "labels": ["North", "South"], "values": [3.0, 2.0], "variant": variant });
        crate::bindings::fn_registry::invoke(entry, &payload.to_string())
    }

    #[test]
    fn pie_title_and_legend_use_dark_ink_on_the_default_white_background() {
        for variant in ["basic", "donut", "kpi", "nested", "subplots", "waffle", "nightingale"] {
            let html = render(variant);
            assert!(!html.contains("fill=\"#e2e8f0\">Share"), "{variant}: title is unreadable on white");
            assert!(!html.contains("fill=\"#cbd5e1\">North"), "{variant}: legend is unreadable on white");
            assert!(html.contains("class=\"sp-ttl\">Share</text>"), "{variant}: title must be a regular sp-ttl text");
        }
    }

    #[test]
    fn pie_text_turns_light_again_on_a_dark_background() {
        let entry = crate::bindings::fn_registry::find("build_pie").expect("build_pie is registered");
        let payload = serde_json::json!({ "title": "Share", "labels": ["North", "South"], "values": [3.0, 2.0], "bg_color": "#0b0e18" });
        let html = crate::bindings::fn_registry::invoke(entry, &payload.to_string());
        assert!(html.contains("data-ink=\"1\""));
        assert!(html.contains(crate::html::hover::DARK_INK_CSS));
    }
}

#[cfg(test)]
mod full_slice_tests {
    fn render(builder: &str, extra: &str) -> String {
        let entry = crate::bindings::fn_registry::find(builder).expect(builder);
        crate::bindings::fn_registry::invoke(entry, &format!(r#"{{"labels":["Only","Empty"],"values":[5,0]{extra}}}"#))
    }

    fn first_slice(html: &str) -> &str {
        let at = html.find("<path data-idx=\"0\" d=\"").expect("the full slice is drawn");
        let d = &html[at + 25..];
        &d[..d.find('"').unwrap()]
    }

    #[test]
    fn a_single_full_slice_is_two_half_arcs_not_one_degenerate_arc() {
        for (builder, extra) in [
            ("build_pie", ""),
            ("build_pie", r#","variant":"donut""#),
            ("build_pie", r#","variant":"kpi""#),
            ("build_pie", r#","variant":"pattern""#),
            ("build_pie", r#","variant":"semi""#),
        ] {
            let html = render(builder, extra);
            let d = first_slice(&html);
            assert!(d.matches(" A").count() >= 2, "{builder}{extra}: {d}");
        }
    }

    #[test]
    fn a_full_slice_has_no_radial_seam_and_an_empty_slice_draws_nothing() {
        for extra in ["", r#","variant":"donut""#] {
            let html = render("build_pie", extra);
            let d = first_slice(&html);
            assert!(!d.contains(" L"), "{extra}: {d}");
            let empty = &html[html.find("<path data-idx=\"1\"").expect("the empty slice keeps its mark")..];
            let empty = &empty[..empty.find("/>").unwrap()];
            assert!(empty.contains("stroke=\"none\"") && !empty.contains(" A"), "{extra}: {empty}");
        }
    }
}
