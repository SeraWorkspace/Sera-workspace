pub const BOOTSTRAP_JS: &str = r#"(function(){
var ws = new WebSocket("ws://" + location.host + "/ws");
window.__sp_ws = ws;
window.spSendEvent = function(id, value){
  if (ws.readyState === 1) ws.send(JSON.stringify({type:"event", id: id, value: value}));
};
function fit(f){
  var d = f.contentDocument;
  if (!d || !d.documentElement) return;
  var go = function(){ f.style.height = d.documentElement.scrollHeight + "px"; };
  go();
  if (window.ResizeObserver) new ResizeObserver(go).observe(d.documentElement);
}
function point(m){
  var s = m.ownerSVGElement || m.closest("svg");
  var i = +m.getAttribute("data-idx");
  var d = ((s && s.__spData) || [])[i] || {};
  var v = parseFloat(m.getAttribute("data-v"));
  var kv = {};
  (d.kv || []).forEach(function(p){ kv[p[0]] = p[1]; });
  var label = d.title || m.getAttribute("data-lbl") || m.getAttribute("aria-label") || null;
  return {idx: i, label: label, value: isFinite(v) ? v : null, data: kv};
}
function wire(f, id){
  var d = f.contentDocument;
  if (!d) return;
  d.addEventListener("click", function(e){
    var m = e.target.closest && e.target.closest("[data-idx]");
    if (!m) return;
    var p = point(m);
    p.type = "click";
    window.spSendEvent(id, JSON.stringify(p));
  });
  d.addEventListener("sp:select", function(e){
    var mark = d.__spMark || function(i){ return d.querySelector('[data-idx="' + i + '"]'); };
    var pts = (e.detail || []).map(mark).filter(Boolean).map(point);
    window.spSendEvent(id, JSON.stringify({type: "select", points: pts}));
  });
}
function mount(el, html){
  if (!/<script/i.test(html)) { el.innerHTML = html; return; }
  var f = el.firstElementChild;
  if (!f || f.tagName !== "IFRAME") {
    el.innerHTML = "";
    f = document.createElement("iframe");
    f.className = "sp-frame";
    f.style.cssText = "width:100%;border:0;display:block;overflow:hidden";
    f.setAttribute("scrolling", "no");
    f.onload = function(){ fit(f); wire(f, el.id.replace(/-wrap$/, "")); };
    el.appendChild(f);
  }
  f.srcdoc = html;
}
window.spMount = mount;
var boot = window.__sp_initial || {};
Object.keys(boot).forEach(function(id){
  var el = document.getElementById(id);
  if (el) mount(el, boot[id]);
});
ws.onmessage = function(ev){
  var msg = JSON.parse(ev.data);
  if (msg.type === "update") {
    var el = document.getElementById(msg.id);
    if (el) mount(el, msg.html);
  }
};
})();"#;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;")
}

pub fn dropdown_html(id: &str, options: &[String], selected: &str) -> String {
    let opts: String = options
        .iter()
        .map(|o| {
            let sel = if o == selected { " selected" } else { "" };
            format!("<option value=\"{}\"{}>{}</option>", esc(o), sel, esc(o))
        })
        .collect();
    format!(
        "<select id=\"{}\" onchange=\"spSendEvent('{}', this.value)\">{}</select>",
        esc(id),
        esc(id),
        opts
    )
}

pub fn slider_html(id: &str, min: f64, max: f64, step: f64, value: f64) -> String {
    format!(
        "<input type=\"range\" id=\"{}\" min=\"{}\" max=\"{}\" step=\"{}\" value=\"{}\" oninput=\"spSendEvent('{}', this.value)\">",
        esc(id),
        min,
        max,
        step,
        value,
        esc(id)
    )
}

pub fn button_html(id: &str, label: &str) -> String {
    format!(
        "<button id=\"{}\" onclick=\"spSendEvent('{}', 'click')\">{}</button>",
        esc(id),
        esc(id),
        esc(label)
    )
}

pub fn text_input_html(id: &str, value: &str, placeholder: &str) -> String {
    format!(
        "<input type=\"text\" id=\"{}\" value=\"{}\" placeholder=\"{}\" oninput=\"spSendEvent('{}', this.value)\">",
        esc(id),
        esc(value),
        esc(placeholder),
        esc(id)
    )
}

pub fn checkbox_html(id: &str, label: &str, checked: bool) -> String {
    let attr = if checked { " checked" } else { "" };
    format!(
        "<label for=\"{}\"><input type=\"checkbox\" id=\"{}\"{} onchange=\"spSendEvent('{}', this.checked ? 'true' : 'false')\"> {}</label>",
        esc(id),
        esc(id),
        attr,
        esc(id),
        esc(label)
    )
}
