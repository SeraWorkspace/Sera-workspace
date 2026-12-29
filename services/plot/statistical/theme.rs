crate::plot_family! {
    pub enum ChartTheme default None {
        None    => "none" | "default" | "standard" | "light",
        Deluxe  => "deluxe" | "retro" | "dark" | "premium",
        Prism   => "prism" | "crystal" | "rainbow",
        Aurora  => "aurora" | "borealis",
        Inferno => "inferno" | "fire" | "lava" | "ember" | "volcanic",
        Frost   => "frost" | "ice" | "arctic" | "winter" | "blizzard",
        Glow    => "glow" | "halo",
        Glass   => "glass" | "translucent" | "frosted",
        Neon    => "neon" | "neon_light" | "cyberpunk" | "vaporwave",
        Cosmic  => "cosmic" | "universe" | "nebula" | "galaxy" | "space",
    }
}

use crate::html::hover::apply_deep;

use super::theme_reach::{self, Census, Filters, Scene};

fn extract_sp_id(html: &str) -> &str {
    html.find("id=\"sp")
        .and_then(|p| {
            let r = &html[p + 4..];
            r.find('"').map(|q| &r[..q])
        })
        .unwrap_or("sp-0")
}

pub fn apply_chart_theme(html: String, theme_str: &str) -> String {
    let t = ChartTheme::from_str(theme_str);
    if t == ChartTheme::None {
        return html;
    }
    if html.contains("class=\"c3w\"") {
        return apply_3d_theme(html, t);
    }
    apply_deep(&html, &|region| match draws(region) {
        true => inject_theme(region.to_string(), t),
        false => region.to_string(),
    })
}

fn draws(region: &str) -> bool {
    let shown = ["<svg", "<canvas"].iter().any(|tag| region.contains(tag));

    shown && !region.contains("class=\"sp-t-")
}

#[derive(Clone, Copy)]
pub struct Dress<F>(pub ChartTheme, pub F);

pub fn dressed<F: Copy>(wardrobe: &[Dress<F>], theme: ChartTheme) -> Option<F> {
    wardrobe
        .iter()
        .find(|Dress(worn, _)| *worn == theme)
        .map(|Dress(_, render)| *render)
}

const VIEWPORT: &str =
    " filterUnits='userSpaceOnUse' x='-20%' y='-20%' width='140%' height='140%'";

#[derive(Clone, Copy)]
struct ThemeStyle {
    canvas_filter: &'static str,
    glow: &'static str,
    extra_2d: &'static str,
    halo: &'static str,
    tint: &'static str,
    scene_tint: &'static str,
    paper_filter: &'static str,
    paper_tint: &'static str,
    sheet: Sheet,
}

