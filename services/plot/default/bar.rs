use crate::plot::statistical::category_index::CategoryIndex;
use crate::plot::{apply, apply_h, parse_all};
use crate::plot::interaction::{drawn, Drawn, Scale, Slot, Slots};
pub struct Bar;

struct TitleRoom {
    left: i32,
    bottom: i32,
    y_title: i32,
    x_title: i32,
}

const UPRIGHT_ROOM: TitleRoom = TitleRoom {
    left: 68,
    bottom: 58,
    y_title: 14,
    x_title: 42,
};

const FLAT_ROOM: TitleRoom = TitleRoom {
    left: 132,
    bottom: 58,
    y_title: 14,
    x_title: 38,
};

impl TitleRoom {
    fn marks(&self, coloured_by_slot: bool) -> String {
        let TitleRoom {
            left,
            bottom,
            y_title,
            x_title,
        } = self;

        let paint = if coloured_by_slot { " data-paint=\"slot\"" } else { "" };

        format!(" data-titles=\"{left},{bottom},{y_title},{x_title}\"{paint}")
    }
}

pub fn render_bars_fast(values: &[f64], labels: &[String], width: i32, height: i32) -> String {
    let n = values.len().min(labels.len());
    if n == 0 {
        return String::new();
    }

    let (_, max_val) = crate::bindings::utils::simd_ops::find_minmax(values);
    let max_val = max_val.max(1.0);
    let bar_width = width as f64 / n as f64;
    let scale = height as f64 / max_val;

    let mut svg = String::with_capacity(n * 120 + 256);
    svg.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"");
    svg.push_str(&width.to_string());
    svg.push_str("\" height=\"");
    svg.push_str(&height.to_string());
    svg.push_str("\" viewBox=\"0 0 ");
    svg.push_str(&width.to_string());
    svg.push(' ');
    svg.push_str(&height.to_string());
    svg.push_str("\"><defs><style>.b{font:10px sans-serif}.v{fill:#1f77b4}.l{fill:#666;font-size:9px}</style></defs>");

    let colors = [
        0x636EFA, 0xEF553B, 0x00CC96, 0xAB63FA, 0xFFA15A, 0x19D3F3, 0xFF6692, 0xB6E880,
    ];

    for i in 0..n {
        let bar_height = (values[i] * scale) as i32;
        let x = (i as f64 * bar_width) as i32;
        let y = height - bar_height;
        let w = bar_width.max(1.0) as i32;
        let color = colors[i % colors.len()];

        svg.push_str("<rect x=\"");
        svg.push_str(&x.to_string());
        svg.push_str("\" y=\"");
        svg.push_str(&y.to_string());
        svg.push_str("\" width=\"");
        svg.push_str(&w.to_string());
        svg.push_str("\" height=\"");
        svg.push_str(&bar_height.to_string());
        svg.push_str("\" fill=\"#");
        svg.push_str(&format!("{:06x}", color));
        svg.push_str("\" data-index=\"");
        svg.push_str(&i.to_string());
        svg.push_str("\"/>");
    }

    svg.push_str("</svg>");
    svg
}

