use std::sync::atomic::{AtomicU64, Ordering};
static CHART_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct HoverSlot {
    pub title: String,
    pub avatar: Option<String>,
    pub subtitle: Option<String>,
    pub kv: Vec<(String, String)>,
    pub image: Option<String>,
    pub video: Option<String>,
    pub html: Option<String>,
}

impl Default for HoverSlot {
    fn default() -> Self {
        HoverSlot {
            title: String::new(),
            avatar: None,
            subtitle: None,
            kv: Vec::new(),
            image: None,
            video: None,
            html: None,
        }
    }
}

impl HoverSlot {
    pub fn new(title: impl Into<String>) -> Self {
        HoverSlot {
            title: title.into(),
            ..Default::default()
        }
    }
    pub fn kv(mut self, k: impl Into<String>, v: impl Into<String>) -> Self {
        self.kv.push((k.into(), v.into()));
        self
    }
    pub fn avatar(mut self, url: impl Into<String>) -> Self {
        self.avatar = Some(url.into());
        self
    }
    pub fn subtitle(mut self, text: impl Into<String>) -> Self {
        self.subtitle = Some(text.into());
        self
    }
    pub fn image(mut self, url: impl Into<String>) -> Self {
        self.image = Some(url.into());
        self
    }
    pub fn video(mut self, url: impl Into<String>) -> Self {
        self.video = Some(url.into());
        self
    }
    pub fn html(mut self, h: impl Into<String>) -> Self {
        self.html = Some(h.into());
        self
    }
}

#[cfg_attr(feature = "audit", crate::sera_audit(phase = Serialize))]
pub fn slots_to_json(slots: &[HoverSlot]) -> String {
    let mut buf = Vec::with_capacity(slots.len() * 128 + 4);
    buf.push(b'[');
    for (i, s) in slots.iter().enumerate() {
        if i > 0 {
            buf.push(b',');
        }
        buf.push(b'{');
        buf.extend_from_slice(b"\"title\":");
        json_str(&mut buf, &s.title);
        if let Some(ref av) = s.avatar {
            buf.extend_from_slice(b",\"avatar\":");
            json_str(&mut buf, av);
        }
        if let Some(ref sub) = s.subtitle {
            buf.extend_from_slice(b",\"subtitle\":");
            json_str(&mut buf, sub);
        }
        buf.extend_from_slice(b",\"kv\":[");
        for (ki, (k, v)) in s.kv.iter().enumerate() {
            if ki > 0 {
                buf.push(b',');
            }
            buf.push(b'[');
            json_str(&mut buf, k);
            buf.push(b',');
            json_str(&mut buf, v);
            buf.push(b']');
        }
        buf.push(b']');
        if let Some(ref img) = s.image {
            buf.extend_from_slice(b",\"image\":");
            json_str(&mut buf, img);
        }
        if let Some(ref vid) = s.video {
            buf.extend_from_slice(b",\"video\":");
            json_str(&mut buf, vid);
        }
        if let Some(ref h) = s.html {
            buf.extend_from_slice(b",\"html\":");
            json_str(&mut buf, h);
        }
        buf.push(b'}');
    }
    buf.push(b']');
    unsafe { String::from_utf8_unchecked(buf) }
}

fn json_str(buf: &mut Vec<u8>, s: &str) {
    buf.push(b'"');
    for byte in s.bytes() {
        match byte {
            b'"' => buf.extend_from_slice(b"\\\""),
            b'\\' => buf.extend_from_slice(b"\\\\"),
            b'\n' => buf.extend_from_slice(b"\\n"),
            b'\r' => buf.extend_from_slice(b"\\r"),
            b'\t' => buf.extend_from_slice(b"\\t"),
            0x00..=0x1f => {
                let h = b"0123456789abcdef";
                buf.extend_from_slice(b"\\u00");
                buf.push(h[(byte >> 4) as usize]);
                buf.push(h[(byte & 0xf) as usize]);
            }
            _ => buf.push(byte),
        }
    }
    buf.push(b'"');
}

pub fn parse_hover_json(json: &str) -> Vec<HoverSlot> {
    if json.is_empty() {
        return Vec::new();
    }
    let Ok(arr) = serde_json::from_str::<serde_json::Value>(json) else {
        return Vec::new();
    };
    let serde_json::Value::Array(arr) = arr else {
        return Vec::new();
    };
    arr.into_iter()
        .map(|obj| {
            let mut slot = HoverSlot::default();
            if let serde_json::Value::Object(map) = obj {
                if let Some(serde_json::Value::String(t)) = map.get("title") {
                    slot.title = t.clone();
                }
                if let Some(serde_json::Value::Array(kv)) = map.get("kv") {
                    slot.kv = kv
                        .iter()
                        .filter_map(|pair| {
                            let serde_json::Value::Array(p) = pair else {
                                return None;
                            };
                            let k = p.first().and_then(|v| v.as_str()).unwrap_or("").to_string();
                            let v = p.get(1).and_then(|v| v.as_str()).unwrap_or("").to_string();
                            Some((k, v))
                        })
                        .collect();
                }
                if let Some(serde_json::Value::String(s)) = map.get("image") {
                    slot.image = Some(s.clone());
                }
                if let Some(serde_json::Value::String(s)) = map.get("video") {
                    slot.video = Some(s.clone());
                }
                if let Some(serde_json::Value::String(s)) = map.get("html") {
                    slot.html = Some(s.clone());
                }
            }
            slot
        })
        .collect()
}

pub const HOVER_CSS: &str = concat!(
    "#sp-tip{position:absolute;z-index:999999;pointer-events:none;opacity:0;",
    "transition:opacity .15s,transform .15s;transform:translateY(6px) scale(.97);",
    "background:#0b0e18;color:#f1f5f9;",
    "font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;",
    "font-size:13px;border-radius:10px;min-width:160px;max-width:340px;",
    "box-shadow:0 4px 20px rgba(0,0,0,.45),0 0 0 1px rgba(255,255,255,.08);",
    "overflow:hidden}",
    "#sp-tip.sp-vis{opacity:1;transform:translateY(0) scale(1);pointer-events:auto}",
    ".sp-nav{display:flex;align-items:center;justify-content:space-between;",
    "padding:5px 10px;border-top:1px solid rgba(255,255,255,.08)}",
    ".sp-nav-btn{cursor:pointer;padding:0 10px;border-radius:5px;height:22px;",
    "line-height:22px;font-size:18px;",
    "background:rgba(255,255,255,.10);color:#e2e8f0;user-select:none;flex-shrink:0}",
    ".sp-nav-btn:hover{background:rgba(255,255,255,.22)}",
    ".sp-nav-dis{opacity:.25;pointer-events:none}",
    ".sp-nav-ctr{flex:1;text-align:center;font-size:11px;color:#94a3b8}",
    ".sp-head{padding:10px 14px 6px;font-weight:700;font-size:14px;color:#e2e8f0;",
    "border-bottom:1px solid rgba(255,255,255,.08)}",
    ".sp-head-av{display:flex;align-items:center;gap:8px}",
    "#sp-tip .sp-avatar{width:26px;height:26px;border-radius:50%;object-fit:cover;flex-shrink:0}",
    ".sp-subtitle{padding:0 14px 8px;font-size:11.5px;font-style:italic;color:#cbd5e1;line-height:1.4}",
    ".sp-body{padding:8px 14px 12px}",
    ".sp-row{display:flex;justify-content:space-between;align-items:baseline;",
    "gap:14px;padding:3px 0;border-bottom:1px solid rgba(255,255,255,.04)}",
    ".sp-row:last-child{border-bottom:none}",
    ".sp-key{color:#94a3b8;font-size:12px;white-space:nowrap}",
    ".sp-val{font-weight:600;font-size:12px;color:#f8fafc;text-align:right;word-break:break-all}",
    "#sp-tip img{display:block;width:100%;max-height:210px;object-fit:contain;",
    "border-top:1px solid rgba(255,255,255,.07)}",
    "#sp-tip video{display:block;width:100%;border-top:1px solid rgba(255,255,255,.07)}",
    ".sp-html{padding:8px 14px;font-size:12px;border-top:1px solid rgba(255,255,255,.07)}",
    "[data-idx]{cursor:pointer;transition:opacity .25s,filter .2s,transform .25s}",
    "[data-idx]:hover{filter:brightness(1.12) saturate(1.08)}",
    ".sp-cpanel{position:absolute;bottom:10px;left:50%;transform:translateX(-50%);",
    "background:#0b0e18;color:#f1f5f9;",
    "border-radius:10px;padding:8px 16px;font-size:12px;",
    "font-family:-apple-system,Arial,sans-serif;",
    "box-shadow:0 8px 24px rgba(0,0,0,.4);z-index:20;white-space:nowrap;display:none}",
    ".sp-cls-x{cursor:pointer;color:#94a3b8;margin-left:6px;font-size:13px}",
    ".sp-cls-x:hover{color:#f87171}",
);
pub const HOVER_JS: &str = "";

