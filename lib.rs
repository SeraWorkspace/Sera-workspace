#[cfg(all(not(target_arch = "wasm32"), not(feature = "audit")))]
#[global_allocator]
static GLOBAL_ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

pub(crate) use bindings::chart_methods::apply::*;
pub mod core;
#[path = "bindings/doc_registry.rs"]
pub mod doc_registry;
#[path = "bindings/model_registry.rs"]
pub mod model_registry;
pub mod services;
pub use services::{data, ml, plot};
pub use crate::core::telemetry;

pub use crate::core::hw_profile::HwProfile;
pub use data::{DataPoint, Dataset, DatasetStats};

#[allow(unused_imports)]
pub(crate) use crate::bindings::registry_macro::{
    for_each_html_util_fn, for_each_json_chart_fn, for_each_ml_oneshot_fn, for_each_util_fn,
};
pub use seraplot_macros::{
    chart_demo, ml_doc, model, params, sera_alias, sera_bind, sera_binding, sera_builder,
    sera_audit, sera_class, sera_doc, sera_doc_impl, sera_impl, sera_register, sera_sig,
};

include!(concat!(env!("OUT_DIR"), "/demo_registry.rs"));
include!(concat!(env!("OUT_DIR"), "/params_registry.rs"));
include!(concat!(env!("OUT_DIR"), "/required_registry.rs"));
include!(concat!(env!("OUT_DIR"), "/sera_aliases.rs"));
include!(concat!(env!("OUT_DIR"), "/chart_alias_registry.rs"));

const GEOMETRY_TWINS: &[(&str, &str)] = &[
    ("bar_3d", "bar"),
    ("heatmap3d", "heatmap"),
    ("candlestick3d", "candlestick"),
    ("boxplot3d", "boxplot"),
    ("waterfall3d", "waterfall"),
    ("histogram3d", "histogram"),
    ("line_3d", "line"),
    ("lollipop3d", "lollipop"),
    ("dumbbell3d", "dumbbell"),
    ("bullet3d", "bullet"),
    ("gantt3d", "gantt"),
    ("funnel3d", "funnel"),
    ("gauge3d", "gauge"),
    ("sunburst3d", "sunburst"),
    ("icicle3d", "icicle"),
    ("treemap3d", "treemap"),
    ("circle_pack3d", "circle_pack"),
    ("dendrogram3d", "dendrogram"),
    ("area3d", "area"),
    ("stackplot3d", "stackplot"),
    ("slope3d", "slope"),
    ("violin3d", "violin"),
    ("ridgeline3d", "ridgeline"),
    ("kde3d", "kde"),
    ("correlogram3d", "correlogram"),
    ("splom3d", "splom"),
    ("hexbin3d", "hexbin"),
    ("eventplot3d", "eventplot"),
    ("scatterternary3d", "scatterternary"),
    ("plot_web3d", "plot_web"),
    ("orbita3d", "orbita"),
    ("scatter3d", "scatter"),
    ("bubble3d", "bubble"),
    ("sankey3d", "sankey"),
    ("chord3d", "chord"),
    ("arc_diagram3d", "arc_diagram"),
    ("hive3d", "hive"),
    ("parallel3d", "parallel"),
    ("parcats3d", "parcats"),
    ("venn3d", "venn"),
    ("wordcloud3d", "wordcloud"),
    ("pulse3d", "pulse"),
    ("choropleth3d", "choropleth"),
    ("bubble_map3d", "bubble_map"),
    ("cartogram3d", "cartogram"),
    ("flow_map3d", "flow_map"),
    ("contour_map3d", "contour_map"),
    ("graticule_map3d", "graticule_map"),
    ("vector_field_map3d", "vector_field_map"),
    ("pie3d", "pie"),
    ("radar3d", "radar"),
];

fn strip_3d_underscore(s: &str) -> std::borrow::Cow<'_, str> {
    if s.contains("_3d") { s.replace("_3d", "3d").into() } else { s.into() }
}

fn geometry_base(family: &str) -> Option<&'static str> {
    let target = strip_3d_underscore(family);
    GEOMETRY_TWINS
        .iter()
        .find(|(twin, _)| strip_3d_underscore(twin) == target)
        .map(|(_, base)| *base)
}

fn registry_kwargs(family: &str, variant: &str) -> Option<&'static str> {
    DEMO_REGISTRY
        .iter()
        .find(|(f, v, _)| *f == family && *v == variant)
        .map(|(_, _, k)| *k)
}

pub fn demo_kwargs(family: &str, variant: &str) -> Option<&'static str> {
    geometry_base(family)
        .and_then(|base| registry_kwargs(base, variant))
        .or_else(|| registry_kwargs(family, variant))
}

pub fn required_params_for(family: &str, variant: &str) -> Option<&'static [&'static str]> {
    let family = geometry_base(family).unwrap_or(family);
    if let Some(e) = PARAMS_REGISTRY
        .iter()
        .find(|(f, v, _)| *f == family && *v == variant)
    {
        return Some(e.2);
    }
    PARAMS_REGISTRY
        .iter()
        .find(|(f, v, _)| *f == family && *v == "basic")
        .map(|e| e.2)
}

pub fn true_required_params_for(family: &str, variant: &str) -> Option<&'static [&'static str]> {
    let family = geometry_base(family).unwrap_or(family);
    if let Some(e) = REQUIRED_REGISTRY
        .iter()
        .find(|(f, v, _)| *f == family && *v == variant)
    {
        return Some(e.2);
    }
    REQUIRED_REGISTRY
        .iter()
        .find(|(f, v, _)| *f == family && *v == "basic")
        .map(|e| e.2)
}

pub fn sera_aliases_for(key: &str) -> Option<&'static [&'static str]> {
    SERA_ALIASES.iter().find(|(k, _)| *k == key).map(|e| e.1)
}

fn wrap_demo_kwargs(s: &str, max_len: usize) -> String {
    let mut out = String::with_capacity(s.len() + s.len() / 16);
    let mut depth: i32 = 0;
    let mut in_str = false;
    let mut line_len: usize = 0;
    for c in s.chars() {
        match c {
            '"' => in_str = !in_str,
            '[' | '{' | '(' if !in_str => depth += 1,
            ']' | '}' | ')' if !in_str => depth -= 1,
            _ => {}
        }
        out.push(c);
        line_len += 1;
        if c == ',' && !in_str && depth > 0 && line_len > max_len {
            out.push('\n');
            out.push_str("        ");
            line_len = 8;
        }
    }
    out
}

#[cfg(test)]
mod wrap_demo_kwargs_tests {
    use super::wrap_demo_kwargs;

    #[test]
    fn never_wraps_at_the_top_level() {
        let s = "a=1, b=2, c=3, d=4, e=5, f=6, g=7, h=8, i=9, j=10, k=11, l=12";
        assert_eq!(wrap_demo_kwargs(s, 5), s);
    }

    #[test]
    fn wraps_long_array_literals_without_losing_any_content() {
        let items: Vec<String> = (0..200).map(|i| format!("\"item{i}\"")).collect();
        let s = format!("labels=[{}]", items.join(","));
        let wrapped = wrap_demo_kwargs(&s, 80);
        assert!(wrapped.contains('\n'));
        assert!(wrapped.lines().all(|l| l.len() <= 80 + 24));
        let stripped: String = wrapped.chars().filter(|c| !c.is_whitespace()).collect();
        let original_stripped: String = s.chars().filter(|c| !c.is_whitespace()).collect();
        assert_eq!(stripped, original_stripped);
    }

    #[test]
    fn the_matrix_demo_snippet_never_hands_monaco_a_multi_kilobyte_line() {
        let snippet = crate::demo_snippet("circle_pack", "matrix").expect("matrix demo exists");
        let longest = snippet.lines().map(|l| l.len()).max().unwrap_or(0);
        assert!(longest < 300, "longest line in the matrix demo snippet is {longest} chars, playground editors choke on huge single lines");
    }

    #[test]
    fn the_swarm_demo_snippet_never_hands_monaco_a_multi_kilobyte_line() {
        let snippet = crate::demo_snippet("circle_pack", "swarm").expect("swarm demo exists");
        let longest = snippet.lines().map(|l| l.len()).max().unwrap_or(0);
        assert!(longest < 300, "longest line in the swarm demo snippet is {longest} chars, playground editors choke on huge single lines");
    }

    #[test]
    fn never_wraps_inside_a_quoted_string_even_with_a_comma_in_it() {
        let s = "labels=[\"a, very, long, message, with, commas, that, keeps, going, and, going, and, going\"]";
        assert_eq!(wrap_demo_kwargs(s, 10), s);
    }
}

#[cfg(test)]
mod geometry_base_tests {
    #[test]
    fn bar_and_line_resolve_their_demo_the_same_whether_called_with_or_without_the_underscore() {
        for (with_underscore, without) in [("bar_3d", "bar3d"), ("line_3d", "line3d")] {
            let a = crate::demo_kwargs(with_underscore, "basic");
            let b = crate::demo_kwargs(without, "basic");
            assert!(a.is_some(), "{with_underscore} must resolve to a real demo");
            assert_eq!(a, b, "{with_underscore} and {without} are the same family and must resolve identically");
        }
    }

    #[test]
    fn a_family_with_no_underscore_variant_is_unaffected() {
        assert_eq!(crate::demo_kwargs("bubble3d", "basic"), crate::demo_kwargs("bubble3d", "basic"));
        assert!(crate::demo_kwargs("bubble3d", "basic").is_some());
    }
}

pub fn demo_snippet(family: &str, variant: &str) -> Option<String> {
    let is_scene = crate::plot::scene3d::Scene3DVariant::keys_and_aliases()
        .iter()
        .any(|(k, aliases)| *k == variant || aliases.contains(&variant));
    let (k, kwarg) = if let Some(k) = demo_kwargs(family, variant) {
        (k, "variant")
    } else if is_scene {
        (demo_kwargs(family, "basic")?, "scene")
    } else {
        return None;
    };
    let mut c = variant.chars();
    let title = c
        .next()
        .map(|f| f.to_uppercase().chain(c).collect::<String>())
        .unwrap_or_default();
    let needle = format!("{}=\"", kwarg);
    let already_set = k
        .match_indices(&needle)
        .any(|(i, _)| i == 0 || !k.as_bytes()[i - 1].is_ascii_alphanumeric() && k.as_bytes()[i - 1] != b'_');
    let suffix = if variant == "basic" || variant == "default" || already_set {
        String::new()
    } else {
        format!(",\n    {}=\"{}\"", kwarg, variant)
    };
    Some(format!(
        "import seraplot as sp\n\nc = sp.{}(\n    \"{} demo\",\n    {}{}\n)\n",
        family, title, wrap_demo_kwargs(k, 110), suffix
    ))
}

#[cfg(feature = "python")]
pub mod _py;
pub mod bindings;
pub use services::plot::html;
#[cfg(any(feature = "python", feature = "gui"))]
pub mod viewer;
#[cfg(feature = "webapp")]
pub mod webapp;
pub mod wiki;
include!(concat!(env!("OUT_DIR"), "/adapters.rs"));

pub use core::math::{self, mean, median, std_dev};
pub use data::loader;
pub use plot::canvas::Canvas;

#[cfg(feature = "gui")]
pub use viewer::gui;

#[cfg(feature = "python")]
use crate::bindings::chart_methods::{build_compare_page, build_grid_page, cmp_score};
pub use wiki::{MethodDoc, ModuleDoc, WikiExport};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub struct SeraPlot;

impl SeraPlot {
    pub fn version() -> &'static str {
        VERSION
    }

    pub fn new_canvas(
        width: f32,
        height: f32,
        labels: Vec<String>,
        values: Vec<f64>,
        type_id: u8,
    ) -> Canvas {
        Canvas::new(width, height, labels, values, type_id)
    }

    pub fn load_csv<P: AsRef<std::path::Path>>(
        path: P,
    ) -> Result<crate::data::loader::CsvData, Box<dyn std::error::Error>> {
        Ok(crate::data::loader::CsvData::load(path)?)
    }
}