pub fn render_bars(ctx: super::PlotRenderContext) {
    let visible_count = ctx.visible_indices.len();

    for (vis_idx, &actual_idx) in ctx.visible_indices.iter().enumerate() {
        let value = ctx.values[actual_idx];
        let norm_val = value / ctx.max_val.max(1.0);

        let pos = if ctx.vertical {
            let x = ctx.plot_rect.left()
                + (ctx.plot_rect.width() / (visible_count as f32 - 1.0).max(1.0)) * vis_idx as f32;
            let y = ctx.plot_rect.bottom() - norm_val as f32 * ctx.plot_rect.height();
            egui::pos2(x, y)
        } else {
            let x = ctx.plot_rect.left() + norm_val as f32 * ctx.plot_rect.width();
            let y = ctx.plot_rect.top()
                + (ctx.plot_rect.height() / (visible_count as f32 - 1.0).max(1.0)) * vis_idx as f32;
            egui::pos2(x, y)
        };

        let color = ctx.colors[actual_idx % ctx.colors.len()];
        let is_hovered = ctx.hovered_idx.map(|h| h == actual_idx).unwrap_or(false);

        let (bar_length, bar_thickness) = if ctx.vertical {
            let width = (ctx.plot_rect.width() / visible_count as f32) * 0.6;
            let height = ctx.plot_rect.bottom() - pos.y;
            (height, width)
        } else {
            let length = norm_val as f32 * ctx.plot_rect.width();
            let thickness = (ctx.plot_rect.height() / visible_count as f32) * 0.6;
            (length, thickness)
        };

        let rect = if ctx.vertical {
            egui::Rect::from_min_size(
                egui::pos2(pos.x - bar_thickness / 2.0, pos.y),
                egui::vec2(bar_thickness, bar_length),
            )
        } else {
            egui::Rect::from_min_size(
                egui::pos2(ctx.plot_rect.left(), pos.y - bar_thickness / 2.0),
                egui::vec2(bar_length, bar_thickness),
            )
        };

        let display_color = crate::plot::interaction::Emphasis::native(is_hovered, color);
        ctx.painter.rect_filled(rect, 0.0, display_color);

        let label_text = if actual_idx < ctx.labels.len() {
            &ctx.labels[actual_idx]
        } else {
            ""
        };

        if ctx.vertical {
            ctx.painter.text(
                egui::pos2(pos.x, ctx.plot_rect.bottom() + 8.0),
                egui::Align2::CENTER_TOP,
                label_text,
                egui::FontId::proportional(10.0),
                egui::Color32::from_gray(100),
            );
        } else {
            ctx.painter.text(
                egui::pos2(ctx.plot_rect.left() - 8.0, pos.y),
                egui::Align2::RIGHT_CENTER,
                label_text,
                egui::FontId::proportional(10.0),
                egui::Color32::from_gray(100),
            );
        }
    }
}

pub fn render_svg_bars(
    svg: &mut String,
    values: &[f64],
    colors: &[&'static str],
    pad: i32,
    plot_width: i32,
    plot_height: i32,
    max_val: f64,
    vertical: bool,
) {
    let visible_count = values.len();

    for (vis_idx, &val) in values.iter().enumerate() {
        let norm_val = val / max_val.max(1.0);
        let color = colors[vis_idx % colors.len()];

        if vertical {
            let bar_spacing = plot_width as f64 / visible_count as f64;
            let x = pad as f64 + bar_spacing * vis_idx as f64;
            let bar_width = bar_spacing * 0.6;
            let bar_height = (norm_val * plot_height as f64) as i32;

            svg.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\" stroke=\"#ccc\" stroke-width=\"0.5\" class=\"interactive-bar\" data-index=\"{}\"/>",
                (x - bar_width / 2.0) as i32, pad + plot_height - bar_height, bar_width as i32, bar_height, color, vis_idx
            ));
        } else {
            let bar_spacing = plot_height as f64 / visible_count as f64;
            let y = pad as f64 + bar_spacing * vis_idx as f64;
            let bar_length = (norm_val * plot_width as f64) as i32;
            let bar_thickness = bar_spacing * 0.6;

            svg.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\" stroke=\"#ccc\" stroke-width=\"0.5\" class=\"interactive-bar\" data-index=\"{}\"/>",
                pad, (y - bar_thickness / 2.0) as i32, bar_length, bar_thickness as i32, color, vis_idx
            ));
        }
    }
}

const NAMED_BARS: usize = 64;