pub const DEFAULT_BG: &str = "transparent";

#[inline]
fn resolve_named_color(c: &str) -> &str {
    match c {
        "none" | "transparent" => "transparent",
        "red" => "#e63946",
        "blue" => "#1d7ce7",
        "green" => "#2a9d8f",
        "yellow" => "#ffd166",
        "orange" => "#f4a261",
        "purple" => "#9d4edd",
        "pink" => "#e91e8c",
        "grey" | "gray" => "#6c757d",
        "white" => "#ffffff",
        "black" => "#1a1a2e",
        other => other,
    }
}

#[inline]
pub fn apply_bg(html: String, bg: Option<&str>) -> String {
    let raw = match bg {
        None | Some("") => return html,
        Some(c) => c,
    };
    let color = resolve_named_color(raw).to_string();
    let ink = if is_dark_color(&color) { DARK_INK_CSS } else { "" };
    apply_deep(&html, &|region| {
        let h = if let Some(pos) = region.find(".sp-bg{fill:") {
            let end = region[pos..]
                .find('}')
                .map(|i| pos + i + 1)
                .unwrap_or(region.len());
            let mut s = region.to_string();
            s.replace_range(pos..end, &format!(".sp-bg{{fill:{color}}}"));
            s
        } else {
            region.to_string()
        };
        h.replacen(
            "</head>",
            &format!("<style>html,body,.chart-container{{background:{color}!important}}{ink}</style></head>"),
            1,
        )
    })
}

pub const CLEAR_CARD_CSS: &str = ".sp-bg{fill:transparent!important}";

pub const DARK_INK_CSS: &str = "[data-ink=\"0\"]{fill:#f1f5f9}[data-ink=\"1\"],.sp-ttl{fill:#e2e8f0}[data-ink=\"2\"],.sp-xl,.sp-yl{fill:#cbd5e1}.sp-xt,.sp-yt{fill:#94a3b8}.sp-ax-x,.sp-ax-y{stroke:#475569}.sp-land{fill:#151b23;stroke:#2a2a4a}.sp-ocean{fill:#0d1117;stroke:#334155}";

fn css_rgb(color: &str) -> Option<(f64, f64, f64)> {
    let c = color.trim();
    if let Some(inner) = c.strip_prefix("rgba(").or_else(|| c.strip_prefix("rgb(")) {
        let parts: Vec<f64> = inner
            .trim_end_matches(')')
            .split(',')
            .filter_map(|p| p.trim().parse::<f64>().ok())
            .collect();
        return (parts.len() >= 3).then(|| (parts[0], parts[1], parts[2]));
    }
    crate::plot::chart_input::parse_color_hex(&serde_json::Value::String(c.to_string()))
        .map(|h| (((h >> 16) & 0xFF) as f64, ((h >> 8) & 0xFF) as f64, (h & 0xFF) as f64))
}

pub fn is_dark_color(color: &str) -> bool {
    let lin = |c: f64| {
        let c = c / 255.0;
        if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    css_rgb(color).is_some_and(|(r, g, b)| 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b) < 0.18)
}

#[inline]
pub fn apply_opts(html: String, bg: Option<&str>, show_x: bool, show_y: bool) -> String {
    let mut h = apply_bg(html, bg);
    if !show_x {
        h = inject_before_head(&h, "<style>.sp-ax-x,.sp-xt,.sp-xl{display:none}</style></head>");
    }
    if !show_y {
        h = inject_before_head(&h, "<style>.sp-ax-y,.sp-yt,.sp-yl{display:none}</style></head>");
    }
    h
}

#[inline]
pub(crate) fn html_unescape_attr(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let tail = &rest[amp..];
        let (replacement, consumed) = if tail.starts_with("&amp;") {
            ("&", 5)
        } else if tail.starts_with("&lt;") {
            ("<", 4)
        } else if tail.starts_with("&gt;") {
            (">", 4)
        } else if tail.starts_with("&quot;") {
            ("\"", 6)
        } else if tail.starts_with("&#39;") {
            ("'", 5)
        } else {
            ("&", 1)
        };
        out.push_str(replacement);
        rest = &tail[consumed..];
    }
    out.push_str(rest);
    out
}