#[cfg(feature = "python")]
use pyo3::prelude::*;

static GLOBAL_BACKGROUND: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

static GLOBAL_PALETTE: std::sync::Mutex<Option<Vec<u32>>> = std::sync::Mutex::new(None);

static GLOBAL_GRIDLINES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

static GLOBAL_THEME_NAME: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

static AUTO_DISPLAY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

static GLOBAL_FONT: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
static GLOBAL_FONT_SIZE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static GLOBAL_TITLE_SIZE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static GLOBAL_BORDER_RADIUS: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static GLOBAL_OPACITY: std::sync::Mutex<Option<f64>> = std::sync::Mutex::new(None);
static GLOBAL_RESPONSIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static GLOBAL_ANIMATION: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static GLOBAL_ANIMATION_DURATION: std::sync::atomic::AtomicI32 =
    std::sync::atomic::AtomicI32::new(300);
static GLOBAL_CROSSHAIR: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static GLOBAL_ZOOM: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static GLOBAL_TOOLTIP: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
static GLOBAL_LOCALE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
static GLOBAL_THOUSANDS_SEP: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
static GLOBAL_MARGIN: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static GLOBAL_EXPORT_BTN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static GLOBAL_TEXT_AUTO: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

static GLOBAL_TEXT_POSITION: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
static GLOBAL_TEXT_ANGLE: std::sync::atomic::AtomicI32 =
    std::sync::atomic::AtomicI32::new(i32::MIN);
static GLOBAL_TEXT_FONT_SIZE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static GLOBAL_TEXT_FONT_COLOR: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
static GLOBAL_UNIFORM_TEXT_MIN: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static GLOBAL_UNIFORM_TEXT_MODE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
static GLOBAL_BAR_CORNER_RADIUS: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
static GLOBAL_HOVER_INFO: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
static GLOBAL_PATTERN_SHAPE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
pub(crate) static GLOBAL_COLOR_BINDINGS: std::sync::Mutex<Vec<(String, u32)>> = std::sync::Mutex::new(Vec::new());

pub fn get_global_background() -> Option<String> {
    GLOBAL_BACKGROUND.lock().ok().and_then(|g| g.clone())
}

pub fn get_global_palette() -> Option<Vec<u32>> {
    GLOBAL_PALETTE.lock().ok().and_then(|g| g.clone())
}

pub fn get_global_gridlines() -> bool {
    GLOBAL_GRIDLINES.load(std::sync::atomic::Ordering::Relaxed)
}

#[cfg_attr(
    feature = "python",
    pyo3::prelude::pyclass(name = "Chart", module = "seraplot")
)]
#[sera_class]
pub struct Chart {
    pub(crate) html: String,
    pub(crate) doc_str: &'static str,
}

pub(crate) fn build_labels_js(pos: &str, forced: &str) -> String {
    let p = match pos {
        "top" | "left" | "right" | "bottom" => pos,
        _ => "bottom",
    };
    let mut s = String::with_capacity(4096);
    s.push_str("<script>(function(){");
    s.push_str("if(window.__SL__)return;window.__SL__=1;");
    s.push_str("function esc(t){return String(t).replace(/&/g,'&amp;').replace(/</g,'&lt;');}");
    s.push_str("function gl2d(svg){var a=[];svg.querySelectorAll('[data-legend]').forEach(function(lg){var rc=lg.querySelector('rect');var tx=lg.querySelector('text');var l=tx?tx.textContent:'';if(!l)return;a.push({lb:l,co:rc?rc.getAttribute('fill'):'',se:lg.getAttribute('data-series')});});return a;}");
    s.push_str("function glCat(svg){var a=[],seen={};svg.querySelectorAll('[data-idx][data-lbl]').forEach(function(el){var lb=el.getAttribute('data-lbl');if(!lb||seen[lb])return;seen[lb]=1;var co=el.getAttribute('fill')||'';a.push({lb:lb,co:co,se:null,idx:el.getAttribute('data-idx')});});return a;}");
    s.push_str("function gl3d(){var sc=document.querySelectorAll('script'),cl=null,pl=[];for(var i=0;i<sc.length;i++){var m=sc[i].textContent.match(/var CL=\\[([\\s\\S]*?)\\];/);if(m){try{cl=JSON.parse('['+m[1]+']');}catch(e){var a=m[1].match(/'([^']*)'/g)||[];cl=a.map(function(x){return x.slice(1,-1);});}break;}}if(!cl||!cl.length)return[];for(var j=0;j<sc.length;j++){var pm=sc[j].textContent.match(/var PAL=\\[([\\s\\S]*?)\\];/);if(pm){try{pl=JSON.parse('['+pm[1]+']');}catch(e){}break;}}var seen={},arr=[];cl.forEach(function(l){if(!seen[l]){seen[l]=1;arr.push({lb:l,co:pl[arr.length%pl.length]||'',se:null});}});return arr;}");
    s.push_str("function glColors(svg){var pal=[];if(!svg)return pal;var seen={};svg.querySelectorAll('rect[fill],path[fill],circle[fill]').forEach(function(e){var f=e.getAttribute('fill');if(f&&f!=='none'&&f!=='#fff'&&f!=='#ffffff'&&!seen[f]){seen[f]=1;pal.push(f);}});return pal;}");
    s.push_str(&format!("var POS='{}';", p));
    if !forced.is_empty() {
        s.push_str("var FRC=");
        s.push_str(forced);
        s.push_str(";");
    } else {
        s.push_str("var FRC=null;");
    }
    s.push_str("document.addEventListener('DOMContentLoaded',function(){");
    s.push_str("var s0=document.querySelector('svg'),cont=document.querySelector('.chart-container')||document.querySelector('.c3w')||(s0&&s0.parentElement);if(!cont)return;");
    s.push_str("if(getComputedStyle(cont).position==='static')cont.style.position='relative';");
    s.push_str("var svg=cont.querySelector('svg');");
    s.push_str("var items;if(FRC){var ac=glColors(svg);items=FRC.map(function(f,i){return{lb:f.l,co:f.c||(ac[i%ac.length]||''),se:f.s};});}else{items=svg?gl2d(svg):gl3d();if((!items||items.length<2)&&svg){var cats=glCat(svg);if(cats.length>=2)items=cats;}}");
    s.push_str("if(!items.length)return;");
    s.push_str("var ov=document.createElement('div');");
    s.push_str("var isH=POS==='top'||POS==='bottom';");
    s.push_str("ov.style.cssText='position:absolute;z-index:200;display:flex;gap:6px;padding:6px 10px;pointer-events:auto;align-items:center;'+(isH?'flex-direction:row;flex-wrap:wrap;justify-content:center;':'flex-direction:column;');");
    s.push_str("if(POS==='top'){ov.style.top='4px';ov.style.left='50%';ov.style.transform='translateX(-50%)';}");
    s.push_str("else if(POS==='bottom'){ov.style.bottom='4px';ov.style.left='50%';ov.style.transform='translateX(-50%)';}");
    s.push_str("else if(POS==='left'){ov.style.left='4px';ov.style.top='50%';ov.style.transform='translateY(-50%)';}");
    s.push_str(
        "else{ov.style.right='4px';ov.style.top='50%';ov.style.transform='translateY(-50%)';}",
    );
    s.push_str("var dis=[];");
    s.push_str(
        "var rb=document.createElement('span');rb.textContent='\\u21BA';rb.title='Show all';",
    );
    s.push_str("rb.style.cssText='display:none;width:22px;height:22px;border-radius:50%;background:rgba(0,0,0,.6);color:#f1f5f9;font-size:13px;cursor:pointer;border:1px solid rgba(255,255,255,.2);align-items:center;justify-content:center;flex-shrink:0;-webkit-backdrop-filter:blur(4px);backdrop-filter:blur(4px);';");
    s.push_str("rb.addEventListener('click',function(){dis.forEach(function(d){d.b.style.display='';setTimeout(function(){d.b.style.opacity='1';},10);if(svg){if(d.se!=null)svg.querySelectorAll('[data-series=\"'+d.se+'\"]:not([data-legend])').forEach(function(e){e.style.display='';});else if(d.ix!=null)svg.querySelectorAll('[data-idx=\"'+d.ix+'\"]').forEach(function(e){e.style.display='';});}});dis=[];rb.style.display='none';});");
    s.push_str("items.forEach(function(it){");
    s.push_str("var b=document.createElement('span');");
    s.push_str("b.style.cssText='display:inline-flex;align-items:center;gap:5px;padding:3px 10px;border-radius:999px;font-size:11px;font-weight:600;cursor:pointer;user-select:none;transition:opacity .2s;background:rgba(0,0,0,.55);color:#f1f5f9;border:1px solid rgba(255,255,255,.15);-webkit-backdrop-filter:blur(4px);backdrop-filter:blur(4px);white-space:nowrap;';");
    s.push_str("if(it.co){var d=document.createElement('span');d.style.cssText='width:8px;height:8px;border-radius:50%;flex-shrink:0;background:'+it.co+';';b.appendChild(d);}");
    s.push_str("b.appendChild(document.createTextNode(esc(it.lb)));");
    s.push_str("b.addEventListener('click',function(){b.style.opacity='0';setTimeout(function(){b.style.display='none';},200);dis.push({b:b,se:it.se,ix:it.idx});rb.style.display='inline-flex';if(svg){if(it.se!=null)svg.querySelectorAll('[data-series=\"'+it.se+'\"]:not([data-legend])').forEach(function(e){e.style.display='none';});else if(it.idx!=null)svg.querySelectorAll('[data-idx=\"'+it.idx+'\"]').forEach(function(e){e.style.display='none';});}});");
    s.push_str("ov.appendChild(b);});");
    s.push_str("ov.appendChild(rb);cont.appendChild(ov);");
    s.push_str("});})();</script></body>");
    s
}

pub(crate) fn encode_forced(labels: &[String], colors: &[String]) -> String {
    let mut j = String::from("[");
    for (i, lb) in labels.iter().enumerate() {
        if i > 0 {
            j.push(',');
        }
        j.push_str("{l:'");
        for ch in lb.chars() {
            match ch {
                '\'' => j.push_str("\\'"),
                '\\' => j.push_str("\\\\"),
                _ => j.push(ch),
            }
        }
        j.push_str("',c:'");
        if let Some(c) = colors.get(i) {
            for ch in c.chars() {
                match ch {
                    '\'' => j.push_str("\\'"),
                    '\\' => j.push_str("\\\\"),
                    _ => j.push(ch),
                }
            }
        }
        j.push_str("',s:");
        j.push_str(&i.to_string());
        j.push('}');
    }
    j.push(']');
    j
}