#[derive(Clone, Copy)]
enum Sheet {
    Bare,
    Plain(&'static str),
    Fade(&'static str, &'static str),
}

const NONE_STYLE: ThemeStyle = ThemeStyle {
    canvas_filter: "",
    glow: "",
    extra_2d: "",
    halo: "",
    tint: "",
    scene_tint: "",
    paper_filter: "",
    paper_tint: "",
    sheet: Sheet::Bare,
};

const KEEP_ALPHA: &str = "0 0 0 1 0";

const FULL_ALPHA: &str = "0 0 0 255 0";

const AURORA_TINT: &str = "0.82 0.04 0.1 0 0  0.08 0.86 0.16 0 0.02  0.28 0.1 0.8 0 0.03";

const AURORA_SCENE: &str = "0.78 0.03 0.08 0 0.02  0.05 0.7 0.18 0 0.07  0.3 0.04 0.56 0 0.08";

const FROST_TINT: &str = "0.62 0.24 0.02 0 0.08  0.05 0.74 0.02 0 0.15  0.05 0.16 0.52 0 0.24";

const FROST_SCENE: &str = "0.47 0.33 0.02 0 0.1  0.06 0.68 0.02 0 0.2  0.06 0.2 0.4 0 0.34";

const CURTAIN: &str =
    "0.35 0.35 0 0 0.2  0.35 0.35 0 0 0.2  0.35 0.35 0 0 0.2  0 0 0 0 1";

const GLASS_TINT: &str = "0.84 0 0 0 0.16  0 0.82 0 0 0.18  0 0 0.8 0 0.2";

const GLOW_TINT: &str = "0.87 0 0 0 0.13  0 0.9 0 0 0.1  0 0 0.93 0 0.07";

const AURORA_PAPER: &str = "0.84 0.04 0.12 0 0  0.06 0.72 0.2 0 0.02  0.32 0.1 0.56 0 0.02";

const FROST_PAPER: &str = "0.66 0.3 0.04 0 0  0.08 0.86 0.04 0 0.02  0.08 0.22 0.64 0 0.06";

const INFERNO_PAPER: &str = "0.4 0.25 0.05 0 0.3  0.35 0.45 0.2 0 0  0.2 0.55 0.35 0 -0.1";

const THEME_STYLES: &[(ChartTheme, ThemeStyle)] = &[
    (ChartTheme::Deluxe, ThemeStyle {
        canvas_filter: "saturate(1.9) hue-rotate(-20deg) brightness(0.92)",
        glow: "0 0 0 1px rgba(0,200,255,0.18),0 0 60px rgba(0,180,255,0.5),0 0 120px rgba(0,80,200,0.25)",
        extra_2d: "saturate(1.3) brightness(1.05) drop-shadow(0 0 8px rgba(0,200,255,0.5))",
        halo: "drop-shadow(0 0 8px rgba(0,200,255,0.5))",
        tint: "",
        scene_tint: "",
        paper_filter: "saturate(1.9) hue-rotate(-20deg)",
        paper_tint: "",
        sheet: Sheet::Fade("#eef7f9", "#dde8f0"),
    }),
    (ChartTheme::Prism, ThemeStyle {
        canvas_filter: "saturate(2.2) contrast(1.08) hue-rotate(30deg) brightness(0.9)",
        glow: "0 0 0 1px rgba(200,80,255,0.18),0 0 55px rgba(180,60,255,0.55)",
        extra_2d: "saturate(2) brightness(1.05) drop-shadow(0 0 6px rgba(200,80,255,0.45))",
        halo: "drop-shadow(0 0 6px rgba(200,80,255,0.45))",
        tint: "",
        scene_tint: "",
        paper_filter: "saturate(2.2) hue-rotate(30deg)",
        paper_tint: "",
        sheet: Sheet::Fade("#fdf0fa", "#eef3ff"),
    }),
    (ChartTheme::Aurora, ThemeStyle {
        canvas_filter: "url(#sp-tint-aurora) saturate(1.3)",
        glow: "0 0 0 1px rgba(110,255,190,0.18),0 0 48px rgba(60,230,160,0.42),0 0 110px rgba(150,90,255,0.3)",
        extra_2d: "saturate(1.4)",
        halo: "drop-shadow(0 0 6px rgba(80,240,170,0.38))",
        tint: AURORA_TINT,
        scene_tint: AURORA_SCENE,
        paper_filter: "saturate(1.25)",
        paper_tint: AURORA_PAPER,
        sheet: Sheet::Fade("#e9fbf3", "#f1ebfd"),
    }),
    (ChartTheme::Inferno, ThemeStyle {
        canvas_filter: "sepia(0.85) saturate(3.5) hue-rotate(-15deg) brightness(0.82)",
        glow: "0 0 0 1px rgba(200,50,0,0.22),0 0 55px rgba(180,40,0,0.6),0 0 110px rgba(100,15,0,0.3)",
        extra_2d: "brightness(1.04) drop-shadow(0 0 5px rgba(160,40,0,0.45))",
        halo: "drop-shadow(0 0 5px rgba(160,40,0,0.45))",
        tint: "",
        scene_tint: "",
        paper_filter: "saturate(2.2)",
        paper_tint: INFERNO_PAPER,
        sheet: Sheet::Fade("#fff6ee", "#fde6da"),
    }),
    (ChartTheme::Frost, ThemeStyle {
        canvas_filter: "url(#sp-tint-frost) saturate(1.1)",
        glow: "0 0 0 1px rgba(235,248,255,0.65),0 0 18px rgba(200,235,255,0.5),0 0 50px rgba(170,215,245,0.25)",
        extra_2d: "saturate(1.35)",
        halo: "drop-shadow(0 1px 2px rgba(120,160,190,0.35))",
        tint: FROST_TINT,
        scene_tint: FROST_SCENE,
        paper_filter: "saturate(1.3)",
        paper_tint: FROST_PAPER,
        sheet: Sheet::Plain("#eaf4fc"),
    }),
    (ChartTheme::Glow, ThemeStyle {
        canvas_filter: "url(#sp-tint-glow) saturate(1.7)",
        glow: "0 0 0 1px rgba(255,255,255,0.1),0 0 40px rgba(255,255,255,0.35)",
        extra_2d: "brightness(1.08) saturate(1.4) drop-shadow(0 0 6px currentColor)",
        halo: "drop-shadow(0 0 6px currentColor)",
        tint: GLOW_TINT,
        scene_tint: GLOW_TINT,
        paper_filter: "saturate(1.7)",
        paper_tint: GLOW_TINT,
        sheet: Sheet::Plain("#fffbea"),
    }),
    (ChartTheme::Glass, ThemeStyle {
        canvas_filter: "url(#sp-tint-glass) saturate(1.35)",
        glow: "0 0 0 1px rgba(255,255,255,0.25),0 8px 32px rgba(0,0,0,0.12)",
        extra_2d: "brightness(1.08) saturate(1.3) drop-shadow(0 2px 6px rgba(40,70,100,0.35))",
        halo: "drop-shadow(0 2px 6px rgba(40,70,100,0.35))",
        tint: GLASS_TINT,
        scene_tint: GLASS_TINT,
        paper_filter: "saturate(1.35)",
        paper_tint: GLASS_TINT,
        sheet: Sheet::Fade("#f4f7fa", "#e4ebf2"),
    }),
    (ChartTheme::Neon, ThemeStyle {
        canvas_filter: "saturate(2.8) contrast(1.15) brightness(1.1)",
        glow: "0 0 0 1px rgba(255,255,255,0.3),0 0 20px currentColor,0 0 60px rgba(255,0,180,0.4)",
        extra_2d: "saturate(2.6) brightness(1.15) drop-shadow(0 0 3px #fff) drop-shadow(0 0 10px currentColor)",
        halo: "drop-shadow(0 0 3px #fff) drop-shadow(0 0 10px currentColor)",
        tint: "",
        scene_tint: "",
        paper_filter: "saturate(2.8) contrast(1.08)",
        paper_tint: "",
        sheet: Sheet::Fade("#fff0fa", "#eafcff"),
    }),
    (ChartTheme::Cosmic, ThemeStyle {
        canvas_filter: "saturate(1.9) hue-rotate(-8deg) brightness(0.96) contrast(1.12)",
        glow: "0 0 0 1px rgba(255,255,255,0.28),0 0 30px rgba(180,120,255,0.55),0 0 70px rgba(120,60,220,0.5),0 0 140px rgba(60,20,140,0.3)",
        extra_2d: "saturate(1.6) brightness(1.04) drop-shadow(0 0 2px #fff) drop-shadow(0 0 9px rgba(170,110,255,0.55))",
        halo: "drop-shadow(0 0 2px #fff) drop-shadow(0 0 9px rgba(170,110,255,0.55))",
        tint: "",
        scene_tint: "",
        paper_filter: "saturate(1.9) hue-rotate(-8deg) contrast(1.08)",
        paper_tint: "",
        sheet: Sheet::Fade("#f4f0ff", "#e4e4f8"),
    }),
];

fn theme_style(t: ChartTheme) -> ThemeStyle {
    THEME_STYLES
        .iter()
        .find(|(k, _)| *k == t)
        .map(|(_, s)| *s)
        .unwrap_or(NONE_STYLE)
}

fn tint_filter(id: &str, tint: &str, region: &str) -> String {
    match tint.is_empty() {
        true => String::new(),
        false => format!(
            "<filter id='{id}' color-interpolation-filters='sRGB'{region}>\
             <feColorMatrix type='matrix' values='{tint}  {KEEP_ALPHA}'/>\
             </filter>"
        ),
    }
}

fn floating_defs(filter: String) -> String {
    match filter.is_empty() {
        true => filter,
        false => format!(
            "<svg width='0' height='0' aria-hidden='true' style='position:absolute'>{filter}</svg>"
        ),
    }
}

fn before_body_end(html: String, defs: &str) -> String {
    match html.rfind("</body>") {
        Some(at) => format!("{}{defs}{}", &html[..at], &html[at..]),
        None => html + defs,
    }
}

fn apply_3d_theme(html: String, t: ChartTheme) -> String {
    let ThemeStyle { canvas_filter: canvas_f, glow, scene_tint, .. } = theme_style(t);

    let extra_css = format!(
        "body{{}}\
         .c3w{{box-shadow:{glow}!important}}\
         .c3w canvas{{filter:{canvas_f}!important}}"
    );

    let defs = floating_defs(tint_filter(&format!("sp-tint-{}", t.name()), scene_tint, ""));
    let html = html.replacen("</style>", &format!("{extra_css}</style>"), 1);

    before_body_end(html, &defs)
}

fn legend_tint(cls: &str, fid: &str, tint: &str) -> (String, String) {
    if tint.is_empty() {
        return (String::new(), String::new());
    }

    let css = format!(
        ".{cls} svg g[data-legend] rect,.{cls} svg g[data-legend] circle,\
         .{cls} svg g[data-legend] path,.{cls} svg .sp-cbar rect\
         {{filter:url(#{fid})!important}}"
    );

    (css, tint_filter(fid, tint, ""))
}

fn paper_filter(fid: &str, style: ThemeStyle) -> String {
    let ThemeStyle { paper_filter, paper_tint, .. } = style;

    match paper_tint.is_empty() {
        true => paper_filter.to_string(),
        false => format!("url(#{fid}) {paper_filter}"),
    }
}

fn draws_svg(html: &str) -> bool {
    html.find("</svg>")
        .is_some_and(|end| !html[..end].contains("<canvas"))
}

const WHITE_CARD: &str = ".sp-bg{fill:#ffffff}";

const PALE_CARD: &str = "<rect width=\"100%\" height=\"100%\" fill=\"#f8f9fa\"";

const CHOSEN_WHITE: &str = ".chart-container{background:#ffffff!important}";

impl Sheet {
    fn fill(self, id: &str) -> Option<String> {
        match self {
            Sheet::Bare => None,
            Sheet::Plain(color) => Some(color.to_string()),
            Sheet::Fade(top, _) => Some(format!("url(#{id}) {top}")),
        }
    }