pub(crate) fn html_escape_attr(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

pub fn inject_before_head(html: &str, head_replacement: &str) -> String {
    apply_deep(html, &|region| region.replacen("</head>", head_replacement, 1))
}

pub fn inject_before_body(html: &str, body_replacement: &str) -> String {
    apply_deep(html, &|region| region.replacen("</body>", body_replacement, 1))
}

pub fn inject_before_svg_close(html: &str, svg_replacement: &str) -> String {
    apply_deep(html, &|region| region.replacen("</svg>", svg_replacement, 1))
}

pub fn insert_after_svg_open(html: &str, insert: &str) -> String {
    apply_deep(html, &|region| match region.find("<svg") {
        Some(pos) => match region[pos..].find('>') {
            Some(end) => {
                let after_open = pos + end + 1;
                let mut h = region.to_string();
                h.insert_str(after_open, insert);
                h
            }
            None => region.to_string(),
        },
        None => region.to_string(),
    })
}

pub fn apply_deep(html: &str, transform: &dyn Fn(&str) -> String) -> String {
    let updated = transform(html);
    if !updated.contains("srcdoc=\"") {
        return updated;
    }
    rewrite_nested_srcdocs(&updated, transform)
}

fn rewrite_nested_srcdocs(html: &str, transform: &dyn Fn(&str) -> String) -> String {
    let needle = "srcdoc=\"";
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    loop {
        let Some(start) = rest.find(needle) else {
            out.push_str(rest);
            break;
        };
        let attr_val_start = start + needle.len();
        out.push_str(&rest[..attr_val_start]);
        let Some(end_rel) = rest[attr_val_start..].find('"') else {
            out.push_str(&rest[attr_val_start..]);
            break;
        };
        let end = attr_val_start + end_rel;
        let decoded = html_unescape_attr(&rest[attr_val_start..end]);
        let transformed = apply_deep(&decoded, transform);
        out.push_str(&html_escape_attr(&transformed));
        out.push('"');
        rest = &rest[end + 1..];
    }
    out
}

pub fn apply_rotation(html: String, deg: i32) -> String {
    if deg == 0 {
        return html;
    }
    let (sw, sh) = extract_svg_dims(&html);
    let (cw, ch) = if deg == 90 || deg == 270 {
        (sh, sw)
    } else {
        (sw, sh)
    };
    let counter = -deg;
    let css = format!(
        "<style>.sp-rot-wrap{{display:inline-block;position:relative;width:{cw}px;height:{ch}px;overflow:visible}}.sp-rot-inner{{position:absolute;top:50%;left:50%;width:{sw}px;height:{sh}px;transform:translate(-50%,-50%) rotate({deg}deg);transform-origin:center center}}.sp-rot-inner > svg{{display:block}}.sp-rot-inner svg text{{transform-box:fill-box;transform-origin:center;transform:rotate({counter}deg)}}</style>"
    );
    let h = html.replacen("</head>", &format!("{}</head>", css), 1);
    let h = h.replacen(
        "border-radius:12px;overflow:hidden;box-shadow:0 2px 8px rgba(0,0,0,.07),0 0 0 1px rgba(0,0,0,.04)\">",
        "border-radius:12px;overflow:visible;box-shadow:0 2px 8px rgba(0,0,0,.07),0 0 0 1px rgba(0,0,0,.04)\"><div class=\"sp-rot-wrap\"><div class=\"sp-rot-inner\">",
        1,
    );
    h.replacen(
        "<div class=\"sp-sel-ov\"",
        "</div></div><div class=\"sp-sel-ov\"",
        1,
    )
}

pub(crate) fn extract_svg_dims(html: &str) -> (i32, i32) {
    let s = html.as_bytes();
    let needle = b"<svg";
    let mut i = 0usize;
    while i + needle.len() <= s.len() {
        if &s[i..i + needle.len()] == needle {
            let end = (i..s.len()).find(|&k| s[k] == b'>').unwrap_or(s.len());
            let chunk = &html[i..end];
            let w = parse_attr_int(chunk, "width=\"");
            let h = parse_attr_int(chunk, "height=\"");
            if w > 0 && h > 0 {
                return (w, h);
            }
        }
        i += 1;
    }
    (900, 480)
}

fn parse_attr_int(s: &str, key: &str) -> i32 {
    if let Some(p) = s.find(key) {
        let rest = &s[p + key.len()..];
        if let Some(q) = rest.find('"') {
            return rest[..q].parse::<i32>().unwrap_or(0);
        }
    }
    0
}

pub(crate) const JS_P1: &str = "<script>(function(){\nvar wrap=document.getElementById('";

pub(crate) const JS_P2: &str =
    "');if(!wrap)return;wrap.id='spp-'+Math.random().toString(36).slice(2);\nvar svg=wrap.querySelector('svg:last-of-type')||wrap.querySelector('svg');if(!svg)return;var data=";

pub(crate) const JS_P3: &str = r#";

var dpts=Array.prototype.slice.call(svg.querySelectorAll('[data-idx]'));svg.__spData=data;
dpts.forEach(function(el,i){el.setAttribute('tabindex',i===0?'0':'-1');if(!el.hasAttribute('role'))el.setAttribute('role','img');var lb=el.getAttribute('data-lbl'),v=el.getAttribute('data-v'),dx=el.getAttribute('data-x'),dy=el.getAttribute('data-y');var lbl;if(lb!=null||v!=null)lbl=(lb||'')+(v!=null?' '+v:'');else if(dx!=null||dy!=null)lbl='x '+(dx||'')+', y '+(dy||'');else lbl='Data point '+(i+1);el.setAttribute('aria-label',lbl.trim());});
if(dpts.length)svg.addEventListener('keydown',function(ev){var cur=document.activeElement;var i=dpts.indexOf(cur);if(i<0)return;var ni=null;if(ev.key==='ArrowRight'||ev.key==='ArrowDown')ni=(i+1)%dpts.length;else if(ev.key==='ArrowLeft'||ev.key==='ArrowUp')ni=(i-1+dpts.length)%dpts.length;else if(ev.key==='Home')ni=0;else if(ev.key==='End')ni=dpts.length-1;if(ni===null)return;ev.preventDefault();dpts[i].setAttribute('tabindex','-1');dpts[ni].setAttribute('tabindex','0');dpts[ni].focus();});

var tip=document.getElementById('sp-tip');
if(!tip){tip=document.createElement('div');tip.id='sp-tip';document.body.appendChild(tip);}
tip.setAttribute('role','status');tip.setAttribute('aria-live','polite');tip.setAttribute('aria-atomic','true');
var tipIdxs=[],tipPos=0,lastE=null;
function esc(s){return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;');}
function cardHTML(d){
 var h='';
 if(d.title)h+='<div class="sp-head'+(d.avatar?' sp-head-av':'')+'">'+(d.avatar?'<img class="sp-avatar" src="'+esc(d.avatar)+'" alt="" loading="lazy">':'')+'<span>'+esc(d.title)+'</span></div>';
 if(d.subtitle)h+='<div class="sp-subtitle">'+esc(d.subtitle)+'</div>';
 var rows='';(d.kv||[]).forEach(function(p){
  rows+='<div class="sp-row"><span class="sp-key">'+esc(p[0])+'</span><span class="sp-val">'+esc(p[1])+'</span></div>';});
 if(rows)h+='<div class="sp-body">'+rows+'</div>';
 var _si=d.image||(d.imgIdx!=null&&typeof _hsImgs!=='undefined'?_hsImgs[d.imgIdx]:null);
 if(_si)h+='<img src="'+esc(_si)+'" alt="" loading="lazy">';
 if(d.video)h+='<video src="'+esc(d.video)+'" controls muted playsinline></video>';
 if(d.html)h+='<div class="sp-html">'+d.html+'</div>';
 return h;}
function placeTip(e){
 var sx=window.scrollX||0,sy=window.scrollY||0;
 var x=e.pageX+16,y=e.pageY-14;
 var tw=tip.offsetWidth||220,th=tip.offsetHeight||60;
 if(x+tw>sx+window.innerWidth-6)x=e.pageX-tw-16;
 if(x<sx+4)x=sx+4;
 if(y<sy+6)y=e.pageY+20;
 if(y+th>sy+window.innerHeight-6)y=sy+window.innerHeight-th-6;
 tip.style.left=x+'px';tip.style.top=y+'px';}

function num(v,d){var n=parseFloat(v);return n===n?String(+n.toFixed(d)):v;}
function getSlot(idx){
 var d=data[idx];if(d)return d;
 var el=svg.querySelector('[data-idx="'+idx+'"]');if(!el)return null;
 var kv=[];
 var lbl=el.getAttribute('data-lbl');
 var vAttr=el.getAttribute('data-v');
 var an=el.attributes;
 if(lbl!=null&&vAttr!=null){
  kv.push(['Value',num(vAttr,2)]);
  if(an){for(var bi=0;bi<an.length;bi++){var b=an[bi];if(b.name.substring(0,8)==='data-kv-'){kv.push([b.name.substring(8),b.value]);}}}
  return{title:lbl,kv:kv};
 }
 var x=el.getAttribute('data-x'),y=el.getAttribute('data-y');
 var xl=el.getAttribute('data-xl');
 if(x!=null){kv.push(['X',num(x,2)]);}
 if(y!=null){kv.push(['Value',num(y,2)]);}
 else{
 if(vAttr!=null){
  var r=el.getAttribute('data-r'),c=el.getAttribute('data-c');
  kv.push(['Value',num(vAttr,3)]);
  if(r)kv.push(['Row',r]);if(c)kv.push(['Column',c]);}}
 var z=el.getAttribute('data-z');
 if(z!=null){kv.push(['Z',num(z,2)]);}
 if(an){for(var ai=0;ai<an.length;ai++){var a=an[ai];if(a.name.substring(0,8)==='data-kv-'){kv.push([a.name.substring(8),a.value]);}}}
 var cell=vAttr!=null&&el.getAttribute('data-r')!=null?el.getAttribute('data-r')+' \u00d7 '+el.getAttribute('data-c'):null;
 var named=lbl&&xl?lbl+' \u00b7 '+xl:lbl||xl;
 var title=cell||named||'Point '+(idx+1);
 return{title:title,kv:kv};}
function renderTip(){
 if(!tipIdxs.length){tip.classList.remove('sp-vis');return;}
 var d=getSlot(tipIdxs[tipPos]);if(!d){tip.classList.remove('sp-vis');return;}
 var h=cardHTML(d);
 if(tipIdxs.length>1){
  var p=tipPos,n=tipIdxs.length;
  h+='<div class="sp-nav">'
   +'<span class="sp-nav-btn'+(p>0?'':' sp-nav-dis')+'" data-d="-1">&#8249;</span>'
   +'<span class="sp-nav-ctr">'+(p+1)+' / '+n+'</span>'
   +'<span class="sp-nav-btn'+(p<n-1?'':' sp-nav-dis')+'" data-d="1">&#8250;</span>'
   +'</div>';}
 tip.innerHTML=h;tip.classList.add('sp-vis');
 if(lastE)placeTip(lastE);
 tip.querySelectorAll('.sp-nav-btn:not(.sp-nav-dis)').forEach(function(btn){
  btn.onclick=function(ev){ev.stopPropagation();
   var nd=tipPos+parseInt(btn.getAttribute('data-d'),10);
   if(nd>=0&&nd<tipIdxs.length){tipPos=nd;renderTip();}};});}
dpts.forEach(function(el){
 el.addEventListener('focus',function(){
  var idx=parseInt(el.getAttribute('data-idx'),10);
  var r=el.getBoundingClientRect();
  tipIdxs=[idx];tipPos=0;renderTip();
  placeTip({pageX:r.left+r.width/2+(window.scrollX||0),pageY:r.top+(window.scrollY||0)});
 });
 el.addEventListener('blur',function(){tip.classList.remove('sp-vis');tipIdxs=[];});
});
var dragging=false,dsx=0,dsy=0,moved=false,pinned=false;

wrap.addEventListener('mouseleave',function(e){
 if(pinned)return;
 var rt=e.relatedTarget;
 if(rt&&(rt===tip||tip.contains(rt)))return;
 tip.classList.remove('sp-vis');tipIdxs=[];});
var mmPending=false,mmEvt=null;
wrap.addEventListener('mousemove',function(e){
 if(dragging||pinned)return;
 lastE=e;mmEvt=e;
 if(mmPending)return;
 mmPending=true;
 requestAnimationFrame(function(){
  mmPending=false;
  var ev=mmEvt;if(!ev)return;
  var hits=[];
  document.elementsFromPoint(ev.clientX,ev.clientY).forEach(function(el){
   if(el===tip||tip.contains(el))return;
   var found=null;
   for(var n=el;n&&n!==document.body;n=n.parentElement){
    if(found===null&&n.getAttribute&&n.getAttribute('data-idx')!==null)found=n;
    if(n===wrap){
     if(found!==null){var idx=parseInt(found.getAttribute('data-idx'),10);
      if(hits.indexOf(idx)===-1)hits.push(idx);}
     return;}
   }
  });
  if(hits.length){
   var same=hits.length===tipIdxs.length&&hits.every(function(v,i){return v===tipIdxs[i];});
   if(!same){tipIdxs=hits;tipPos=0;renderTip();}else placeTip(ev);
  }else{tip.classList.remove('sp-vis');tipIdxs=[];}
 });});

var origVB=svg.getAttribute('viewBox')||'';
function parseVB(s){return s.split(/[\s,]+/).map(Number);}
function svgRect(el){
 var r=el.getBoundingClientRect();
 if(!r.width&&!r.height)return null;
 var ctm=svg.getScreenCTM();if(!ctm)return null;
 var inv=ctm.inverse();
 var p1=svg.createSVGPoint();p1.x=r.left;p1.y=r.top;var s1=p1.matrixTransform(inv);
 var p2=svg.createSVGPoint();p2.x=r.right;p2.y=r.bottom;var s2=p2.matrixTransform(inv);
 var x=Math.min(s1.x,s2.x),y=Math.min(s1.y,s2.y);
 return{x:x,y:y,width:Math.abs(s2.x-s1.x),height:Math.abs(s2.y-s1.y)};}
function animateVB(x,y,w,h){
 svg.style.transition='all 0.5s cubic-bezier(.4,0,.2,1)';
 svg.setAttribute('viewBox',x+' '+y+' '+w+' '+h);}
var origTicksX=null,origTicksY=null;
function captureTicks(){
 if(origTicksX)return;
 origTicksX=Array.prototype.slice.call(svg.querySelectorAll('.sp-xt')).map(function(t){return{x:parseFloat(t.getAttribute('x')),v:parseFloat(t.textContent),txt:t.textContent};}).filter(function(p){return isFinite(p.x);});
 origTicksY=Array.prototype.slice.call(svg.querySelectorAll('.sp-yt')).map(function(t){return{y:parseFloat(t.getAttribute('y')),v:parseFloat(t.textContent),txt:t.textContent};}).filter(function(p){return isFinite(p.y);});}
function linFit(pts,key){
 if(!pts||pts.length<2||isNaN(pts[0].v))return null;
 var a=pts[0],b=pts[pts.length-1];
 if(a[key]===b[key])return null;
 var m=(b.v-a.v)/(b[key]-a[key]);
 return{m:m,c:a.v-m*a[key]};}
function regenTicks(vb){
 captureTicks();
 var fx=linFit(origTicksX,'x'),fy=linFit(origTicksY,'y');
 var xts=svg.querySelectorAll('.sp-xt'),yts=svg.querySelectorAll('.sp-yt');
 if(fx&&xts.length){var n=xts.length;for(var i=0;i<n;i++){var px=vb[0]+(i+0.5)/n*vb[2];xts[i].setAttribute('x',px);xts[i].textContent=(fx.m*px+fx.c).toFixed(2);}}
 if(fy&&yts.length){var n2=yts.length;for(var j=0;j<n2;j++){var py=vb[1]+vb[3]-(j+0.5)/n2*vb[3];yts[j].setAttribute('y',py);yts[j].textContent=(fy.m*py+fy.c).toFixed(2);}}}
function restoreTicks(){
 if(!origTicksX)return;
 var xts=svg.querySelectorAll('.sp-xt'),yts=svg.querySelectorAll('.sp-yt');
 for(var i=0;i<xts.length&&i<origTicksX.length;i++){xts[i].setAttribute('x',origTicksX[i].x);xts[i].textContent=origTicksX[i].txt;}
 for(var j=0;j<yts.length&&j<origTicksY.length;j++){yts[j].setAttribute('y',origTicksY[j].y);yts[j].textContent=origTicksY[j].txt;}}
function resetVB(){
 svg.style.transition='all 0.45s cubic-bezier(.4,0,.2,1)';
 if(origVB)svg.setAttribute('viewBox',origVB);
 restoreTicks();
 setTimeout(function(){svg.style.transition='';},500);}
function reAnim(){var els=svg.querySelectorAll('[data-idx]');els.forEach(function(el){el.style.animation='none';el.style.filter='';});
requestAnimationFrame(function(){requestAnimationFrame(function(){
var st=Math.min(14,650/Math.max(els.length,1));els.forEach(function(el,i){el.style.animation='';el.style.animationDelay=(i*st)+'ms';});});});}
var ov=wrap.querySelector('.sp-sel-ov');var panel=wrap.querySelector('.sp-cpanel');
wrap.addEventListener('mousedown',function(e){
 if(window.__sp_no_select__)return;
 if(e.button!==0)return;
 var t=e.target;if(t===panel||panel.contains(t))return;if(t===tip||tip.contains(t))return;
 dragging=true;moved=false;
 var r=wrap.getBoundingClientRect();dsx=e.clientX-r.left;dsy=e.clientY-r.top;
 ov.style.cssText='display:none;position:absolute;pointer-events:none;border:2px solid #6366F1;background:rgba(99,102,241,.12);box-sizing:border-box;border-radius:3px;z-index:10';
 e.preventDefault();});
document.addEventListener('mousemove',function(e){if(!dragging)return;
 var r=wrap.getBoundingClientRect();var cx=e.clientX-r.left,cy=e.clientY-r.top;
 if(!moved&&Math.abs(cx-dsx)<8&&Math.abs(cy-dsy)<8)return;
 if(!moved){pinned=false;tip.classList.remove('sp-vis');tipIdxs=[];}
 moved=true;ov.style.display='block';
 ov.style.left=Math.min(dsx,cx)+'px';ov.style.top=Math.min(dsy,cy)+'px';
 ov.style.width=Math.abs(cx-dsx)+'px';ov.style.height=Math.abs(cy-dsy)+'px';});
document.addEventListener('mouseup',function(e){if(!dragging)return;dragging=false;
 ov.style.display='none';if(!moved){
 var ch=[];document.elementsFromPoint(e.clientX,e.clientY).forEach(function(el){if(el===tip||tip.contains(el))return;var fd=null;for(var n2=el;n2&&n2!==document.body;n2=n2.parentElement){if(fd===null&&n2.getAttribute&&n2.getAttribute('data-idx')!==null)fd=n2;if(n2===wrap){if(fd!==null){var idx=parseInt(fd.getAttribute('data-idx'),10);if(ch.indexOf(idx)===-1)ch.push(idx);}return;}}});
 if(ch.length){pinned=true;tipIdxs=ch;tipPos=0;lastE=e;renderTip();}else{pinned=false;tip.classList.remove('sp-vis');tipIdxs=[];}return;}
 var r=wrap.getBoundingClientRect();var cx=e.clientX-r.left,cy=e.clientY-r.top;
 var rx1=Math.min(dsx,cx),ry1=Math.min(dsy,cy),rx2=Math.max(dsx,cx),ry2=Math.max(dsy,cy);
 if(rx2-rx1<8&&ry2-ry1<8)return;
 var ctm=svg.getScreenCTM();if(!ctm)return;var inv=ctm.inverse();
 function toS(px,py){var pt=svg.createSVGPoint();pt.x=px+r.left;pt.y=py+r.top;return pt.matrixTransform(inv);}
 var p1=toS(rx1,ry1),p2=toS(rx2,ry2);
 var bx1=Math.min(p1.x,p2.x),by1=Math.min(p1.y,p2.y),bx2=Math.max(p1.x,p2.x),by2=Math.max(p1.y,p2.y);
 var pts=svg.querySelectorAll('[data-idx]');var sel=[],unsel=[];
 pts.forEach(function(el){var bb=svgRect(el)||(function(){try{return el.getBBox();}catch(ex){return null;}})();
  if(!bb){unsel.push(el);return;}
  var ecx=bb.x+bb.width/2,ecy=bb.y+bb.height/2;
  if(ecx>=bx1&&ecx<=bx2&&ecy>=by1&&ecy<=by2)sel.push(el);else unsel.push(el);});
 if(!sel.length)return;
 sel.forEach(function(el){el.style.stroke='#6366F1';el.style.strokeWidth='2.5';el.style.opacity='';el.style.transform='';});
 unsel.forEach(function(el){
  el.style.transformBox='fill-box';el.style.transformOrigin='center';
  el.style.transition='transform 0.28s cubic-bezier(.4,0,.2,1),opacity 0.28s';
  el.style.transform='scale(0,0)';el.style.opacity='0';
  setTimeout(function(){el.style.display='none';el.style.transition='';},300);});

 var mnx=Infinity,mny=Infinity,mxx=-Infinity,mxy=-Infinity;
 sel.forEach(function(el){var bb=svgRect(el)||(function(){try{return el.getBBox();}catch(ex){return null;}})();
  if(!bb)return;
  mnx=Math.min(mnx,bb.x);mny=Math.min(mny,bb.y);
  mxx=Math.max(mxx,bb.x+bb.width);mxy=Math.max(mxy,bb.y+bb.height);});
 var vb=parseVB(origVB.length?origVB:(svg.getAttribute('viewBox')||'0 0 800 500'));
 var axL=mnx-vb[0],axT=mny-vb[1],axR=(vb[0]+vb[2])-mxx,axB=(vb[1]+vb[3])-mxy;
 var sw=mxx-mnx||1,sh=mxy-mny||1;
 var pL=Math.max(sw*0.12,axL>0?axL*0.7:sw*0.12);
 var pR=Math.max(sw*0.08,axR>0?axR*0.5:sw*0.08);
 var pT=Math.max(sh*0.12,axT>0?axT*0.7:sh*0.12);
 var pB=Math.max(sh*0.20,axB>0?axB*0.8:sh*0.20);
 animateVB(mnx-pL,mny-pT,(mxx+pR)-(mnx-pL),(mxy+pB)-(mny-pT));
 regenTicks([mnx-pL,mny-pT,(mxx+pR)-(mnx-pL),(mxy+pB)-(mny-pT)]);

 var xs=sel.map(function(el){return parseFloat(el.getAttribute('data-x'));}).filter(Number.isFinite);
 var ys=sel.map(function(el){return parseFloat(el.getAttribute('data-y'));}).filter(Number.isFinite);
 var s='<span style="color:#6366F1;font-weight:700">'+sel.length+' pts</span>';
 if(xs.length&&ys.length){
  var mx=xs.reduce(function(a,b){return a+b;})/xs.length;
  var my=ys.reduce(function(a,b){return a+b;})/ys.length;
  var vX=xs.map(function(v){return(v-mx)*(v-mx);}).reduce(function(a,b){return a+b;})/xs.length;
  var vY=ys.map(function(v){return(v-my)*(v-my);}).reduce(function(a,b){return a+b;})/ys.length;
  s+=' &middot; X&#772; <b>'+mx.toFixed(2)+'</b> &plusmn;'+Math.sqrt(vX).toFixed(2);
  s+=' &middot; Y&#772; <b>'+my.toFixed(2)+'</b> &plusmn;'+Math.sqrt(vY).toFixed(2);}
 s+=' <span class="sp-cls-x">&#10005;</span>';
 panel.innerHTML=s;panel.style.display='block';
 panel.querySelector('.sp-cls-x').addEventListener('click',clearSel);});
function clearSel(){panel.style.display='none';resetVB();
 svg.querySelectorAll('[data-idx]').forEach(function(el){
  el.style.display='';el.style.opacity='';el.style.stroke='';el.style.strokeWidth='';el.style.filter='';
  el.style.transform='';el.style.transition='';el.style.transformBox='';el.style.transformOrigin='';});
 reAnim();}
document.addEventListener('keydown',function(e){if(e.key==='Escape'){if(dblZoomed){dblZoomed=false;resetVB();svg.querySelectorAll('[data-idx]').forEach(function(el){el.style.opacity='';el.style.display='';el.style.transform='';el.style.transition='';});reAnim();}if(pinned){pinned=false;tip.classList.remove('sp-vis');tipIdxs=[];}}});
var dblZoomed=false;
svg.addEventListener('dblclick',function(e){
 if(dblZoomed){dblZoomed=false;resetVB();svg.querySelectorAll('[data-idx]').forEach(function(el){el.style.opacity='';el.style.display='';el.style.transform='';el.style.transition='';el.style.filter='';});reAnim();return;}
 var found=null;
 for(var nd=e.target;nd&&nd!==svg;nd=nd.parentElement){if(nd.getAttribute&&nd.getAttribute('data-idx')!==null){found=nd;break;}}
 if(!found)return;
 e.stopPropagation();
 var idx=parseInt(found.getAttribute('data-idx'),10);
 var bb=svgRect(found)||(function(){try{return found.getBBox();}catch(ex){return null;}})();
 if(!bb)return;
 var pad=Math.max(bb.width,bb.height)*1.5+30;
 svg.querySelectorAll('[data-idx]').forEach(function(el){
  var eli=parseInt(el.getAttribute('data-idx'),10);
  if(eli===idx){el.style.opacity='1';el.style.filter='drop-shadow(0 0 6px rgba(99,102,241,.45))';}else{el.style.display='none';}});
 var vb=parseVB(origVB.length?origVB:(svg.getAttribute('viewBox')||'0 0 800 500'));
 var nx=Math.max(vb[0],bb.x-pad),ny=Math.max(vb[1],bb.y-pad);
 var nw=Math.min(vb[2],bb.width+pad*2),nh=Math.min(vb[3],bb.height+pad*2);
 animateVB(nx,ny,nw,nh);
 regenTicks([nx,ny,nw,nh]);
 dblZoomed=true;
},false);
var legs=svg.querySelectorAll('[data-legend]');
legs.forEach(function(lg){lg.style.cursor='pointer';
lg.addEventListener('click',function(){
 var s=lg.getAttribute('data-series');if(!s)return;
 var h=lg.getAttribute('data-hidden')==='1';
 var els=svg.querySelectorAll('[data-series="'+s+'"]:not([data-legend])');
 if(h){els.forEach(function(el){el.style.display='';el.style.opacity='';el.style.transform='';el.style.transformBox='';el.style.transformOrigin='';el.style.transition='';});lg.style.opacity='';lg.removeAttribute('data-hidden');}
 else{els.forEach(function(el){
  el.style.transformBox='fill-box';el.style.transformOrigin='center';
  el.style.transition='transform 0.3s cubic-bezier(.4,0,.2,1),opacity 0.3s';
  el.style.transform='scale(0,0)';el.style.opacity='0';
  setTimeout(function(){el.style.display='none';el.style.transition='';},320);});
  lg.style.opacity='0.3';lg.setAttribute('data-hidden','1');}spRescale();});});
function spRescale(){
 var m=svg.getAttribute('data-sp');if(!m)return;
 var p=m.split(',').map(Number),pL=p[0],pT=p[1],pW=p[2],pH=p[3];
 var vals=[];
 svg.querySelectorAll('[data-pts]').forEach(function(el){if(el.style.display==='none')return;el.getAttribute('data-pts').split(',').forEach(function(v){var f=parseFloat(v);if(isFinite(f))vals.push(f);});});
 svg.querySelectorAll('circle[data-y]').forEach(function(el){if(el.style.display==='none')return;var f=parseFloat(el.getAttribute('data-y'));if(isFinite(f))vals.push(f);});
 svg.querySelectorAll('rect[data-y]').forEach(function(el){if(el.style.display==='none')return;var f=parseFloat(el.getAttribute('data-y'));if(isFinite(f))vals.push(f);});
 svg.querySelectorAll('rect[data-v]').forEach(function(el){if(el.style.display==='none')return;if(el.hasAttribute('data-y'))return;var f=parseFloat(el.getAttribute('data-v'));if(isFinite(f))vals.push(f);});
 if(!vals.length)return;
 var mn=Math.min.apply(null,vals),mx=Math.max.apply(null,vals);if(mn>0)mn=0;var rg=mx-mn;if(rg<1e-12)rg=1;
 svg.querySelectorAll('polyline[data-pts]').forEach(function(el){if(el.style.display==='none')return;var vs=el.getAttribute('data-pts').split(','),n=vs.length,sx=pW/Math.max(n-1,1),r='';for(var i=0;i<n;i++){var f=(parseFloat(vs[i])-mn)/rg;if(i>0)r+=' ';r+=(pL+Math.round(i*sx))+','+(pT+Math.round((1-f)*pH));}el.setAttribute('points',r);});
 svg.querySelectorAll('circle[data-y]').forEach(function(el){if(el.style.display==='none')return;var f=(parseFloat(el.getAttribute('data-y'))-mn)/rg;el.setAttribute('cy',pT+Math.round((1-f)*pH));});
 svg.querySelectorAll('rect[data-y]').forEach(function(el){if(el.style.display==='none')return;var v=parseFloat(el.getAttribute('data-y'));if(!isFinite(v))return;var f=(v-mn)/rg;var ny=pT+Math.round((1-f)*pH);var base=pT+pH;if(mn<0){base=pT+Math.round((0-mn)/rg*pH);}if(v>=0){el.setAttribute('y',ny);el.setAttribute('height',Math.max(1,base-ny));}else{el.setAttribute('y',base);el.setAttribute('height',Math.max(1,ny-base));}});
 svg.querySelectorAll('rect[data-v]').forEach(function(el){if(el.style.display==='none')return;if(el.hasAttribute('data-y'))return;var v=parseFloat(el.getAttribute('data-v'));if(!isFinite(v))return;var f=(v-mn)/rg;var ny=pT+Math.round((1-f)*pH);var base=pT+pH;if(mn<0){base=pT+Math.round((0-mn)/rg*pH);}if(v>=0){el.setAttribute('y',ny);el.setAttribute('height',Math.max(1,base-ny));}else{el.setAttribute('y',base);el.setAttribute('height',Math.max(1,ny-base));}});
 var tks=svg.querySelectorAll('.sp-yt'),nT=tks.length;if(nT>1)for(var i=0;i<nT;i++){var f=i/(nT-1);var v=mn+f*rg;tks[i].textContent=v>=1000?Math.round(v)+'':v.toFixed(2);tks[i].setAttribute('y',pT+Math.round((1-f)*pH)+3);}
 var gls=svg.querySelectorAll('.sp-gl');if(gls.length&&nT>1)for(var j=0;j<gls.length;j++){var f=(j+1)/(nT-1);var gy=pT+Math.round((1-f)*pH);gls[j].setAttribute('y1',gy);gls[j].setAttribute('y2',gy);}
}
var _dpe=svg.querySelectorAll('[data-idx]');var _dst=Math.min(18,650/Math.max(_dpe.length,1));_dpe.forEach(function(el,i){el.style.animationDelay=(i*_dst)+'ms';});
})();</script>"#;