pub(crate) fn extract_c3d_id(html: &str) -> Option<&str> {
    let start = html.find("class=\"c3w\"")?;
    let id_attr = html[..start].rfind("id=\"")? + 4;
    let rest = &html[id_attr..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

pub(crate) fn extract_c3d_dims(html: &str) -> Option<(f64, f64)> {
    let cid = extract_c3d_id(html)?;
    let start = html.find(&format!("id=\"{cid}\""))?;
    let rel = html[start..].find("aspect-ratio:")? + "aspect-ratio:".len();
    let seg_start = start + rel;
    let seg_end = seg_start + html[seg_start..].find('"')?;
    let seg = &html[seg_start..seg_end];
    let (w_s, h_s) = seg.split_once('/')?;
    Some((w_s.trim().parse().ok()?, h_s.trim().parse().ok()?))
}

pub(crate) fn apply_3d_cfg(html: String, opts_json: &str) -> String {
    let cid = match extract_c3d_id(&html) {
        Some(c) => c.to_string(),
        None => return html,
    };
    let snippet = format!(
        "<script>(function(){{var f=window['__sp3dCfg_{}'];if(f)f({});}})();</script></body>",
        cid, opts_json
    );
    crate::html::hover::inject_before_body(&html, &snippet)
}

fn strip_existing_labels_script(html: &str) -> String {
    let needle = "<script>(function(){if(window.__SL__)return;window.__SL__=1;";
    let Some(start) = html.find(needle) else {
        return html.to_string();
    };
    let Some(rel_end) = html[start..].find("</script>") else {
        return html.to_string();
    };
    let end = start + rel_end + "</script>".len();
    let mut out = String::with_capacity(html.len());
    out.push_str(&html[..start]);
    out.push_str(&html[end..]);
    out
}

pub(crate) fn inject_labels(html: &str, pos: &str, labels: &[String], colors: &[String]) -> String {
    if html.contains("class=\"c3w\"") {
        return apply_3d_cfg(html.to_string(), &format!("{{\"legend\":true,\"legendPos\":{}}}", json_str(pos)));
    }
    let stripped = strip_existing_labels_script(html);
    let forced = if labels.is_empty() {
        String::new()
    } else {
        encode_forced(labels, colors)
    };
    crate::html::hover::inject_before_body(&stripped, &build_labels_js(pos, &forced))
}

#[cfg(test)]
mod inject_labels_tests {
    use super::inject_labels;

    fn html_with_default_legend() -> String {
        format!(
            "<html><body><svg></svg>{}",
            super::build_labels_js("bottom", "")
        )
    }

    #[test]
    fn the_filter_overlay_falls_back_to_the_svg_wrapper_when_the_page_has_no_chart_container() {
        let js = super::build_labels_js("top", "");
        let lookup = js.find("(s0&&s0.parentElement)").expect("svg wrapper fallback");
        assert!(lookup < js.find("if(!cont)return;").unwrap());
    }

    #[test]
    fn calling_show_labels_again_replaces_the_already_present_default_legend_instead_of_no_opping() {
        let before = html_with_default_legend();
        let out = inject_labels(&before, "top", &[], &[]);
        assert!(out.contains("var POS='top';"));
        assert_eq!(out.matches("window.__SL__=1").count(), 1);
    }

    #[test]
    fn custom_labels_and_colors_survive_a_repeated_call_on_an_already_legended_chart() {
        let before = html_with_default_legend();
        let out = inject_labels(
            &before,
            "left",
            &["Alpha".to_string()],
            &["#ff0000".to_string()],
        );
        assert!(out.contains("Alpha"));
        assert!(out.contains("#ff0000"));
        assert!(out.contains("var POS='left';"));
    }
}

const SP_CROSSHAIR_JS: &str = crate::bindings::chart_methods::js::SP_CROSSHAIR_JS;

const SP_ZOOM_JS: &str = crate::bindings::chart_methods::js::SP_ZOOM_JS;




pub(crate) const SP_LEGEND_JS: &str = crate::bindings::chart_methods::js::SP_LEGEND_JS;

#[cfg(feature = "python")]
const SP_AUTOCLASS_JS: &str = crate::bindings::chart_methods::js::SP_AUTOCLASS_JS;


pub(crate) const SP_TEXT_JS: &str = crate::bindings::chart_methods::js::SP_TEXT_JS;
const SP_AFTER_ANIM_JS: &str = crate::bindings::chart_methods::js::SP_AFTER_ANIM_JS;
const SP_MODEL_JS: &str = crate::bindings::chart_methods::js::SP_MODEL_JS;

const SP_BAR_RADIUS_JS: &str = crate::bindings::chart_methods::js::SP_BAR_RADIUS_JS;

const SP_EXPORT_JS: &str = crate::bindings::chart_methods::js::SP_EXPORT_JS;

#[cfg_attr(feature = "audit", crate::sera_audit(phase = Serialize))]
pub(crate) fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(feature = "python")]
fn card_radius_css(br: i32) -> String {
    let meta = format!("<meta name=\"sp-radius\" content=\"{br}\">");
    let cards = "[id^='spp'],.chart-container,.c3w";
    let rule = format!("{cards}{{border-radius:{br}px!important;overflow:hidden}}");

    format!("</style>{meta}<style>{rule}")
}

#[cfg(feature = "python")]
fn card_margin_css(mg: i32) -> String {
    let body = format!("body{{padding:{mg}px!important;box-sizing:border-box}}");
    let wrap = format!(".c3w{{margin:{mg}px!important}}");

    format!("{body}{wrap}")
}

#[cfg(all(test, feature = "python"))]
mod global_card_tests {
    #[test]
    fn global_border_radius_and_margin_reach_the_chart_card_and_the_notebook_frame() {
        let radius = super::card_radius_css(18);
        let margin = super::card_margin_css(24);

        assert!(
            radius.contains("<meta name=\"sp-radius\" content=\"18\">"),
            "the notebook frame reads its radius from this meta"
        );
        assert!(
            radius.contains("[id^='spp'],.chart-container,.c3w{border-radius:18px!important"),
            "2D charts wrap their svg in the spp card"
        );
        assert!(
            radius.starts_with("</style>") && radius.ends_with('}'),
            "spliced into the global style block"
        );
        assert_eq!(
            margin,
            "body{padding:24px!important;box-sizing:border-box}.c3w{margin:24px!important}"
        );
    }
}

#[cfg(feature = "python")]
const TOOLTIP_MODES: [(&str, &str); 4] = [
    ("none", "#sp-tip{display:none!important}"),
    ("off", "#sp-tip{display:none!important}"),
    ("hidden", "#sp-tip{display:none!important}"),
    ("compact", "#sp-tip{font-size:11px!important;padding:4px 8px!important;max-width:220px}"),
];

#[cfg(feature = "python")]
fn tooltip_css(mode: &str) -> Option<&'static str> {
    TOOLTIP_MODES
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(mode.trim()))
        .map(|(_, rule)| *rule)
}

#[cfg(feature = "python")]
fn number_format_js(locale: Option<&str>, thousands_sep: Option<&str>) -> Option<String> {
    if locale.is_none() && thousands_sep.is_none() {
        return None;
    }

    let cfg = format!(
        "{{\"locale\":{},\"sep\":{}}}",
        locale.map(json_str).unwrap_or_else(|| "null".to_string()),
        thousands_sep.map(json_str).unwrap_or_else(|| "null".to_string()),
    );
    let script = crate::bindings::chart_methods::js::SP_NUMBER_FORMAT_JS;

    Some(format!("window.__sp_number_format__={cfg};{script};"))
}

