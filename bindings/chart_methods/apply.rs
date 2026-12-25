use crate::{json_str, apply_3d_cfg, extract_c3d_id};
use crate::plot::statistical::common::escape_xml_s;
use super::js::*;

pub(crate) fn apply_3d_wrapper_css(html: &str, css_body: &str) -> Option<String> {
    let cid = extract_c3d_id(html)?.to_string();
    let css = format!("<style>#{cid}.c3w{{{css_body}}}</style></head>");
    Some(crate::html::hover::inject_before_head(html, &css))
}

pub(crate) fn apply_joint_wrapper_css(html: &str, css_body: &str) -> Option<String> {
    if !html.contains("class=\"sp-joint-grid\"") {
        return None;
    }
    let css = format!("<style>.sp-joint-grid{{{css_body}}}</style></head>");
    Some(crate::html::hover::inject_before_head(html, &css))
}

fn unescape_xml(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

pub(crate) fn apply_to_joint_panel(html: &str, transform: impl FnOnce(String) -> String) -> Option<String> {
    let marker = "class=\"sp-joint-panel\"";
    let panel_pos = html.find(marker)?;
    let needle = "srcdoc=\"";
    let rel = html[panel_pos..].find(needle)?;
    let start = panel_pos + rel + needle.len();
    let end = start + html[start..].find('"')?;
    let inner = unescape_xml(&html[start..end]);
    let transformed = transform(inner);
    let reescaped = escape_xml_s(&transformed);
    let mut out = String::with_capacity(html.len() + reescaped.len());
    out.push_str(&html[..start]);
    out.push_str(&reescaped);
    out.push_str(&html[end..]);
    Some(out)
}

pub(crate) fn apply_3d_overlay(html: &str, inner: &str) -> Option<String> {
    let cid = extract_c3d_id(html)?;
    let needle = format!("id=\"{cid}c\"");
    let pos = html.find(&needle)?;
    let close_rel = html[pos..].find("</canvas>")?;
    let insert_at = pos + close_rel + "</canvas>".len();
    let overlay = format!(
        "<svg width=\"100%\" height=\"100%\" style=\"position:absolute;inset:0;pointer-events:none\" preserveAspectRatio=\"none\">{inner}</svg>"
    );
    let mut out = String::with_capacity(html.len() + overlay.len());
    out.push_str(&html[..insert_at]);
    out.push_str(&overlay);
    out.push_str(&html[insert_at..]);
    Some(out)
}

pub(crate) fn apply_despine(html: String) -> String {
    crate::html::hover::inject_before_head(&html, "<style>.sp-ax-x,.sp-ax-y{display:none!important}</style></head>")
}

pub(crate) fn apply_no_value(html: String) -> String {
    crate::html::hover::inject_before_head(&html, "<style>.sp-val{display:none!important}</style></head>")
}

pub(crate) fn apply_watermark(html: String, text: &str, opacity: f64) -> String {
    let o = opacity.clamp(0.0, 1.0);
    let css = format!(
        "<style>.sp-watermark{{position:fixed;top:50%;left:50%;transform:translate(-50%,-50%) rotate(-28deg);font-size:42px;font-weight:800;letter-spacing:.08em;color:rgba(148,163,184,{o});pointer-events:none;z-index:1;white-space:nowrap;user-select:none;font-family:-apple-system,Arial,sans-serif}}</style></head>",
    );
    let html = crate::html::hover::inject_before_head(&html, &css);
    let snippet = format!(
        "<div class=\"sp-watermark\">{}</div></body>",
        text.replace('&', "&amp;").replace('<', "&lt;")
    );
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_caption(html: String, text: &str) -> String {
    let css = "<style>.sp-caption{text-align:center;font-size:11px;color:#94a3b8;margin:6px 0 0;font-family:-apple-system,Arial,sans-serif}</style></head>";
    let html = crate::html::hover::inject_before_head(&html, css);
    let snippet = format!(
        "<script>window.__sp_caption__={};{}</script></body>",
        json_str(text),
        SP_CAPTION_JS
    );
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_glow(html: String, color: &str) -> String {
    if let Some(out) = apply_3d_wrapper_css(
        &html,
        &format!("filter:drop-shadow(0 0 8px {color})"),
    ) {
        return out;
    }
    let mut html = html;
    if let Some(svg_pos) = html.find("<svg") {
        if let Some(rel_end) = html[svg_pos..].find('>') {
            let insert_at = svg_pos + rel_end + 1;
            let defs = format!(
                "<defs><filter id=\"sp-glow-f\" filterUnits=\"userSpaceOnUse\" x=\"-10%\" y=\"-10%\" width=\"120%\" height=\"120%\"><feDropShadow dx=\"0\" dy=\"0\" stdDeviation=\"4\" flood-color=\"{}\" flood-opacity=\"0.85\"/></filter></defs>",
                color
            );
            html.insert_str(insert_at, &defs);
        }
    }
    crate::html::hover::inject_before_head(&html, "<style>svg [data-idx]{filter:url(#sp-glow-f)}</style></head>")
}

pub(crate) fn apply_neon_bloom(html: String, color: &str) -> String {
    if let Some(out) = apply_3d_wrapper_css(
        &html,
        &format!("filter:drop-shadow(0 0 20px {color}) drop-shadow(0 0 8px {color})"),
    ) {
        return out;
    }
    let mut html = html;
    if let Some(svg_pos) = html.find("<svg") {
        if let Some(rel_end) = html[svg_pos..].find('>') {
            let insert_at = svg_pos + rel_end + 1;
            let defs = format!(
                "<defs><filter id=\"sp-bloom\" filterUnits=\"userSpaceOnUse\" x=\"-10%\" y=\"-10%\" width=\"120%\" height=\"120%\" color-interpolation-filters=\"sRGB\">\
                <feFlood flood-color=\"{c}\" flood-opacity=\"1\" result=\"fc\"/>\
                <feComposite in=\"fc\" in2=\"SourceGraphic\" operator=\"in\" result=\"col\"/>\
                <feGaussianBlur in=\"col\" stdDeviation=\"16\" result=\"o3\"/>\
                <feGaussianBlur in=\"col\" stdDeviation=\"7\" result=\"o2\"/>\
                <feGaussianBlur in=\"col\" stdDeviation=\"2.5\" result=\"o1\"/>\
                <feMerge>\
                <feMergeNode in=\"o3\"/><feMergeNode in=\"o3\"/>\
                <feMergeNode in=\"o2\"/><feMergeNode in=\"o1\"/>\
                <feMergeNode in=\"SourceGraphic\"/>\
                </feMerge></filter></defs>",
                c = color
            );
            html.insert_str(insert_at, &defs);
        }
    }
    crate::html::hover::inject_before_head(&html, "<style>svg [data-idx],svg path[stroke]:not([stroke=\"none\"]),svg circle[fill]:not([fill=\"none\"]),svg line[stroke]{filter:url(#sp-bloom)}</style></head>")
}

pub(crate) fn apply_void(html: String, bg_color: &str) -> String {
    let css = format!(
        "<style>\
        body,html{{background:{bg}!important}}\
        [id^='spp'],.c3w{{background:{bg}!important;border-radius:8px}}\
        svg text:not([data-idx]):not([data-ink]):not([fill^='#e']):not([fill^='#f']):not([fill^='#a']):not([fill^='#c']){{fill:#94a3b8!important}}\
        {ink}{card}\
        svg line[stroke='#e2e8f0'],svg line[stroke='#cbd5e1'],svg line[stroke='#f1f5f9']{{stroke:#1e293b!important}}\
        </style></head>",
        bg = bg_color,
        ink = crate::html::hover::DARK_INK_CSS,
        card = crate::html::hover::CLEAR_CARD_CSS
    );
    let bg_json = json_str(bg_color);
    let js = format!(
        "<script>(function(){{\
        var svg=document.querySelector('svg');\
        if(!svg)return;\
        var vb=svg.viewBox.baseVal;\
        var sw=vb&&vb.width>0?vb.width:+(svg.getAttribute('width')||900);\
        var sh=vb&&vb.height>0?vb.height:+(svg.getAttribute('height')||500);\
        var ns='http://www.w3.org/2000/svg';\
        var bg=document.createElementNS(ns,'rect');\
        bg.setAttribute('width','100%');bg.setAttribute('height','100%');\
        bg.setAttribute('fill',{bg});\
        var first=svg.firstChild;\
        if(first&&first.nodeName==='rect'){{first.setAttribute('fill',{bg});}}else{{svg.insertBefore(bg,(function(n){{while(n&&n.parentNode!==svg)n=n.parentNode;return n||null;}})(first));}}\
        var n=Math.ceil(sw*sh/3800);\
        var seed=2654435761;\
        function rand(){{seed=(seed^(seed<<13))>>>0;seed=(seed^(seed>>7))>>>0;seed=(seed^(seed<<17))>>>0;return seed/4294967296;}}\
        var sg=svg.insertBefore(document.createElementNS(ns,'g'),svg.firstChild.nextSibling||svg.firstChild);\
        sg.setAttribute('pointer-events','none');\
        for(var i=0;i<n;i++){{\
        var c=document.createElementNS(ns,'circle');\
        c.setAttribute('cx',(rand()*sw).toFixed(1));\
        c.setAttribute('cy',(rand()*sh).toFixed(1));\
        c.setAttribute('r',(rand()*1.1+0.2).toFixed(2));\
        c.setAttribute('fill','#ffffff');\
        c.setAttribute('fill-opacity',(rand()*0.32+0.04).toFixed(2));\
        sg.appendChild(c);\
        }}\
        }})();</script></body>",
        bg = bg_json
    );
    crate::html::hover::inject_before_body(
        &crate::html::hover::inject_before_head(&html, &css),
        &js,
    )
}

fn extract_bracket_range(html: &str, marker: &str) -> Option<(f64, f64)> {
    let start = html.find(marker)? + marker.len();
    let end = html[start..].find(']')? + start;
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for tok in html[start..end].split(',') {
        if let Ok(v) = tok.trim().parse::<f64>() {
            if v < lo {
                lo = v;
            }
            if v > hi {
                hi = v;
            }
        }
    }
    if lo.is_finite() && hi.is_finite() {
        Some((lo, hi))
    } else {
        None
    }
}

fn extract_attr_range(html: &str, attr: &str) -> Option<(f64, f64)> {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    let mut from = 0usize;
    while let Some(rel) = html[from..].find(attr) {
        let start = from + rel + attr.len();
        let end = start + html[start..].find('"')?;
        if let Ok(v) = html[start..end].parse::<f64>() {
            if v < lo {
                lo = v;
            }
            if v > hi {
                hi = v;
            }
        }
        from = end;
    }
    if lo.is_finite() && hi.is_finite() {
        Some((lo, hi))
    } else {
        None
    }
}

fn strip_existing_colorbar(html: &str) -> String {
    let Some(marker_pos) = html.find(OVERLAY_COLORBAR) else {
        return html.to_string();
    };
    let Some(div_start) = html[..marker_pos].rfind("<div") else {
        return html.to_string();
    };
    let Some(rel_end) = html[marker_pos..].find("</div>") else {
        return html.to_string();
    };
    let div_end = marker_pos + rel_end + "</div>".len();
    let mut out = String::with_capacity(html.len());
    out.push_str(&html[..div_start]);
    out.push_str(&html[div_end..]);
    out
}

const COLORBAR_STOPS: [&str; 5] = ["#6366f1", "#06b6d4", "#22c55e", "#fbbf24", "#ef4444"];
const COLORBAR_3D_STOPS: [&str; 5] = ["#00008f", "#00ffff", "#00ff00", "#ffff00", "#ff0000"];
const NATIVE_COLORBAR: &str = "class=\"sp-leg-grp sp-cbar\"";
const OVERLAY_COLORBAR: &str =
    "box-shadow:0 2px 8px rgba(0,0,0,.25),0 0 0 1px rgba(255,255,255,.15)";

const COLORBAR_3D_LAYOUT: [(&str, &str, u32, u32, &str); 4] = [
    ("left", "top:50%;left:10px;transform:translateY(-50%)", 14, 150, "left:18px"),
    ("top", "top:10px;left:50%;transform:translateX(-50%)", 150, 14, "top:16px"),
    ("bottom", "bottom:10px;left:50%;transform:translateX(-50%)", 150, 14, "top:16px"),
    (
        "right",
        "top:50%;right:10px;transform:translateY(-50%)",
        14,
        150,
        "right:18px;text-align:right",
    ),
];

const COLORBAR_LABEL_CSS: &str =
    "position:absolute;font-size:10px;color:#94a3b8;font-family:-apple-system,Arial,sans-serif;\
     white-space:nowrap";

pub(crate) fn colorbar_tick(v: f64) -> String {
    let a = v.abs();

    if a >= 10_000.0 {
        format!("{}k", (v / 1000.0).round())
    } else if a >= 100.0 || v.fract() == 0.0 {
        format!("{}", v.round())
    } else if a >= 10.0 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    }
}

struct Colorbar<'a> {
    pos: &'a str,
    lo: f64,
    hi: f64,
}

impl<'a> Colorbar<'a> {
    fn read(html: &str, position: &'a str, is_3d: bool) -> Self {
        let pos = match position {
            "left" | "right" | "top" | "bottom" => position,
            _ => "right",
        };
        let range = if is_3d {
            extract_bracket_range(html, ",Z=[")
        } else {
            extract_attr_range(html, "data-v=\"").or_else(|| extract_attr_range(html, "data-y=\""))
        };
        let (lo, hi) = range.unwrap_or((0.0, 1.0));

        Self { pos, lo, hi }
    }

    fn horizontal(&self) -> bool {
        self.pos == "top" || self.pos == "bottom"
    }

    fn inside_svg(&self, html: &str) -> String {
        let stops = COLORBAR_STOPS.map(json_str).join(",");
        let cfg = format!(
            "{{\"pos\":{},\"lo\":{},\"hi\":{},\"stops\":[{stops}]}}",
            json_str(self.pos),
            json_str(&colorbar_tick(self.lo)),
            json_str(&colorbar_tick(self.hi)),
        );
        let script = format!("<script>window.__sp_colorbar__={cfg};{SP_COLORBAR_JS}</script>");

        crate::html::hover::inject_before_body(html, &format!("{script}</body>"))
    }

    fn overlay(&self, html: &str, stops: &[&str]) -> String {
        let (_, css_pos, w, h, side) = COLORBAR_3D_LAYOUT
            .into_iter()
            .find(|layout| layout.0 == self.pos)
            .unwrap_or(COLORBAR_3D_LAYOUT[3]);
        let direction = if self.horizontal() { "right" } else { "top" };
        let gradient = format!("linear-gradient(to {direction},{})", stops.join(","));
        let (lo_pos, hi_pos) = if self.horizontal() {
            ("left:0", "right:0")
        } else {
            ("bottom:0", "top:0")
        };

        let label = |at: &str, v: f64| {
            format!("<span style=\"{COLORBAR_LABEL_CSS};{side};{at}\">{}</span>", colorbar_tick(v))
        };
        let style = format!(
            "position:absolute;{css_pos};width:{w}px;height:{h}px;background:{gradient};\
             border-radius:4px;{OVERLAY_COLORBAR};z-index:50"
        );
        let bar = format!(
            "<div style=\"{style}\">{}{}</div>",
            label(lo_pos, self.lo),
            label(hi_pos, self.hi),
        );

        html.replacen("</button></div>", &format!("</button>{bar}</div>"), 1)
    }
}

fn with_colorbar(html: String, position: &str, stops_3d: &[&str]) -> String {
    let is_3d = html.contains("class=\"c3w\"");
    let colorbar = Colorbar::read(&html, position, is_3d);

    if is_3d {
        colorbar.overlay(&html, stops_3d)
    } else {
        colorbar.inside_svg(&html)
    }
}

pub(crate) fn apply_colorbar(html: String, position: &str) -> String {
    if html.contains(NATIVE_COLORBAR) {
        return html;
    }

    with_colorbar(strip_existing_colorbar(&html), position, &COLORBAR_3D_STOPS)
}

pub(crate) fn apply_heatify(html: String, position: &str) -> String {
    if html.contains(NATIVE_COLORBAR) {
        return html;
    }

    let gauged = html.contains(OVERLAY_COLORBAR) || html.contains("window.__sp_colorbar__=");
    let recolor = format!("<script>{SP_COLOR_DENSITY_JS}</script></body>");
    let recolored = crate::html::hover::inject_before_body(&html, &recolor);

    if gauged {
        return recolored;
    }

    with_colorbar(recolored, position, &COLORBAR_STOPS)
}

pub(crate) fn apply_orient3d(html: String, mode: &str) -> String {
    let (yaw, pitch) = crate::plot::scene3d::Orientation3D::from_str(mode).angles();
    let marker = "var yaw=";
    if let Some(start) = html.find(marker) {
        if let Some(rel) = html[start..].find(",zoom=") {
            let end = start + rel;
            let mut out = String::with_capacity(html.len() + 16);
            out.push_str(&html[..start]);
            out.push_str(&format!("var yaw={:.4},pitch={:.4}", yaw, pitch));
            out.push_str(&html[end..]);
            return out;
        }
    }
    html
}

pub(crate) fn apply_highlight(html: String, index: usize, color: &str) -> String {
    let css = format!(
        "<style>svg [data-idx=\"{}\"]{{fill:{}!important;stroke:{}!important;filter:drop-shadow(0 0 6px {})}}</style></head>",
        index, color, color, color
    );
    let html = crate::html::hover::inject_before_head(&html, &css);
    let grow = format!(
        concat!(
            "document.querySelectorAll('svg circle[data-idx=\"{index}\"]').forEach(function(c){{",
            "var r=parseFloat(c.getAttribute('r'))||0;",
            "if(r>0&&r<7)c.setAttribute('r',7);",
            "}});"
        ),
        index = index
    );

    crate::html::hover::inject_before_body(&html, &model_snippet("", &grow))
}

pub(crate) fn primed_snippet(assign: &str, js: &str) -> String {
    model_snippet("", js).replacen("<script>", &format!("<script>{assign}"), 1)
}

pub(crate) fn text_snippet(assign: &str) -> String {
    primed_snippet(assign, &format!("{SP_TEXT_JS};{SP_TEXT_CLEAR_JS}"))
}

pub(crate) fn stat_snippet(assign: &str, js: &str) -> String {
    model_snippet(assign, &format!("{SP_STAT_JS}{js}"))
}

pub(crate) fn model_snippet(assign: &str, js: &str) -> String {
    let helpers = [
        SP_STACK_INIT_JS,
        SP_AFTER_ANIM_JS,
        SP_MODEL_JS,
        SP_HEADER_CLEAR_JS,
        SP_LINE_LABEL_JS,
    ]
    .concat();
    let mark = "var __spPre=window.__spHeaderMark();";
    let clear = "window.__spHeaderClear(__spPre)";
    let body = format!("{assign}{mark}{js};{clear}");
    let deferred = format!("window.__spAfterAnim(function(){{{body}}});");

    format!("{SP_OVERLAY_FONT_CSS}<script>{helpers}{deferred}</script></body>")
}

pub(crate) fn apply_hline(html: String, value: f64, color: &str, label: Option<&str>) -> String {
    let cfg = format!(
        "{{\"v\":{},\"c\":{},\"lbl\":{}}}",
        value,
        json_str(color),
        label.map(json_str).unwrap_or_else(|| "null".to_string())
    );
    let snippet = model_snippet(&format!("window.__sp_hline__={};", cfg), SP_HLINE_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_trendline(html: String, color: &str, width: f64) -> String {
    let cfg = format!("{{\"c\":{},\"w\":{}}}", json_str(color), width);
    let snippet = model_snippet(&format!("window.__sp_trendline__={};", cfg), SP_TRENDLINE_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_annotate_extreme(
    html: String,
    mode: &str,
    color: &str,
    label: Option<&str>,
) -> String {
    let cfg = format!(
        "{{\"mode\":{},\"c\":{},\"lbl\":{}}}",
        json_str(mode),
        json_str(color),
        label.map(json_str).unwrap_or_else(|| "null".to_string())
    );
    let snippet = model_snippet(&format!("window.__sp_annotate_extreme__={};", cfg), SP_ANNOTATE_EXTREME_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_reference_band(html: String, low: f64, high: f64, color: &str, opacity: f64) -> String {
    let cfg = format!(
        "{{\"lo\":{},\"hi\":{},\"c\":{},\"op\":{}}}",
        low,
        high,
        json_str(color),
        opacity.clamp(0.0, 1.0)
    );
    let snippet = model_snippet(&format!("window.__sp_ref_band__={};", cfg), SP_REFERENCE_BAND_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_responsive(html: String) -> String {
    crate::html::hover::inject_before_head(&html, "<style>html,body{max-width:100%;overflow:hidden}body>div{max-width:100%;min-width:0}svg{max-width:100%;width:100%;height:auto;display:block}canvas,.c3w,.sp-wrap,.chart-container{max-width:100%;overflow:hidden}</style></head>")
}

pub(crate) fn apply_value_labels(html: String, decimals: i32, color: &str) -> String {
    let cfg = format!("{{\"d\":{},\"c\":{}}}", decimals.max(0), json_str(color));
    let snippet = model_snippet(&format!("window.__sp_value_labels__={};", cfg), SP_VALUE_LABELS_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_error_bars(html: String, margin: f64, color: &str) -> String {
    let cfg = format!("{{\"m\":{},\"c\":{}}}", margin.abs(), json_str(color));
    let snippet = stat_snippet(&format!("window.__sp_error_bars__={};", cfg), SP_ERROR_BARS_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_delta_labels(html: String, pos_color: &str, neg_color: &str) -> String {
    let cfg = format!(
        "{{\"pc\":{},\"nc\":{}}}",
        json_str(pos_color),
        json_str(neg_color)
    );
    let snippet = model_snippet(&format!("window.__sp_delta_labels__={};", cfg), SP_DELTA_LABELS_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_cumulative_line(html: String, color: &str) -> String {
    let cfg = format!("{{\"c\":{}}}", json_str(color));
    let snippet = model_snippet(&format!("window.__sp_cumulative_line__={};", cfg), SP_CUMULATIVE_LINE_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_rank_badges(html: String, top_n: usize, color: &str) -> String {
    let cfg = format!("{{\"n\":{},\"c\":{}}}", top_n.max(1), json_str(color));
    let snippet = model_snippet(&format!("window.__sp_rank_badges__={};", cfg), SP_RANK_BADGES_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_log_scale(html: String) -> String {
    let snippet = format!("<script>{}</script></body>", SP_LOG_SCALE_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_moving_average(html: String, window: usize, color: &str) -> String {
    let cfg = format!("{{\"w\":{},\"c\":{}}}", window.max(1), json_str(color));
    let snippet = model_snippet(&format!("window.__sp_moving_avg__={};", cfg), SP_MOVING_AVG_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_outliers(html: String, threshold_std: f64, color: &str) -> String {
    let cfg = format!("{{\"t\":{},\"c\":{}}}", threshold_std.max(0.1), json_str(color));
    let snippet = format!(
        concat!(
            "<script>{clear}var __spOutPre=window.__spHeaderMark();",
            "window.__sp_outliers__={cfg};{js};",
            "window.__spHeaderClear(__spOutPre);</script></body>"
        ),
        clear = SP_HEADER_CLEAR_JS,
        cfg = cfg,
        js = SP_OUTLIERS_JS
    );
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_rolling_median(html: String, window: usize, color: &str) -> String {
    let cfg = format!("{{\"w\":{},\"c\":{}}}", window.max(1), json_str(color));
    let snippet = model_snippet(&format!("window.__sp_rolling_median__={};", cfg), SP_ROLLING_MEDIAN_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_change_points(html: String, threshold_std: f64, color: &str) -> String {
    let cfg = format!("{{\"t\":{},\"c\":{}}}", threshold_std.max(0.1), json_str(color));
    let snippet = model_snippet(&format!("window.__sp_change_points__={};", cfg), SP_CHANGE_POINTS_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_rank_labels(html: String, ascending: bool) -> String {
    let cfg = format!("{{\"asc\":{}}}", ascending);
    let snippet = model_snippet(&format!("window.__sp_rank_labels__={};", cfg), SP_RANK_LABELS_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_fill_between(html: String, color: &str, opacity: f64) -> String {
    let cfg = format!("{{\"c\":{},\"op\":{}}}", json_str(color), opacity.clamp(0.0, 1.0));
    let snippet = format!(
        "<script>window.__sp_fill_between__={};{}</script></body>",
        cfg, SP_FILL_BETWEEN_JS
    );
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_box_annotate(html: String, color: &str) -> String {
    let cfg = format!("{{\"c\":{}}}", json_str(color));
    let snippet = model_snippet(&format!("window.__sp_box_annotate__={};", cfg), SP_BOX_ANNOTATE_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_pct_of_total(html: String, decimals: i32, color: &str) -> String {
    let cfg = format!(
        "{{\"d\":{},\"c\":{}}}",
        decimals.max(0),
        json_str(color)
    );
    let snippet = model_snippet(&format!("window.__sp_pct_of_total__={};", cfg), SP_PCT_OF_TOTAL_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_correlation_badge(html: String, color: &str) -> String {
    let cfg = format!("{{\"c\":{}}}", json_str(color));
    let snippet = format!(
        "<script>window.__sp_correlation_badge__={};{}</script></body>",
        cfg, SP_CORRELATION_BADGE_JS
    );
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_highlight_range(html: String, low: usize, high: usize, color: &str, opacity: f64) -> String {
    let cfg = format!(
        "{{\"lo\":{},\"hi\":{},\"c\":{},\"op\":{}}}",
        low,
        high,
        json_str(color),
        opacity.clamp(0.0, 1.0)
    );
    let snippet = model_snippet(&format!("window.__sp_highlight_range__={};", cfg), SP_HIGHLIGHT_RANGE_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_iqr_band(html: String, color: &str, opacity: f64) -> String {
    let cfg = format!("{{\"c\":{},\"op\":{}}}", json_str(color), opacity.clamp(0.0, 1.0));
    let snippet = stat_snippet(&format!("window.__sp_iqr_band__={};", cfg), SP_IQR_BAND_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_growth_badge(html: String, color: &str) -> String {
    let cfg = format!("{{\"c\":{}}}", json_str(color));
    let snippet = model_snippet(&format!("window.__sp_growth_badge__={};", cfg), SP_GROWTH_BADGE_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_zscore_heat(html: String) -> String {
    let snippet = model_snippet("window.__sp_zscore_heat__=true;", SP_ZSCORE_HEAT_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_pareto_marker(html: String, threshold_pct: f64, color: &str) -> String {
    let cfg = format!(
        "{{\"t\":{},\"c\":{}}}",
        threshold_pct.clamp(1.0, 99.0),
        json_str(color)
    );
    let snippet = model_snippet(&format!("window.__sp_pareto_marker__={};", cfg), SP_PARETO_MARKER_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_diff_from_mean(html: String, pos_color: &str, neg_color: &str) -> String {
    let cfg = format!(
        "{{\"pc\":{},\"nc\":{}}}",
        json_str(pos_color),
        json_str(neg_color)
    );
    let snippet = model_snippet(&format!("window.__sp_diff_from_mean__={};", cfg), SP_DIFF_FROM_MEAN_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_rolling_std_band(html: String, window: usize, color: &str, opacity: f64) -> String {
    let cfg = format!(
        "{{\"w\":{},\"c\":{},\"op\":{}}}",
        window.max(1),
        json_str(color),
        opacity.clamp(0.0, 1.0)
    );
    let snippet = stat_snippet(&format!("window.__sp_rolling_std_band__={};", cfg), SP_ROLLING_STD_BAND_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_forecast_line(html: String, periods: usize, color: &str) -> String {
    let cfg = format!("{{\"n\":{},\"c\":{}}}", periods.max(1), json_str(color));
    let assign = format!("window.__sp_forecast_line__={cfg};");
    let snippet = stat_snippet(&assign, &format!("{SP_SQUEEZE_JS}{SP_FORECAST_LINE_JS}"));
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_percentile_band(html: String, low_pct: f64, high_pct: f64, color: &str, opacity: f64) -> String {
    let cfg = format!(
        "{{\"lo\":{},\"hi\":{},\"c\":{},\"op\":{}}}",
        low_pct.clamp(0.0, 100.0),
        high_pct.clamp(0.0, 100.0),
        json_str(color),
        opacity.clamp(0.0, 1.0)
    );
    let snippet = stat_snippet(&format!("window.__sp_percentile_band__={};", cfg), SP_PERCENTILE_BAND_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_scatter_regression(html: String, color: &str, width: f64) -> String {
    let cfg = format!("{{\"c\":{},\"w\":{}}}", json_str(color), width.max(0.5));
    let snippet = format!(
        "<script>window.__sp_scatter_regression__={};{}</script></body>",
        cfg, SP_SCATTER_REGRESSION_JS
    );
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_cluster(html: String, eps: f64, min_samples: usize) -> String {
    let cfg = format!("{{\"eps\":{},\"m\":{}}}", eps.max(0.001), min_samples.max(1));
    let snippet = format!(
        "<script>window.__sp_cluster__={};{}</script></body>",
        cfg, SP_CLUSTER_JS
    );
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_nice_x_axis(html: String, step: Option<f64>) -> String {
    let step = step
        .filter(|s| s.is_finite() && *s > 0.0)
        .map(|s| s.to_string())
        .unwrap_or_else(|| "null".to_string());

    let config = format!("window.__sp_nice_x__={{step:{step}}};");
    let snippet = format!("<script>{config}{SP_NICE_X_AXIS_JS}</script></body>");

    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_rotate_labels(html: String, angle: i32) -> String {
    let snippet = format!("<script>window.__sp_rotate_labels__={};{}</script></body>", angle, SP_ROTATE_LABELS_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_subtitle(html: String, text: &str) -> String {
    let snippet = format!(
        "<script>{}window.__sp_subtitle__={};{}</script></body>",
        SP_HEADROOM_JS,
        json_str(text),
        SP_SUBTITLE_JS
    );
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_shadow(html: String, blur: i32, color: &str) -> String {
    let css = format!(
        "<meta name=\"sp-shadow\" content=\"0 {0}px {1}px -8px {2}\"><style>[id^='spp'],.c3w{{box-shadow:0 {0}px {1}px -8px {2} !important}}</style></head>",
        blur / 2,
        blur,
        color
    );
    crate::html::hover::inject_before_head(&html, &css)
}

pub(crate) fn apply_pulse(
    html: String,
    duration: f64,
    indices: Option<&[usize]>,
    above: Option<f64>,
    color: Option<&str>,
) -> String {
    let d = duration.max(0.1);
    let keyframes = "@keyframes sp-pulse{0%,100%{opacity:1}50%{opacity:.55}}";
    if let Some(c) = color {
        let css = format!(
            "<style>{}@keyframes sp-pulse-c{{0%,100%{{fill:var(--sp-c0,currentColor)}}50%{{fill:var(--sp-c1,currentColor)}}}}</style></head>",
            keyframes
        );
        let html = crate::html::hover::inject_before_head(&html, &css);
        let selector = match indices {
            Some(idxs) if !idxs.is_empty() => idxs
                .iter()
                .map(|i| format!("svg [data-idx=\"{}\"]", i))
                .collect::<Vec<_>>()
                .join(","),
            _ if above.is_some() => "svg [data-v],svg [data-idx][data-y]".to_string(),
            _ => "svg [data-idx]".to_string(),
        };
        let thr = above.map(|t| t.to_string()).unwrap_or_else(|| "null".to_string());
        let snippet = format!(
            "<script>(function(){{var sel={},c={},d={},thr={};document.querySelectorAll(sel).forEach(function(e){{if(thr!==null){{var v=parseFloat(e.getAttribute('data-v')||e.getAttribute('data-y'));if(!(v>thr))return;}}var f=e.getAttribute('fill')||getComputedStyle(e).fill||'currentColor';e.style.setProperty('--sp-c0',f);e.style.setProperty('--sp-c1',c);e.style.setProperty('animation','sp-pulse '+d+'s ease-in-out infinite, sp-pulse-c '+d+'s ease-in-out infinite','important');}});}})();</script></body>",
            json_str(&selector), json_str(c), d, thr
        );
        return crate::html::hover::inject_before_body(&html, &snippet);
    }
    if let Some(thr) = above {
        let css = format!("<style>{}</style></head>", keyframes);
        let html = crate::html::hover::inject_before_head(&html, &css);
        let snippet = format!(
            "<script>(function(){{var thr={},d={};document.querySelectorAll('svg [data-v],svg [data-idx][data-y]').forEach(function(e){{if(parseFloat(e.getAttribute('data-v')||e.getAttribute('data-y'))>thr){{e.style.setProperty('animation','sp-pulse '+d+'s ease-in-out infinite','important');}}}});}})();</script></body>",
            thr, d
        );
        return crate::html::hover::inject_before_body(&html, &snippet);
    }
    let selector = match indices {
        Some(idxs) if !idxs.is_empty() => idxs
            .iter()
            .map(|i| format!("svg [data-idx=\"{}\"]", i))
            .collect::<Vec<_>>()
            .join(","),
        _ => "svg [data-idx]".to_string(),
    };
    let css = format!(
        "<style>{}{}{{animation:sp-pulse {}s ease-in-out infinite !important}}</style></head>",
        keyframes, selector, d
    );
    crate::html::hover::inject_before_head(&html, &css)
}

pub(crate) fn apply_outline(html: String, color: &str, width: f64) -> String {
    let css = format!(
        "<style>svg [data-idx]{{stroke:{} !important;stroke-width:{}px !important}}</style></head>",
        color, width
    );
    crate::html::hover::inject_before_head(&html, &css)
}

pub(crate) fn apply_turning_points(html: String, peak_color: &str, trough_color: &str) -> String {
    let cfg = format!(
        "{{\"pc\":{},\"tc\":{}}}",
        json_str(peak_color),
        json_str(trough_color)
    );
    let snippet = stat_snippet(&format!("window.__sp_turning_points__={};", cfg), SP_TURNING_POINTS_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_sigma_bands(html: String, n: f64, color: &str, opacity: f64) -> String {
    let cfg = format!(
        "{{\"n\":{},\"c\":{},\"op\":{}}}",
        n,
        json_str(color),
        opacity.clamp(0.0, 1.0)
    );
    let snippet = stat_snippet(&format!("window.__sp_sigma_bands__={};", cfg), SP_SIGMA_BANDS_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_annotate_gap(html: String, idx1: usize, idx2: usize, color: &str) -> String {
    let cfg = format!("{{\"i1\":{},\"i2\":{},\"c\":{}}}", idx1, idx2, json_str(color));
    let snippet = model_snippet(&format!("window.__sp_annotate_gap__={};", cfg), SP_ANNOTATE_GAP_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_event_markers(html: String, indices: &[usize], labels: &[String], color: &str) -> String {
    let cfg = serde_json::json!({ "i": indices, "l": labels, "c": color }).to_string();
    let snippet = model_snippet(&format!("window.__sp_event_markers__={};", cfg), SP_EVENT_MARKERS_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_callout(html: String, index: usize, text: &str, color: &str) -> String {
    let cfg = format!(
        "{{\"i\":{},\"t\":{},\"c\":{}}}",
        index,
        json_str(text),
        json_str(color)
    );
    let snippet = model_snippet(&format!("window.__sp_callout__={};", cfg), SP_CALLOUT_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_threshold_crossings(html: String, threshold: f64, up_color: &str, down_color: &str) -> String {
    let cfg = format!(
        "{{\"t\":{},\"up\":{},\"dn\":{}}}",
        threshold,
        json_str(up_color),
        json_str(down_color)
    );
    let snippet = stat_snippet(&format!("window.__sp_threshold_crossings__={};", cfg), SP_THRESHOLD_CROSSINGS_JS);
    crate::html::hover::inject_before_body(&html, &snippet)
}

pub(crate) fn apply_stats_badge(html: String, color: &str) -> String {
    let cfg = format!("{{\"c\":{}}}", json_str(color));
    let snippet = format!(
        "<script>window.__sp_stats_badge__={};{}</script></body>",
        cfg, SP_STATS_BADGE_JS
    );
    crate::html::hover::inject_before_body(&html, &snippet)
}

fn texture_pattern_body(pattern: &str) -> (&'static str, u32, u32, &'static str) {
    match pattern {
        "dots" | "dotted" => (
            "<circle cx=\"5\" cy=\"5\" r=\"1.1\" fill=\"#000\"/>",
            10,
            10,
            "",
        ),
        "diagonal" | "diag" => (
            "<rect width=\"12\" height=\"1.4\" fill=\"#000\"/>",
            12,
            12,
            " patternTransform=\"rotate(45)\"",
        ),
        "crosshatch" | "hatch" | "hatching" | "cross" => (
            "<path d=\"M0,0L12,12M12,0L0,12\" stroke=\"#000\" stroke-width=\"0.6\" fill=\"none\"/>",
            12,
            12,
            "",
        ),
        "grid" | "waffle" => (
            "<path d=\"M12,0L0,0L0,12\" stroke=\"#000\" stroke-width=\"0.6\" fill=\"none\"/>",
            12,
            12,
            "",
        ),
        "noise" | "static" | "grain" => (
            "<circle cx=\"2\" cy=\"2\" r=\"0.5\" fill=\"#000\"/><circle cx=\"7\" cy=\"4.5\" r=\"0.45\" fill=\"#000\"/><circle cx=\"4\" cy=\"8\" r=\"0.4\" fill=\"#000\"/>",
            10,
            10,
            "",
        ),
        _ => (
            "<rect width=\"12\" height=\"1.4\" fill=\"#000\"/>",
            12,
            12,
            "",
        ),
    }
}

fn escape_text(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn parse_plot_rect(html: &str) -> Option<(f64, f64, f64, f64)> {
    let pos = html.find("data-sp=\"")?;
    let start = pos + "data-sp=\"".len();
    let end = html[start..].find('"')? + start;
    let mut parts = html[start..end].split(',');
    let l: f64 = parts.next()?.trim().parse().ok()?;
    let t: f64 = parts.next()?.trim().parse().ok()?;
    let w: f64 = parts.next()?.trim().parse().ok()?;
    let h: f64 = parts.next()?.trim().parse().ok()?;
    Some((l, t, w, h))
}

fn replace_text_class(html: &str, class: &str, new_text: &str) -> Option<String> {
    let marker = format!("class=\"{}\">", class);
    let pos = html.find(&marker)?;
    let start = pos + marker.len();
    let end_rel = html[start..].find("</text>")?;
    let mut out = String::with_capacity(html.len());
    out.push_str(&html[..start]);
    out.push_str(&escape_text(new_text));
    out.push_str(&html[start + end_rel..]);
    Some(out)
}

fn replace_joint_title(html: &str, new_text: &str) -> Option<String> {
    let marker = "class=\"sp-joint-title\">";
    let pos = html.find(marker)?;
    let start = pos + marker.len();
    let end_rel = html[start..].find("</p>")?;
    let mut out = String::with_capacity(html.len());
    out.push_str(&html[..start]);
    out.push_str(&escape_text(new_text));
    out.push_str(&html[start + end_rel..]);
    Some(out)
}

fn promote_first_svg_text(html: &str, new_text: &str) -> Option<String> {
    let svg_pos = html.find("<svg")?;
    let rel = html[svg_pos..].find("<text")?;
    let text_pos = svg_pos + rel;
    let tag_close_rel = html[text_pos..].find('>')?;
    let tag_end = text_pos + tag_close_rel;
    let content_start = tag_end + 1;
    let content_end_rel = html[content_start..].find("</text>")?;
    let content_end = content_start + content_end_rel;
    let mut out = String::with_capacity(html.len() + new_text.len() + 20);
    out.push_str(&html[..tag_end]);
    out.push_str(" class=\"sp-ttl\"");
    out.push_str(&html[tag_end..content_start]);
    out.push_str(&escape_text(new_text));
    out.push_str(&html[content_end..]);
    Some(out)
}

fn joint_content_size(html: &str) -> Option<(f64, f64)> {
    let marker = "name=\"sp-content-size\" content=\"";
    let start = html.find(marker)? + marker.len();
    let end = start + html[start..].find('"')?;
    let (w_s, h_s) = html[start..end].split_once('x')?;
    Some((w_s.parse().ok()?, h_s.parse().ok()?))
}

fn plot_rect_or_svg_bounds(html: &str) -> Option<(f64, f64, f64, f64)> {
    if let Some(rect) = parse_plot_rect(html) {
        return Some(rect);
    }
    let (w, h) = crate::html::hover::extract_svg_dims(html);
    if w > 0 && h > 0 {
        return Some((0.0, 0.0, w as f64, h as f64));
    }
    None
}

fn replace_attr(tag: &str, attr: &str, value: &str) -> String {
    let marker = format!("{}=\"", attr);
    if let Some(pos) = tag.find(&marker) {
        let start = pos + marker.len();
        if let Some(end_rel) = tag[start..].find('"') {
            let mut out = String::with_capacity(tag.len());
            out.push_str(&tag[..start]);
            out.push_str(value);
            out.push_str(&tag[start + end_rel..]);
            return out;
        }
    }
    tag.to_string()
}

pub(crate) fn apply_set_title(html: String, text: &str) -> String {
    if html.contains("class=\"c3w\"") {
        return apply_3d_cfg(html, &format!("{{\"title\":{}}}", json_str(text)));
    }
    if let Some(out) = replace_text_class(&html, "sp-ttl", text) {
        return out;
    }
    if let Some(out) = replace_joint_title(&html, text) {
        return out;
    }
    if let Some((l, _t, w, _h)) = parse_plot_rect(&html) {
        let cx = l + w / 2.0;
        let snippet = format!(
            "<text x=\"{cx}\" y=\"22\" text-anchor=\"middle\" font-family=\"-apple-system,Arial,sans-serif\" font-size=\"15\" font-weight=\"700\" fill=\"#1a202c\" class=\"sp-ttl\">{}</text>",
            escape_text(text)
        );
        if let Some(pos) = html.find("</svg>") {
            let mut out = html.clone();
            out.insert_str(pos, &snippet);
            return out;
        }
    }
    if let Some(out) = promote_first_svg_text(&html, text) {
        return out;
    }
    let (w, _h) = crate::html::hover::extract_svg_dims(&html);
    if w > 0 {
        let snippet = format!(
            "<text x=\"{}\" y=\"22\" text-anchor=\"middle\" font-family=\"-apple-system,Arial,sans-serif\" font-size=\"15\" font-weight=\"700\" fill=\"#1a202c\" class=\"sp-ttl\">{}</text>",
            w / 2,
            escape_text(text)
        );
        if let Some(pos) = html.find("</svg>") {
            let mut out = html.clone();
            out.insert_str(pos, &snippet);
            return out;
        }
    }
    html
}

pub(crate) fn apply_set_x_label(html: String, text: &str) -> String {
    if html.contains("class=\"c3w\"") {
        return apply_3d_cfg(html, &format!("{{\"xLabel\":{}}}", json_str(text)));
    }
    if let Some(out) = apply_to_joint_panel(&html, |panel| apply_set_x_label(panel, text)) {
        return out;
    }
    if let Some(out) = replace_text_class(&html, "sp-xl", text) {
        return out;
    }
    let Some((l, t, w, h)) = plot_rect_or_svg_bounds(&html) else {
        return html;
    };
    let (_sw, sh) = crate::html::hover::extract_svg_dims(&html);
    let cx = l + w / 2.0;
    let y = (t + h + 42.0).min(sh as f64 - 4.0);
    let snippet = format!(
        "<text x=\"{cx}\" y=\"{y}\" text-anchor=\"middle\" font-family=\"Arial,sans-serif\" font-size=\"10\" fill=\"#6b7280\" class=\"sp-xl\">{}</text>",
        escape_text(text)
    );
    let Some(pos) = html.find("</svg>") else {
        return html;
    };
    let mut out = html.clone();
    out.insert_str(pos, &snippet);
    out
}

pub(crate) fn apply_set_y_label(html: String, text: &str) -> String {
    if html.contains("class=\"c3w\"") {
        return apply_3d_cfg(html, &format!("{{\"yLabel\":{}}}", json_str(text)));
    }
    if let Some(out) = apply_to_joint_panel(&html, |panel| apply_set_y_label(panel, text)) {
        return out;
    }
    if let Some(out) = replace_text_class(&html, "sp-yl", text) {
        return out;
    }
    let Some((l, t, _w, h)) = plot_rect_or_svg_bounds(&html) else {
        return html;
    };
    let cy = t + h / 2.0;
    let x: f64 = (l - 54.0).max(14.0);
    let snippet = format!(
        "<text x=\"{x}\" y=\"{cy}\" text-anchor=\"middle\" font-family=\"Arial,sans-serif\" font-size=\"10\" fill=\"#6b7280\" transform=\"rotate(-90,{x},{cy})\" class=\"sp-yl\">{}</text>",
        escape_text(text)
    );
    let Some(pos) = html.find("</svg>") else {
        return html;
    };
    let mut out = html.clone();
    out.insert_str(pos, &snippet);
    out
}

pub(crate) fn apply_set_size(html: String, w: Option<i32>, h: Option<i32>) -> String {
    if html.contains("class=\"c3w\"") {
        let mut opts = String::from("{");
        if let Some(neww) = w {
            opts.push_str(&format!("\"width\":{neww}"));
        }
        if let Some(newh) = h {
            if opts.len() > 1 {
                opts.push(',');
            }
            opts.push_str(&format!("\"height\":{newh}"));
        }
        opts.push('}');
        return apply_3d_cfg(html, &opts);
    }
    if html.contains("class=\"sp-joint-grid\"") {
        if let Some((orig_w, orig_h)) = joint_content_size(&html) {
            let new_w = w.map(|v| v as f64).unwrap_or(orig_w);
            let new_h = h.map(|v| v as f64).unwrap_or(orig_h);
            let sx = new_w / orig_w;
            let sy = new_h / orig_h;
            let css = format!(
                "<style>body{{width:{new_w}px;height:{new_h}px;overflow:hidden}}.sp-joint-grid{{transform:scale({sx:.4},{sy:.4});transform-origin:top left}}</style></head>"
            );
            return crate::html::hover::inject_before_head(&html, &css);
        }
    }
    let Some(svg_pos) = html.find("<svg") else {
        return html;
    };
    let Some(rel_end) = html[svg_pos..].find('>') else {
        return html;
    };
    let tag_end = svg_pos + rel_end;
    let mut tag = html[svg_pos..tag_end].to_string();
    if let Some(neww) = w {
        tag = replace_attr(&tag, "width", &neww.to_string());
    }
    if let Some(newh) = h {
        tag = replace_attr(&tag, "height", &newh.to_string());
    }
    let mut out = String::with_capacity(html.len());
    out.push_str(&html[..svg_pos]);
    out.push_str(&tag);
    out.push_str(&html[tag_end..]);
    out
}

fn collect_tagged_colors(html: &str, needle: &str) -> Vec<(usize, String)> {
    let mut pairs: Vec<(usize, String)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut idx = 0usize;
    while let Some(rel) = html[idx..].find(needle) {
        let pos = idx + rel + needle.len();
        let Some(end_rel) = html[pos..].find('"') else {
            break;
        };
        let series_str = &html[pos..pos + end_rel];
        if let Ok(series_idx) = series_str.parse::<usize>() {
            let tag_start = html[..pos].rfind('<').unwrap_or(pos);
            if html[tag_start..].starts_with("<text") {
                idx = pos + end_rel;
                continue;
            }
            let tag_end = html[pos..].find('>').map(|r| pos + r).unwrap_or(html.len());
            let window_end = if html[tag_start..].starts_with("<g") {
                html[pos..]
                    .find(needle)
                    .map(|r| pos + r)
                    .unwrap_or_else(|| (pos + 1200).min(html.len()))
            } else {
                tag_end
            };
            let window = &html[tag_start..window_end];
            for attr in ["fill=\"#", "stroke=\"#"] {
                if let Some(frel) = window.find(attr) {
                    let fpos = tag_start + frel + attr.len() - 1;
                    if let Some(fend) = html[fpos..].find('"') {
                        let color = html[fpos..fpos + fend].to_string();
                        if seen.insert((series_idx, color.clone())) {
                            pairs.push((series_idx, color));
                        }
                    }
                }
            }
        }
        idx = pos + end_rel;
    }
    pairs.sort_by_key(|(i, _)| *i);
    pairs
}

const CHROME_COLOR_BLOCKLIST: &[&str] = &[
    "#ffffff", "#fff", "#f1f5f9", "#e2e8f0", "#e5e7eb", "#6b7280", "#9ca3af",
    "#1a202c", "#1e293b", "#374151", "#0d1117", "#f8fafc", "#0f172a",
    "#64748b", "#3a4a5a",
];

fn collect_untagged_colors_for_attr(html: &str, attr: &str) -> Vec<(usize, String)> {
    let mut pairs: Vec<(usize, String)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut idx = 0usize;
    let needle = format!("{attr}=\"#");
    while let Some(rel) = html[idx..].find(&needle) {
        let fpos = idx + rel + needle.len() - 1;
        let Some(fend) = html[fpos..].find('"') else {
            break;
        };
        let color = html[fpos..fpos + fend].to_string();
        let tag_start = html[..fpos].rfind('<').unwrap_or(fpos);
        let tag_name_end = html[tag_start..].find(|c: char| c == ' ' || c == '>').map(|e| tag_start + e).unwrap_or(fpos);
        let tag_name = &html[tag_start + 1..tag_name_end];
        let is_shape = matches!(tag_name, "circle" | "path" | "polygon" | "ellipse" | "line");
        if is_shape && !CHROME_COLOR_BLOCKLIST.contains(&color.to_lowercase().as_str()) && seen.insert(color.clone()) {
            pairs.push((pairs.len(), color));
        }
        idx = fpos + fend;
    }
    pairs
}

fn collect_untagged_fill_colors(html: &str) -> Vec<(usize, String)> {
    let mut seen = std::collections::HashSet::new();
    let mut pairs = Vec::new();
    for attr in ["fill", "stroke"] {
        for (_, color) in collect_untagged_colors_for_attr(html, attr) {
            if seen.insert(color.clone()) {
                pairs.push((pairs.len(), color));
            }
        }
    }
    pairs
}

fn collect_series_colors(html: &str) -> Vec<(usize, String)> {
    let pairs = collect_tagged_colors(html, "data-series=\"");
    if !pairs.is_empty() {
        return pairs;
    }
    let pairs = collect_tagged_colors(html, "data-idx=\"");
    if !pairs.is_empty() {
        return pairs;
    }
    collect_untagged_fill_colors(html)
}

pub(crate) fn palette_3d_cfg(colors: &[u32]) -> String {
    let hex: Vec<String> = colors
        .iter()
        .map(|c| format!("\"#{:06x}\"", c & 0xFFFFFF))
        .collect();

    format!("{{\"palette\":[{}]}}", hex.join(","))
}

pub(crate) fn apply_palette(html: String, colors: &[u32]) -> String {
    if colors.is_empty() || html.contains("data-sp-scale=\"seq\"") {
        return html;
    }

    if html.contains("class=\"c3w\"") {
        return apply_3d_cfg(html, &palette_3d_cfg(colors));
    }
    let pairs = collect_series_colors(&html);
    let mut out = html;
    for (i, (_, old_color)) in pairs.iter().enumerate() {
        let token = format!("@@SPPAL{}@@", i);
        out = out.replace(old_color.as_str(), &token);
    }
    for (i, (series_idx, _)) in pairs.iter().enumerate() {
        let token = format!("@@SPPAL{}@@", i);
        let new_color = format!("#{:06x}", colors[series_idx % colors.len()] & 0xFFFFFF);
        out = out.replace(&token, &new_color);
    }
    out
}

pub(crate) fn apply_color_hex(html: String, color: &str) -> String {
    if html.contains("class=\"c3w\"") {
        return apply_3d_cfg(html, &format!("{{\"colorHex\":{}}}", json_str(color)));
    }
    let axisless = html.contains("class=\"sp-bg\"")
        && !html.contains("class=\"sp-xt\"")
        && !html.contains("class=\"sp-gl\"");

    if axisless && html.contains("data-idx") {
        let config = format!("window.__sp_color_hex__={};", json_str(color));
        let shades = format!("<script>{config}{SP_COLOR_SHADES_JS}</script></body>");

        return crate::html::hover::inject_before_body(&html, &shades);
    }

    let pairs = collect_series_colors(&html);
    let mut out = html;
    for (_, old_color) in pairs {
        out = out.replace(old_color.as_str(), color);
    }
    out
}

pub(crate) const SPARSE_GRID_CSS: &str = concat!(
    "line.sp-gl{display:block!important;opacity:1!important;",
    "stroke-dasharray:4 4!important;stroke-opacity:.4!important}"
);

pub(crate) fn shown_grid_css() -> String {
    let shown = ".sp-gl{display:block!important;opacity:1!important}";

    format!("<style>{shown}{SP_GRID_INK_CSS}</style></head>")
}

pub(crate) fn apply_gridlines(html: String, on: bool) -> String {
    if on {
        crate::html::hover::inject_before_head(&html, &shown_grid_css())
    } else {
        crate::html::hover::inject_before_head(&html, "<style>.sp-gl{display:none!important}</style></head>")
    }
}

pub(crate) fn apply_hover_toggle(html: String, on: bool) -> String {
    if on {
        return html;
    }
    crate::html::hover::inject_before_head(&html, "<style>#sp-tip{display:none!important}[data-idx]{pointer-events:none!important}[data-idx]:hover{filter:none!important}</style></head>")
}

pub(crate) fn apply_texture(html: String, pattern: &str, opacity: f64) -> String {
    let mut html = html;
    let (body, w, h, transform) = texture_pattern_body(pattern);
    if let Some(svg_pos) = html.find("<svg") {
        if let Some(rel_end) = html[svg_pos..].find('>') {
            let insert_at = svg_pos + rel_end + 1;
            let defs = format!(
                "<defs><pattern id=\"sp-texture-pat\" width=\"{w}\" height=\"{h}\" patternUnits=\"userSpaceOnUse\"{transform}>{body}</pattern></defs>"
            );
            html.insert_str(insert_at, &defs);
        }
    }
    let cfg = format!("{{\"op\":{}}}", opacity.clamp(0.0, 1.0));
    let snippet = format!(
        "<script>window.__sp_texture__={};{}</script></body>",
        cfg, SP_TEXTURE_JS
    );
    crate::html::hover::inject_before_body(&html, &snippet)
}

#[cfg(test)]
mod three_d_text_tests {
    use super::{apply_glow, apply_neon_bloom, apply_set_title, apply_set_x_label, apply_set_y_label, escape_xml_s};

    fn fixture_joint_with_panel_svg() -> String {
        let panel = "<html><body><svg width=\"400\" height=\"200\"><path d=\"M0,0\"/></svg></body></html>";
        format!(
            "<!DOCTYPE html><html><body><div class=\"sp-joint-grid\"><div class=\"sp-joint-top\"><iframe srcdoc=\"ignored\"></iframe></div><div class=\"sp-joint-panel\"><iframe srcdoc=\"{}\"></iframe></div></div></body></html>",
            escape_xml_s(panel)
        )
    }

    #[test]
    fn x_label_on_a_joint_chart_forwards_into_the_main_panels_own_svg_instead_of_no_opping() {
        let out = apply_set_x_label(fixture_joint_with_panel_svg(), "Joint X");
        assert!(out.contains("Joint X"));
        assert!(out.contains("sp-xl"));
        assert!(out.contains("srcdoc=\"ignored\""));
    }

    #[test]
    fn y_label_on_a_joint_chart_forwards_into_the_main_panels_own_svg_instead_of_no_opping() {
        let out = apply_set_y_label(fixture_joint_with_panel_svg(), "Joint Y");
        assert!(out.contains("Joint Y"));
        assert!(out.contains("sp-yl"));
    }

    #[test]
    fn glow_on_a_3d_chart_applies_a_css_drop_shadow_filter_instead_of_injecting_dead_svg_defs() {
        let out = apply_glow(fixture_3d_html(), "#ff00ff");
        assert!(out.contains("filter:drop-shadow(0 0 8px #ff00ff)"));
        assert!(!out.contains("sp-glow-f"));
    }

    #[test]
    fn neon_bloom_on_a_3d_chart_applies_a_css_drop_shadow_filter_instead_of_injecting_dead_svg_defs() {
        let out = apply_neon_bloom(fixture_3d_html(), "#ff00ff");
        assert!(out.contains("filter:drop-shadow(0 0 20px #ff00ff) drop-shadow(0 0 8px #ff00ff)"));
        assert!(!out.contains("sp-bloom"));
    }

    fn fixture_3d_html() -> String {
        "<!DOCTYPE html><html><head></head><body><div id=\"c3d0\" class=\"c3w\"><canvas id=\"c3d0c\"></canvas></div><script>(function(){var ttl='Basic demo';window['__sp3dCfg_c3d0']=function(opts){};})();</script></body></html>".to_string()
    }

    #[test]
    fn palette_on_a_3d_chart_routes_through_the_sp3dcfg_hook() {
        let out = apply_palette(fixture_3d_html(), &[0xFF0000, 0x00AA00]);

        assert!(out.contains("__sp3dCfg_c3d0"));
        assert!(out.contains("{\"palette\":[\"#ff0000\",\"#00aa00\"]}"));
    }

    #[test]
    fn setting_the_title_on_a_3d_chart_routes_through_the_sp3dcfg_hook_instead_of_no_opping() {
        let out = apply_set_title(fixture_3d_html(), "New Title Here");
        assert!(out.contains("__sp3dCfg_c3d0"));
        assert!(out.contains("\"title\":\"New Title Here\""));
    }

    #[test]
    fn setting_the_x_label_on_a_3d_chart_routes_through_the_sp3dcfg_hook_instead_of_no_opping() {
        let out = apply_set_x_label(fixture_3d_html(), "My X");
        assert!(out.contains("\"xLabel\":\"My X\""));
    }

    #[test]
    fn setting_the_y_label_on_a_3d_chart_routes_through_the_sp3dcfg_hook_instead_of_no_opping() {
        let out = apply_set_y_label(fixture_3d_html(), "My Y");
        assert!(out.contains("\"yLabel\":\"My Y\""));
    }

    #[test]
    fn a_2d_svg_chart_still_uses_the_plain_text_element_injection_for_its_title() {
        let svg_html = "<html><body><svg width=\"100\" height=\"100\" data-sp=\"10,10,80,80\"></svg></body></html>".to_string();
        let out = apply_set_title(svg_html, "A Title");
        assert!(out.contains("class=\"sp-ttl\""));
        assert!(!out.contains("__sp3dCfg_"));
    }

    #[test]
    fn resizing_a_3d_chart_routes_through_the_sp3dcfg_hook_instead_of_no_opping() {
        let out = super::apply_set_size(fixture_3d_html(), Some(640), Some(480));
        assert!(out.contains("\"width\":640"));
        assert!(out.contains("\"height\":480"));
        assert!(out.contains("__sp3dCfg_c3d0"));
    }

    #[test]
    fn resizing_only_the_width_of_a_3d_chart_omits_height_from_the_opts() {
        let out = super::apply_set_size(fixture_3d_html(), Some(640), None);
        assert!(out.contains("\"width\":640"));
        assert!(!out.contains("\"height\""));
    }

    #[test]
    fn colorbars_reserve_their_own_room_and_follow_the_density_colors() {
        let page = concat!(
            "<html><head></head><body><div><svg viewBox=\"0 0 900 520\">",
            "<rect data-idx=\"0\" data-v=\"2\"/><rect data-idx=\"1\" data-v=\"15\"/>",
            "</svg></div></body></html>"
        )
        .to_string();
        let bar = super::apply_colorbar(page.clone(), "right");
        let js = super::SP_COLORBAR_JS;

        assert!(bar.contains(r#"window.__sp_colorbar__={"pos":"right","lo":"2","hi":"15""#));
        assert!(
            bar.contains(r##""#6366f1","#06b6d4","#22c55e","#fbbf24","#ef4444""##),
            "same ramp as color_density"
        );
        assert!(
            js.contains("nw=w+pad") && js.contains("svg.setAttribute('viewBox'"),
            "the view grows so the labels are never cut"
        );
        assert!(super::apply_heatify(page, "bottom").contains(r#""pos":"bottom""#));

        let heatmap = r#"<html><body><svg><g class="sp-leg-grp sp-cbar"></g></svg></body></html>"#;

        assert_eq!(
            super::apply_colorbar(heatmap.to_string(), "right"),
            heatmap,
            "a heatmap keeps its own colorbar only"
        );
        assert_eq!(super::apply_heatify(heatmap.to_string(), "right"), heatmap);

        let ticks = [15.0, 14.9, 0.25, 31200.0].map(super::colorbar_tick);

        assert_eq!(ticks, ["15", "14.9", "0.25", "31k"].map(String::from));
    }

    #[test]
    fn calling_colorbar_again_replaces_an_already_present_default_colorbar_instead_of_no_opping() {
        let html = "<!DOCTYPE html><html><body><div id=\"c3d0\" class=\"c3w\"><canvas id=\"c3d0c\"></canvas><div style=\"position:absolute;top:50%;right:10px;transform:translateY(-50%);width:14px;height:150px;background:linear-gradient(to top,#00008f,#00ffff,#00ff00,#ffff00,#ff0000);border-radius:4px;box-shadow:0 2px 8px rgba(0,0,0,.25),0 0 0 1px rgba(255,255,255,.15);z-index:50\"><span>0.00</span><span>1.00</span></div><button id=\"c3d0x\"></button><button id=\"c3d0z\"></button></div></body></html>".to_string();
        let out = super::apply_colorbar(html, "left");
        assert_eq!(out.matches("box-shadow:0 2px 8px").count(), 1);
        assert!(out.contains("left:10px"));
    }

    #[test]
    fn color_hex_on_a_3d_chart_overrides_the_palette_through_the_sp3dcfg_hook_instead_of_no_opping() {
        let out = super::apply_color_hex(fixture_3d_html(), "#00ff00");
        assert!(out.contains("\"colorHex\":\"#00ff00\""));
    }

    #[test]
    fn color_hex_recolors_untagged_shape_fills_when_no_data_series_or_data_idx_exists_anywhere() {
        let html = "<html><body><svg><rect class=\"sp-bg\"/><rect x=\"0\" width=\"10\" height=\"10\" fill=\"#f1f5f9\"/><circle cx=\"1\" cy=\"1\" r=\"2\" fill=\"#636efa\" fill-opacity=\"0.55\"/><circle cx=\"2\" cy=\"2\" r=\"2\" fill=\"#636efa\" fill-opacity=\"0.55\"/></svg></body></html>".to_string();
        let out = super::apply_color_hex(html, "#00ff00");
        assert!(out.contains("fill=\"#00ff00\""));
        assert!(!out.contains("#636efa"));
        assert!(out.contains("#f1f5f9"));
    }

    #[test]
    fn color_hex_recolors_a_color_found_on_a_descendant_of_the_data_series_tagged_group() {
        let html = "<html><body><svg><g data-series=\"0\" data-idx=\"0\"><path d=\"M0,0\" fill=\"none\" stroke=\"#636efa\"/></g><g data-series=\"1\" data-idx=\"1\"><path d=\"M1,1\" fill=\"none\" stroke=\"#ef553b\"/></g></svg></body></html>".to_string();
        let out = super::apply_color_hex(html, "#00ff00");
        assert!(out.contains("stroke=\"#00ff00\""));
        assert!(!out.contains("#636efa"));
        assert!(!out.contains("#ef553b"));
    }

    #[test]
    fn color_hex_recolors_elements_tagged_with_data_idx_when_no_data_series_attribute_exists() {
        let html = "<html><body><svg><path data-idx=\"0\" fill=\"#636efa\" d=\"M0,0\"/><path data-idx=\"1\" fill=\"#ef553b\" d=\"M1,1\"/></svg></body></html>".to_string();
        let out = super::apply_color_hex(html, "#00ff00");
        assert!(out.contains("fill=\"#00ff00\""));
        assert!(!out.contains("#636efa"));
        assert!(!out.contains("#ef553b"));
    }

    #[test]
    fn resizing_a_joint_chart_scales_the_grid_wrapper_via_css_transform_instead_of_no_opping() {
        let html = "<html><head><meta name=\"sp-content-size\" content=\"800x600\"></head><body><div class=\"sp-joint-grid\"></div></body></html>".to_string();
        let out = super::apply_set_size(html, Some(400), Some(300));
        assert!(out.contains("transform:scale(0.5000,0.5000)"));
        assert!(out.contains("width:400px;height:300px"));
    }

    #[test]
    fn setting_the_title_on_a_renderer_with_no_sp_ttl_class_and_no_data_sp_promotes_the_first_svg_text_instead_of_no_opping() {
        let html = "<html><body><svg width=\"400\" height=\"200\"><text x=\"200\" y=\"22\" text-anchor=\"middle\" font-weight=\"700\">Old Title</text><path d=\"M0,0\"/></svg></body></html>".to_string();
        let out = super::apply_set_title(html, "New Title");
        assert!(out.contains("class=\"sp-ttl\""));
        assert!(out.contains(">New Title<"));
        assert!(!out.contains("Old Title"));
    }

    #[test]
    fn setting_the_title_on_a_renderer_with_no_text_at_all_inserts_a_fresh_title_from_svg_width() {
        let html = "<html><body><svg width=\"400\" height=\"200\"><path d=\"M0,0\"/></svg></body></html>".to_string();
        let out = super::apply_set_title(html, "Fresh Title");
        assert!(out.contains("class=\"sp-ttl\""));
        assert!(out.contains("x=\"200\""));
        assert!(out.contains(">Fresh Title<"));
    }

    #[test]
    fn bar_scale_stretches_the_length_of_horizontal_bars() {
        let js = super::SP_BAR_SCALE_JS;

        assert!(
            js.contains("var horiz=dim('width')>dim('height')"),
            "orientation from the spread of bar lengths"
        );
        assert!(js.contains("r.setAttribute('width',newW)"), "horizontal bars grow along x");
        assert!(
            js.contains("if(!neg)r.setAttribute('y',oy+oh-newH)"),
            "a negative bar keeps its baseline"
        );
    }

    #[test]
    fn setting_the_title_on_a_joint_chart_replaces_the_sp_joint_title_paragraph() {
        let html = "<html><body><p class=\"sp-joint-title\">Old</p><div class=\"sp-joint-grid\"></div></body></html>".to_string();
        let out = super::apply_set_title(html, "New Joint Title");
        assert!(out.contains("class=\"sp-joint-title\">New Joint Title</p>"));
    }

    #[test]
    fn setting_the_x_label_on_a_renderer_with_no_placeholder_and_no_data_sp_falls_back_to_svg_bounds() {
        let html = "<html><body><svg width=\"400\" height=\"200\"><path d=\"M0,0\"/></svg></body></html>".to_string();
        let out = super::apply_set_x_label(html, "X Axis");
        assert!(out.contains("class=\"sp-xl\""));
        assert!(out.contains(">X Axis<"));
        assert!(out.contains("y=\"196\""));
    }

    #[test]
    fn setting_the_y_label_on_a_renderer_with_no_placeholder_and_no_data_sp_falls_back_to_svg_bounds() {
        let html = "<html><body><svg width=\"400\" height=\"200\"><path d=\"M0,0\"/></svg></body></html>".to_string();
        let out = super::apply_set_y_label(html, "Y Axis");
        assert!(out.contains("class=\"sp-yl\""));
        assert!(out.contains(">Y Axis<"));
    }
}

#[cfg(test)]
mod model_method_timing_tests {
    use super::*;

    const PAGE: &str = "<html><head></head><body><svg data-sp=\"40,30,400,300\"><rect data-idx=\"0\" data-v=\"1\" x=\"50\" y=\"100\" width=\"20\" height=\"230\"/></svg></body></html>";

    fn deferred(html: &str, cfg_global: &str) -> bool {
        html.contains(&format!("window.__spAfterAnim(function(){{window.{cfg_global}="))
    }

    #[test]
    fn model_based_methods_wait_for_entrance_animations_before_measuring_marks() {
        let p = || PAGE.to_string();
        assert!(deferred(&apply_value_labels(p(), 0, "#000"), "__sp_value_labels__"));
        assert!(deferred(&apply_trendline(p(), "#000", 2.0), "__sp_trendline__"));
        assert!(deferred(&apply_annotate_extreme(p(), "max", "#000", None), "__sp_annotate_extreme__"));
        assert!(deferred(&apply_moving_average(p(), 3, "#000"), "__sp_moving_avg__"));
        assert!(deferred(&apply_callout(p(), 0, "note", "#000"), "__sp_callout__"));
        assert!(deferred(&apply_event_markers(p(), &[0], &["launch".to_string()], "#000"), "__sp_event_markers__"));
        assert!(deferred(&apply_hline(p(), 1.0, "#000", None), "__sp_hline__"));
    }

    #[test]
    fn secondary_axis_gap_bracket_and_box_glyph_follow_the_model() {
        let p = || PAGE.to_string();
        assert!(deferred(&apply_annotate_gap(p(), 0, 1, "#000"), "__sp_annotate_gap__"));
        assert!(deferred(&apply_box_annotate(p(), "#000"), "__sp_box_annotate__"));
        let chart = crate::Chart { html: p(), doc_str: "" };
        assert!(deferred(&chart.secondary_y(vec![1.0, 2.0], None, None).html, "__sp_sec_y__"));
        for js in [SP_ANNOTATE_GAP_JS, SP_BOX_ANNOTATE_JS, SP_SECONDARY_Y_JS] {
            assert!(js.contains("window.__spModel()") && !js.contains("data-sp"));
        }
    }

    #[test]
    fn every_model_snippet_ships_the_animation_gate_before_its_callback() {
        let html = apply_value_labels(PAGE.to_string(), 0, "#000");
        let gate = html.find("window.__spAfterAnim=").expect("gate defined");
        let call = html.find("window.__spAfterAnim(function(){").expect("gate used");
        assert!(gate < call);
        assert!(SP_AFTER_ANIM_JS.contains("getAnimations"));
        assert!(SP_AFTER_ANIM_JS.contains("isFinite(t.endTime)"), "infinite animations must not block forever");
    }

    #[test]
    fn the_animation_gate_finishes_unsettled_entrance_animations_before_marks_are_measured() {
        let finish = SP_AFTER_ANIM_JS.find("x.finish()").expect("entrance animations are finished");
        let callback = SP_AFTER_ANIM_JS.find("f();").expect("callback runs");
        assert!(finish < callback, "a throttled sp-bar grow-in must not leave scaleY(0) bars when the timeout fires");
    }

    #[test]
    fn callout_and_event_markers_resolve_positions_through_the_model_not_raw_attributes() {
        assert!(SP_CALLOUT_JS.contains("window.__spModel()"));
        assert!(SP_CALLOUT_JS.contains("e.tip(m)"));
        assert!(SP_EVENT_MARKERS_JS.contains("window.__spModel()"));
        assert!(SP_EVENT_MARKERS_JS.contains("e.horiz"), "horizontal bars need horizontal event lines");
    }

    #[test]
    fn annotate_extreme_never_fills_a_line_path_and_rounds_its_label() {
        assert!(SP_ANNOTATE_EXTREME_JS.contains("rect|circle|ellipse|polygon"));
        assert!(SP_ANNOTATE_EXTREME_JS.contains("e.el('circle'"));
        assert!(SP_ANNOTATE_EXTREME_JS.contains("toPrecision(3)"));
        assert!(!SP_ANNOTATE_EXTREME_JS.contains("t.lbl||n.v)"));
    }

    #[test]
    fn subtitle_grows_the_viewbox_upwards_so_it_never_overlaps_the_tallest_mark() {
        let html = apply_subtitle(PAGE.to_string(), "Monthly revenue");
        assert!(html.contains("window.__sp_subtitle__=\"Monthly revenue\";"));
        assert!(html.contains(SP_HEADROOM_JS));
        assert!(SP_HEADROOM_JS.contains("svg.setAttribute('viewBox',vx+' '+(vy-dy)"));
        assert!(SP_HEADROOM_JS.contains("svg.setAttribute('viewBox','0 0 '+w+' '+h)"), "an svg without a viewBox gets one so the header can still move up");
        assert!(SP_SUBTITLE_JS.contains("window.__spHeadroom(svg,20)"));
    }

    #[test]
    fn scatter_outliers_use_the_residual_from_trend_rule_before_the_value_z_score() {
        let resid = SP_OUTLIERS_JS.find("[data-idx][data-x][data-y]:not([data-v])").expect("xy selector");
        let gate = SP_OUTLIERS_JS.find("if(xyEls.length<3&&vEls.length>=2)").expect("z-score only without an xy cloud");
        assert!(resid < gate);
        assert!(SP_OUTLIERS_JS.contains("isFinite(parseFloat(p.getAttribute('data-x')))"), "categorical data-x must keep the z-score rule");
    }

    #[test]
    fn value_axis_statistics_measure_the_model_after_animations() {
        let p = || PAGE.to_string();
        for html in [
            apply_sigma_bands(p(), 1.0, "#000", 0.2),
            apply_percentile_band(p(), 10.0, 90.0, "#000", 0.2),
            apply_iqr_band(p(), "#000", 0.2),
        ] {
            let stat = html.find("window.__spStat=").expect("shared statistics helper");
            let call = html.find("window.__spAfterAnim(function(){").expect("deferred");
            assert!(stat > call);
        }
        assert!(deferred(&apply_iqr_band(p(), "#000", 0.2), "__sp_iqr_band__"));
        assert!(SP_STAT_JS.contains("m.band(lo,hi)") && SP_STAT_JS.contains("m.across(val)"));
    }

    #[test]
    fn text_label_methods_draw_labels_and_keep_them_off_the_built_in_labels() {
        let html = text_snippet("window.__sp_text__={on:1};");
        let drawn = html.find("window.__spt__=1").expect("labels are drawn");
        let cleared = html.find("window.__sptc__=1").expect("labels are moved off built-in ones");

        assert!(drawn < cleared);
        assert!(
            html.contains(&format!("{SP_TEXT_JS};{SP_TEXT_CLEAR_JS}")),
            "two separate statements, the second is not called on the result of the first"
        );
        assert!(
            SP_TEXT_CLEAR_JS.contains("t.setAttribute('y',low+fs*0.95);"),
            "an overlapping label moves under the built-in label"
        );
        assert!(
            SP_TEXT_CLEAR_JS.contains("gr=Math.max(gr,b.x+b.width+4-R);"),
            "an outside label past the edge widens the view instead of being cut"
        );

        let chart = crate::Chart {
            html: "<html><body><svg></svg></body></html>".to_string(),
            doc_str: "",
        };
        let styled = [
            chart.text_angle(-90).html,
            chart.text_position("inside").html,
            chart.text_font(None, Some(14), None).html,
            chart.uniform_text(10, "hide").html,
        ];

        for out in styled {
            assert!(out.contains("{on:1,"), "a label styling method shows the labels it styles");
            assert!(out.contains("window.__sptc__=1"));
        }
    }

    #[test]
    fn primed_snippets_set_their_config_before_the_deferred_render() {
        let html = primed_snippet("window.__sp_text__={position:'inside'};", SP_TEXT_JS);
        let cfg = html.find("window.__sp_text__={position:'inside'};").expect("config");
        let call = html.find("window.__spAfterAnim(function(){").expect("deferred");
        assert!(cfg < call);
        assert!(SP_TEXT_JS.contains("m.out(k,6)"), "outside labels follow the chart orientation");
    }

    #[test]
    fn badges_use_a_sans_serif_font_and_rank_badges_stay_inside_the_chart() {
        for js in [SP_CORRELATION_BADGE_JS, SP_STATS_BADGE_JS, SP_RANK_BADGES_JS] {
            assert!(js.contains("system-ui,-apple-system,Segoe UI,Arial,sans-serif"));
        }
        assert!(
            SP_RANK_BADGES_JS.contains("d=Math.min(Math.max(12,a.x),R-12)"),
            "the badge of the longest bar is not cut at the right edge"
        );
    }

    #[test]
    fn glow_filters_use_user_space_so_zero_width_stems_keep_their_glow() {
        let html = apply_glow(PAGE.to_string(), "#f00");
        assert!(html.contains("id=\"sp-glow-f\" filterUnits=\"userSpaceOnUse\""));
    }

    #[test]
    fn rotate_labels_restores_full_text_and_hangs_negative_angles_below_the_axis() {
        let html = apply_rotate_labels(PAGE.to_string(), -90);
        assert!(html.contains("window.__sp_rotate_labels__=-90;"));
        assert!(SP_ROTATE_LABELS_JS.contains("data-full"));
    }

    #[test]
    fn category_methods_detect_orientation_from_bar_lengths_not_bar_centers() {
        for js in [SP_SORT_JS, SP_BAR_GAP_JS, SP_LOG_SCALE_JS, SP_CUT_BARS_JS] {
            assert!(js.contains("'width'") && js.contains("'height'"));
        }
        assert!(SP_LOG_SCALE_JS.contains("polyline[data-pts]") && SP_LOG_SCALE_JS.contains("circle[data-idx][data-y]"));
        assert!(SP_SORT_JS.contains("polyline[data-pts]"));
        assert!(!SP_BAR_GAP_JS.contains("maxV"), "bar_gap must only change bar thickness");
    }

    #[test]
    fn sequence_overlays_follow_the_model_on_every_orientation() {
        let p = || PAGE.to_string();
        for html in [
            apply_error_bars(p(), 5.0, "#000"),
            apply_forecast_line(p(), 3, "#000"),
            apply_rolling_std_band(p(), 3, "#000", 0.2),
            apply_turning_points(p(), "#0f0", "#f00"),
            apply_threshold_crossings(p(), 1.0, "#0f0", "#f00"),
        ] {
            let seq = html.find("window.__spSeq=").expect("ordered sequence helper");
            let call = html.find("window.__spAfterAnim(function(){").expect("deferred");
            assert!(seq > call);
        }
        assert!(SP_STAT_JS.contains("m.px(v+1)>=m.px(v)"), "markers point along the value axis");
    }

    #[test]
    fn error_bars_on_the_longest_bar_grow_the_view_instead_of_being_clipped() {
        assert!(SP_ERROR_BARS_JS.contains("g.push(a,b)"));
        assert!(SP_ERROR_BARS_JS.contains("window.__spGrow(m,g)"));
        assert!(stat_snippet("", SP_ERROR_BARS_JS).contains("window.__spGrow="));
    }

    #[test]
    fn grown_overlays_also_extend_the_view_upwards_and_lift_the_header_they_reach() {
        assert!(SP_STAT_JS.contains("if(x1<vb.x){vb.width+=vb.x-x1;vb.x=x1;}"));
        assert!(SP_STAT_JS.contains("up=hb+4>y1?hb+4-y1:0"));
        assert!(SP_STAT_JS.contains("if(top<vb.y){var gr=vb.y-top;vb.y=top;vb.height+=gr;"));
        assert!(SP_STAT_JS.contains("m.svg.setAttribute('height',ha+gr)"), "the chart keeps its scale when the view grows upwards");
    }

    #[test]
    fn model_labels_clear_native_value_labels_and_stay_inside_the_view() {
        assert!(SP_MODEL_JS.contains("text.sp-val") && SP_MODEL_JS.contains("n+=t.nat||0"));
        assert!(SP_MODEL_JS.contains("z.width=b.x+b.w+4-z.x"));
    }

    #[test]
    fn marker_and_label_rules_match_the_documented_behaviour() {
        assert!(SP_PARETO_MARKER_JS.contains("r.pos(t)-r.pos(e)"), "pareto accumulates in display order");
        assert!(SP_ZSCORE_HEAT_JS.contains("40+215*Math.abs(e)"), "a mean bar keeps a visible tint");
        assert!(SP_SCATTER_REGRESSION_JS.contains("clip-path"));
        assert!(SP_TEXT_JS.contains("if(!o.on||window.__spt__)return;"), "text styling alone draws nothing");
        assert!(SP_ROTATE_LABELS_JS.contains("[data-lbl]"), "rotated ticks recover truncated labels");
    }

    #[test]
    fn page_backgrounds_clear_the_white_card() {
        let html = apply_void(PAGE.to_string(), "#05070f");
        assert!(html.contains(crate::html::hover::CLEAR_CARD_CSS));
    }

    #[test]
    fn series_recolor_ignores_value_label_text() {
        let html = "<svg><polyline data-series=\"0\" stroke=\"#636efa\"/><text class=\"sp-val\" data-series=\"0\" fill=\"#6b7280\">1</text><text class=\"sp-xt\" fill=\"#6b7280\">a</text><line class=\"sp-ax-x\" stroke=\"#6b7280\"/></svg>".to_string();
        let out = apply_color_hex(html, "#ff0000");
        assert!(out.contains("stroke=\"#ff0000\""));
        assert_eq!(out.matches("#6b7280").count(), 3);
    }

    #[test]
    fn margin_moves_line_series_with_their_axes() {
        assert!(SP_MARGIN_JS.contains("tg==='polyline'||tg==='polygon'"));
    }
}

#[cfg(test)]
mod method_behaviour_tests {
    use super::*;

    const PAGE: &str = "<html><head></head><body><svg></svg></body></html>";

    #[test]
    fn horizontal_flips_lollipops_histograms_and_waterfalls() {
        let chart = crate::Chart { html: PAGE.to_string(), doc_str: "" };
        let html = chart.horizontal().html;

        assert!(html.contains("data-sp-flipped"), "the generic flip runs after the bar flip");
        assert!(SP_FLIP_ANY_JS.contains("var map=function(x,y){"));
        assert!(SP_FLIP_ANY_JS.contains("all('circle')"), "lollipop heads move too");
    }

    #[test]
    fn faint_grid_lines_become_visible_when_a_grid_method_shows_them() {
        let html = apply_gridlines(PAGE.to_string(), true);

        assert!(html.contains(SP_GRID_INK_CSS));
        assert!(SP_GRID_INK_CSS.contains(r##"line.sp-gl[stroke="#e2e8f0"]"##));
    }

    #[test]
    fn color_hex_shades_the_tiles_of_charts_without_axes() {
        let tiles = concat!(
            "<html><head></head><body><svg>",
            "<rect class=\"sp-bg\"/><rect data-idx=\"0\"/>",
            "</svg></body></html>"
        );
        let html = apply_color_hex(tiles.to_string(), "#0ea5e9");

        assert!(html.contains(r##"window.__sp_color_hex__="#0ea5e9";"##));
        let separator = "e.style.setProperty('stroke','#ffffff','important');";

        assert!(SP_COLOR_SHADES_JS.contains(separator));
    }

    #[test]
    fn value_label_sizes_and_si_formats_follow_their_settings() {
        assert!(SP_TEXT_JS.contains("fs=Math.max(o.font_size||11,o.uniform_min||0)"));
        assert!(
            SP_TEXT_JS.contains("parseFloat(sn.toPrecision(Math.max(1,d)))+u[i]"),
            "'.2s' keeps two significant digits"
        );
    }
}

#[cfg(test)]
mod glyph_and_category_axis_tests {
    use super::*;

    #[test]
    fn point_markers_stay_visible_on_lines_and_areas() {
        let page = "<html><head></head><body><svg></svg></body></html>".to_string();
        let html = apply_highlight(page, 3, "#f43f5e");

        assert!(html.contains("svg circle[data-idx=\"3\"]"));
        assert!(
            html.contains("if(r>0&&r<7)c.setAttribute('r',7);"),
            "a small highlighted point grows"
        );
        assert!(
            html.contains("window.__spAfterAnim(function(){"),
            "after the entrance animation"
        );

        assert!(SP_OUTLIERS_JS.contains("'sp-out-ring'"), "a flagged point gets a ring");
        assert!(
            SP_OUTLIERS_JS.contains("if(tag!=='circle'&&svg.querySelector("),
            "a lollipop gets one warning, on its head"
        );
        assert!(
            SP_CHANGE_POINTS_JS.contains("'sp-cp-guide'"),
            "a change point gets a guide across the plot"
        );
    }

    #[test]
    fn change_point_arrows_ship_as_real_triangles_not_mojibake() {
        assert!(SP_CHANGE_POINTS_JS.contains('\u{25b2}') && SP_CHANGE_POINTS_JS.contains('\u{25bc}'));
        assert!(!SP_CHANGE_POINTS_JS.contains('\u{e2}'));
    }

    #[test]
    fn pulse_above_a_value_also_reads_scatter_points() {
        let page = || "<html><head></head><body><svg></svg></body></html>".to_string();
        let plain = apply_pulse(page(), 1.0, None, Some(90.0), None);
        let colored = apply_pulse(page(), 1.0, None, Some(90.0), Some("#dc2626"));

        assert!(plain.contains("querySelectorAll('svg [data-v],svg [data-idx][data-y]')"));
        assert!(colored.contains("e.getAttribute('data-v')||e.getAttribute('data-y')"));
    }

    #[test]
    fn nice_x_axis_leaves_category_ticks_untouched() {
        let chart = crate::Chart { html: "<html><body><svg></svg></body></html>".to_string(), doc_str: "" };
        let html = chart.nice_x_axis(None).html;
        let guard = html.find("isNaN(val(t))").expect("category guard");
        assert!(guard < html.find("var step=").unwrap());
    }

    #[test]
    fn nice_x_axis_places_round_ticks_at_their_true_position() {
        let js = SP_NICE_X_AXIS_JS;
        let page = || "<html><body><svg></svg></body></html>".to_string();

        assert!(
            js.contains("xa+(v-va)*(xb-xa)/(vb-va)"),
            "ticks are placed on the existing linear scale"
        );
        assert!(
            js.contains("t.setAttribute('x',px(v))"),
            "each label moves to the position of its value"
        );
        assert!(!js.contains("i*step"), "labels are never renumbered in place");

        assert!(apply_nice_x_axis(page(), Some(10.0)).contains("window.__sp_nice_x__={step:10};"));
        assert!(apply_nice_x_axis(page(), Some(-2.0)).contains("{step:null}"));
    }
}

#[cfg(test)]
mod overlay_text_tests {
    use super::*;

    const PAGE: &str = "<html><head></head><body><svg viewBox=\"0 0 400 300\" height=\"300\"><text class=\"sp-ttl\" y=\"22\">t</text><rect data-idx=\"0\" data-v=\"1\" x=\"50\" y=\"30\" width=\"20\" height=\"230\"/></svg></body></html>";

    #[test]
    fn model_overlays_ship_a_sans_serif_default_that_never_overrides_an_explicit_font() {
        let html = apply_annotate_gap(PAGE.to_string(), 0, 1, "#000");
        assert!(html.contains(SP_OVERLAY_FONT_CSS));
        assert!(SP_OVERLAY_FONT_CSS.contains(":where(svg text:not([font-family]):not([font-family] text))"));
        assert!(SP_OVERLAY_FONT_CSS.contains("sans-serif"));
        assert!(html.find(SP_OVERLAY_FONT_CSS).unwrap() < html.find("</body>").unwrap());
    }

    #[test]
    fn model_overlays_lift_the_title_when_their_marks_reach_it() {
        let html = apply_annotate_extreme(PAGE.to_string(), "max", "#22c55e", None);
        assert!(html.contains(SP_HEADER_CLEAR_JS));
        assert!(html.contains("window.__spAfterAnim(function(){window.__sp_annotate_extreme__="), "the overlay config is still assigned first");
        assert!(html.contains("var __spPre=window.__spHeaderMark();"));
        assert!(html.contains(";window.__spHeaderClear(__spPre)})"), "the header is cleared after the overlay has drawn");
        assert!(SP_HEADER_CLEAR_JS.contains("if(pre.has(e)"), "only marks added by the overlay can push the title");
        assert!(SP_HEADER_CLEAR_JS.contains("s.setAttribute('height',ha+gr)"));
    }

    #[test]
    fn annotate_gap_label_uses_a_sans_serif_font_and_plain_numbers() {
        assert!(SP_ANNOTATE_GAP_JS.contains("'font-family':'-apple-system,Arial,sans-serif'"));
        assert!(!SP_ANNOTATE_GAP_JS.contains("d.toFixed(2)"), "the gap must not be forced to two decimals");
        assert!(SP_ANNOTATE_GAP_JS.contains("maximumFractionDigits:Math.abs(v)>=100?0:2"));
    }

    #[test]
    fn annotate_gap_moves_the_title_above_the_bracket_and_grows_the_viewbox_to_keep_it() {
        assert!(SP_ANNOTATE_GAP_JS.contains("querySelectorAll('.sp-ttl,.sp-subtitle')"));
        assert!(SP_ANNOTATE_GAP_JS.contains("lift=hb+4>r.y?hb+4-r.y:0"));
        assert!(SP_ANNOTATE_GAP_JS.contains("e.setAttribute('y',parseFloat(e.getAttribute('y'))-lift)"));
        assert!(SP_ANNOTATE_GAP_JS.contains("s.setAttribute('height',ha+gr)"), "the svg keeps its scale when the viewBox grows");
    }

    #[test]
    fn annotate_gap_bracket_clears_value_labels_and_taller_marks_between_its_ends() {
        assert!(SP_ANNOTATE_GAP_JS.contains("!e.closest('.sp-ttl,.sp-subtitle,.sp-gap')"), "labels of the chart are measured, the header and the bracket itself are not");
        assert!(SP_ANNOTATE_GAP_JS.contains("q.x<=n.cx&&q.x+q.width>=n.cx&&q.y+q.height>=t-30"), "a leg stops above the label sitting on its bar");
        assert!(SP_ANNOTATE_GAP_JS.contains("n.cx>=lo&&n.cx<=hi?Math.min(v,up(n)):v"), "the bracket rises above every mark between its two ends");
        assert!(SP_ANNOTATE_GAP_JS.contains("n.cy>=lo&&n.cy<=hi?Math.max(v,rt(n)):v"), "horizontal bars get the same clearance");
        assert!(SP_ANNOTATE_GAP_JS.contains("draw();setTimeout(draw,0)"), "the bracket is redrawn once overlays chained after it have drawn their labels");
    }
}

#[cfg(test)]
mod overlay_layout_tests {
    use super::*;

    const PAGE: &str = "<html><head></head><body><svg></svg></body></html>";

    #[test]
    fn forecast_squeezes_the_plot_and_labels_the_new_periods_instead_of_shrinking_the_chart() {
        let html = apply_forecast_line(PAGE.to_string(), 3, "#7c3aed");

        assert!(html.contains("window.__spSqueeze="));
        assert!(SP_FORECAST_LINE_JS.contains("window.__spSqueeze(m,X,k);"));
        assert!(SP_FORECAST_LINE_JS.contains("'+'+(j+1)"), "each new period gets a tick");
    }

    #[test]
    fn the_label_of_the_lowest_negative_bar_moves_inside_the_bar() {
        assert!(SP_VALUE_LABELS_JS.contains("if(!o.horiz&&o.down(i)&&a.y>bottom-2){"));
        assert!(SP_VALUE_LABELS_JS.contains("a.y=tip.y-6;"));
    }

    #[test]
    fn outlier_glyphs_and_event_labels_keep_clear_of_the_title() {
        let html = apply_outliers(PAGE.to_string(), 2.0, "#dc2626");

        assert!(html.contains("var __spOutPre=window.__spHeaderMark();"));
        assert!(html.contains("window.__spHeaderClear(__spOutPre);"));
        assert!(
            SP_EVENT_MARKERS_JS.contains("'text-anchor':'end',"),
            "rotated labels hang down into the plot"
        );
    }

    #[test]
    fn line_labels_step_aside_when_they_overlap() {
        let html = apply_hline(PAGE.to_string(), 35.0, "#16a34a", Some("target"));

        assert!(html.contains("window.__spLineLabel="));
        assert!(SP_HLINE_JS.contains("window.__spLineLabel(e,at,i.lbl);"));
        assert!(SP_STAT_JS.contains("window.__spLineLabel(m,"));
        assert!(SP_LINE_LABEL_JS.contains("t.setAttribute('x',o.x-8);"));
    }

    #[test]
    fn a_callout_box_never_covers_its_point() {
        assert!(SP_CALLOUT_JS.contains("if(covers(tx,ty))ty=a.y+40;"));
        assert!(SP_CALLOUT_JS.contains("tx=clampX(a.x-W/2-18);"));
    }

    #[test]
    fn the_draw_toolbar_moves_below_a_title_it_would_cover() {
        assert!(SP_DRAW_TOOL_JS.contains("var tt=document.querySelector('.sp-ttl');"));
        let moved = "tb.style.top=(ta.bottom-cont.getBoundingClientRect().top+6)+'px';";

        assert!(SP_DRAW_TOOL_JS.contains(moved));
    }

    #[test]
    fn the_notebook_frame_fits_its_content() {
        let frame = super::super::pages::chart_iframe(
            "<html><head></head><body><svg width=\"600\" height=\"400\"></svg></body></html>",
        );

        assert!(frame.contains("frame.style.height=h+'px'"));
        assert!(SP_FRAME_FIT_JS.contains("frame.style.aspectRatio='auto';"));
    }
}