#[cfg_attr(feature = "audit", crate::sera_audit(phase = Emit))]
pub fn build_chart_html(title: &str, svg: &str, hover_json: &str) -> String {
    let id = html_id();

    const CSS: &str = concat!(
        "<style>",
        "#sp-tip{position:absolute;z-index:999999;pointer-events:none;opacity:0;",
          "transition:opacity .15s,transform .15s;transform:translateY(6px) scale(.97);",
          "background:#0b0e18;color:#f1f5f9;",
          "font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;",
          "font-size:13px;border-radius:10px;min-width:160px;max-width:340px;",
          "box-shadow:0 4px 20px rgba(0,0,0,.45),0 0 0 1px rgba(255,255,255,.08);",
          "overflow:hidden}",
        "#sp-tip.sp-vis{opacity:1;transform:translateY(0) scale(1);pointer-events:auto}",
        ".sp-nav{display:flex;align-items:center;justify-content:space-between;",
          "padding:5px 10px;border-top:1px solid rgba(255,255,255,.08)}",
        ".sp-nav-btn{cursor:pointer;padding:0 10px;border-radius:5px;height:22px;",
          "line-height:22px;font-size:18px;",
          "background:rgba(255,255,255,.10);color:#e2e8f0;user-select:none;flex-shrink:0}",
        ".sp-nav-btn:hover{background:rgba(255,255,255,.22)}",
        ".sp-nav-dis{opacity:.25;pointer-events:none}",
        ".sp-nav-ctr{flex:1;text-align:center;font-size:11px;color:#94a3b8}",
        ".sp-head{padding:10px 14px 6px;font-weight:700;font-size:14px;color:#e2e8f0;",
          "border-bottom:1px solid rgba(255,255,255,.08)}",
        ".sp-head-av{display:flex;align-items:center;gap:8px}",
        "#sp-tip .sp-avatar{width:26px;height:26px;border-radius:50%;object-fit:cover;flex-shrink:0}",
        ".sp-subtitle{padding:0 14px 8px;font-size:11.5px;font-style:italic;color:#cbd5e1;line-height:1.4}",
        ".sp-body{padding:8px 14px 12px}",
        ".sp-row{display:flex;justify-content:space-between;align-items:baseline;",
          "gap:14px;padding:3px 0;border-bottom:1px solid rgba(255,255,255,.04)}",
        ".sp-row:last-child{border-bottom:none}",
        ".sp-key{color:#94a3b8;font-size:12px;white-space:nowrap}",
        ".sp-val{font-weight:600;font-size:12px;color:#f8fafc;text-align:right;word-break:break-all}",
        "#sp-tip img{display:block;width:100%;max-height:210px;object-fit:contain;",
          "border-top:1px solid rgba(255,255,255,.07)}",
        "#sp-tip video{display:block;width:100%;border-top:1px solid rgba(255,255,255,.07)}",
        ".sp-html{padding:8px 14px;font-size:12px;border-top:1px solid rgba(255,255,255,.07)}",
        "[data-idx]{cursor:pointer;transition:opacity .25s,filter .2s,transform .25s}",
        "[data-idx]:hover{filter:brightness(1.12) saturate(1.08)}",
        ".sp-cpanel{position:absolute;bottom:10px;left:50%;transform:translateX(-50%);",
          "background:#0b0e18;color:#f1f5f9;",
          "border-radius:10px;padding:8px 16px;font-size:12px;",
          "font-family:-apple-system,Arial,sans-serif;",
          "box-shadow:0 8px 24px rgba(0,0,0,.4);z-index:20;white-space:nowrap;display:none}",
        ".sp-cls-x{cursor:pointer;color:#94a3b8;margin-left:6px;font-size:13px}",
        ".sp-cls-x:hover{color:#f87171}",
        "@media (prefers-contrast: more){.sp-xt,.sp-yt,.sp-xl,.sp-yl{fill:#1f2937!important}",
          ".sp-ax-x,.sp-ax-y{stroke:#000000!important;stroke-width:1.5!important}",
          ".sp-gl{stroke:#94a3b8!important}}",
        ".sp-sr-only{position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border:0}",
        "</style>"
    );

    let display_title = if title.is_empty() { "SeraPlot Chart" } else { title };
    let cap = 256
        + display_title.len()
        + CSS.len()
        + svg.len()
        + JS_P1.len()
        + JS_P2.len()
        + hover_json.len()
        + JS_P3.len();
    let mut buf = Vec::with_capacity(cap);
    buf.extend_from_slice(b"<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>");
    buf.extend_from_slice(html_attr_esc(display_title).as_bytes());
    buf.extend_from_slice(b"</title>");
    buf.extend_from_slice(CSS.as_bytes());
    buf.extend_from_slice(b"<style>body{margin:0;background:transparent;display:flex;justify-content:center;padding:0}@keyframes sp-i{from{opacity:0;transform:translateY(8px) scale(.94)}}@keyframes sp-bar{from{opacity:0;transform:scaleY(0)}}@keyframes sp-pop{0%{opacity:0;transform:scale(0)}70%{transform:scale(1.08)}100%{transform:scale(1)}}@keyframes sp-arc{from{opacity:0;transform:scale(.82) rotate(-6deg)}}@keyframes sp-fn{from{opacity:0;transform:scaleX(.7) translateY(8px)}}svg rect[data-idx]{transform-box:fill-box;transform-origin:bottom center;animation:sp-bar .5s cubic-bezier(.22,.61,.36,1) both}svg circle[data-idx]{transform-box:fill-box;transform-origin:center;animation:sp-pop .42s cubic-bezier(.34,1.56,.64,1) both}svg path[data-idx]{transform-box:fill-box;transform-origin:center;animation:sp-arc .48s cubic-bezier(.22,.61,.36,1) both}svg polygon[data-idx]{transform-box:fill-box;transform-origin:center;animation:sp-fn .48s cubic-bezier(.22,.61,.36,1) both}svg line[data-idx]{animation:sp-i .45s cubic-bezier(.22,.61,.36,1) both}svg rect[data-idx]:hover{transform:scaleY(1.03);filter:brightness(1.12) saturate(1.1)}svg circle[data-idx]:hover{transform:scale(1.3);filter:brightness(1.15)}svg path[data-idx]:hover{filter:brightness(1.1) drop-shadow(0 2px 8px rgba(0,0,0,.2))}.sp-bg{fill:#ffffff}</style></head><body>");
    buf.extend_from_slice(b"<div role=\"main\"><h1 class=\"sp-sr-only\">");
    buf.extend_from_slice(html_attr_esc(display_title).as_bytes());
    buf.extend_from_slice(b"</h1><div id=\"");
    push_pid(&mut buf, id);
    buf.extend_from_slice(b"\" style=\"position:relative;display:inline-block;border-radius:12px;overflow:hidden;box-shadow:0 2px 8px rgba(0,0,0,.07),0 0 0 1px rgba(0,0,0,.04)\">");
    buf.extend_from_slice(svg.as_bytes());
    buf.extend_from_slice(b"<div class=\"sp-sel-ov\" style=\"display:none\"></div>");
    buf.extend_from_slice(b"<div class=\"sp-cpanel\"></div>");
    buf.extend_from_slice(JS_P1.as_bytes());
    push_pid(&mut buf, id);
    buf.extend_from_slice(JS_P2.as_bytes());
    buf.extend_from_slice(hover_json.as_bytes());
    buf.extend_from_slice(JS_P3.as_bytes());
    buf.extend_from_slice(b"</div></div></body></html>");
    unsafe { String::from_utf8_unchecked(buf) }
}