    fn defs(self, id: &str) -> String {
        match self {
            Sheet::Fade(top, bottom) => format!(
                "<linearGradient id='{id}' x1='0' y1='0' x2='0.35' y2='1'>\
                 <stop offset='0' stop-color='{top}'/>\
                 <stop offset='1' stop-color='{bottom}'/>\
                 </linearGradient>"
            ),
            _ => String::new(),
        }
    }

    fn lay(self, html: String, id: &str) -> String {
        if html.contains(CHOSEN_WHITE) {
            return html;
        }

        let Some(fill) = self.fill(id) else {
            return html;
        };

        html.replacen(WHITE_CARD, &format!(".sp-bg{{fill:{fill}}}"), 1)
            .replacen(PALE_CARD, "<rect class=\"sp-bg\" width=\"100%\" height=\"100%\"", 1)
    }
}

fn inject_theme(html: String, t: ChartTheme) -> String {
    let id = extract_sp_id(&html).to_owned();
    let fid = format!("{}-{}", t.name(), id.trim_start_matches("sp"));
    let cls = format!("sp-t-{}", t.name());

    let style = theme_style(t);
    let ThemeStyle { glow, extra_2d: extra, halo, tint, paper_tint, sheet, .. } = style;

    let fid_s = format!("{fid}-s");
    let html = sheet.lay(html, &fid_s);

    let fid_f = format!("{fid}-f");
    let fid_t = format!("{fid}-t");
    let (key_css, key_defs) = legend_tint(&cls, &format!("{fid}-k"), tint);

    let svg = draws_svg(&html);
    let region = if svg { VIEWPORT } else { "" };
    let paper_defs = tint_filter(&fid_t, paper_tint, region);

    let paper = paper_filter(&fid_t, style);
    let stroke = format!("{paper} {halo}");

    let filters = Filters {
        round: &fid,
        flat: &fid_f,
        stroke: &stroke,
        extra,
    };

    let scene = Scene {
        filter: &paper,
        shadow: glow,
    };

    let census = Census::of(&html);

    let (css, defs) = match census.needs_scene() {
        true => (String::new(), paper_defs),
        false => (
            key_css,
            format!(
                "{}{}{paper_defs}{key_defs}",
                build_filter(&fid, t),
                build_flat_filter(&fid_f, t)
            ),
        ),
    };

    let defs = format!("{defs}{}", sheet.defs(&fid_s));
    let css = format!("{}{css}", theme_reach::css(&cls, census, &filters, &scene));

    let mut h = html.replace(
        &format!("id=\"{id}\""),
        &format!("id=\"{id}\" class=\"{cls}\""),
    );
    h = h.replacen("</title>", &format!("</title><style>{css}</style>"), 1);

    h = match (defs.is_empty(), svg) {
        (true, _) => h,
        (false, true) => h.replacen("</svg>", &format!("<defs>{defs}</defs></svg>"), 1),
        (false, false) => before_body_end(h, &floating_defs(defs)),
    };

    h = h.replace("filter=\"url(#dlxgf)\"", &format!("filter=\"url(#{fid})\""));
    h = h.replace("filter=\"url(#prsf)\"", &format!("filter=\"url(#{fid})\""));
    h
}

fn build_filter(fid: &str, t: ChartTheme) -> String {
    match t {
        ChartTheme::Deluxe => format!(
            "<filter id='{fid}' color-interpolation-filters='sRGB' x='-30%' y='-30%' width='160%' height='160%'>\
             <feColorMatrix in='SourceGraphic' type='matrix' \
               values='0.3 0.1 1.2 0 0  0.05 0.5 1.0 0 0  1.0 0.2 0.5 0 0  0 0 0 1 0' result='tinted'/>\
             <feComposite in='tinted' in2='SourceGraphic' operator='in' result='colored'/>\
             <feGaussianBlur in='SourceGraphic' stdDeviation='7' result='dome'/>\
             <feSpecularLighting in='dome' surfaceScale='7' specularConstant='2.0' specularExponent='60' \
               lighting-color='#b0f0ff' result='top-spec'>\
               <feDistantLight azimuth='310' elevation='58'/>\
             </feSpecularLighting>\
             <feComposite in='top-spec' in2='SourceGraphic' operator='in' result='top-lit'/>\
             <feSpecularLighting in='dome' surfaceScale='2' specularConstant='1.0' specularExponent='10' \
               lighting-color='#0044cc' result='rim-spec'>\
               <feDistantLight azimuth='130' elevation='10'/>\
             </feSpecularLighting>\
             <feComposite in='rim-spec' in2='SourceGraphic' operator='in' result='rim-lit'/>\
             <feTurbulence type='fractalNoise' baseFrequency='0.65 0.8' numOctaves='4' seed='5' result='tex'/>\
             <feColorMatrix in='tex' type='saturate' values='0' result='tex-g'/>\
             <feBlend in='colored' in2='tex-g' mode='soft-light' result='textured'/>\
             <feComposite in='textured' in2='SourceGraphic' operator='in' result='tex-clip'/>\
             <feBlend in='tex-clip' in2='top-lit' mode='screen' result='s1'/>\
             <feBlend in='s1' in2='rim-lit' mode='screen' result='full-lit'/>\
             <feOffset in='full-lit' dx='2' dy='4' result='s-off'/>\
             <feGaussianBlur in='s-off' stdDeviation='4' result='s-blur'/>\
             <feFlood flood-color='#000510' flood-opacity='0.88' result='s-col'/>\
             <feComposite in='s-col' in2='s-blur' operator='in' result='shadow'/>\
             <feMerge><feMergeNode in='shadow'/><feMergeNode in='full-lit'/></feMerge>\
             </filter>"
        ),

        ChartTheme::Prism => format!(
            "<filter id='{fid}' color-interpolation-filters='sRGB' x='-30%' y='-30%' width='160%' height='160%'>\
             <feColorMatrix in='SourceGraphic' type='saturate' values='3.5' result='vivid'/>\
             <feComposite in='vivid' in2='SourceGraphic' operator='in' result='colored'/>\
             <feGaussianBlur in='SourceGraphic' stdDeviation='7' result='dome'/>\
             <feSpecularLighting in='dome' surfaceScale='10' specularConstant='2.5' specularExponent='80' \
               lighting-color='#ffffff' result='top-spec'>\
               <feDistantLight azimuth='305' elevation='52'/>\
             </feSpecularLighting>\
             <feComposite in='top-spec' in2='SourceGraphic' operator='in' result='top-lit'/>\
             <feSpecularLighting in='dome' surfaceScale='3' specularConstant='1.2' specularExponent='14' \
               lighting-color='#cc44ff' result='rim-spec'>\
               <feDistantLight azimuth='130' elevation='12'/>\
             </feSpecularLighting>\
             <feComposite in='rim-spec' in2='SourceGraphic' operator='in' result='rim-lit'/>\
             <feTurbulence type='fractalNoise' baseFrequency='0.55 0.7' numOctaves='4' seed='11' result='tex'/>\
             <feColorMatrix in='tex' type='saturate' values='0' result='tex-g'/>\
             <feBlend in='colored' in2='tex-g' mode='soft-light' result='textured'/>\
             <feComposite in='textured' in2='SourceGraphic' operator='in' result='tex-clip'/>\
             <feBlend in='tex-clip' in2='top-lit' mode='screen' result='s1'/>\
             <feBlend in='s1' in2='rim-lit' mode='screen' result='full-lit'/>\
             <feOffset in='full-lit' dx='2' dy='4' result='s-off'/>\
             <feGaussianBlur in='s-off' stdDeviation='4' result='s-blur'/>\
             <feFlood flood-color='#0a001a' flood-opacity='0.88' result='s-col'/>\
             <feComposite in='s-col' in2='s-blur' operator='in' result='shadow'/>\
             <feMerge><feMergeNode in='shadow'/><feMergeNode in='full-lit'/></feMerge>\
             </filter>"
        ),

        ChartTheme::Aurora => format!(
            "<filter id='{fid}' color-interpolation-filters='sRGB' x='-35%' y='-35%' width='170%' height='170%'>\
             <feColorMatrix in='SourceGraphic' type='matrix' values='{AURORA_TINT}  {FULL_ALPHA}' \
               result='tinted'/>\
             <feTurbulence type='fractalNoise' baseFrequency='0.03 0.002' numOctaves='2' \
               seed='29' result='curtain-n'/>\
             <feColorMatrix in='curtain-n' type='matrix' values='{CURTAIN}' result='curtain-g'/>\
             <feBlend in='curtain-g' in2='tinted' mode='soft-light' result='curtained'/>\
             <feComposite in='curtained' in2='SourceGraphic' operator='in' result='colored'/>\
             <feGaussianBlur in='SourceAlpha' stdDeviation='6' result='dome'/>\
             <feSpecularLighting in='dome' surfaceScale='5' specularConstant='0.55' \
               specularExponent='70' \
               lighting-color='#b8ffe0' result='top-spec'>\
               <feDistantLight azimuth='270' elevation='62'/>\
             </feSpecularLighting>\
             <feComposite in='top-spec' in2='SourceGraphic' operator='in' result='top-lit'/>\
             <feBlend in='colored' in2='top-lit' mode='screen' result='lit'/>\
             <feGaussianBlur in='colored' stdDeviation='6' result='halo-b'/>\
             <feColorMatrix in='halo-b' type='matrix' \
               values='0.3 0 0.5 0 0.05  0.1 0.9 0.1 0 0.1  0.5 0.1 0.6 0 0.12  0 0 0 0.55 0' \
                 result='halo-c'/>\
             <feComposite in='halo-c' in2='tinted' operator='out' result='halo'/>\
             <feMerge><feMergeNode in='halo'/><feMergeNode in='lit'/></feMerge>\
             </filter>"
        ),

        ChartTheme::Inferno => format!(
            "<filter id='{fid}' color-interpolation-filters='sRGB' x='-30%' y='-30%' width='160%' height='160%'>\
             <feTurbulence type='fractalNoise' baseFrequency='0.028 0.055' numOctaves='5' seed='3' result='magma-n'/>\
             <feColorMatrix in='magma-n' type='saturate' values='0' result='magma-g'/>\
             <feDisplacementMap in='SourceGraphic' in2='magma-g' scale='9' xChannelSelector='R' yChannelSelector='G' result='displaced'/>\
             <feColorMatrix in='displaced' type='matrix' \
               values='1.0 0.3 0 0 0.04  0.0 0.5 0 0 0  0.0 0 0.3 0 0  0 0 0 1 0' result='lava-col'/>\
             <feComposite in='lava-col' in2='SourceGraphic' operator='in' result='colored'/>\
             <feTurbulence type='turbulence' baseFrequency='0.012 0.02' numOctaves='3' seed='9' result='bump-n'/>\
             <feGaussianBlur in='displaced' stdDeviation='6' result='dome'/>\
             <feDisplacementMap in='dome' in2='bump-n' scale='8' xChannelSelector='R' yChannelSelector='G' result='warped-dome'/>\
             <feSpecularLighting in='warped-dome' surfaceScale='9' specularConstant='2.0' specularExponent='50' \
               lighting-color='#ffe0a0' result='top-spec'>\
               <feDistantLight azimuth='305' elevation='55'/>\
             </feSpecularLighting>\
             <feComposite in='top-spec' in2='displaced' operator='in' result='top-lit'/>\
             <feSpecularLighting in='warped-dome' surfaceScale='4' specularConstant='1.2' specularExponent='9' \
               lighting-color='#cc2200' result='crack-spec'>\
               <feDistantLight azimuth='135' elevation='8'/>\
             </feSpecularLighting>\
             <feComposite in='crack-spec' in2='displaced' operator='in' result='crack-lit'/>\
             <feTurbulence type='fractalNoise' baseFrequency='0.055 0.09' numOctaves='3' seed='7' result='surface-n'/>\
             <feColorMatrix in='surface-n' type='saturate' values='0' result='surface-g'/>\
             <feBlend in='colored' in2='surface-g' mode='multiply' result='deep-tex'/>\
             <feComposite in='deep-tex' in2='displaced' operator='in' result='tex-clip'/>\
             <feBlend in='tex-clip' in2='top-lit' mode='screen' result='s1'/>\
             <feBlend in='s1' in2='crack-lit' mode='screen' result='full-lit'/>\
             <feOffset in='full-lit' dx='2' dy='4' result='s-off'/>\
             <feGaussianBlur in='s-off' stdDeviation='4' result='s-blur'/>\
             <feFlood flood-color='#060000' flood-opacity='0.9' result='s-col'/>\
             <feComposite in='s-col' in2='s-blur' operator='in' result='shadow'/>\
             <feMerge><feMergeNode in='shadow'/><feMergeNode in='full-lit'/></feMerge>\
             </filter>"
        ),

        ChartTheme::Frost => format!(
            "<filter id='{fid}' color-interpolation-filters='sRGB' x='-30%' y='-30%' width='160%' height='160%'>\
             <feColorMatrix in='SourceGraphic' type='matrix' values='{FROST_TINT}  {FULL_ALPHA}' \
               result='iced'/>\
             <feTurbulence type='fractalNoise' baseFrequency='0.9' numOctaves='2' seed='23' result='crystal-n'/>\
             <feColorMatrix in='crystal-n' type='saturate' values='0' result='crystal-g'/>\
             <feBlend in='crystal-g' in2='iced' mode='soft-light' result='frosted'/>\
             <feComposite in='frosted' in2='SourceGraphic' operator='in' result='colored'/>\
             <feGaussianBlur in='SourceAlpha' stdDeviation='3' result='dome'/>\
             <feSpecularLighting in='dome' surfaceScale='4' specularConstant='1.4' specularExponent='90' \
               lighting-color='#ffffff' result='spec'>\
               <feDistantLight azimuth='225' elevation='60'/>\
             </feSpecularLighting>\
             <feComposite in='spec' in2='SourceGraphic' operator='in' result='glint'/>\
             <feBlend in='colored' in2='glint' mode='screen' result='lit'/>\
             <feMorphology in='SourceAlpha' operator='erode' radius='1' result='eroded'/>\
             <feComposite in='SourceAlpha' in2='eroded' operator='out' result='rim-a'/>\
             <feFlood flood-color='#f4fbff' flood-opacity='0.3' result='rim-col'/>\
             <feComposite in='rim-col' in2='rim-a' operator='in' result='rim'/>\
             <feOffset in='SourceAlpha' dx='0' dy='2' result='s-off'/>\
             <feGaussianBlur in='s-off' stdDeviation='2.5' result='s-blur'/>\
             <feFlood flood-color='#7fa6c4' flood-opacity='0.35' result='s-col'/>\
             <feComposite in='s-col' in2='s-blur' operator='in' result='shadow-c'/>\
             <feComposite in='shadow-c' in2='iced' operator='out' result='shadow'/>\
             <feMerge><feMergeNode in='shadow'/><feMergeNode in='lit'/><feMergeNode in='rim'/></feMerge>\
             </filter>"
        ),

        ChartTheme::Glow => format!(
            "<filter id='{fid}' x='-60%' y='-60%' width='220%' height='220%'>\
             <feGaussianBlur in='SourceGraphic' stdDeviation='5' result='b'/>\
             <feMerge><feMergeNode in='b'/><feMergeNode in='SourceGraphic'/></feMerge>\
             </filter>"
        ),

        ChartTheme::Glass => format!(
            "<filter id='{fid}' color-interpolation-filters='sRGB' x='-30%' y='-30%' width='160%' height='160%'>\
             <feGaussianBlur in='SourceGraphic' stdDeviation='5' result='dome'/>\
             <feSpecularLighting in='dome' surfaceScale='6' specularConstant='1.6' specularExponent='70' \
               lighting-color='#ffffff' result='spec'>\
               <feDistantLight azimuth='300' elevation='55'/>\
             </feSpecularLighting>\
             <feComposite in='spec' in2='SourceGraphic' operator='in' result='lit'/>\
             <feComponentTransfer in='SourceGraphic' result='soft'>\
               <feFuncA type='linear' slope='0.78'/></feComponentTransfer>\
             <feBlend in='soft' in2='lit' mode='screen' result='glassed'/>\
             <feMerge><feMergeNode in='glassed'/></feMerge>\
             </filter>"
        ),

        ChartTheme::Neon => format!(
            "<filter id='{fid}' x='-60%' y='-60%' width='220%' height='220%'>\
             <feColorMatrix in='SourceGraphic' type='saturate' values='2.8' result='vivid'/>\
             <feComposite in='vivid' in2='SourceGraphic' operator='in' result='colored'/>\
             <feGaussianBlur in='colored' stdDeviation='3' result='core'/>\
             <feGaussianBlur in='colored' stdDeviation='9' result='outer'/>\
             <feMerge><feMergeNode in='outer'/><feMergeNode in='core'/><feMergeNode in='colored'/></feMerge>\
             </filter>"
        ),

        ChartTheme::Cosmic => format!(
            "<filter id='{fid}' color-interpolation-filters='sRGB' x='-35%' y='-35%' width='170%' height='170%'>\
             <feTurbulence type='fractalNoise' baseFrequency='0.01 0.016' numOctaves='5' seed='42' result='neb-big'/>\
             <feTurbulence type='fractalNoise' baseFrequency='0.06 0.09' numOctaves='3' seed='11' result='neb-fine'/>\
             <feBlend in='neb-big' in2='neb-fine' mode='screen' result='neb-n'/>\
             <feColorMatrix in='neb-n' type='matrix' \
               values='0.7 0 0.5 0 0.05  0.15 0 0.75 0 0.02  0.85 0 1.1 0 0.08  0 0 0 1 0' result='neb-col'/>\
             <feComposite in='neb-col' in2='SourceGraphic' operator='in' result='nebula'/>\
             <feBlend in='SourceGraphic' in2='nebula' mode='screen' result='blended'/>\
             <feTurbulence type='fractalNoise' baseFrequency='1.1' numOctaves='2' seed='7' result='stars-n'/>\
             <feColorMatrix in='stars-n' type='matrix' \
               values='0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0 0 0 24 -20' result='stars'/>\
             <feComposite in='stars' in2='SourceGraphic' operator='in' result='stars-clip'/>\
             <feBlend in='blended' in2='stars-clip' mode='screen' result='full'/>\
             <feGaussianBlur in='SourceGraphic' stdDeviation='9' result='halo-src'/>\
             <feColorMatrix in='halo-src' type='matrix' \
               values='0.6 0 0.4 0 0  0.25 0 0.55 0 0  0.85 0 1.0 0 0.05  0 0 0 1 0' result='halo-col'/>\
             <feMorphology in='SourceAlpha' operator='erode' radius='1.4' result='eroded'/>\
             <feComposite in='SourceAlpha' in2='eroded' operator='out' result='rim-a'/>\
             <feFlood flood-color='#f4ecff' flood-opacity='0.95' result='rim-white'/>\
             <feComposite in='rim-white' in2='rim-a' operator='in' result='rim'/>\
             <feGaussianBlur in='rim' stdDeviation='0.6' result='rim-soft'/>\
             <feMerge><feMergeNode in='halo-col'/><feMergeNode in='full'/><feMergeNode in='rim-soft'/></feMerge>\
             </filter>"
        ),

        ChartTheme::None => String::new(),
    }
}

fn build_flat_filter(fid: &str, t: ChartTheme) -> String {
    match t {
        ChartTheme::Deluxe => format!(
            "<filter id='{fid}' color-interpolation-filters='sRGB' x='-20%' y='-20%' width='140%' height='140%'>\
             <feColorMatrix in='SourceGraphic' type='matrix' \
               values='0.3 0.1 1.2 0 0  0.05 0.5 1.0 0 0  1.0 0.2 0.5 0 0  0 0 0 1 0' result='tinted'/>\
             <feComposite in='tinted' in2='SourceGraphic' operator='in' result='colored'/>\
             <feOffset in='SourceAlpha' dx='0' dy='3' result='shdn'/>\
             <feComposite in='SourceAlpha' in2='shdn' operator='out' result='top-strip'/>\
             <feGaussianBlur in='top-strip' stdDeviation='1.5' result='top-blur'/>\
             <feFlood flood-color='#88eeff' flood-opacity='0.9' result='edge-col'/>\
             <feComposite in='edge-col' in2='top-blur' operator='in' result='top-glow'/>\
             <feTurbulence type='fractalNoise' baseFrequency='0.06 0.03' numOctaves='3' seed='5' result='tex'/>\
             <feColorMatrix in='tex' type='saturate' values='0' result='tex-g'/>\
             <feBlend in='colored' in2='tex-g' mode='soft-light' result='textured'/>\
             <feComposite in='textured' in2='SourceGraphic' operator='in' result='tex-clip'/>\
             <feBlend in='tex-clip' in2='top-glow' mode='screen' result='lit'/>\
             <feOffset in='lit' dx='1' dy='4' result='s-off'/>\
             <feGaussianBlur in='s-off' stdDeviation='4' result='s-blur'/>\
             <feFlood flood-color='#000510' flood-opacity='0.9' result='s-col'/>\
             <feComposite in='s-col' in2='s-blur' operator='in' result='shadow'/>\
             <feMerge><feMergeNode in='shadow'/><feMergeNode in='lit'/></feMerge>\
             </filter>"
        ),

        ChartTheme::Prism => format!(
            "<filter id='{fid}' color-interpolation-filters='sRGB' x='-20%' y='-20%' width='140%' height='140%'>\
             <feColorMatrix in='SourceGraphic' type='saturate' values='3.5' result='vivid'/>\
             <feComposite in='vivid' in2='SourceGraphic' operator='in' result='colored'/>\
             <feOffset in='SourceAlpha' dx='0' dy='3' result='shdn'/>\
             <feComposite in='SourceAlpha' in2='shdn' operator='out' result='top-strip'/>\
             <feGaussianBlur in='top-strip' stdDeviation='1' result='top-blur'/>\
             <feFlood flood-color='#ffffff' flood-opacity='0.9' result='wht'/>\
             <feComposite in='wht' in2='top-blur' operator='in' result='top-glow'/>\
             <feTurbulence type='fractalNoise' baseFrequency='0.05 0.025' numOctaves='3' seed='11' result='tex'/>\
             <feColorMatrix in='tex' type='saturate' values='0' result='tex-g'/>\
             <feBlend in='colored' in2='tex-g' mode='soft-light' result='textured'/>\
             <feComposite in='textured' in2='SourceGraphic' operator='in' result='tex-clip'/>\
             <feBlend in='tex-clip' in2='top-glow' mode='screen' result='lit'/>\
             <feOffset in='lit' dx='1' dy='4' result='s-off'/>\
             <feGaussianBlur in='s-off' stdDeviation='4' result='s-blur'/>\
             <feFlood flood-color='#0a001a' flood-opacity='0.9' result='s-col'/>\
             <feComposite in='s-col' in2='s-blur' operator='in' result='shadow'/>\
             <feMerge><feMergeNode in='shadow'/><feMergeNode in='lit'/></feMerge>\
             </filter>"
        ),

        ChartTheme::Aurora => format!(
            "<filter id='{fid}' color-interpolation-filters='sRGB' x='-25%' y='-25%' width='150%' height='150%'>\
             <feColorMatrix in='SourceGraphic' type='matrix' values='{AURORA_TINT}  {FULL_ALPHA}' \
               result='tinted'/>\
             <feTurbulence type='fractalNoise' baseFrequency='0.03 0.002' numOctaves='2' \
               seed='29' result='curtain-n'/>\
             <feColorMatrix in='curtain-n' type='matrix' values='{CURTAIN}' result='curtain-g'/>\
             <feBlend in='curtain-g' in2='tinted' mode='soft-light' result='curtained'/>\
             <feComposite in='curtained' in2='SourceGraphic' operator='in' result='colored'/>\
             <feOffset in='SourceAlpha' dx='0' dy='3' result='shdn'/>\
             <feComposite in='SourceAlpha' in2='shdn' operator='out' result='top-strip'/>\
             <feGaussianBlur in='top-strip' stdDeviation='1.5' result='top-blur'/>\
             <feFlood flood-color='#9effd8' flood-opacity='0.85' result='edge-col'/>\
             <feComposite in='edge-col' in2='top-blur' operator='in' result='top-glow'/>\
             <feBlend in='colored' in2='top-glow' mode='screen' result='lit'/>\
             <feGaussianBlur in='colored' stdDeviation='5' result='halo-b'/>\
             <feColorMatrix in='halo-b' type='matrix' \
               values='0.3 0 0.5 0 0.05  0.1 0.9 0.1 0 0.1  0.5 0.1 0.6 0 0.12  0 0 0 0.5 0' \
                 result='halo-c'/>\
             <feComposite in='halo-c' in2='tinted' operator='out' result='halo'/>\
             <feMerge><feMergeNode in='halo'/><feMergeNode in='lit'/></feMerge>\
             </filter>"
        ),

        ChartTheme::Inferno => format!(
            "<filter id='{fid}' color-interpolation-filters='sRGB' x='-20%' y='-20%' width='140%' height='140%'>\
             <feTurbulence type='fractalNoise' baseFrequency='0.028 0.055' numOctaves='5' seed='3' result='magma-n'/>\
             <feColorMatrix in='magma-n' type='saturate' values='0' result='magma-g'/>\
             <feDisplacementMap in='SourceGraphic' in2='magma-g' scale='7' xChannelSelector='R' yChannelSelector='G' result='displaced'/>\
             <feColorMatrix in='displaced' type='matrix' \
               values='1.0 0.3 0 0 0.04  0.0 0.5 0 0 0  0.0 0 0.3 0 0  0 0 0 1 0' result='lava-col'/>\
             <feComposite in='lava-col' in2='SourceGraphic' operator='in' result='colored'/>\
             <feTurbulence type='fractalNoise' baseFrequency='0.055 0.09' numOctaves='3' seed='7' result='surface-n'/>\
             <feColorMatrix in='surface-n' type='saturate' values='0' result='surface-g'/>\
             <feBlend in='colored' in2='surface-g' mode='multiply' result='tex-blend'/>\
             <feComposite in='tex-blend' in2='SourceGraphic' operator='in' result='textured'/>\
             <feOffset in='SourceAlpha' dx='0' dy='4' result='shdn'/>\
             <feComposite in='SourceAlpha' in2='shdn' operator='out' result='top-strip'/>\
             <feGaussianBlur in='top-strip' stdDeviation='2' result='top-blur'/>\
             <feFlood flood-color='#ffcc44' flood-opacity='0.85' result='edge-col'/>\
             <feComposite in='edge-col' in2='top-blur' operator='in' result='top-glow'/>\
             <feBlend in='textured' in2='top-glow' mode='screen' result='lit'/>\
             <feOffset in='lit' dx='1' dy='4' result='s-off'/>\
             <feGaussianBlur in='s-off' stdDeviation='4' result='s-blur'/>\
             <feFlood flood-color='#060000' flood-opacity='0.92' result='s-col'/>\
             <feComposite in='s-col' in2='s-blur' operator='in' result='shadow'/>\
             <feMerge><feMergeNode in='shadow'/><feMergeNode in='lit'/></feMerge>\
             </filter>"
        ),

        ChartTheme::Frost => format!(
            "<filter id='{fid}' color-interpolation-filters='sRGB' x='-20%' y='-20%' width='140%' height='140%'>\
             <feColorMatrix in='SourceGraphic' type='matrix' values='{FROST_TINT}  {FULL_ALPHA}' \
               result='iced'/>\
             <feTurbulence type='fractalNoise' baseFrequency='0.9' numOctaves='2' seed='23' result='crystal-n'/>\
             <feColorMatrix in='crystal-n' type='saturate' values='0' result='crystal-g'/>\
             <feBlend in='crystal-g' in2='iced' mode='soft-light' result='frosted'/>\
             <feComposite in='frosted' in2='SourceGraphic' operator='in' result='colored'/>\
             <feOffset in='SourceAlpha' dx='0' dy='2' result='shdn'/>\
             <feComposite in='SourceAlpha' in2='shdn' operator='out' result='top-strip'/>\
             <feGaussianBlur in='top-strip' stdDeviation='0.6' result='top-blur'/>\
             <feFlood flood-color='#ffffff' flood-opacity='0.95' result='edge-col'/>\
             <feComposite in='edge-col' in2='top-blur' operator='in' result='top-glow'/>\
             <feBlend in='colored' in2='top-glow' mode='screen' result='lit'/>\
             <feOffset in='SourceAlpha' dx='0' dy='2' result='s-off'/>\
             <feGaussianBlur in='s-off' stdDeviation='2.5' result='s-blur'/>\
             <feFlood flood-color='#7fa6c4' flood-opacity='0.35' result='s-col'/>\
             <feComposite in='s-col' in2='s-blur' operator='in' result='shadow-c'/>\
             <feComposite in='shadow-c' in2='iced' operator='out' result='shadow'/>\
             <feMerge><feMergeNode in='shadow'/><feMergeNode in='lit'/></feMerge>\
             </filter>"
        ),

        ChartTheme::Glow => format!(
            "<filter id='{fid}' x='-40%' y='-40%' width='180%' height='180%'>\
             <feGaussianBlur in='SourceGraphic' stdDeviation='4' result='b'/>\
             <feMerge><feMergeNode in='b'/><feMergeNode in='SourceGraphic'/></feMerge>\
             </filter>"
        ),

        ChartTheme::Glass => format!(
            "<filter id='{fid}' color-interpolation-filters='sRGB' x='-20%' y='-20%' width='140%' height='140%'>\
             <feOffset in='SourceAlpha' dx='0' dy='2' result='shdn'/>\
             <feComposite in='SourceAlpha' in2='shdn' operator='out' result='top-strip'/>\
             <feGaussianBlur in='top-strip' stdDeviation='1' result='top-blur'/>\
             <feFlood flood-color='#ffffff' flood-opacity='0.85' result='wht'/>\
             <feComposite in='wht' in2='top-blur' operator='in' result='top-glow'/>\
             <feComponentTransfer in='SourceGraphic' result='soft'>\
               <feFuncA type='linear' slope='0.8'/></feComponentTransfer>\
             <feBlend in='soft' in2='top-glow' mode='screen'/>\
             </filter>"
        ),

        ChartTheme::Neon => format!(
            "<filter id='{fid}' x='-40%' y='-40%' width='180%' height='180%'>\
             <feColorMatrix in='SourceGraphic' type='saturate' values='2.8' result='vivid'/>\
             <feComposite in='vivid' in2='SourceGraphic' operator='in' result='colored'/>\
             <feGaussianBlur in='colored' stdDeviation='2.5' result='core'/>\
             <feGaussianBlur in='colored' stdDeviation='7' result='outer'/>\
             <feMerge><feMergeNode in='outer'/><feMergeNode in='core'/><feMergeNode in='colored'/></feMerge>\
             </filter>"
        ),

        ChartTheme::Cosmic => format!(
            "<filter id='{fid}' color-interpolation-filters='sRGB' x='-25%' y='-25%' width='150%' height='150%'>\
             <feTurbulence type='fractalNoise' baseFrequency='0.018 0.028' numOctaves='5' seed='42' result='neb-big'/>\
             <feTurbulence type='fractalNoise' baseFrequency='0.1 0.14' numOctaves='2' seed='11' result='neb-fine'/>\
             <feBlend in='neb-big' in2='neb-fine' mode='screen' result='neb-n'/>\
             <feColorMatrix in='neb-n' type='matrix' \
               values='0.7 0 0.5 0 0.05  0.15 0 0.75 0 0.02  0.85 0 1.1 0 0.08  0 0 0 1 0' result='neb-col'/>\
             <feComposite in='neb-col' in2='SourceGraphic' operator='in' result='nebula'/>\
             <feBlend in='SourceGraphic' in2='nebula' mode='screen' result='blended'/>\
             <feTurbulence type='fractalNoise' baseFrequency='1.3' numOctaves='2' seed='7' result='stars-n'/>\
             <feColorMatrix in='stars-n' type='matrix' \
               values='0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0 0 0 24 -20' result='stars'/>\
             <feComposite in='stars' in2='SourceGraphic' operator='in' result='stars-clip'/>\
             <feBlend in='blended' in2='stars-clip' mode='screen' result='full'/>\
             <feGaussianBlur in='SourceGraphic' stdDeviation='5' result='halo-src'/>\
             <feColorMatrix in='halo-src' type='matrix' \
               values='0.6 0 0.4 0 0  0.25 0 0.55 0 0  0.85 0 1.0 0 0.05  0 0 0 1 0' result='halo-col'/>\
             <feMorphology in='SourceAlpha' operator='erode' radius='1' result='eroded'/>\
             <feComposite in='SourceAlpha' in2='eroded' operator='out' result='rim-a'/>\
             <feFlood flood-color='#f4ecff' flood-opacity='0.95' result='rim-white'/>\
             <feComposite in='rim-white' in2='rim-a' operator='in' result='rim'/>\
             <feMerge><feMergeNode in='halo-col'/><feMergeNode in='full'/><feMergeNode in='rim'/></feMerge>\
             </filter>"
        ),

        ChartTheme::None => String::new(),
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    const SVG: &str = "<html><head><title>t</title></head><body>\
        <div id=\"sp7\"><svg viewBox=\"0 0 10 10\">\
        <rect data-idx=\"0\" width=\"4\" height=\"6\" fill=\"#636efa\"/>\
        <circle data-idx=\"1\" r=\"2\" fill=\"#ef553b\"/>\
        </svg></div></body></html>";

    const SCENE: &str = "<html><head><style>.c3w{}</style></head><body>\
        <div class=\"c3w\"><canvas></canvas></div></body></html>";

    fn themed(html: &str, theme: &str) -> String {
        apply_chart_theme(html.to_string(), theme).replace(theme, "")
    }

    #[test]
    fn frost_and_aurora_render_distinct_2d_marks() {
        assert_ne!(themed(SVG, "frost"), themed(SVG, "aurora"));
        assert_ne!(
            build_filter("f", ChartTheme::Frost),
            build_filter("f", ChartTheme::Aurora)
        );
        assert_ne!(
            build_flat_filter("f", ChartTheme::Frost),
            build_flat_filter("f", ChartTheme::Aurora)
        );
    }

    #[test]
    fn frost_and_aurora_render_distinct_3d_scenes() {
        let frost = theme_style(ChartTheme::Frost);
        let aurora = theme_style(ChartTheme::Aurora);

        assert_ne!(frost.scene_tint, aurora.scene_tint);
        assert_ne!(frost.glow, aurora.glow);
        assert_ne!(themed(SCENE, "frost"), themed(SCENE, "aurora"));
    }

    #[test]
    fn a_tinted_theme_recolours_legend_keys_like_the_marks() {
        let legend = SVG.replace(
            "</svg>",
            "<g data-legend=\"1\" data-series=\"0\"><rect width=\"9\" height=\"9\"/></g></svg>",
        );

        for theme in ["frost", "aurora"] {
            let html = apply_chart_theme(legend.clone(), theme);

            assert!(html.contains("g[data-legend] rect"));
            assert!(html.contains(&format!("<filter id='{theme}-7-k'")));
        }

        assert!(!apply_chart_theme(legend, "cosmic").contains("g[data-legend] rect"));
    }

    #[test]
    fn a_tinted_3d_theme_ships_the_filter_its_canvas_refers_to() {
        let html = apply_chart_theme(SCENE.to_string(), "aurora");

        assert!(html.contains("url(#sp-tint-aurora)"));
        assert!(html.contains("<filter id='sp-tint-aurora'"));
        assert!(html.find("sp-tint-aurora'").unwrap() < html.find("</body>").unwrap());
    }

    const CARD: &str = "<html><head><title>t</title><style>.sp-bg{fill:#ffffff}</style></head>\
        <body><div id=\"sp9\"><svg><rect class=\"sp-bg\"/><rect data-idx=\"0\"/></svg></div>\
        </body></html>";

    #[test]
    fn frost_and_aurora_lay_their_own_sheet_under_a_default_card() {
        let frost = apply_chart_theme(CARD.to_string(), "frost");
        let aurora = apply_chart_theme(CARD.to_string(), "aurora");

        assert!(frost.contains(".sp-bg{fill:#eaf4fc}"));
        assert!(aurora.contains(".sp-bg{fill:url(#aurora-9-s) #e9fbf3}"));
        assert!(aurora.contains("<linearGradient id='aurora-9-s'"));
    }

    #[test]
    fn every_theme_lays_a_sheet_of_its_own() {
        let sheets: std::collections::BTreeSet<String> = THEME_STYLES
            .iter()
            .filter_map(|(_, style)| style.sheet.fill("s"))
            .collect();

        assert_eq!(sheets.len(), THEME_STYLES.len());

        for (theme, _) in THEME_STYLES {
            let html = apply_chart_theme(CARD.to_string(), theme.name());

            assert!(!html.contains(WHITE_CARD), "{}", theme.name());
        }
    }

    #[test]
    fn a_chosen_background_wins_over_the_sheet() {
        for color in ["white", "#fef3c7", "#0b0e18", "transparent"] {
            let chosen = crate::html::hover::apply_bg(CARD.to_string(), Some(color));
            let card = chosen.split(".sp-bg{fill:").nth(1).unwrap().split('}').next().unwrap();
            let themed = apply_chart_theme(chosen.clone(), "frost");

            assert!(themed.contains(&format!(".sp-bg{{fill:{card}}}")), "{color}");
        }
    }

    #[test]
    fn a_chart_nested_in_a_frame_is_themed_like_its_page() {
        let frame = "<title>t</title><body><iframe srcdoc=\"&lt;title&gt;t&lt;/title&gt;\
                     &lt;div id=&quot;sp4&quot;&gt;\
                     &lt;svg&gt;&lt;circle data-idx=&quot;0&quot;/&gt;\
                     &lt;/svg&gt;&lt;/div&gt;\"></iframe></body>";

        let once = apply_chart_theme(frame.to_string(), "frost");

        assert!(once.contains("sp-t-frost"));
        assert_eq!(apply_chart_theme(once.clone(), "frost"), once);
    }

    #[test]
    fn a_paper_theme_keeps_white_white() {
        for (theme, style) in THEME_STYLES {
            for darkening in ["brightness(", "sepia("] {
                assert!(!style.paper_filter.contains(darkening), "{}", theme.name());
            }

            let cells: Vec<f64> = style
                .paper_tint
                .split_whitespace()
                .map(|cell| cell.parse().unwrap())
                .collect();

            for row in cells.chunks(5) {
                assert!((row.iter().sum::<f64>() - 1.0).abs() < 1e-9, "{}", theme.name());
            }
        }
    }

    #[test]
    fn a_canvas_chart_is_themed_with_its_filter_outside_the_canvas() {
        let canvas = "<title>t</title><body><div id=\"sp3\"><canvas></canvas></div>\
                      <script>q('</svg>')</script></body>";

        for theme in ChartTheme::all().iter().filter(|t| **t != ChartTheme::None) {
            let html = apply_chart_theme(canvas.to_string(), theme.name());

            assert!(html.contains(&format!("class=\"sp-t-{}\"", theme.name())));
            assert!(html.contains("q('</svg>')"));
        }

        let frost = apply_chart_theme(canvas.to_string(), "frost");

        assert!(frost.contains("<filter id='frost-3-t'"));
        assert!(frost.find("<filter").unwrap() > frost.find("</script>").unwrap());
    }
}