#[cfg(all(test, feature = "python"))]
mod number_format_tests {
    #[test]
    fn tooltip_locale_and_thousands_sep_reach_the_chart() {
        assert_eq!(super::tooltip_css("none"), Some("#sp-tip{display:none!important}"));
        assert!(super::tooltip_css("Compact").unwrap().contains("font-size:11px"));
        assert_eq!(super::tooltip_css("default"), None);

        let script = super::number_format_js(Some("fr-FR"), Some(" ")).unwrap();

        assert!(script.starts_with(r#"window.__sp_number_format__={"locale":"fr-FR","sep":" "};"#));
        assert!(script.contains("useGrouping:Math.abs(v)>=1e4"));
        assert_eq!(super::number_format_js(None, None), None);
    }
}

#[cfg(feature = "python")]
fn inject_global_cfg(html: String) -> String {
    use std::sync::atomic::Ordering::Relaxed;
    let mut css = String::new();
    let mut js = String::new();
    if let Ok(f) = GLOBAL_FONT.lock() {
        if let Some(ref font) = *f {
            css.push_str(&format!(
                "svg text,body{{font-family:'{}',system-ui,sans-serif!important}}",
                font
            ));
        }
    }
    let fs = GLOBAL_FONT_SIZE.load(Relaxed);
    if fs > 0 {
        css.push_str(&format!("svg text{{font-size:{}px!important}}", fs));
    }
    let ts = GLOBAL_TITLE_SIZE.load(Relaxed);
    if ts > 0 {
        css.push_str(&format!(".sp-ttl{{font-size:{}px!important}}", ts));
    }
    let br = GLOBAL_BORDER_RADIUS.load(Relaxed);
    if br > 0 {
        css.push_str(&card_radius_css(br));
    }
    if let Ok(op) = GLOBAL_OPACITY.lock() {
        if let Some(o) = *op {
            if o < 1.0 {
                css.push_str(&format!("svg rect[data-idx],svg circle[data-idx],svg path.sp-area{{opacity:{}!important}}", o));
            }
        }
    }
    if GLOBAL_RESPONSIVE.load(Relaxed) {
        css.push_str("svg{width:100%!important;height:auto!important}");
    }
    let mg = GLOBAL_MARGIN.load(Relaxed);
    if mg > 0 {
        css.push_str(&card_margin_css(mg));
    }
    if GLOBAL_ANIMATION.load(Relaxed) {
        let dur = GLOBAL_ANIMATION_DURATION.load(Relaxed);
        css.push_str(&format!("@keyframes sp-in{{from{{opacity:0;transform:translateY(8px)}}to{{opacity:1;transform:none}}}}svg rect[data-idx],svg circle[data-idx],svg path.sp-area{{animation:sp-in {}ms ease-out both}}", dur));
        js.push_str("(function(){if(window.__spa__)return;window.__spa__=1;var els=document.querySelectorAll('svg [data-idx]');for(var i=0;i<els.length;i++)els[i].style.animationDelay=i*30+'ms';})();");
    }
    if GLOBAL_CROSSHAIR.load(Relaxed) {
        js.push_str(SP_CROSSHAIR_JS);
        js.push(';');
    }
    if GLOBAL_ZOOM.load(Relaxed) {
        js.push_str(SP_ZOOM_JS);
        js.push(';');
    }
    if GLOBAL_EXPORT_BTN.load(Relaxed) {
        js.push_str(SP_EXPORT_JS);
        js.push(';');
    }
    let text_auto_v = GLOBAL_TEXT_AUTO.lock().ok().and_then(|g| g.clone());
    let text_pos_v = GLOBAL_TEXT_POSITION.lock().ok().and_then(|g| g.clone());
    let text_angle_v = GLOBAL_TEXT_ANGLE.load(Relaxed);
    let text_fs_v = GLOBAL_TEXT_FONT_SIZE.load(Relaxed);
    let text_col_v = GLOBAL_TEXT_FONT_COLOR.lock().ok().and_then(|g| g.clone());
    let utext_min = GLOBAL_UNIFORM_TEXT_MIN.load(Relaxed);
    let utext_mode = GLOBAL_UNIFORM_TEXT_MODE.lock().ok().and_then(|g| g.clone());
    if text_auto_v.is_some()
        || text_pos_v.is_some()
        || text_angle_v != i32::MIN
        || text_fs_v > 0
        || text_col_v.is_some()
    {
        let mut opts = String::from("window.__sp_text__={on:1,");
        if let Some(ref t) = text_auto_v {
            opts.push_str(&format!("format:{},", json_str(t)));
        }
        if let Some(ref p) = text_pos_v {
            opts.push_str(&format!("position:{},", json_str(p)));
        }
        if text_angle_v != i32::MIN {
            opts.push_str(&format!("angle:{},", text_angle_v));
        }
        if text_fs_v > 0 {
            opts.push_str(&format!("font_size:{},", text_fs_v));
        }
        if let Some(ref c) = text_col_v {
            opts.push_str(&format!("color:{},", json_str(c)));
        }
        if utext_min > 0 {
            opts.push_str(&format!("uniform_min:{},", utext_min));
        }
        if let Some(ref m) = utext_mode {
            opts.push_str(&format!("uniform_mode:{},", json_str(m)));
        }
        opts.push_str("};");
        js.push_str(&opts);
        js.push_str(SP_AFTER_ANIM_JS);
        js.push_str(SP_MODEL_JS);
        js.push_str("window.__spAfterAnim(function(){");
        js.push_str(SP_TEXT_JS);
        js.push_str("});");
    }
    let bar_r = GLOBAL_BAR_CORNER_RADIUS.lock().ok().and_then(|g| g.clone());
    if let Some(r) = bar_r {
        js.push_str(&format!(
            "window.__sp_bar_r__={};",
            if r.ends_with('%') {
                json_str(&r)
            } else {
                r.parse::<f64>()
                    .map(|v| v.to_string())
                    .unwrap_or_else(|_| json_str(&r))
            }
        ));
        js.push_str(SP_BAR_RADIUS_JS);
        js.push(';');
    }
    let tooltip = GLOBAL_TOOLTIP.lock().ok().and_then(|g| g.clone());
    let locale = GLOBAL_LOCALE.lock().ok().and_then(|g| g.clone());
    let thousands_sep = GLOBAL_THOUSANDS_SEP.lock().ok().and_then(|g| g.clone());

    if let Some(rule) = tooltip.as_deref().and_then(tooltip_css) {
        css.push_str(rule);
    }
    if let Some(script) = number_format_js(locale.as_deref(), thousands_sep.as_deref()) {
        js.push_str(&script);
    }
    js.push_str(SP_AUTOCLASS_JS);
    js.push(';');
    let mut out = html;
    if !css.is_empty() {
        out = crate::html::hover::inject_before_head(&out, &format!("<style>{}</style></head>", css));
    }
    out = crate::html::hover::inject_before_body(&out, &format!("<script>{}</script></body>", js));
    out
}

#[cfg_attr(feature = "audit", crate::sera_audit(phase = Serialize))]
pub(crate) fn hover_dedup_images(slots_json: &str) -> (String, String) {
    use serde_json::Value;
    let Ok(Value::Array(mut slots)) = serde_json::from_str::<Value>(slots_json) else {
        return (slots_json.to_string(), String::new());
    };
    let mut imgs: Vec<String> = Vec::new();
    let mut img_idx: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut any = false;
    for slot in &mut slots {
        if let Value::Object(map) = slot {
            if let Some(Value::String(img)) = map.remove("image") {
                let idx = if let Some(&i) = img_idx.get(&img) {
                    i
                } else {
                    let i = imgs.len();
                    img_idx.insert(img.clone(), i);
                    imgs.push(img);
                    i
                };
                map.insert("imgIdx".to_string(), Value::Number(idx.into()));
                any = true;
            }
        }
    }
    if !any {
        return (slots_json.to_string(), String::new());
    }
    let deduped = serde_json::to_string(&slots).unwrap_or_else(|_| slots_json.to_string());
    let imgs_js = serde_json::to_string(&imgs).unwrap_or_else(|_| "[]".to_string());
    (deduped, imgs_js)
}

impl Chart {
    #[cfg(feature = "python")]
    fn new(html: String) -> Self {
        let html = if let Some(bg) = get_global_background() {
            crate::html::hover::apply_bg(html, Some(&bg))
        } else {
            html
        };
        let html = crate::plot::skin::apply_active(html);
        let html = inject_global_cfg(html);
        let chart = Self { html, doc_str: "" };
        #[cfg(feature = "python")]
        if AUTO_DISPLAY.load(std::sync::atomic::Ordering::Relaxed) {
            Python::with_gil(|py| auto_show_in_jupyter(py, &chart));
        }
        chart
    }

    #[cfg(feature = "python")]
    fn new_doc(html: String, doc: &'static str) -> Self {
        let mut c = Self::new(html);
        c.doc_str = doc;
        c
    }

    fn propagate(&self, html: String) -> Self {
        Self {
            html,
            doc_str: self.doc_str,
        }
    }

    fn chart_iframe(&self) -> String {
        crate::bindings::chart_methods::chart_iframe(&self.html)
    }
}

#[cfg(feature = "python")]
fn auto_show_in_jupyter(py: Python<'_>, chart: &Chart) {
    let _ = (|| -> PyResult<()> {
        let ipython = py.import_bound("IPython")?;
        let ip = ipython.getattr("get_ipython")?.call0()?;
        if ip.is_none() {
            return Ok(());
        }
        let display_mod = py.import_bound("IPython.display")?;
        let html_cls = display_mod.getattr("HTML")?;
        let display_fn = display_mod.getattr("display")?;
        let html_obj = html_cls.call1((chart.chart_iframe().as_str(),))?;
        display_fn.call1((html_obj,))?;
        Ok(())
    })();
}


#[cfg(feature = "python")]
#[pyo3::pymethods]
impl Chart {
    pub fn compare(
        &self,
        others: Vec<pyo3::Bound<'_, Chart>>,
        metric: Option<String>,
        arrows: Option<bool>,
        scale: Option<bool>,
        scale_to: Option<usize>,
    ) -> Chart {
        let mut htmls = vec![self.html.clone()];
        for bound in &others {
            htmls.push(bound.borrow().html.clone());
        }
        let scale_target = if let Some(idx) = scale_to {
            htmls.get(idx).map(|h| cmp_score(h, "max"))
        } else if scale.unwrap_or(false) {
            htmls.iter().map(|h| cmp_score(h, "max")).fold(None, |acc: Option<f64>, v| {
                Some(acc.map_or(v, |a| a.max(v)))
            })
        } else {
            None
        };
        self.propagate(build_compare_page(
            &htmls,
            metric.as_deref().unwrap_or("sum"),
            arrows.unwrap_or(false),
            scale_target,
        ))
    }

    pub fn subplot(
        &self,
        others: Vec<pyo3::Bound<'_, Chart>>,
        cols: Option<usize>,
        title: Option<String>,
    ) -> Chart {
        let mut htmls = vec![self.html.clone()];
        for bound in &others {
            htmls.push(bound.borrow().html.clone());
        }
        let c = cols.unwrap_or(2).max(1);
        self.propagate(build_grid_page(
            &htmls,
            c,
            title.as_deref(),
            12,
            "transparent",
        ))
    }

}

#[sera_doc(
    category = "config",
    file = "config/global.md",
    en = "Binds label names to specific colors. Every chart built after this call will automatically apply these color overrides to elements matching those labels.",
    fr = "Associe des noms de labels à des couleurs spécifiques. Tous les graphiques créés après cet appel appliquent automatiquement ces couleurs aux éléments correspondants."
)]
#[sera_bind(ffi)]
pub fn bind_colors(bindings: Vec<(String, u32)>) {
    if let Ok(mut g) = GLOBAL_COLOR_BINDINGS.lock() {
        for (lbl, col) in bindings {
            if let Some(pos) = g.iter().position(|(k, _)| k == &lbl) {
                g[pos].1 = col;
            } else {
                g.push((lbl, col));
            }
        }
    }
}

#[sera_doc(
    category = "config",
    file = "config/global.md",
    en = "Removes all label→color bindings registered via bind_colors().",
    fr = "Supprime toutes les correspondances label→couleur enregistrées via bind_colors()."
)]
#[sera_bind]
pub fn clear_color_bindings() {
    if let Ok(mut g) = GLOBAL_COLOR_BINDINGS.lock() {
        g.clear();
    }
}

pub(crate) fn apply_global_color_bindings(html: String) -> String {
    let bindings = match GLOBAL_COLOR_BINDINGS.lock() {
        Ok(g) => g.clone(),
        Err(_) => return html,
    };
    if bindings.is_empty() {
        return html;
    }
    let entries: String = bindings.iter()
        .map(|(lbl, col)| format!("\"{}\":\"#{:06X}\"", lbl.replace('"', "\\\""), col))
        .collect::<Vec<_>>()
        .join(",");
    let js = format!(
        "(function(){{var m={{{}}};var svg=document.querySelector('svg');if(!svg)return;svg.querySelectorAll('[data-lbl]').forEach(function(el){{var lbl=el.getAttribute('data-lbl');if(m[lbl])el.style.setProperty('fill',m[lbl],'important');}});}})()",
        entries
    );
    crate::html::hover::inject_before_body(&html, &format!("<script>{}</script></body>", js))
}

#[sera_doc(
    category = "config",
    file = "config/global.md",
    en = "Sets a global background color applied to all charts created after this call.",
    fr = "Définit une couleur d'arrière-plan globale appliquée à tous les graphiques créés après cet appel.",
    param(
        name = "color",
        ty = "str",
        en = "CSS color string (hex, rgb, named). Empty string removes it.",
        fr = "Couleur CSS (hex, rgb, nommée). Chaîne vide pour la supprimer."
    )
)]
#[sera_bind]
pub fn set_global_background(color: &str) {
    if let Ok(mut bg) = GLOBAL_BACKGROUND.lock() {
        *bg = Some(color.to_string());
    }
    crate::plot::set_global_bg(Some(color.to_string()));
}

#[sera_doc(
    category = "config",
    file = "config/global.md",
    en = "Clears the global background color so charts use their default background.",
    fr = "Efface la couleur d'arrière-plan globale afin que les graphiques utilisent leur arrière-plan par défaut."
)]
#[sera_bind]
pub fn reset_global_background() {
    if let Ok(mut bg) = GLOBAL_BACKGROUND.lock() {
        *bg = None;
    }
    crate::plot::set_global_bg(None);
}

#[sera_doc(
    category = "config",
    file = "config/global.md",
    en = "Enables or disables automatic display of charts in Jupyter notebooks upon creation.",
    fr = "Active ou désactive l'affichage automatique des graphiques dans les notebooks Jupyter à la création.",
    param(
        name = "enabled",
        ty = "bool",
        en = "True to auto-display charts in Jupyter; False to suppress auto-display.",
        fr = "True pour afficher automatiquement les graphiques dans Jupyter; False pour supprimer l'affichage automatique."
    )
)]
#[sera_bind]
pub fn set_auto_display(enabled: bool) {
    AUTO_DISPLAY.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

#[sera_doc(
    category = "theme",
    file = "theme/theme.md",
    en = "Resets the active theme back to the framework default.",
    fr = "Réinitialise le thème actif vers le thème par défaut du framework."
)]
#[sera_bind]
pub fn reset_theme() {
    if let Ok(mut bg) = GLOBAL_BACKGROUND.lock() {
        *bg = None;
    }
    if let Ok(mut pal) = GLOBAL_PALETTE.lock() {
        *pal = None;
    }
    GLOBAL_GRIDLINES.store(false, std::sync::atomic::Ordering::Relaxed);
    if let Ok(mut tn) = GLOBAL_THEME_NAME.lock() {
        *tn = None;
    }
    crate::plot::set_global_bg(None);
    crate::plot::set_global_pal(Vec::new());
    crate::plot::set_global_grid(false);
    crate::plot::skin::deactivate();
}

#[sera_doc(
    category = "theme",
    file = "theme/theme.md",
    en = "Returns a list of all available theme names.",
    fr = "Retourne la liste de tous les noms de thèmes disponibles."
)]
#[sera_bind]
pub fn themes() -> Vec<String> {
    vec![
        "dark",
        "light",
        "scientific",
        "apple",
        "notion",
        "minimal",
        "neon",
        "ledger",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

#[sera_doc(
    category = "utility",
    file = "api/reference.md",
    en = "Returns a list of all available chart family names that have demo snippets.",
    fr = "Retourne la liste de tous les noms de familles de graphiques ayant des extraits de démonstration."
)]
#[sera_bind]
pub fn demos() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = crate::DEMO_REGISTRY.iter().map(|(f, _, _)| *f).collect();
    out.sort();
    out.dedup();
    out
}

#[sera_doc(
    category = "utility",
    file = "api/reference.md",
    en = "Returns a Python code snippet demonstrating how to create the specified chart type, or None if unknown.",
    fr = "Retourne un extrait de code Python illustrant comment créer le type de graphique spécifié, ou None si inconnu.",
    param(
        name = "chart",
        ty = "str",
        en = "Chart family name (e.g. 'bar', 'line', 'scatter').",
        fr = "Nom de la famille de graphique (ex: 'bar', 'line', 'scatter')."
    ),
    param(
        name = "variant",
        ty = "str | None",
        en = "Variant name. Defaults to 'basic' if None.",
        fr = "Nom de la variante. Par défaut 'basic' si None."
    )
)]
#[sera_sig(chart, variant=None)]
#[sera_bind]
pub fn demo(chart: &str, variant: Option<&str>) -> Option<String> {
    crate::demo_snippet(chart, variant.unwrap_or("basic"))
}