#[inline]
fn html_attr_esc(s: &str) -> std::borrow::Cow<'_, str> {
    if s.bytes()
        .any(|b| b == b'<' || b == b'>' || b == b'&' || b == b'"')
    {
        std::borrow::Cow::Owned(
            s.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&quot;"),
        )
    } else {
        std::borrow::Cow::Borrowed(s)
    }
}

pub fn html_id() -> u64 {
    CHART_ID.fetch_add(1, Ordering::Relaxed)
}

#[inline(always)]
fn push_u64(buf: &mut Vec<u8>, mut n: u64) {
    if n == 0 {
        buf.push(b'0');
        return;
    }
    let mut d = [0u8; 20];
    let mut len = 0;
    while n > 0 {
        d[len] = (n % 10) as u8 + b'0';
        n /= 10;
        len += 1;
    }
    for &b in d[..len].iter().rev() {
        buf.push(b);
    }
}

#[inline(always)]
fn push_pid(buf: &mut Vec<u8>, id: u64) {
    buf.extend_from_slice(b"spp");
    push_u64(buf, id);
}

#[cfg_attr(feature = "audit", crate::sera_audit(phase = Emit))]
pub fn html_prefix(buf: &mut Vec<u8>, title: &str, id: u64) {
    const TPL: &[u8] =
        concat!("<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>",).as_bytes();
    const TPL2: &[u8] = concat!(
        "</title>",
        "<style>",
        "#sp-tip{position:absolute;z-index:999999;pointer-events:none;opacity:0;",
          "transition:opacity .15s,transform .15s;transform:translateY(6px) scale(.97);",
          "background:#0b0e18;color:#f1f5f9;",
          "font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;",
          "font-size:13px;border-radius:10px;min-width:160px;max-width:340px;",
          "box-shadow:0 4px 20px rgba(0,0,0,.45),0 0 0 1px rgba(255,255,255,.08);",
          "overflow:hidden}",
        "#sp-tip.sp-vis{opacity:1;transform:translateY(0) scale(1);pointer-events:auto}",
        ".sp-nav{display:flex;align-items:center;justify-content:space-between;",
          "padding:5px 10px;border-top:1px solid rgba(255,255,255,.08)}",
        ".sp-nav-btn{cursor:pointer;padding:0 10px;border-radius:5px;height:22px;",
          "line-height:22px;font-size:18px;",
          "background:rgba(255,255,255,.10);color:#e2e8f0;user-select:none;flex-shrink:0}",
        ".sp-nav-btn:hover{background:rgba(255,255,255,.22)}",
        ".sp-nav-dis{opacity:.25;pointer-events:none}",
        ".sp-nav-ctr{flex:1;text-align:center;font-size:11px;color:#94a3b8}",
        ".sp-head{padding:10px 14px 6px;font-weight:700;font-size:14px;color:#e2e8f0;",
          "border-bottom:1px solid rgba(255,255,255,.08)}",
        ".sp-head-av{display:flex;align-items:center;gap:8px}",
        "#sp-tip .sp-avatar{width:26px;height:26px;border-radius:50%;object-fit:cover;flex-shrink:0}",
        ".sp-subtitle{padding:0 14px 8px;font-size:11.5px;font-style:italic;color:#cbd5e1;line-height:1.4}",
        ".sp-body{padding:8px 14px 12px}",
        ".sp-row{display:flex;justify-content:space-between;align-items:baseline;",
          "gap:14px;padding:3px 0;border-bottom:1px solid rgba(255,255,255,.04)}",
        ".sp-row:last-child{border-bottom:none}",
        ".sp-key{color:#94a3b8;font-size:12px;white-space:nowrap}",
        ".sp-val{font-weight:600;font-size:12px;color:#f8fafc;text-align:right;word-break:break-all}",
        "#sp-tip img{display:block;width:100%;max-height:210px;object-fit:contain;",
          "border-top:1px solid rgba(255,255,255,.07)}",
        "#sp-tip video{display:block;width:100%;border-top:1px solid rgba(255,255,255,.07)}",
        ".sp-html{padding:8px 14px;font-size:12px;border-top:1px solid rgba(255,255,255,.07)}",
        "[data-idx]{cursor:pointer;transition:opacity .25s,filter .2s,transform .25s}",
        "[data-idx]:hover{filter:brightness(1.12) saturate(1.08)}",
        ".sp-cpanel{position:absolute;bottom:10px;left:50%;transform:translateX(-50%);",
          "background:#0b0e18;color:#f1f5f9;",
          "border-radius:10px;padding:8px 16px;font-size:12px;",
          "font-family:-apple-system,Arial,sans-serif;",
          "box-shadow:0 8px 24px rgba(0,0,0,.4);z-index:20;white-space:nowrap;display:none}",
        ".sp-cls-x{cursor:pointer;color:#94a3b8;margin-left:6px;font-size:13px}",
        ".sp-cls-x:hover{color:#f87171}",
        "</style>",
        "<style>body{margin:0;background:transparent;display:flex;justify-content:center;padding:0}",
        "@keyframes sp-i{from{opacity:0;transform:translateY(8px) scale(.94)}}",
        "@keyframes sp-bar{from{opacity:0;transform:scaleY(0)}}",
        "@keyframes sp-pop{0%{opacity:0;transform:scale(0)}70%{transform:scale(1.08)}100%{transform:scale(1)}}",
        "@keyframes sp-arc{from{opacity:0;transform:scale(.82) rotate(-6deg)}}",
        "@keyframes sp-fn{from{opacity:0;transform:scaleX(.7) translateY(8px)}}",
        "svg rect[data-idx]{transform-box:fill-box;transform-origin:bottom center;animation:sp-bar .5s cubic-bezier(.22,.61,.36,1) both}",
        "svg circle[data-idx]{transform-box:fill-box;transform-origin:center;animation:sp-pop .42s cubic-bezier(.34,1.56,.64,1) both}",
        "svg path[data-idx]{transform-box:fill-box;transform-origin:center;animation:sp-arc .48s cubic-bezier(.22,.61,.36,1) both}",
        "svg polygon[data-idx]{transform-box:fill-box;transform-origin:center;animation:sp-fn .48s cubic-bezier(.22,.61,.36,1) both}",
        "svg line[data-idx]{animation:sp-i .45s cubic-bezier(.22,.61,.36,1) both}",
        "svg rect[data-idx]:hover{transform:scaleY(1.03);filter:brightness(1.12) saturate(1.1)}",
        "svg circle[data-idx]:hover{transform:scale(1.3);filter:brightness(1.15)}",
        "svg path[data-idx]:hover{filter:brightness(1.1) drop-shadow(0 2px 8px rgba(0,0,0,.2))}",
        ".sp-bg{fill:#ffffff}",
        "@media (prefers-contrast: more){.sp-xt,.sp-yt,.sp-xl,.sp-yl{fill:#1f2937!important}",
          ".sp-ax-x,.sp-ax-y{stroke:#000000!important;stroke-width:1.5!important}",
          ".sp-gl{stroke:#94a3b8!important}}",
        ".sp-sr-only{position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border:0}",
        "</style></head><body><div role=\"main\"><h1 class=\"sp-sr-only\">",
    ).as_bytes();
    const TPL2B: &[u8] = b"</h1><div id=\"";
    const TPL3: &[u8] = b"\" style=\"position:relative;display:inline-block;border-radius:12px;overflow:hidden;box-shadow:0 2px 8px rgba(0,0,0,.07),0 0 0 1px rgba(0,0,0,.04)\">";
    let display_title = if title.is_empty() { "SeraPlot Chart" } else { title };
    buf.extend_from_slice(TPL);
    buf.extend_from_slice(html_attr_esc(display_title).as_bytes());
    buf.extend_from_slice(TPL2);
    buf.extend_from_slice(html_attr_esc(display_title).as_bytes());
    buf.extend_from_slice(TPL2B);
    push_pid(buf, id);
    buf.extend_from_slice(TPL3);
}