pub fn render_bars_html(
    title: &str,
    labels: &[String],
    values: &[f64],
    width: i32,
    height: i32,
    hover: &[crate::html::hover::HoverSlot],
    orientation: u8,
    color_groups: &[String],
    show_text: bool,
    x_label: &str,
    y_label: &str,
    palette: &[u32],
    color_hex: u32,
    gridlines: bool,
    sort_order: &str,
    legend_position: &str,
) -> String {
    use crate::html::hover::{html_id, html_prefix, html_suffix, slots_to_json};
    use crate::plot::statistical::common::{
        apply_sort, apply_sort_groups, escape_xml, hex6, palette_color, push_b, push_f2, push_i,
        push_value_label, svg_axis_lines, svg_hgrid_vis, svg_legend_item, svg_open_marked,
        svg_tick_x, svg_tick_y, svg_title, svg_vgrid_vis, svg_x_label, svg_y_label, truncate,
        PALETTE as DEFAULT_PAL,
    };
    let n = values.len().min(labels.len());
    if n == 0 {
        return String::new();
    }
    let has_groups = !color_groups.is_empty() && color_groups.len() >= n;
    let (labels, values, color_groups_sorted) = if has_groups {
        let (sl, sv, sg) = apply_sort_groups(labels, values, color_groups, sort_order);
        (sl, sv, sg)
    } else {
        let (sl, sv) = apply_sort(labels, values, sort_order);
        (sl, sv, Vec::new())
    };
    let cg_ref: &[String] = if has_groups {
        &color_groups_sorted
    } else {
        &[]
    };
    let (min_raw, max_val) = crate::bindings::utils::simd_ops::find_minmax(&values);
    let min_val = min_raw.min(0.0);
    let max_val = if min_val < 0.0 { max_val.max(0.0) } else { max_val.max(1.0) };
    let span = (max_val - min_val).max(f64::EPSILON);
    let horizontal = orientation == b'h';
    let pal = if !palette.is_empty() {
        palette
    } else {
        DEFAULT_PAL
    };
    let single_color = color_hex != 0;

    let grouped = if has_groups { n } else { 0 };
    let (group_index, group_slots) = CategoryIndex::assign(&cg_ref[..grouped]);
    let group_names = group_index.names();

    let legend_w: i32 = if has_groups { 148 } else { 20 };
    let has_legend = has_groups && !legend_position.is_empty() && legend_position != "none";
    let flowing = has_groups || n <= NAMED_BARS;
    let series_of = |i: usize| group_slots.get(i).copied().unwrap_or(i);
    let room = if horizontal { FLAT_ROOM } else { UPRIGHT_ROOM };

    let pad_l: i32 = if horizontal || !y_label.is_empty() {
        room.left
    } else {
        52
    };
    let pad_t: i32 = 36;
    let pad_b: i32 = if !x_label.is_empty() { room.bottom } else { 48 };
    let pad_r: i32 = legend_w;
    let plot_w = width - pad_l - pad_r;
    let plot_h = height - pad_t - pad_b;

    let hid = html_id();
    let mut buf = Vec::<u8>::with_capacity(n * 280 + 16_000);
    html_prefix(&mut buf, title, hid);
    svg_open_marked(
        &mut buf,
        (width, height),
        (pad_l, pad_t, plot_w, plot_h),
        &room.marks(!has_groups && !single_color),
    );
    svg_title(&mut buf, title, pad_l + plot_w / 2, 24);

    if flowing {
        let (scale, slots, zero) = if horizontal {
            let zero = pad_l + ((-min_val / span) * plot_w as f64) as i32;

            (Scale::Across, Slots::Down, zero)
        } else {
            let zero = pad_t + ((max_val / span) * plot_h as f64) as i32;

            (Scale::Up, Slots::Across, zero)
        };

        Drawn::scaled(scale)
            .slots(slots)
            .based(zero)
            .framed([pad_l, pad_t, plot_w, plot_h])
            .live(has_legend)
            .declare(&mut buf);
    }

    if horizontal {
        let n_xticks = 5i32;
        for ti in 0..=n_xticks {
            let frac = ti as f64 / n_xticks as f64;
            let tx = pad_l + (frac * plot_w as f64) as i32;
            let val = min_val + frac * span;
            svg_vgrid_vis(&mut buf, tx, pad_t, pad_t + plot_h, gridlines);
            svg_tick_x(&mut buf, tx, pad_t + plot_h + 14, val);
        }
    } else {
        for i in 0..=5 {
            let frac = i as f64 / 5.0;
            let y = pad_t + ((1.0 - frac) * plot_h as f64) as i32;
            let val = min_val + frac * span;
            if i > 0 {
                svg_hgrid_vis(&mut buf, pad_l, pad_l + plot_w, y, gridlines);
            }
            svg_tick_y(&mut buf, pad_l - 4, y + 3, val);
        }
        let bar_w_f = plot_w as f64 / n.max(1) as f64;
        for i in 0..=n {
            let x = pad_l + (i as f64 * bar_w_f) as i32;
            let owned = flowing && i < n;

            if owned {
                push_b(&mut buf, b"<g");
                drawn::item(&mut buf, series_of(i));
                drawn::still(&mut buf);
                Slot::nth(i, pad_l, bar_w_f).tag(&mut buf);
                push_b(&mut buf, b">");
            }

            svg_vgrid_vis(&mut buf, x, pad_t, pad_t + plot_h, gridlines);

            if owned {
                push_b(&mut buf, b"</g>");
            }
        }
    }

    svg_axis_lines(&mut buf, pad_l, pad_t, plot_w, plot_h);
    svg_x_label(
        &mut buf,
        x_label,
        pad_l + plot_w / 2,
        pad_t + plot_h + room.x_title,
    );
    svg_y_label(&mut buf, y_label, room.y_title, pad_t, plot_h);

    if horizontal {
        let pitch = plot_h as f64 / n as f64;
        let bar_h = (pitch * 0.62) as i32;

        for i in 0..n {
            let bar_y = pad_t + (i as f64 * pitch + (pitch - bar_h as f64) / 2.0) as i32;
            let zero_x = pad_l + ((-min_val / span) * plot_w as f64) as i32;
            let end_x = pad_l + (((values[i] - min_val) / span) * plot_w as f64) as i32;
            let bar_x = zero_x.min(end_x);
            let bar_w = (end_x - zero_x).abs();

            let color = if single_color {
                color_hex
            } else if has_groups {
                palette_color(pal, group_slots[i])
            } else {
                palette_color(pal, i)
            };
            let hx = hex6(color);

            let series_idx = series_of(i);

            if flowing {
                push_b(&mut buf, b"<g");
                drawn::item(&mut buf, series_idx);
                Slot::nth(i, pad_t, pitch).tag(&mut buf);
                push_b(&mut buf, b">");
            }

            push_b(&mut buf, b"<rect data-idx=\"");
            push_i(&mut buf, i as i32);
            push_b(&mut buf, b"\" data-series=\"");
            push_i(&mut buf, series_idx as i32);
            push_b(&mut buf, b"\" data-v=\"");
            push_f2(&mut buf, values[i]);
            push_b(&mut buf, b"\" data-lbl=\"");
            escape_xml(&mut buf, &labels[i]);
            push_b(&mut buf, b"\" x=\"");
            push_i(&mut buf, bar_x);
            push_b(&mut buf, b"\" y=\"");
            push_i(&mut buf, bar_y);
            push_b(&mut buf, b"\" width=\"");
            push_i(&mut buf, bar_w.max(1));
            push_b(&mut buf, b"\" height=\"");
            push_i(&mut buf, bar_h);
            push_b(&mut buf, b"\" fill=\"#");
            buf.extend_from_slice(&hx);
            push_b(&mut buf, b"\" rx=\"2\"/>");

            push_b(&mut buf, b"<text x=\"");
            push_i(&mut buf, pad_l - 5);
            push_b(&mut buf, b"\" y=\"");
            push_i(&mut buf, bar_y + bar_h / 2 + 4);
            push_b(&mut buf, b"\" text-anchor=\"end\" font-family=\"Arial,sans-serif\" font-size=\"10\" fill=\"#374151\" class=\"sp-yt\" data-full=\"");
            escape_xml(&mut buf, &labels[i]);
            push_b(&mut buf, b"\">");
            escape_xml(&mut buf, truncate(&labels[i], 18));
            push_b(&mut buf, b"</text>");

            if show_text && bar_w > 8 {
                push_b(&mut buf, b"<text class=\"sp-val\" data-series=\"");
                push_i(&mut buf, series_idx as i32);
                push_b(&mut buf, b"\" x=\"");
                push_i(&mut buf, bar_x + bar_w + 4);
                push_b(&mut buf, b"\" y=\"");
                push_i(&mut buf, bar_y + bar_h / 2 + 4);
                push_b(
                    &mut buf,
                    b"\" font-family=\"Arial,sans-serif\" font-size=\"9\" fill=\"#6b7280\">",
                );
                push_value_label(&mut buf, values[i]);
                push_b(&mut buf, b"</text>");
            }

            if flowing {
                push_b(&mut buf, b"</g>");
            }
        }
    } else {
        let bar_w_f = plot_w as f64 / n as f64;

        for i in 0..n {
            let zero_y = pad_t + ((max_val / span) * plot_h as f64) as i32;
            let end_y = pad_t + (((max_val - values[i]) / span) * plot_h as f64) as i32;
            let bh = (end_y - zero_y).abs();
            let x = pad_l + (i as f64 * bar_w_f) as i32;
            let y = zero_y.min(end_y);
            let w = (bar_w_f as i32).max(2) - 1;

            let color = if single_color {
                color_hex
            } else if has_groups {
                palette_color(pal, group_slots[i])
            } else {
                palette_color(pal, i)
            };
            let hx = hex6(color);
            let series_idx = series_of(i);

            if flowing {
                push_b(&mut buf, b"<g");
                drawn::item(&mut buf, series_idx);
                Slot::nth(i, pad_l, bar_w_f).tag(&mut buf);
                push_b(&mut buf, b">");
            }

            push_b(&mut buf, b"<rect data-idx=\"");
            push_i(&mut buf, i as i32);
            push_b(&mut buf, b"\" data-series=\"");
            push_i(&mut buf, series_idx as i32);
            push_b(&mut buf, b"\" data-v=\"");
            push_f2(&mut buf, values[i]);
            push_b(&mut buf, b"\" data-lbl=\"");
            escape_xml(&mut buf, &labels[i]);
            push_b(&mut buf, b"\" x=\"");
            push_i(&mut buf, x);
            push_b(&mut buf, b"\" y=\"");
            push_i(&mut buf, y);
            push_b(&mut buf, b"\" width=\"");
            push_i(&mut buf, w);
            push_b(&mut buf, b"\" height=\"");
            push_i(&mut buf, bh);
            push_b(&mut buf, b"\" fill=\"#");
            buf.extend_from_slice(&hx);
            push_b(&mut buf, b"\" rx=\"2\"/>");

            let trunc_lbl = truncate(&labels[i], 12);
            push_b(&mut buf, b"<text x=\"");
            push_i(&mut buf, x + w / 2);
            push_b(&mut buf, b"\" y=\"");
            push_i(&mut buf, pad_t + plot_h + 14);
            push_b(&mut buf, b"\" text-anchor=\"middle\" font-family=\"Arial,sans-serif\" font-size=\"9\" fill=\"#6b7280\" class=\"sp-xt\" data-full=\"");
            escape_xml(&mut buf, &labels[i]);
            push_b(&mut buf, b"\">");
            escape_xml(&mut buf, trunc_lbl);
            push_b(&mut buf, b"</text>");

            if show_text && bh > 14 {
                push_b(&mut buf, b"<text class=\"sp-val\" data-series=\"");
                push_i(&mut buf, series_idx as i32);
                push_b(&mut buf, b"\" x=\"");
                push_i(&mut buf, x + w / 2);
                push_b(&mut buf, b"\" y=\"");
                push_i(&mut buf, y - 4);
                push_b(&mut buf, b"\" text-anchor=\"middle\" font-family=\"Arial,sans-serif\" font-size=\"9\" fill=\"#374151\">");
                push_value_label(&mut buf, values[i]);
                push_b(&mut buf, b"</text>");
            }

            if flowing {
                push_b(&mut buf, b"</g>");
            }
        }
    }

    if has_legend {
        let leg_x = width - legend_w + 12;
        for (gi, gname) in group_names.iter().enumerate() {
            let ly = pad_t + 8 + gi as i32 * 18;
            svg_legend_item(
                &mut buf,
                gi as i32,
                gname,
                palette_color(pal, gi),
                leg_x,
                ly,
                14,
            );
        }
    }

    push_b(&mut buf, b"</svg>");
    html_suffix(&mut buf, hid, &slots_to_json(hover));
    unsafe { String::from_utf8_unchecked(buf) }
}