#[sera_doc(
    category = "utility",
    file = "api/reference.md",
    en = "Returns the optional keyword arguments accepted by the specified chart type.",
    fr = "Retourne les arguments nommés optionnels acceptés par le type de graphique spécifié.",
    param(
        name = "chart",
        ty = "str | None",
        en = "Chart family name. Returns all charts if None.",
        fr = "Nom de la famille de graphique. Retourne tous les graphiques si None."
    ),
    param(
        name = "variant",
        ty = "str | None",
        en = "Variant name for variant-specific params.",
        fr = "Nom de la variante pour les paramètres spécifiques à la variante."
    )
)]
#[sera_sig(chart=None, variant=None)]
#[sera_bind(serde)]
pub fn params(chart: Option<&str>, variant: Option<&str>) -> serde_json::Value {
    use serde_json::{Map, Value};
    if let (Some(c), Some(v)) = (chart, variant) {
        for (f, vv, k) in crate::DEMO_REGISTRY.iter() {
            if *f == c && *vv == v {
                return Value::String((*k).to_string());
            }
        }
        return Value::Null;
    }
    if let Some(c) = chart {
        let mut m = Map::new();
        for (f, v, k) in crate::DEMO_REGISTRY.iter() {
            if *f == c {
                m.insert((*v).to_string(), Value::String((*k).to_string()));
            }
        }
        if m.is_empty() {
            return Value::Null;
        }
        return Value::Object(m);
    }
    let mut root = Map::new();
    for (f, v, k) in crate::DEMO_REGISTRY.iter() {
        let entry = root
            .entry((*f).to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        if let Value::Object(inner) = entry {
            inner.insert((*v).to_string(), Value::String((*k).to_string()));
        }
    }
    Value::Object(root)
}

#[sera_doc(
    category = "utility",
    file = "api/reference.md",
    en = "Returns the required positional argument names for the specified chart type.",
    fr = "Retourne les noms d'arguments positionnels requis pour le type de graphique spécifié.",
    param(
        name = "chart",
        ty = "str | None",
        en = "Chart family name.",
        fr = "Nom de la famille de graphique."
    ),
    param(
        name = "variant",
        ty = "str | None",
        en = "Variant name.",
        fr = "Nom de la variante."
    )
)]
#[sera_sig(chart=None, variant=None)]
#[sera_bind(serde)]
pub fn required_params(chart: Option<&str>, variant: Option<&str>) -> serde_json::Value {
    use serde_json::{Map, Value};
    if let (Some(c), Some(v)) = (chart, variant) {
        let list = crate::required_params_for(c, v).unwrap_or(&[]);
        return Value::Array(
            list.iter()
                .map(|s| Value::String((*s).to_string()))
                .collect(),
        );
    }
    if let Some(c) = chart {
        let mut m = Map::new();
        for (f, v, p) in crate::PARAMS_REGISTRY.iter() {
            if *f == c {
                m.insert(
                    (*v).to_string(),
                    Value::Array(p.iter().map(|s| Value::String((*s).to_string())).collect()),
                );
            }
        }
        return Value::Object(m);
    }
    let mut root = Map::new();
    for (f, v, p) in crate::PARAMS_REGISTRY.iter() {
        let entry = root
            .entry((*f).to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        if let Value::Object(inner) = entry {
            inner.insert(
                (*v).to_string(),
                Value::Array(p.iter().map(|s| Value::String((*s).to_string())).collect()),
            );
        }
    }
    Value::Object(root)
}

#[sera_doc(
    category = "utility",
    file = "api/reference.md",
    en = "Returns the data parameters a chart variant cannot render anything meaningful without \
          (e.g. the labels/values a bar chart plots) -- a strict subset of required_params(), \
          which lists every parameter the variant accepts rather than the ones that are truly \
          mandatory.",
    fr = "Retourne les paramètres de données sans lesquels une variante de graphique ne peut rien \
          afficher de significatif (ex. les labels/values d'un bar chart) -- un sous-ensemble \
          strict de required_params(), qui liste tous les paramètres acceptés par la variante \
          plutôt que ceux réellement obligatoires.",
    param(
        name = "chart",
        ty = "str | None",
        en = "Chart family name.",
        fr = "Nom de la famille de graphique."
    ),
    param(
        name = "variant",
        ty = "str | None",
        en = "Variant name.",
        fr = "Nom de la variante."
    )
)]
#[sera_sig(chart=None, variant=None)]
#[sera_bind(serde)]
pub fn true_required_params(chart: Option<&str>, variant: Option<&str>) -> serde_json::Value {
    use serde_json::{Map, Value};
    if let (Some(c), Some(v)) = (chart, variant) {
        let list = crate::true_required_params_for(c, v).unwrap_or(&[]);
        return Value::Array(
            list.iter()
                .map(|s| Value::String((*s).to_string()))
                .collect(),
        );
    }
    if let Some(c) = chart {
        let mut m = Map::new();
        for (f, v, p) in crate::REQUIRED_REGISTRY.iter() {
            if *f == c {
                m.insert(
                    (*v).to_string(),
                    Value::Array(p.iter().map(|s| Value::String((*s).to_string())).collect()),
                );
            }
        }
        return Value::Object(m);
    }
    let mut root = Map::new();
    for (f, v, p) in crate::REQUIRED_REGISTRY.iter() {
        let entry = root
            .entry((*f).to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        if let Value::Object(inner) = entry {
            inner.insert(
                (*v).to_string(),
                Value::Array(p.iter().map(|s| Value::String((*s).to_string())).collect()),
            );
        }
    }
    Value::Object(root)
}

fn view_axes() -> serde_json::Value {
    use crate::plot::scene3d::{Orientation3D, Scene3DVariant};
    use crate::plot::statistical::theme::ChartTheme;
    use serde_json::{Map, Value};

    fn axis(keys: &'static [(&'static str, &'static [&'static str])], default_key: &'static str) -> Value {
        let mut m = Map::new();
        m.insert("default".to_string(), Value::String(default_key.to_string()));
        m.insert(
            "keys".to_string(),
            Value::Array(keys.iter().map(|(k, _)| Value::String((*k).to_string())).collect()),
        );
        Value::Object(m)
    }

    let mut axes = Map::new();
    axes.insert("scene".to_string(), axis(Scene3DVariant::keys_and_aliases(), Scene3DVariant::default_key()));
    axes.insert(
        "orientation3d".to_string(),
        axis(Orientation3D::keys_and_aliases(), Orientation3D::default_key()),
    );
    axes.insert("theme".to_string(), axis(ChartTheme::keys_and_aliases(), ChartTheme::default_key()));
    Value::Object(axes)
}

#[sera_doc(
    category = "utility",
    file = "api/reference.md",
    en = "Returns a mapping of each chart family name to its list of available variant names and aliases.",
    fr = "Retourne une association de chaque nom de famille de graphique à sa liste de variantes disponibles et alias."
)]
#[sera_bind(serde)]
pub fn chart_variants() -> serde_json::Value {
    use serde_json::{Map, Value};

    fn build(
        keys: &'static [(&'static str, &'static [&'static str])],
        default_key: &'static str,
        kind: &'static str,
    ) -> Value {
        let mut outer = Map::new();
        outer.insert(
            "default".to_string(),
            Value::String(default_key.to_string()),
        );
        outer.insert("kind".to_string(), Value::String(kind.to_string()));
        let arr: Vec<Value> = keys
            .iter()
            .map(|(k, aliases)| {
                let mut item = Map::new();
                item.insert("key".to_string(), Value::String((*k).to_string()));
                item.insert(
                    "aliases".to_string(),
                    Value::Array(
                        aliases
                            .iter()
                            .map(|a| Value::String((*a).to_string()))
                            .collect(),
                    ),
                );
                Value::Object(item)
            })
            .collect();
        outer.insert("variants".to_string(), Value::Array(arr));
        Value::Object(outer)
    }

    let mut out = Map::new();
    for entry in crate::plot::family_macro::chart_families() {
        out.insert(
            entry.name.to_string(),
            build((entry.keys_and_aliases)(), (entry.default_key)(), entry.kind),
        );
    }
    use crate::plot::scene3d::Scene3DVariant;
    let scene_keys = Scene3DVariant::keys_and_aliases();
    let scene_default = Scene3DVariant::default_key();
    let default_only: &[(&str, &[&str])] = &[("default", &["default", "classic", "categorical"])];
    for family in [
        "scatter_3d",
        "kde3d",
        "ridgeline3d",
        "stacked_bar3d",
        "violin3d",
    ] {
        out.insert(family.to_string(), build(scene_keys, scene_default, "3d"));
    }
    for family in ["radar3d", "pie3d"] {
        out.insert(family.to_string(), build(default_only, "default", "3d"));
    }
    out.insert("globe".to_string(), build(default_only, "default", "map"));
    for (twin, base) in GEOMETRY_TWINS {
        if let Some(entry) = crate::plot::family_macro::chart_families().find(|e| e.name == *base) {
            let twin_kind = if entry.kind == "map" { "map" } else { "3d" };
            let mut twin_entry = build((entry.keys_and_aliases)(), (entry.default_key)(), twin_kind);
            if let Value::Object(map) = &mut twin_entry {
                map.insert("axes".to_string(), view_axes());
            }
            out.insert(twin.to_string(), twin_entry);
        }
    }
    Value::Object(out)
}

#[cfg(test)]
mod chart_variants_demo_coverage_tests {
    #[test]
    fn every_registered_family_has_a_working_demo_for_its_default_variant() {
        let registry = crate::chart_variants();
        let families = registry.as_object().expect("chart_variants must be an object");
        let mut missing = Vec::new();
        for (family, entry) in families {
            let default_key = entry
                .get("default")
                .and_then(|v| v.as_str())
                .unwrap_or("basic");
            if crate::demo_snippet(family, default_key).is_none() {
                missing.push(format!("{family}:{default_key}"));
            }
        }
        assert!(
            missing.is_empty(),
            "families registered in chart_variants() with no working demo for their default variant: {missing:?}"
        );
    }
}

#[cfg(test)]
mod manifest_drift_tests {
    use std::collections::BTreeMap;

    fn section_entries(src: &str, header: &str) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        let needle = format!("[{header}]");
        let Some(start) = src.find(&needle) else {
            return out;
        };
        let body_start = start + needle.len();
        let rest = &src[body_start..];
        let body_end = rest.find("\n[").map(|i| i + 1).unwrap_or(rest.len());
        for line in rest[..body_end].lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            out.insert(key.trim().to_string(), value.trim().to_string());
        }
        out
    }

    #[test]
    #[ignore]
    fn report_dependency_and_feature_drift_against_the_surrounding_v2_workspace_manifest() {
        let this_manifest = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
        )
        .expect("this crate's own Cargo.toml must be readable");
        let sibling_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../Cargo.toml");
        let Ok(sibling_manifest) = std::fs::read_to_string(&sibling_path) else {
            println!("no sibling manifest found at {sibling_path:?}, skipping - nothing to compare against outside this checkout");
            return;
        };

        for section in ["dependencies", "features"] {
            let mine = section_entries(&this_manifest, section);
            let theirs = section_entries(&sibling_manifest, section);
            println!("=== [{section}] ===");
            for (key, value) in &mine {
                match theirs.get(key) {
                    None => println!("  only in this manifest: {key} = {value}"),
                    Some(other) if other != value => {
                        println!("  value differs for {key}:");
                        println!("    this manifest:    {value}");
                        println!("    sibling manifest: {other}");
                    }
                    _ => {}
                }
            }
            for key in theirs.keys() {
                if !mine.contains_key(key) {
                    println!("  only in sibling manifest: {key} = {}", theirs[key]);
                }
            }
        }
    }
}