#[cfg_attr(feature = "audit", crate::sera_audit(phase = Emit))]
pub fn html_suffix(buf: &mut Vec<u8>, id: u64, hover_json: &str) {
    const SUFF1: &[u8] =
        b"<div class=\"sp-sel-ov\" style=\"display:none\"></div><div class=\"sp-cpanel\"></div>";
    buf.extend_from_slice(SUFF1);
    buf.extend_from_slice(JS_P1.as_bytes());
    push_pid(buf, id);
    buf.extend_from_slice(JS_P2.as_bytes());
    buf.extend_from_slice(hover_json.as_bytes());
    buf.extend_from_slice(JS_P3.as_bytes());
    buf.extend_from_slice(b"</div></div></body></html>");
}

#[crate::sera_register(custom, native)]
pub fn set_bg(input: &str) -> String {
    #[derive(serde::Deserialize, Default)]
    struct In {
        html: Option<String>,
        color: Option<String>,
    }
    if let Ok(payload) = serde_json::from_str::<In>(input) {
        return apply_bg(payload.html.unwrap_or_default(), payload.color.as_deref());
    }
    apply_bg(input.to_string(), None)
}

#[cfg(test)]
mod inject_marker_composition_tests {
    use super::{inject_before_head, inject_before_svg_close, html_escape_attr};