#[crate::sera_alias("bar_chart")]
#[crate::sera_builder]
pub fn build_bar_chart(input: &str) -> String {
    let (title_s, a, o) = parse_all(input);
    let title = title_s.as_str();
    let labels = a.labels.unwrap_or_default();
    let values = a.values.unwrap_or_default();
    let orient = o.orient_byte();
    let groups = o.color_groups.clone().unwrap_or_default();
    let hover = o.hj();
    let html = crate::plot::default::render_bars_html(
        title,
        &labels,
        &values,
        o.w(900),
        o.h(480),
        &hover,
        orient,
        &groups,
        o.show_text.unwrap_or(false),
        &o.xl(),
        &o.yl(),
        &o.pal(),
        o.color_hex.unwrap_or(0),
        o.grid(),
        &o.srt(),
        &o.lp(),
    );
    apply_h(html, &o)
}

#[crate::sera_alias("hbar", "barh", "horizontal_bar")]
#[crate::sera_builder]
pub fn build_hbar(input: &str) -> String {
    let (title_s, a, o) = parse_all(input);
    let title = title_s.as_str();
    let labels = a.labels.unwrap_or_default();
    let values = a.values.unwrap_or_default();
    let groups = o.color_groups.clone().unwrap_or_default();
    let hover = o.hj();
    let html = crate::plot::default::render_bars_html(
        title,
        &labels,
        &values,
        o.w(900),
        o.h(500),
        &hover,
        b'h',
        &groups,
        o.show_text.unwrap_or(true),
        &o.xl(),
        &o.yl(),
        &o.pal(),
        o.color_hex.unwrap_or(0),
        o.grid(),
        &o.srt(),
        &o.lp(),
    );
    apply(html, &o)
}