pub fn chart_themes() -> serde_json::Value {
    use crate::plot::statistical::theme::ChartTheme;
    use serde_json::{Map, Value};

    let mut out = Map::new();
    out.insert(
        "default".to_string(),
        Value::String(ChartTheme::default_key().to_string()),
    );
    let arr: Vec<Value> = ChartTheme::keys_and_aliases()
        .iter()
        .map(|(k, aliases)| {
            let mut item = Map::new();
            item.insert("key".to_string(), Value::String((*k).to_string()));
            item.insert(
                "aliases".to_string(),
                Value::Array(
                    aliases
                        .iter()
                        .map(|a| Value::String((*a).to_string()))
                        .collect(),
                ),
            );
            Value::Object(item)
        })
        .collect();
    out.insert("themes".to_string(), Value::Array(arr));
    Value::Object(out)
}

pub fn map_regions() -> serde_json::Value {
    use serde_json::{Map, Value};

    let mut out = Map::new();
    out.insert("default".to_string(), Value::String("world".to_string()));
    let arr: Vec<Value> = crate::plot::map::regions::all_region_sets()
        .map(|entry| {
            let mut item = Map::new();
            item.insert("key".to_string(), Value::String(entry.key.to_string()));
            item.insert(
                "display_name".to_string(),
                Value::String(entry.display_name.to_string()),
            );
            item.insert(
                "aliases".to_string(),
                Value::Array(
                    entry
                        .aliases
                        .iter()
                        .map(|a| Value::String((*a).to_string()))
                        .collect(),
                ),
            );
            item.insert(
                "count".to_string(),
                Value::Number(((entry.all)().len() as u64).into()),
            );
            item.insert(
                "groups".to_string(),
                Value::Array(
                    (entry.groups)()
                        .iter()
                        .map(|(name, _)| Value::String((*name).to_string()))
                        .collect(),
                ),
            );
            Value::Object(item)
        })
        .collect();
    out.insert("regions".to_string(), Value::Array(arr));
    Value::Object(out)
}

pub fn region_labels(map: Option<&str>, group: Option<&str>) -> serde_json::Value {
    use serde_json::Value;

    let Some(region) = crate::plot::map::regions::resolve(map.unwrap_or(""))
        .or_else(crate::plot::map::regions::default_region_set)
    else {
        return Value::Array(Vec::new());
    };
    let shapes = match group {
        Some(g) if !g.trim().is_empty() => crate::plot::map::regions::shapes_in_group(region, g),
        _ => (region.all)().iter().collect(),
    };
    Value::Array(shapes.iter().map(|s| Value::String(s.id.clone())).collect())
}

#[cfg(test)]
mod region_labels_tests {
    use super::region_labels;

    #[test]
    fn returns_every_country_when_no_group_is_given() {
        let out = region_labels(None, None);
        let arr = out.as_array().expect("must be a json array");
        assert!(arr.len() > 200, "world has 200+ countries, got {}", arr.len());
    }

    #[test]
    fn restricts_to_a_named_group_for_a_sub_national_map() {
        let out = region_labels(Some("usa_states"), Some("West"));
        let arr = out.as_array().expect("must be a json array");
        assert_eq!(arr.len(), 13);
        assert!(arr.iter().any(|v| v.as_str() == Some("CA")));
        assert!(!arr.iter().any(|v| v.as_str() == Some("NY")));
    }

    #[test]
    fn falls_back_to_world_for_an_unknown_map_key() {
        let out = region_labels(Some("atlantis"), None);
        let arr = out.as_array().expect("must be a json array");
        assert!(arr.len() > 200);
    }
}

pub fn scenes3d() -> serde_json::Value {
    use crate::plot::scene3d::{iter_entries, Scene3DVariant};
    use serde_json::{Map, Value};

    let mut out = Map::new();
    out.insert(
        "default".to_string(),
        Value::String(Scene3DVariant::default_key().to_string()),
    );
    let arr: Vec<Value> = Scene3DVariant::keys_and_aliases()
        .iter()
        .map(|(k, aliases)| {
            let mut item = Map::new();
            item.insert("key".to_string(), Value::String((*k).to_string()));
            item.insert(
                "aliases".to_string(),
                Value::Array(
                    aliases
                        .iter()
                        .map(|a| Value::String((*a).to_string()))
                        .collect(),
                ),
            );
            if let Some(entry) = iter_entries().find(|e| e.name == *k) {
                item.insert("en".to_string(), Value::String(entry.en.to_string()));
                item.insert("fr".to_string(), Value::String(entry.fr.to_string()));
            }
            Value::Object(item)
        })
        .collect();
    out.insert("scenes".to_string(), Value::Array(arr));
    Value::Object(out)
}

#[sera_doc(
    category = "config",
    file = "config/config.md",
    en = "Resets all global config settings applied via config() back to their defaults.",
    fr = "Réinitialise tous les paramètres de configuration globale définis via config() à leurs valeurs par défaut."
)]
#[sera_bind]
pub fn reset_config() {
    use std::sync::atomic::Ordering::Relaxed;
    if let Ok(mut f) = GLOBAL_FONT.lock() {
        *f = None;
    }
    GLOBAL_FONT_SIZE.store(0, Relaxed);
    GLOBAL_TITLE_SIZE.store(0, Relaxed);
    GLOBAL_BORDER_RADIUS.store(0, Relaxed);
    if let Ok(mut o) = GLOBAL_OPACITY.lock() {
        *o = None;
    }
    GLOBAL_RESPONSIVE.store(false, Relaxed);
    GLOBAL_ANIMATION.store(false, Relaxed);
    GLOBAL_ANIMATION_DURATION.store(300, Relaxed);
    GLOBAL_CROSSHAIR.store(false, Relaxed);
    GLOBAL_ZOOM.store(false, Relaxed);
    if let Ok(mut t) = GLOBAL_TOOLTIP.lock() {
        *t = None;
    }
    if let Ok(mut l) = GLOBAL_LOCALE.lock() {
        *l = None;
    }
    if let Ok(mut s) = GLOBAL_THOUSANDS_SEP.lock() {
        *s = None;
    }
    GLOBAL_MARGIN.store(0, Relaxed);
    GLOBAL_EXPORT_BTN.store(false, Relaxed);
    if let Ok(mut bg) = GLOBAL_BACKGROUND.lock() {
        *bg = None;
    }
    if let Ok(mut pal) = GLOBAL_PALETTE.lock() {
        *pal = None;
    }
    GLOBAL_GRIDLINES.store(false, Relaxed);
    if let Ok(mut tn) = GLOBAL_THEME_NAME.lock() {
        *tn = None;
    }
    if let Ok(mut g) = GLOBAL_TEXT_AUTO.lock() {
        *g = None;
    }
    if let Ok(mut g) = GLOBAL_TEXT_POSITION.lock() {
        *g = None;
    }
    GLOBAL_TEXT_ANGLE.store(i32::MIN, Relaxed);
    GLOBAL_TEXT_FONT_SIZE.store(0, Relaxed);
    if let Ok(mut g) = GLOBAL_TEXT_FONT_COLOR.lock() {
        *g = None;
    }
    GLOBAL_UNIFORM_TEXT_MIN.store(0, Relaxed);
    if let Ok(mut g) = GLOBAL_UNIFORM_TEXT_MODE.lock() {
        *g = None;
    }
    if let Ok(mut g) = GLOBAL_BAR_CORNER_RADIUS.lock() {
        *g = None;
    }
    if let Ok(mut g) = GLOBAL_HOVER_INFO.lock() {
        *g = None;
    }
    if let Ok(mut g) = GLOBAL_PATTERN_SHAPE.lock() {
        *g = None;
    }
    crate::plot::set_global_bg(None);
    crate::plot::set_global_pal(Vec::new());
    crate::plot::set_global_grid(false);
    crate::plot::utils::set_global_despine(false);
    crate::plot::utils::set_global_watermark(None);
    crate::plot::utils::set_global_shadow(None);
    crate::plot::skin::deactivate();
}

#[cfg(test)]
mod reset_config_tests {
    #[test]
    fn reset_config_clears_the_background_palette_and_gridlines_read_by_the_renderers() {
        crate::plot::set_global_bg(Some("#0f172a".to_string()));
        crate::plot::set_global_pal(vec![0x0EA5E9, 0xF97316]);
        crate::plot::set_global_grid(true);
        crate::reset_config();
        assert_eq!(crate::plot::get_global_bg(), None);
        assert!(crate::plot::get_global_pal().is_empty());
        assert!(!crate::plot::get_global_grid());
    }
}

#[sera_doc(
    category = "performance",
    file = "config/performance.md",
    en = "Returns hardware profile information: CPU thread count, parallelism threshold, and L2 cache chunk size.",
    fr = "Retourne les informations du profil matériel: nombre de threads CPU, seuil de parallélisme et taille de chunk du cache L2."
)]
#[sera_bind(serde)]
pub fn hw() -> crate::core::hw_profile::HwProfile {
    *crate::core::hw_profile::hw()
}

#[cfg(feature = "python")]
pub use crate::data::{PyDataset, PyDatasetStats};


#[sera_doc(
    category = "performance",
    file = "config/performance.md",
    en = "Enables or disables the adaptive retry system. When enabled, operations that panic will auto-degrade chunk sizes and retry.",
    fr = "Active ou désactive le système de réessai adaptatif. Quand activé, les opérations qui paniquent réduisent automatiquement les tailles de chunks et réessaient.",
    param(
        name = "on",
        ty = "bool",
        en = "True to enable adaptive retry (default). False to disable.",
        fr = "True pour activer le réessai adaptatif (défaut). False pour désactiver."
    )
)]
#[sera_bind]
pub fn set_adaptive_retry(on: bool) {
    crate::core::adaptive_exec::set_adaptive_retry(on);
}

#[sera_doc(
    category = "performance",
    file = "config/performance.md",
    en = "Resets the degradation level back to 0 (full-speed operation).",
    fr = "Réinitialise le niveau de dégradation à 0 (opération à pleine vitesse)."
)]
#[sera_bind]
pub fn reset_perf_state() {
    crate::core::adaptive_exec::reset_perf_state();
}

#[sera_doc(
    category = "performance",
    file = "config/performance.md",
    en = "Returns the current degradation level (0 = full speed, 4 = maximum degradation).",
    fr = "Retourne le niveau de dégradation actuel (0 = pleine vitesse, 4 = dégradation maximale)."
)]
#[sera_bind]
pub fn adaptive_degrade_level() -> usize {
    crate::core::adaptive_exec::degrade_level()
}

#[sera_doc(
    category = "telemetry",
    file = "about/telemetry.md",
    en = "Enables or disables usage telemetry collection. Disabled by default.",
    fr = "Active ou désactive la collecte de télémétrie d'utilisation. Désactivé par défaut.",
    param(
        name = "enabled",
        ty = "bool",
        en = "True to enable telemetry, False to disable.",
        fr = "True pour activer la télémétrie, False pour désactiver."
    )
)]
#[sera_bind]
pub fn telemetry_consent(enabled: bool) {
    crate::telemetry::set_consent(enabled);
}

#[sera_doc(
    category = "telemetry",
    file = "about/telemetry.md",
    en = "Returns the filesystem path where telemetry data is stored.",
    fr = "Retourne le chemin du système de fichiers où les données de télémétrie sont stockées."
)]
#[sera_bind]
pub fn telemetry_path() -> String {
    crate::telemetry::telemetry_file_path()
}

#[sera_doc(
    category = "telemetry",
    file = "about/telemetry.md",
    en = "Returns a JSON string with aggregated usage metrics summary.",
    fr = "Retourne une chaîne JSON avec un résumé des métriques d'utilisation agrégées."
)]
#[sera_bind]
pub fn get_metrics() -> String {
    serde_json::to_string(&crate::telemetry::get_metrics_summary()).unwrap_or_default()
}