    fn make_composed_page(inner: &str) -> String {
        format!(
            "<!DOCTYPE html><html><head></head><body><iframe srcdoc=\"{}\"></iframe></body></html>",
            html_escape_attr(inner)
        )
    }

    #[test]
    fn head_injection_reaches_into_nested_srcdoc_iframes() {
        let inner = "<!DOCTYPE html><html><head></head><body><svg></svg></body></html>";
        let composed = make_composed_page(inner);
        let result = inject_before_head(&composed, "<style>x</style></head>");
        assert!(!result.contains("<head></head>"), "outer head should have been rewritten too");
        let iframe_start = result.find("srcdoc=\"").unwrap() + "srcdoc=\"".len();
        let iframe_end = result[iframe_start..].find('"').unwrap() + iframe_start;
        assert!(
            result[iframe_start..iframe_end].contains("style"),
            "injected style did not reach the nested iframe's own head"
        );
    }

    #[test]
    fn svg_injection_reaches_into_nested_srcdoc_iframes_even_when_outer_has_no_svg() {
        let inner = "<!DOCTYPE html><html><head></head><body><svg><rect/></svg></body></html>";
        let composed = make_composed_page(inner);
        let result = inject_before_svg_close(&composed, "<circle/></svg>");
        let iframe_start = result.find("srcdoc=\"").unwrap() + "srcdoc=\"".len();
        let iframe_end = result[iframe_start..].find('"').unwrap() + iframe_start;
        assert!(
            result[iframe_start..iframe_end].contains("circle"),
            "injected svg content did not reach the nested iframe, even though the outer page has no <svg> at all"
        );
    }