pub const BAR_PAD_L: i32 = 56;
pub const BAR_PAD_T: i32 = 36;
pub const BAR_PAD_B: i32 = 48;
pub const BAR_PAD_R: i32 = 20;

pub fn bar_plot_h(height: i32) -> i32 {
    (height - BAR_PAD_T - BAR_PAD_B).max(10)
}

pub fn render_bar_family_native(
    title: &str,
    labels: &[String],
    values: &[f64],
    opts: &crate::plot::canvas_points::NativeChartOpts,
) -> (String, u64) {
    use crate::html::hover::{html_id, html_prefix, html_suffix};
    use crate::plot::canvas_points::{pack_scalar_i16, push_scalar_patch_js_oriented};
    use crate::plot::statistical::common::{escape_xml, hex6, push_b, push_f2, push_i};

    let n = values.len().min(labels.len());
    let horizontal = opts.variant == "horizontal";
    let pad_l = if horizontal { 132 } else { BAR_PAD_L };
    let pad_t = BAR_PAD_T;
    let pad_r = BAR_PAD_R;
    let plot_w = (opts.width - pad_l - pad_r).max(10);
    let plot_h = bar_plot_h(opts.height);
    let axis_y = pad_t + plot_h;
    let axis_px = if horizontal { plot_w } else { plot_h };

    let (min_v_raw, max_v) = crate::bindings::utils::simd_ops::find_minmax(values);
    let min_v = min_v_raw.min(0.0);
    let range_v = (max_v - min_v).max(1e-12);
    let sizes_px = pack_scalar_i16(values, min_v, range_v, axis_px);
    let color = hex6(if opts.color_hex != 0 { opts.color_hex } else { 0x636EFA });
    let pitch = if horizontal { plot_h as f64 } else { plot_w as f64 } / (n.max(1) as f64);

    let hid = html_id();
    let svg_id = format!("spbarsvg{hid}");
    let mut buf = Vec::<u8>::with_capacity(n * 24 + 8192);
    html_prefix(&mut buf, title, hid);
    push_b(&mut buf, b"<svg id=\"");
    buf.extend_from_slice(svg_id.as_bytes());
    push_b(&mut buf, b"\" width=\"");
    push_i(&mut buf, opts.width);
    push_b(&mut buf, b"\" height=\"");
    push_i(&mut buf, opts.height);
    push_b(&mut buf, b"\" style=\"display:block\">");

    if opts.gridlines {
        push_b(&mut buf, b"<g stroke=\"#e2e8f0\">");
        for gi in 0..=4 {
            if horizontal {
                let gx = pad_l + (plot_w * gi) / 4;
                push_b(&mut buf, b"<line x1=\"");
                push_i(&mut buf, gx);
                push_b(&mut buf, b"\" x2=\"");
                push_i(&mut buf, gx);
                push_b(&mut buf, b"\" y1=\"");
                push_i(&mut buf, pad_t);
                push_b(&mut buf, b"\" y2=\"");
                push_i(&mut buf, pad_t + plot_h);
                push_b(&mut buf, b"\"/>");
            } else {
                let gy = pad_t + (plot_h * gi) / 4;
                push_b(&mut buf, b"<line x1=\"");
                push_i(&mut buf, pad_l);
                push_b(&mut buf, b"\" x2=\"");
                push_i(&mut buf, pad_l + plot_w);
                push_b(&mut buf, b"\" y1=\"");
                push_i(&mut buf, gy);
                push_b(&mut buf, b"\" y2=\"");
                push_i(&mut buf, gy);
                push_b(&mut buf, b"\"/>");
            }
        }
        push_b(&mut buf, b"</g>");
    }

    if horizontal {
        push_b(&mut buf, b"<line x1=\"");
        push_i(&mut buf, pad_l);
        push_b(&mut buf, b"\" x2=\"");
        push_i(&mut buf, pad_l);
        push_b(&mut buf, b"\" y1=\"");
        push_i(&mut buf, pad_t);
        push_b(&mut buf, b"\" y2=\"");
        push_i(&mut buf, pad_t + plot_h);
        push_b(&mut buf, b"\" stroke=\"#64748b\"/>");
    } else {
        push_b(&mut buf, b"<line x1=\"");
        push_i(&mut buf, pad_l);
        push_b(&mut buf, b"\" x2=\"");
        push_i(&mut buf, pad_l + plot_w);
        push_b(&mut buf, b"\" y1=\"");
        push_i(&mut buf, axis_y);
        push_b(&mut buf, b"\" y2=\"");
        push_i(&mut buf, axis_y);
        push_b(&mut buf, b"\" stroke=\"#64748b\"/>");
    }

    if !title.is_empty() {
        push_b(&mut buf, b"<text x=\"");
        push_i(&mut buf, opts.width / 2);
        push_b(&mut buf, b"\" y=\"22\" text-anchor=\"middle\" font-family=\"-apple-system,Arial,sans-serif\" font-weight=\"700\" font-size=\"15\" fill=\"#1a202c\">");
        escape_xml(&mut buf, title);
        push_b(&mut buf, b"</text>");
    }

    let tick_count = n.min(6);
    if tick_count > 0 && !horizontal {
        push_b(&mut buf, b"<g class=\"sp-xt\" fill=\"#6b7280\" font-family=\"Arial,sans-serif\" font-size=\"9\" text-anchor=\"middle\">");
        for t in 0..tick_count {
            let idx = if tick_count == 1 { 0 } else { t * (n - 1) / (tick_count - 1) };
            let x = pad_l as f64 + (idx as f64 + 0.5) * pitch;
            push_b(&mut buf, b"<text x=\"");
            push_f2(&mut buf, x);
            push_b(&mut buf, b"\" y=\"");
            push_i(&mut buf, axis_y + 14);
            push_b(&mut buf, b"\">");
            escape_xml(&mut buf, &labels[idx]);
            push_b(&mut buf, b"</text>");
        }
        push_b(&mut buf, b"</g>");
    }

    if horizontal {
        push_b(&mut buf, b"<g class=\"sp-yt\" fill=\"#374151\" font-family=\"Arial,sans-serif\" font-size=\"10\" text-anchor=\"end\">");
        for i in 0..n {
            let y = pad_t as f64 + (i as f64 + 0.5) * pitch;
            push_b(&mut buf, b"<text x=\"");
            push_i(&mut buf, pad_l - 8);
            push_b(&mut buf, b"\" y=\"");
            push_f2(&mut buf, y + 3.0);
            push_b(&mut buf, b"\">");
            escape_xml(&mut buf, crate::plot::statistical::common::truncate(&labels[i], 18));
            push_b(&mut buf, b"</text>");
        }
        push_b(&mut buf, b"</g>");
    }

    push_b(&mut buf, b"<g>");
    for i in 0..n {
        if horizontal {
            let y = pad_t as f64 + i as f64 * pitch + (pitch - (pitch - 1.0).max(1.0)) / 2.0;
            let h = (pitch - 1.0).max(1.0);
            push_b(&mut buf, b"<rect class=\"bar\" x=\"");
            push_i(&mut buf, pad_l);
            push_b(&mut buf, b"\" y=\"");
            push_f2(&mut buf, y);
            push_b(&mut buf, b"\" width=\"0\" height=\"");
            push_f2(&mut buf, h);
            push_b(&mut buf, b"\" fill=\"#");
            buf.extend_from_slice(&color);
            push_b(&mut buf, b"\"/>");
        } else {
            let x = pad_l as f64 + i as f64 * pitch;
            let w = (pitch - 1.0).max(1.0);
            push_b(&mut buf, b"<rect class=\"bar\" x=\"");
            push_f2(&mut buf, x);
            push_b(&mut buf, b"\" y=\"");
            push_i(&mut buf, axis_y);
            push_b(&mut buf, b"\" width=\"");
            push_f2(&mut buf, w);
            push_b(&mut buf, b"\" height=\"0\" fill=\"#");
            buf.extend_from_slice(&color);
            push_b(&mut buf, b"\"/>");
        }
    }
    push_b(&mut buf, b"</g></svg>");

    push_b(&mut buf, b"<script>(function(){");
    push_b(&mut buf, b"var svg=document.getElementById('");
    buf.extend_from_slice(svg_id.as_bytes());
    push_b(&mut buf, b"');");
    push_b(&mut buf, b"var BARS=svg.querySelectorAll('rect.bar');");
    push_b(&mut buf, b"function b64(s){var b=atob(s),n=b.length,a=new Int16Array(n/2);for(var i=0;i<n;i+=2)a[i/2]=b.charCodeAt(i)|(b.charCodeAt(i+1)<<8);return a;}");
    push_b(&mut buf, b"var H=b64('");
    buf.extend_from_slice(sizes_px.as_bytes());
    push_b(&mut buf, b"');");
    if horizontal {
        push_b(&mut buf, b"for(var i=0;i<BARS.length;i++){BARS[i].setAttribute('width',H[i]);}");
    } else {
        push_b(&mut buf, b"for(var i=0;i<BARS.length;i++){BARS[i].setAttribute('height',H[i]);BARS[i].setAttribute('y',");
        push_i(&mut buf, axis_y);
        push_b(&mut buf, b"-H[i]);}");
    }
    push_scalar_patch_js_oriented(&mut buf, hid, b"BARS", axis_px, !horizontal);
    push_b(&mut buf, b"})();</script>");

    html_suffix(&mut buf, hid, "[]");
    (unsafe { String::from_utf8_unchecked(buf) }, hid)
}

#[cfg(test)]
mod signed_scale_tests {
    use super::*;

    fn bars(orientation: u8, values: &[f64]) -> String {
        let labels: Vec<String> = (0..values.len()).map(|i| format!("category number {i}")).collect();
        render_bars_html("t", &labels, values, 600, 400, &[], orientation, &[], false, "", "", &[], 0, false, "none", "none")
    }

    fn widths(html: &str) -> Vec<f64> {
        html.match_indices("<rect data-idx=")
            .filter_map(|(i, _)| {
                let tag = &html[i..i + html[i..].find('>')?];
                let w = tag.split(" width=\"").nth(1)?;
                w[..w.find('"')?].parse().ok()
            })
            .collect()
    }

    #[test]
    fn horizontal_negative_values_draw_a_bar_left_of_zero() {
        let html = bars(b'h', &[30.0, -20.0, 10.0]);
        let w = widths(&html);
        assert_eq!(w.len(), 3);
        assert!(w.iter().all(|&x| x > 1.0), "{w:?}");
    }

    #[test]
    fn category_ticks_keep_the_full_label_for_rotation() {
        assert!(bars(b'v', &[1.0, 2.0]).contains("data-full=\"category number 0\""));
    }
}