#[sera_doc(
    category = "utility",
    file = "api/reference.md",
    en = "Returns all documented functions with their signatures, parameters, and bilingual descriptions.",
    fr = "Retourne toutes les fonctions documentées avec leurs signatures, paramètres et descriptions bilingues."
)]
#[sera_bind(serde)]
pub fn docs() -> Vec<&'static crate::doc_registry::FnDoc> {
    crate::doc_registry::all_docs()
}

#[sera_doc(
    category = "utility",
    file = "api/reference.md",
    en = "Returns documentation for a single function by name, or null if not found.",
    fr = "Retourne la documentation d'une seule fonction par nom, ou null si introuvable.",
    param(
        name = "name",
        ty = "str",
        en = "Function name.",
        fr = "Nom de la fonction."
    )
)]
#[sera_bind(serde)]
pub fn doc(name: &str) -> Option<&'static crate::doc_registry::FnDoc> {
    crate::doc_registry::doc_for(name)
}

#[sera_doc(
    category = "utility",
    file = "api/reference.md",
    en = "Returns all registered ML and plot model structs with their fields and categories.",
    fr = "Retourne tous les modèles ML et plot enregistrés avec leurs champs et catégories."
)]
#[sera_bind(serde)]
pub fn models() -> Vec<&'static crate::model_registry::ModelInfo> {
    crate::model_registry::all_models()
}

#[sera_doc(
    category = "utility",
    file = "api/reference.md",
    en = "Returns all models for a given category.",
    fr = "Retourne tous les modèles pour une catégorie donnée.",
    param(
        name = "category",
        ty = "str",
        en = "Category name.",
        fr = "Nom de la catégorie."
    )
)]
#[sera_bind(serde)]
pub fn models_for_category(category: &str) -> Vec<&'static crate::model_registry::ModelInfo> {
    crate::model_registry::models_by_category(category)
}

#[sera_doc(
    category = "utility",
    file = "api/reference.md",
    en = "Returns all models for a given domain (ml or plot).",
    fr = "Retourne tous les modèles pour un domaine donné (ml ou plot).",
    param(
        name = "domain",
        ty = "str",
        en = "Domain: 'ml' or 'plot'.",
        fr = "Domaine: 'ml' ou 'plot'."
    )
)]
#[sera_bind(serde)]
pub fn models_for_domain(domain: &str) -> Vec<&'static crate::model_registry::ModelInfo> {
    crate::model_registry::models_by_domain(domain)
}

macro_rules! chart_html_fns {
    ($( $fn_name:ident( $($arg:ident : $ty:ty),* ) => $method:ident( $($call:expr),* ); )+) => {
        $(
            #[sera_bind(serde)]
            pub fn $fn_name(html: String, $($arg: $ty),*) -> String {
                Chart { html, doc_str: "" }.$method($($call),*).html
            }
        )+
    };
}

chart_html_fns! {
    no_hover_html() => no_hover();
    no_x_axis_html() => no_x_axis();
    no_y_axis_html() => no_y_axis();
    no_axes_html() => no_axes();
    no_legend_html() => no_legend();
    no_title_html() => no_title();
    no_background_html() => no_background();
    responsive_html() => responsive();
    show_grid_html() => show_grid();
    flip_html() => flip();
    crosshair_html() => crosshair();
    zoom_html() => zoom();
    export_button_html() => export_button();
    inject_css_html(css: String) => inject_css(&css);
    inject_js_html(js: String) => inject_js(&js);
    group_hover_opacity_html(dim: f64) => group_hover_opacity(dim);
    desaturate_html(indices: Option<Vec<usize>>, factor: f64) => desaturate(indices, factor);
    sparse_grid_html() => sparse_grid();
    grid_y_html() => grid_y();
    grid_x_html() => grid_x();
    color_density_html() => color_density();
    highlight_group_html(labels: Vec<String>, dim: f64) => highlight_group(labels, dim);
    apply_color_bindings_html() => apply_color_bindings();
    grid_at_html(value: f64, color: String, label: Option<String>) => grid_at(value, &color, label.as_deref());
    cut_bars_html(step: Option<f64>, gap: i32, color: Option<String>) => cut_bars(step, gap, color.as_deref());
    draw_tool_html(color: String) => draw_tool(&color);
    no_select_html() => no_select();
    hover_slots_html(slots_json: String) => hover_slots(&slots_json);
}

#[cfg(any(feature = "python", feature = "ffi"))]
struct ThemePreset {
    bg: Option<&'static str>,
    palette: &'static [u32],
    gridlines: bool,
}

#[cfg(any(feature = "python", feature = "ffi"))]
const THEME_DARK: ThemePreset = ThemePreset {
    bg: Some("#0f172a"),
    palette: &[
        0x818CF8, 0xFB7185, 0x34D399, 0xFBBF24, 0xA78BFA, 0x22D3EE, 0xF472B6, 0xA3E635, 0xF87171,
        0x2DD4BF,
    ],
    gridlines: true,
};

#[cfg(any(feature = "python", feature = "ffi"))]
const THEME_LIGHT: ThemePreset = ThemePreset {
    bg: None,
    palette: &[
        0x636EFA, 0xEF553B, 0x00CC96, 0xAB63FA, 0xFFA15A, 0x19D3F3, 0xFF6692, 0xB6E880, 0xFF97FF,
        0xFECB52,
    ],
    gridlines: false,
};

#[cfg(any(feature = "python", feature = "ffi"))]
const THEME_SCIENTIFIC: ThemePreset = ThemePreset {
    bg: Some("#fafafa"),
    palette: &[
        0x1F77B4, 0xFF7F0E, 0x2CA02C, 0xD62728, 0x9467BD, 0x8C564B, 0xE377C2, 0x7F7F7F, 0xBCBD22,
        0x17BECF,
    ],
    gridlines: true,
};

#[cfg(any(feature = "python", feature = "ffi"))]
const THEME_APPLE: ThemePreset = ThemePreset {
    bg: Some("#000000"),
    palette: &[
        0x0A84FF, 0x30D158, 0xFF453A, 0xFFD60A, 0xBF5AF2, 0x64D2FF, 0xFF9F0A, 0xFF375F, 0xAC8E68,
        0x63E6E2,
    ],
    gridlines: false,
};

#[cfg(any(feature = "python", feature = "ffi"))]
const THEME_NOTION: ThemePreset = ThemePreset {
    bg: Some("#191919"),
    palette: &[
        0x529CCA, 0xD08B65, 0x6C9B7D, 0xCB7C7A, 0x9A6DD7, 0x868686, 0xCCAA55, 0x75B5AA, 0xD477A8,
        0x507AA6,
    ],
    gridlines: false,
};

#[cfg(any(feature = "python", feature = "ffi"))]
const THEME_MINIMAL: ThemePreset = ThemePreset {
    bg: None,
    palette: &[
        0x374151, 0x6B7280, 0x9CA3AF, 0xD1D5DB, 0x111827, 0x4B5563, 0x1F2937, 0xE5E7EB, 0x030712,
        0x6B7280,
    ],
    gridlines: false,
};

#[cfg(any(feature = "python", feature = "ffi"))]
const THEME_NEON: ThemePreset = ThemePreset {
    bg: Some("#0a0a0a"),
    palette: &[
        0x00FF87, 0xFF006E, 0x00B4D8, 0xFFBE0B, 0xE500A4, 0x8338EC, 0x3A86FF, 0xFB5607, 0xFF006E,
        0x06D6A0,
    ],
    gridlines: false,
};

#[cfg(any(feature = "python", feature = "ffi"))]
const THEME_LEDGER: ThemePreset = ThemePreset {
    bg: Some("#ffffff"),
    palette: &[
        0x257DE0, 0xF47230, 0x00B894, 0xF2A600, 0xEE7FAC, 0x008A17, 0x6A4CE2, 0xEC4647,
    ],
    gridlines: true,
};

#[cfg(any(feature = "python", feature = "ffi"))]
fn resolve_theme(name: &str) -> Option<&'static ThemePreset> {
    match name {
        "dark" => Some(&THEME_DARK),
        "light" => Some(&THEME_LIGHT),
        "scientific" => Some(&THEME_SCIENTIFIC),
        "apple" => Some(&THEME_APPLE),
        "notion" => Some(&THEME_NOTION),
        "minimal" => Some(&THEME_MINIMAL),
        "neon" => Some(&THEME_NEON),
        "ledger" => Some(&THEME_LEDGER),
        _ => None,
    }
}

#[cfg(feature = "python")]
#[sera_doc(
    category = "theme",
    file = "theme/theme.md",
    en = "Applies a named color theme to all subsequent chart renders.",
    fr = "Applique un thème de couleurs nommé à tous les rendus de graphiques suivants.",
    param(
        name = "name",
        ty = "str",
        en = "Theme name (e.g. 'dark', 'light', 'ocean'). Use sp.themes() to list all.",
        fr = "Nom du thème (ex: 'dark', 'light', 'ocean'). Utilisez sp.themes() pour lister tous les thèmes."
    )
)]
#[sera_register]
#[pyfunction]
#[pyo3(signature = (name))]
pub fn theme(name: &str) -> PyResult<()> {
    let preset = resolve_theme(name).ok_or_else(|| {
        pyo3::exceptions::PyValueError::new_err(format!(
            "Unknown theme '{}'. Available: {}",
            name,
            themes().join(", ")
        ))
    })?;
    if let Ok(mut bg) = GLOBAL_BACKGROUND.lock() {
        *bg = preset.bg.map(|value| value.to_string());
    }
    if let Ok(mut palette) = GLOBAL_PALETTE.lock() {
        *palette = Some(preset.palette.to_vec());
    }
    GLOBAL_GRIDLINES.store(preset.gridlines, std::sync::atomic::Ordering::Relaxed);
    if let Ok(mut theme_name) = GLOBAL_THEME_NAME.lock() {
        *theme_name = Some(name.to_string());
    }
    crate::plot::set_global_bg(preset.bg.map(|value| value.to_string()));
    crate::plot::set_global_pal(preset.palette.to_vec());
    crate::plot::set_global_grid(preset.gridlines);
    crate::plot::skin::activate(name);
    Ok(())
}