    #[test]
    fn non_composed_single_chart_html_is_unaffected() {
        let single = "<!DOCTYPE html><html><head></head><body><svg></svg></body></html>";
        let result = inject_before_head(single, "<style>x</style></head>");
        assert_eq!(result, single.replacen("</head>", "<style>x</style></head>", 1));
    }
}

#[cfg(test)]
mod background_ink_tests {
    use super::{apply_bg, is_dark_color, DARK_INK_CSS};

    const PAGE: &str = "<html><head></head><body><svg><rect class=\"sp-bg\"/></svg></body></html>";

    #[test]
    fn a_dark_background_switches_ink_marked_text_to_light_colors() {
        assert!(apply_bg(PAGE.to_string(), Some("#0b0e18")).contains(DARK_INK_CSS));
        assert!(apply_bg(PAGE.to_string(), Some("rgb(10, 12, 20)")).contains(DARK_INK_CSS));
        assert!(apply_bg(PAGE.to_string(), Some("black")).contains(DARK_INK_CSS));
    }

    #[test]
    fn a_light_or_transparent_background_keeps_the_dark_default_ink() {
        for bg in ["#ffffff", "white", "transparent", "#f8fafc"] {
            assert!(!apply_bg(PAGE.to_string(), Some(bg)).contains(DARK_INK_CSS), "{bg} must keep dark text");
        }
    }

    #[test]
    fn luminance_split_is_sane() {
        assert!(is_dark_color("#000000"));
        assert!(is_dark_color("#1e293b"));
        assert!(!is_dark_color("#ffffff"));
        assert!(!is_dark_color("#e2e8f0"));
        assert!(!is_dark_color("none"));
    }
}

#[cfg(test)]
mod card_id_tests {
    #[test]
    fn chart_script_keeps_a_card_id_that_card_methods_can_target() {
        assert!(super::JS_P2.contains("wrap.id='spp-'+"), "[id^='spp'] rules of set_padding, border_radius, set_margin and shadow must still match once the chart script has run");
        assert!(!super::JS_P2.contains("removeAttribute('id')"));
    }
}
