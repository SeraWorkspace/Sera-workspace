use std::sync::OnceLock;

use super::{AxisHide, Background, Note, Size, TickAngle};
use crate::bindings::chart_methods::js::{
    SP_BAR_GAP_JS, SP_CAPTION_JS, SP_HEADROOM_JS, SP_MARGIN_JS, SP_NO_BG_DEEP_JS, SP_SUBTITLE_JS,
};
use crate::html::hover::{inject_before_body, inject_before_head};
use crate::json_str;

const SCENE_BROADCAST: (&str, &str) = (
    concat!(
        "<script>Object.keys(window).filter(function(k){return k.indexOf('__sp3dCfg_')===0;})",
        ".forEach(function(k){window[k]({",
    ),
    "});});</script></body>",
);

const HIDDEN_TITLE_CSS: &str = "<style>.sp-ttl{display:none!important}</style></head>";

const SHOWN_TITLE_CSS: &str = concat!(
    "<style>.sp-ttl{display:block!important;visibility:visible!important;opacity:1!important;",
    "fill:#e2e8f0!important;paint-order:stroke;stroke:rgba(0,0,0,.6);stroke-width:.6px}",
    "</style></head>"
);

const CLEAR_BACKGROUND_CSS: &str = concat!(
    "<style>html,body,.chart-container,.c3w,.sp-wrap,svg,canvas,iframe",
    "{background:transparent!important}.sp-bg{fill:transparent!important}",
    "body>:first-child{box-shadow:none!important}</style></head>"
);

const WATERMARK_CSS: &str = concat!(
    "position:fixed;top:50%;left:50%;transform:translate(-50%,-50%) rotate(-28deg);",
    "font-size:42px;font-weight:800;letter-spacing:.08em;color:rgba(148,163,184,{O});",
    "pointer-events:none;z-index:1;white-space:nowrap;user-select:none;",
    "font-family:-apple-system,Arial,sans-serif"
);

const CAPTION_CSS: &str = concat!(
    "<style>.sp-caption{text-align:center;font-size:11px;color:#94a3b8;margin:6px 0 0;",
    "font-family:-apple-system,Arial,sans-serif}</style></head>"
);

fn axis_css(axes: AxisHide) -> &'static str {
    match axes {
        AxisHide::X => "<style>.sp-ax-x,.sp-xt,.sp-xl{display:none}</style></head>",
        AxisHide::Y => "<style>.sp-ax-y,.sp-yt,.sp-yl{display:none}</style></head>",
        AxisHide::Both => concat!(
            "<style>.sp-ax-x,.sp-ax-y,.sp-xt,.sp-yt,.sp-xl,.sp-yl{display:none}",
            "</style></head>"
        ),
        AxisHide::Spines => "<style>.sp-ax-x,.sp-ax-y{display:none!important}</style></head>",
    }
}

pub(super) fn scene_broadcast(patch: &str) -> String {
    let (open, close) = SCENE_BROADCAST;

    format!("{open}{patch}{close}")
}

pub(super) fn frame_css(html: &str, color: &str) -> String {
    let css = format!(
        concat!(
            "<style>svg{{background:{c}!important}}",
            ".c3w canvas{{background:{c}!important}}",
            ".c3w{{background:{c}!important}}{clear}</style></head>"
        ),
        c = color,
        clear = crate::html::hover::CLEAR_CARD_CSS,
    );

    inject_before_head(html, &css)
}

fn font_family_css(name: &str) -> String {
    let quoted = name.contains(',') || name.contains('\'') || name.contains('"');

    let family = match quoted {
        true => name.replace('"', "'"),
        false => format!("'{name}'"),
    };

    format!(
        "<style>svg text,body{{font-family:{family},system-ui,sans-serif!important}}</style></head>"
    )
}

fn tick_angle_css(angle: &TickAngle) -> String {
    let rule = |class: &str, deg: i32| {
        format!(
            ".{class}{{transform-box:fill-box;transform-origin:center;transform:rotate({deg}deg)}}"
        )
    };

    let TickAngle(x, y) = angle;
    let mut css = String::from("<style>");

    if let Some(deg) = x {
        css.push_str(&rule("sp-xt", *deg));
    }

    if let Some(deg) = y {
        css.push_str(&rule("sp-yt", *deg));
    }

    css.push_str("</style></head>");
    css
}

fn margin_script(px: i32) -> String {
    let gap = ((px as f64) / 80.0).clamp(0.0, 0.7);

    format!(
        concat!(
            "<script>window.__sp_margin_px__={px};window.__sp_bar_gap__={gap:.4};",
            "{margin};{bar_gap};</script></body>"
        ),
        px = px,
        gap = gap,
        margin = SP_MARGIN_JS,
        bar_gap = SP_BAR_GAP_JS,
    )
}