#[sera_doc(
    category = "config",
    file = "config/config.md",
    en = "Sets global defaults applied to every chart created after this call. Pass only the keys you want to change; all are optional and keep their previous value when omitted.",
    fr = "Définit des valeurs par défaut globales appliquées à tous les graphiques créés après cet appel. Ne passez que les clés à modifier ; toutes sont optionnelles et conservent leur valeur précédente si omises.",
    param(name = "font", ty = "str", en = "Font family for every text element. Default: system font.", fr = "Police pour chaque élément texte. Défaut : police système."),
    param(name = "font_size", ty = "int", en = "Base font size in px. Default: 12.", fr = "Taille de police de base en px. Défaut : 12."),
    param(name = "title_size", ty = "int", en = "Title font size in px. Default: 16.", fr = "Taille de police du titre en px. Défaut : 16."),
    param(name = "border_radius", ty = "int", en = "Container border radius in px. Default: 0.", fr = "Rayon des coins du conteneur en px. Défaut : 0."),
    param(name = "opacity", ty = "float", en = "Element opacity, 0.0-1.0. Default: 1.0.", fr = "Opacité des éléments, 0.0-1.0. Défaut : 1.0."),
    param(name = "responsive", ty = "bool", en = "Auto-resize chart to its container width. Default: False.", fr = "Redimensionnement automatique selon la largeur du conteneur. Défaut : False."),
    param(name = "animation", ty = "bool", en = "Fade-in animation on chart load. Default: False.", fr = "Animation de fondu au chargement. Défaut : False."),
    param(name = "animation_duration", ty = "int", en = "Animation duration in ms. Default: 300.", fr = "Durée de l'animation en ms. Défaut : 300."),
    param(name = "crosshair", ty = "bool", en = "Crosshair lines follow mouse hover. Default: False.", fr = "Lignes de visée suivant la souris. Défaut : False."),
    param(name = "zoom", ty = "bool", en = "Mouse wheel zoom + pan, double-click resets. Default: False.", fr = "Zoom à la molette + pan, double-clic réinitialise. Défaut : False."),
    param(
        name = "tooltip",
        ty = "str",
        en = "Tooltip mode: 'compact' for smaller tooltips, 'none' to hide them. Default: unset.",
        fr = "Mode d'infobulle : 'compact' pour des infobulles plus petites, 'none' pour les \
              masquer. Défaut : non défini."
    ),
    param(
        name = "locale",
        ty = "str",
        en = "Locale of the numbers on ticks, value labels and tooltips, such as 'fr-FR'. \
              Default: unset.",
        fr = "Locale des nombres des graduations, étiquettes et infobulles, par exemple \
              'fr-FR'. Défaut : non défini."
    ),
    param(
        name = "thousands_sep",
        ty = "str",
        en = "Thousands separator for numbers of 10 000 and more. Default: unset.",
        fr = "Séparateur de milliers pour les nombres à partir de 10 000. Défaut : non défini."
    ),
    param(name = "margin", ty = "int", en = "Container padding in px. Default: 0.", fr = "Marge interne du conteneur en px. Défaut : 0."),
    param(name = "export_button", ty = "bool", en = "Show a download button on every chart. Default: False.", fr = "Affiche un bouton de téléchargement sur chaque chart. Défaut : False."),
    param(name = "palette", ty = "list[int]", en = "Color palette as hex ints, e.g. [0x6366F1, 0xFB7185]. Default: unset.", fr = "Palette de couleurs en hex, ex. [0x6366F1, 0xFB7185]. Défaut : non défini."),
    param(name = "background", ty = "str", en = "Background color, any CSS color. Default: unset.", fr = "Couleur de fond, toute couleur CSS. Défaut : non défini."),
    param(name = "gridlines", ty = "bool", en = "Show grid lines in chart. Default: False.", fr = "Affiche la grille dans le chart. Défaut : False."),
    param(name = "text_auto", ty = "bool | str", en = "Display values on bars/markers. True for raw values, or a d3 format string like '.2s'. Default: False.", fr = "Affiche les valeurs sur barres/marqueurs. True pour brut, ou un format d3 comme '.2s'. Défaut : False."),
    param(name = "text_position", ty = "str", en = "'auto' / 'inside' / 'outside'. Default: 'auto'.", fr = "'auto' / 'inside' / 'outside'. Défaut : 'auto'."),
    param(name = "text_angle", ty = "int", en = "Value label rotation in degrees. Default: 0.", fr = "Rotation des étiquettes de valeur en degrés. Défaut : 0."),
    param(name = "text_font_size", ty = "int", en = "Max font size for value labels in px. Default: 12.", fr = "Taille de police max des étiquettes de valeur en px. Défaut : 12."),
    param(name = "text_font_color", ty = "str", en = "Value label color. Default: unset.", fr = "Couleur des étiquettes de valeur. Défaut : non défini."),
    param(name = "uniform_text_min_size", ty = "int", en = "Minimum px before a label is hidden. Default: 0.", fr = "Taille px minimale avant masquage de l'étiquette. Défaut : 0."),
    param(name = "uniform_text_mode", ty = "str", en = "'hide' small labels or 'show' overflow. Default: 'hide'.", fr = "'hide' masque les petites étiquettes ou 'show' autorise le débordement. Défaut : 'hide'."),
    param(name = "bar_corner_radius", ty = "int | str", en = "Bar corner radius in px, or a percent string like '20%' of bar width. Default: 0.", fr = "Rayon des coins de barre en px, ou un pourcentage comme '20%' de la largeur. Défaut : 0."),
    param(name = "despine", ty = "bool", en = "Remove the top/right axis spines on every chart. Default: False.", fr = "Retire les axes haut/droite sur chaque chart. Défaut : False."),
    param(name = "watermark_text", ty = "str", en = "Diagonal watermark text drawn across every chart. Default: unset (no watermark).", fr = "Texte de watermark diagonal dessiné sur chaque chart. Défaut : non défini (pas de watermark)."),
    param(name = "watermark_opacity", ty = "float", en = "Watermark text opacity, 0.0-1.0. Default: 0.08.", fr = "Opacité du texte de watermark, 0.0-1.0. Défaut : 0.08."),
    param(name = "shadow_blur", ty = "int", en = "Drop-shadow blur radius in px applied to chart elements. Default: 24.", fr = "Rayon de flou de l'ombre en px appliqué aux éléments du chart. Défaut : 24."),
    param(name = "shadow_color", ty = "str", en = "Drop-shadow color, any CSS color. Default: unset (no shadow).", fr = "Couleur de l'ombre, toute couleur CSS. Défaut : non défini (pas d'ombre).")
)]
#[cfg(feature = "python")]
#[sera_register]
#[pyfunction]
#[pyo3(signature = (*, font=None, font_size=None, title_size=None, border_radius=None, opacity=None, responsive=None, animation=None, animation_duration=None, crosshair=None, zoom=None, tooltip=None, locale=None, thousands_sep=None, margin=None, export_button=None, palette=None, background=None, gridlines=None, text_auto=None, text_position=None, text_angle=None, text_font_size=None, text_font_color=None, uniform_text_min_size=None, uniform_text_mode=None, bar_corner_radius=None, despine=None, watermark_text=None, watermark_opacity=None, shadow_blur=None, shadow_color=None))]
pub fn config(
    font: Option<&str>,
    font_size: Option<i32>,
    title_size: Option<i32>,
    border_radius: Option<i32>,
    opacity: Option<f64>,
    responsive: Option<bool>,
    animation: Option<bool>,
    animation_duration: Option<i32>,
    crosshair: Option<bool>,
    zoom: Option<bool>,
    tooltip: Option<&str>,
    locale: Option<&str>,
    thousands_sep: Option<&str>,
    margin: Option<i32>,
    export_button: Option<bool>,
    palette: Option<Vec<u32>>,
    background: Option<&str>,
    gridlines: Option<bool>,
    text_auto: Option<&Bound<'_, PyAny>>,
    text_position: Option<&str>,
    text_angle: Option<i32>,
    text_font_size: Option<i32>,
    text_font_color: Option<&str>,
    uniform_text_min_size: Option<i32>,
    uniform_text_mode: Option<&str>,
    bar_corner_radius: Option<&Bound<'_, PyAny>>,
    despine: Option<bool>,
    watermark_text: Option<&str>,
    watermark_opacity: Option<f64>,
    shadow_blur: Option<i32>,
    shadow_color: Option<&str>,
) {
    use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};
    use std::sync::Mutex;

    fn set_atomic_i32(field: &AtomicI32, value: Option<i32>) {
        if let Some(v) = value {
            field.store(v, Relaxed);
        }
    }
    fn set_atomic_bool(field: &AtomicBool, value: Option<bool>) {
        if let Some(v) = value {
            field.store(v, Relaxed);
        }
    }
    fn set_string_field(field: &Mutex<Option<String>>, value: Option<&str>) {
        if let Some(v) = value {
            if let Ok(mut guard) = field.lock() {
                *guard = Some(v.to_string());
            }
        }
    }

    set_atomic_i32(&GLOBAL_FONT_SIZE, font_size);
    set_atomic_i32(&GLOBAL_TITLE_SIZE, title_size);
    set_atomic_i32(&GLOBAL_BORDER_RADIUS, border_radius);
    set_atomic_bool(&GLOBAL_RESPONSIVE, responsive);
    set_atomic_bool(&GLOBAL_ANIMATION, animation);
    set_atomic_i32(&GLOBAL_ANIMATION_DURATION, animation_duration);
    set_atomic_bool(&GLOBAL_CROSSHAIR, crosshair);
    set_atomic_bool(&GLOBAL_ZOOM, zoom);
    set_atomic_i32(&GLOBAL_MARGIN, margin);
    set_atomic_bool(&GLOBAL_EXPORT_BTN, export_button);
    set_atomic_i32(&GLOBAL_TEXT_ANGLE, text_angle);
    set_atomic_i32(&GLOBAL_TEXT_FONT_SIZE, text_font_size);
    set_atomic_i32(&GLOBAL_UNIFORM_TEXT_MIN, uniform_text_min_size);

    set_string_field(&GLOBAL_FONT, font);
    set_string_field(&GLOBAL_TOOLTIP, tooltip);
    set_string_field(&GLOBAL_LOCALE, locale);
    set_string_field(&GLOBAL_THOUSANDS_SEP, thousands_sep);
    set_string_field(&GLOBAL_TEXT_POSITION, text_position);
    set_string_field(&GLOBAL_TEXT_FONT_COLOR, text_font_color);
    set_string_field(&GLOBAL_UNIFORM_TEXT_MODE, uniform_text_mode);

    if let Some(value) = despine {
        crate::plot::utils::set_global_despine(value);
    }
    if let Some(value) = watermark_text {
        crate::plot::utils::set_global_watermark(Some((
            value.to_string(),
            watermark_opacity.unwrap_or(0.08),
        )));
    }
    if shadow_blur.is_some() || shadow_color.is_some() {
        crate::plot::utils::set_global_shadow(Some((
            shadow_blur.unwrap_or(24),
            shadow_color.map(|s| s.to_string()),
        )));
    }
    if let Some(value) = opacity {
        if let Ok(mut field) = GLOBAL_OPACITY.lock() {
            *field = if value < 1.0 { Some(value) } else { None };
        }
    }
    if let Some(value) = background {
        set_string_field(&GLOBAL_BACKGROUND, Some(value));
        crate::plot::set_global_bg(Some(value.to_string()));
    }
    if let Some(value) = palette {
        if let Ok(mut field) = GLOBAL_PALETTE.lock() {
            *field = Some(value.clone());
        }
        crate::plot::set_global_pal(value);
    }
    if let Some(value) = gridlines {
        GLOBAL_GRIDLINES.store(value, Relaxed);
        crate::plot::set_global_grid(value);
    }
    if let Some(value) = text_auto {
        let text = match value.extract::<bool>() {
            Ok(true) => Some(String::new()),
            Ok(false) => None,
            Err(_) => value.extract::<String>().ok(),
        };
        match text {
            Some(text) => {
                if let Ok(mut field) = GLOBAL_TEXT_AUTO.lock() {
                    *field = Some(text);
                }
            }
            None => reset_text_auto(),
        }
    }
    if let Some(value) = bar_corner_radius {
        let radius = if let Ok(integer) = value.extract::<i32>() {
            integer.to_string()
        } else if let Ok(number) = value.extract::<f64>() {
            number.to_string()
        } else if let Ok(text) = value.extract::<String>() {
            text
        } else {
            return;
        };
        if let Ok(mut field) = GLOBAL_BAR_CORNER_RADIUS.lock() {
            *field = Some(radius);
        }
    }
}

#[cfg(feature = "python")]
fn reset_text_auto() {
    if let Ok(mut field) = GLOBAL_TEXT_AUTO.lock() {
        *field = None;
    }
}

pub use bindings::live_stream::LiveStream;

#[cfg(feature = "python")]
#[pymodule]
fn seraplot(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    if let Ok(sys) = py.import_bound("sys") {
        if let Ok(vi) = sys.getattr("version_info") {
            if let (Ok(maj), Ok(min), Ok(mic)) = (
                vi.getattr("major").and_then(|v| v.extract::<u32>()),
                vi.getattr("minor").and_then(|v| v.extract::<u32>()),
                vi.getattr("micro").and_then(|v| v.extract::<u32>()),
            ) {
                crate::telemetry::set_python_version(&format!("{}.{}.{}", maj, min, mic));
            }
        }
    }
    _py::__init(py, m)
}