fn watermark(html: &str, text: &str, opacity: f64) -> String {
    let rule = WATERMARK_CSS.replace("{O}", &opacity.clamp(0.0, 1.0).to_string());
    let css = format!("<style>.sp-watermark{{{rule}}}</style></head>");
    let html = inject_before_head(html, &css);
    let safe = text.replace('&', "&amp;").replace('<', "&lt;");

    inject_before_body(&html, &format!("<div class=\"sp-watermark\">{safe}</div></body>"))
}

fn caption(html: &str, text: &str) -> String {
    let html = inject_before_head(html, CAPTION_CSS);
    let script = format!(
        "<script>window.__sp_caption__={};{SP_CAPTION_JS}</script></body>",
        json_str(text)
    );

    inject_before_body(&html, &script)
}

pub trait Surface: Sync {
    fn name(&self) -> &'static str;

    fn claims(&self, html: &str) -> bool;

    fn title(&self, html: String, text: &str) -> String;

    fn x_label(&self, html: String, text: &str) -> String;

    fn y_label(&self, html: String, text: &str) -> String;

    fn size(&self, html: String, size: &Size) -> String;

    fn subtitle(&self, html: String, text: &str) -> String {
        let text = json_str(text);
        let script = format!(
            "<script>{}window.__sp_subtitle__={text};{}</script></body>",
            SP_HEADROOM_JS, SP_SUBTITLE_JS,
        );

        inject_before_body(&html, &script)
    }

    fn title_visible(&self, html: String, visible: bool) -> String {
        if visible {
            return inject_before_head(&html, SHOWN_TITLE_CSS);
        }

        let html = inject_before_head(&html, HIDDEN_TITLE_CSS);

        inject_before_body(&html, &scene_broadcast("noTitle:true"))
    }

    fn title_color(&self, html: String, color: &str) -> String {
        let css = format!("<style>.sp-ttl{{fill:{color}!important}}</style></head>");

        inject_before_head(&html, &css)
    }

    fn title_size(&self, html: String, px: i32) -> String {
        let css = format!("<style>.sp-ttl{{font-size:{px}px!important}}</style></head>");

        inject_before_head(&html, &css)
    }

    fn margin(&self, html: String, px: i32) -> String {
        let css = format!(
            concat!(
                "<style>body{{padding:{px}px!important;box-sizing:border-box}}",
                ".c3w{{margin:{px}px!important}}</style></head>"
            ),
            px = px,
        );
        let html = inject_before_head(&html, &css);

        inject_before_body(&html, &margin_script(px))
    }

    fn padding(&self, html: String, px: i32) -> String {
        let css = format!(
            concat!(
                "<style>[id^='spp'],.c3w{{padding:{px}px!important;box-sizing:border-box}}",
                "</style></head>"
            ),
            px = px,
        );

        inject_before_head(&html, &css)
    }

    fn frame(&self, html: String, color: &str) -> String {
        frame_css(&html, color)
    }

    fn font_family(&self, html: String, name: &str) -> String {
        inject_before_head(&html, &font_family_css(name))
    }

    fn font_size(&self, html: String, px: u32) -> String {
        let css = format!("<style>svg text{{font-size:{px}px!important}}</style></head>");

        inject_before_head(&html, &css)
    }

    fn hide_axes(&self, html: String, axes: AxisHide) -> String {
        let html = inject_before_head(&html, axis_css(axes));

        match axes {
            AxisHide::Both => inject_before_body(&html, &scene_broadcast("noAxes:true")),
            _ => html,
        }
    }

    fn tick_angle(&self, html: String, angle: &TickAngle) -> String {
        inject_before_head(&html, &tick_angle_css(angle))
    }

    fn background(&self, html: String, background: &Background) -> String {
        match background {
            Background::Color(color) => crate::html::hover::apply_bg(html, Some(color)),
            Background::Clear => {
                let html = inject_before_head(&html, CLEAR_BACKGROUND_CSS);

                let script = format!("<script>{SP_NO_BG_DEEP_JS}</script></body>");

                inject_before_body(&html, &script)
            }
        }
    }

    fn note(&self, html: String, note: &Note) -> String {
        match note {
            Note::Caption(text) => caption(&html, text),
            Note::Watermark(text, opacity) => watermark(&html, text, *opacity),
        }
    }
}

pub struct SurfaceEntry(pub u8, pub &'static dyn Surface);

inventory::collect!(SurfaceEntry);

fn ranked() -> &'static [&'static SurfaceEntry] {
    static RANKED: OnceLock<Vec<&'static SurfaceEntry>> = OnceLock::new();

    RANKED.get_or_init(|| {
        let mut entries: Vec<&'static SurfaceEntry> = inventory::iter::<SurfaceEntry>().collect();

        entries.sort_by_key(|entry| entry.0);
        entries
    })
}

pub fn detect(html: &str) -> &'static dyn Surface {
    ranked()
        .iter()
        .find(|entry| entry.1.claims(html))
        .map(|entry| entry.1)
        .unwrap_or(&super::flat::Flat)
}
