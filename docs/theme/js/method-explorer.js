(function () {
  var RAW = null, SP = null, TARGET = "", LOADED = false;
  var ARGS = {}, DEFAULTS = {}, BASE = {}, SELECTED = [];
  var panel = null, launcher = null, isOpen = false, isMin = false;
  var composerTimer = null, argTimers = {};
  var FIT = "<style>html,body{margin:0}svg{max-width:100%;height:auto}</style>" +
    "<script>(function(){function h(){parent.postMessage({sp_h:document.body.scrollHeight},\"*\")}" +
    "addEventListener(\"load\",h);addEventListener(\"resize\",h);setTimeout(h,200);setTimeout(h,900);})();</script>";

  function esc(s) {
    return String(s == null ? "" : s)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function fx() { return window.SeraPlotMethodEffects; }

  function isFr() {
    var v = document.querySelector(".lang-fr");
    return !!(v && v.offsetParent !== null);
  }

  function families() { return Object.keys(RAW || {}).sort(); }

  function firstVariant(family) {
    var keys = fx().variantKeysOf(RAW[family]);
    return keys[0] || "basic";
  }

  function hasFamily(name, family) {
    return fx().entries(name).some(function (e) { return e.family === family; });
  }

  function defaultEntry(name) {
    var list = fx().entries(name);
    return list[0] || null;
  }

  function bestFamily() {
    var counts = {};
    var map = fx().state().map || {};
    Object.keys(map).forEach(function (m) {
      map[m].forEach(function (e) { counts[e.family] = (counts[e.family] || 0) + 1; });
    });
    var best = families()[0];
    Object.keys(counts).forEach(function (f) {
      if (counts[f] > (counts[best] || 0)) best = f;
    });
    return best;
  }

  function baseFamily() { return TARGET || bestFamily(); }

  function load(cb) {
    if (LOADED) return cb(SP);
    var tries = 0;
    (function tick() {
      var sp = window.SeraplotWASM;
      if (sp && sp.__ready) {
        SP = sp;
        try { RAW = JSON.parse(sp.chartVariants()) || {}; } catch (e) { RAW = {}; }
        LOADED = true;
        return cb(SP);
      }
      if (++tries > 200) return cb(null);
      setTimeout(tick, 150);
    })();
  }

  function baseHtml(family, variant) {
    var key = family + "|" + variant;
    if (BASE[key] !== undefined) return BASE[key];
    var html = null;
    try {
      var snippet = SP.demo(JSON.stringify({ family: family, variant: variant }));
      var parsed = window.SeraPlotParseDemoInput ? window.SeraPlotParseDemoInput(snippet) : null;
      if (parsed && parsed.input) html = SP.call(family, JSON.stringify(parsed.input));
    } catch (e) { html = null; }
    BASE[key] = html;
    return html;
  }

  function chainFor(family, variant, names) {
    var html = baseHtml(family, variant);
    var chain = [], skipped = [];
    if (!html) return { html: null, chain: chain, skipped: names.slice() };
    names.forEach(function (name) {
      if (!hasFamily(name, family)) { skipped.push(name); return; }
      var args = ARGS[name] || {};
      try {
        html = SP.applyChartMethod(html, name, JSON.stringify(args));
        chain.push({ name: name, args: args });
      } catch (e) { skipped.push(name); }
    });
    return { html: html, chain: chain, skipped: skipped };
  }

  function chainText(family, chain) {
    return family + chain.map(function (c) { return "." + c.name + "(" + JSON.stringify(c.args) + ")"; }).join("");
  }

  function frameFor(html, height) {
    var f = document.createElement("iframe");
    f.className = "cm-ex-frame";
    f.setAttribute("sandbox", "allow-scripts");
    f.style.height = (height || 320) + "px";
    f.srcdoc = html + FIT;
    return f;
  }

  function parseValue(ty, raw) {
    var t = String(ty || "").toLowerCase();
    if (/^bool/.test(t)) return raw === true;
    if (typeof raw !== "string") return undefined;
    var s = raw.trim();
    if (s === "") return undefined;
    if (/^(int|i64|u64)/.test(t)) { var i = parseInt(s, 10); return isNaN(i) ? undefined : i; }
    if (/^float/.test(t)) { var f = parseFloat(s); return isNaN(f) ? undefined : f; }
    if (/^list\[(float|int)\]/.test(t)) {
      var nums = s.split(",").map(function (x) { return Number(x.trim()); }).filter(function (x) { return !isNaN(x); });
      return nums.length ? nums : undefined;
    }
    if (/^list\[str\]/.test(t)) {
      var strs = s.split(",").map(function (x) { return x.trim(); }).filter(Boolean);
      return strs.length ? strs : undefined;
    }
    if (/^dict/.test(t)) { try { return JSON.parse(s); } catch (e) { return undefined; } }
    return s;
  }

  function readArgs(card) {
    var args = {};
    card.querySelectorAll(".cm-ex-in").forEach(function (input) {
      var raw = input.type === "checkbox" ? input.checked : input.value;
      var v = parseValue(input.getAttribute("data-ty"), raw);
      if (v !== undefined) args[input.getAttribute("data-param")] = v;
    });
    return args;
  }

  function showValue(v) {
    if (Array.isArray(v)) return v.join(", ");
    if (v !== null && typeof v === "object") return JSON.stringify(v);
    return v == null ? "" : String(v);
  }

  function fillArgs(card) {
    var name = card.getAttribute("data-method");
    var args = ARGS[name] || {};
    card.querySelectorAll(".cm-ex-in").forEach(function (input) {
      if (input === document.activeElement) return;
      var v = args[input.getAttribute("data-param")];
      if (input.type === "checkbox") input.checked = v === true;
      else input.value = v === undefined ? "" : showValue(v);
    });
  }

  function cardsOf(name) {
    return Array.prototype.slice.call(document.querySelectorAll(".cm-card[data-method=\"" + name + "\"]"));
  }

  function allCards() {
    return Array.prototype.slice.call(document.querySelectorAll(".cm-card[data-method]")).filter(function (c) {
      return c.querySelector(".cm-ex-pick-in");
    });
  }

  function renderCardPreview(card) {
    var name = card.getAttribute("data-method");
    var body = card.querySelector("[data-ex-method]");
    var det = card.querySelector("details.cm-ex");
    if (!body || !det || !det.open) return;
    var fr = isFr();
    if (!LOADED || !fx().state().map) {
      body.innerHTML = "<p class=\"cm-ex-msg\">" + (fr ? "Mesure de la compatibilité…" : "Measuring compatibility…") + "</p>";
      return;
    }
    var family = TARGET && hasFamily(name, TARGET) ? TARGET : (defaultEntry(name) || {}).family;
    if (!family) {
      body.innerHTML = "<p class=\"cm-ex-msg\">" + (fr ? "Aucun graphique compatible." : "No compatible chart.") + "</p>";
      return;
    }
    var res = chainFor(family, firstVariant(family), [name]);
    if (!res.html) {
      body.innerHTML = "<p class=\"cm-ex-msg\">" + (fr ? "Rendu indisponible pour cette combinaison." : "Rendering unavailable for this combination.") + "</p>";
      return;
    }
    body.innerHTML = "<div class=\"cm-ex-cap\"><code>" + esc(chainText(family, res.chain)) + "</code></div>";
    body.appendChild(frameFor(res.html, 320));
  }

  function refreshOpenPreviews() {
    allCards().forEach(renderCardPreview);
  }

  function scheduleCard(card) {
    var name = card.getAttribute("data-method");
    clearTimeout(argTimers[name]);
    argTimers[name] = setTimeout(function () {
      cardsOf(name).forEach(renderCardPreview);
      if (SELECTED.indexOf(name) !== -1) scheduleComposer();
    }, 260);
  }

  function scheduleComposer() {
    clearTimeout(composerTimer);
    composerTimer = setTimeout(renderComposer, 180);
  }

  function setPickState(name, on) {
    document.querySelectorAll(".cm-ex-pick-in[data-method=\"" + name + "\"]").forEach(function (i) { i.checked = on; });
  }

  function toggleSelect(name, on) {
    var at = SELECTED.indexOf(name);
    if (on && at === -1) SELECTED.push(name);
    if (!on && at !== -1) SELECTED.splice(at, 1);
    setPickState(name, on);
    updateLauncher();
    scheduleComposer();
  }

  function applyFilter() {
    allCards().forEach(function (card) {
      var n = card.getAttribute("data-method");
      card.style.display = !TARGET || hasFamily(n, TARGET) ? "" : "none";
    });
    document.querySelectorAll(".cm-ex-target").forEach(function (s) { s.value = TARGET; });
    scheduleComposer();
  }

  function setTarget(value) {
    TARGET = value || "";
    applyFilter();
    refreshOpenPreviews();
  }

  function updateLauncher() {
    if (!launcher) return;
    var fr = isFr();
    launcher.textContent = (fr ? "✦ Composer" : "✦ Compose") + (SELECTED.length ? " · " + SELECTED.length : "");
  }

  function renderComposer() {
    if (!panel) return;
    var fr = isFr();
    var family = baseFamily();
    var res = chainFor(family, firstVariant(family), SELECTED);
    panel.querySelector(".cm-ex-count").textContent = SELECTED.length + (fr ? " méthode(s)" : " method(s)");
    var chips = panel.querySelector(".cm-ex-chips");
    chips.innerHTML = SELECTED.length ? SELECTED.map(function (n) {
      return "<span class=\"cm-ex-chip\"><code>" + esc(n) + "</code><button type=\"button\" data-remove=\"" + esc(n) + "\" aria-label=\"remove\">×</button></span>";
    }).join("") : "<span class=\"cm-ex-msg\">" + (fr ? "Coche « Ajouter au composeur » sur les cartes des méthodes." : "Tick “Add to composer” on the method cards.") + "</span>";
    var stage = panel.querySelector(".cm-ex-stage");
    stage.innerHTML = "";
    if (!res.html) {
      stage.innerHTML = "<p class=\"cm-ex-msg\">" + (fr ? "Rendu indisponible." : "Rendering unavailable.") + "</p>";
    } else {
      stage.appendChild(frameFor(res.html, 360));
    }
    panel.querySelector(".cm-ex-cap").innerHTML = "<code>" + esc(chainText(family, res.chain)) + "</code>";
    var skip = panel.querySelector(".cm-ex-skip");
    skip.textContent = res.skipped.length
      ? (fr ? "Ignorées pour ce graphique : " : "Skipped for this chart: ") + res.skipped.join(", ")
      : "";
    panel.querySelector(".cm-ex-title").textContent = (fr ? "Composeur · " : "Composer · ") + family;
  }

  function createPanel() {
    panel = document.createElement("div");
    panel.className = "cm-ex-panel";
    panel.style.display = "none";
    panel.innerHTML =
      "<div class=\"cm-ex-panel-head\">" +
        "<span class=\"cm-ex-grip\">⠿</span>" +
        "<span class=\"cm-ex-title\"></span>" +
        "<span class=\"cm-ex-count\"></span>" +
        "<button type=\"button\" class=\"cm-ex-clear\"></button>" +
        "<button type=\"button\" class=\"cm-ex-min\" aria-label=\"minimize\">–</button>" +
        "<button type=\"button\" class=\"cm-ex-close\" aria-label=\"close\">×</button>" +
      "</div>" +
      "<div class=\"cm-ex-panel-body\">" +
        "<div class=\"cm-ex-chips\"></div>" +
        "<div class=\"cm-ex-cap\"></div>" +
        "<div class=\"cm-ex-stage\"></div>" +
        "<div class=\"cm-ex-skip\"></div>" +
      "</div>";
    document.body.appendChild(panel);
    panel.querySelector(".cm-ex-clear").textContent = isFr() ? "Tout retirer" : "Clear all";
    panel.querySelector(".cm-ex-min").addEventListener("click", function () {
      isMin = !isMin;
      panel.querySelector(".cm-ex-panel-body").style.display = isMin ? "none" : "";
    });
    panel.querySelector(".cm-ex-close").addEventListener("click", togglePanel);
    panel.querySelector(".cm-ex-clear").addEventListener("click", function () {
      SELECTED.slice().forEach(function (n) { toggleSelect(n, false); });
    });
    panel.querySelector(".cm-ex-chips").addEventListener("click", function (e) {
      var b = e.target.closest("button[data-remove]");
      if (b) toggleSelect(b.getAttribute("data-remove"), false);
    });
    makeDraggable(panel, panel.querySelector(".cm-ex-panel-head"));
  }

  function makeDraggable(el, handle) {
    var drag = null;
    handle.addEventListener("pointerdown", function (e) {
      if (e.target.closest("button")) return;
      var r = el.getBoundingClientRect();
      drag = { dx: e.clientX - r.left, dy: e.clientY - r.top };
      el.style.left = r.left + "px";
      el.style.top = r.top + "px";
      el.style.bottom = "auto";
      el.style.right = "auto";
      el.style.transform = "none";
      handle.setPointerCapture(e.pointerId);
    });
    handle.addEventListener("pointermove", function (e) {
      if (!drag) return;
      var x = Math.min(Math.max(0, e.clientX - drag.dx), window.innerWidth - 120);
      var y = Math.min(Math.max(0, e.clientY - drag.dy), window.innerHeight - 40);
      el.style.left = x + "px";
      el.style.top = y + "px";
    });
    handle.addEventListener("pointerup", function () { drag = null; });
    handle.addEventListener("pointercancel", function () { drag = null; });
  }

  function createLauncher() {
    launcher = document.createElement("button");
    launcher.type = "button";
    launcher.className = "cm-ex-launch";
    document.body.appendChild(launcher);
    launcher.addEventListener("click", togglePanel);
    updateLauncher();
  }

  function togglePanel() {
    isOpen = !isOpen;
    if (!panel) createPanel();
    panel.style.display = isOpen ? "" : "none";
    if (isOpen) renderComposer();
  }

  function clone(v) { return JSON.parse(JSON.stringify(v)); }

  function defaultsOf(name) {
    if (DEFAULTS[name] === undefined) {
      var def = defaultEntry(name);
      DEFAULTS[name] = def && def.args ? clone(def.args) : {};
    }
    return clone(DEFAULTS[name]);
  }

  function resetArgs(name) {
    ARGS[name] = defaultsOf(name);
    var cards = cardsOf(name);
    cards.forEach(fillArgs);
    if (cards.length) scheduleCard(cards[0]);
  }

  function onMapReady() {
    allCards().forEach(function (card) {
      var name = card.getAttribute("data-method");
      if (ARGS[name] === undefined) ARGS[name] = defaultsOf(name);
      fillArgs(card);
    });
    applyFilter();
    refreshOpenPreviews();
  }

  function mountBar(el) {
    var fr = isFr();
    el.innerHTML =
      "<div class=\"cm-ex-bar\">" +
        "<label class=\"cm-ex-label\">" + (fr ? "Graphique cible" : "Target chart") +
        " <select class=\"cm-ex-target\"><option value=\"\">" + (fr ? "Toutes les méthodes" : "All methods") + "</option></select></label>" +
        "<span class=\"cm-ex-status\"></span>" +
        "<button type=\"button\" class=\"cm-ex-open\">" + (fr ? "Ouvrir le composeur" : "Open composer") + "</button>" +
      "</div>";
    el.querySelector(".cm-ex-open").addEventListener("click", togglePanel);
    var sel = el.querySelector(".cm-ex-target");
    families().forEach(function (f) {
      var o = document.createElement("option");
      o.value = f;
      o.textContent = f;
      sel.appendChild(o);
    });
    sel.value = TARGET;
  }

  function wire() {
    document.addEventListener("change", function (e) {
      var t = e.target;
      if (t.classList && t.classList.contains("cm-ex-target")) setTarget(t.value);
      else if (t.classList && t.classList.contains("cm-ex-pick-in")) toggleSelect(t.getAttribute("data-method"), t.checked);
      else if (t.classList && t.classList.contains("cm-ex-in")) argChanged(t);
    });
    document.addEventListener("input", function (e) {
      var t = e.target;
      if (t.classList && t.classList.contains("cm-ex-in") && t.type !== "checkbox") argChanged(t);
    });
    document.addEventListener("click", function (e) {
      var b = e.target.closest && e.target.closest(".cm-ex-reset");
      if (b) resetArgs(b.getAttribute("data-method"));
    });
    window.addEventListener("message", function (e) {
      if (!e.data || typeof e.data.sp_h !== "number") return;
      document.querySelectorAll("iframe.cm-ex-frame").forEach(function (f) {
        if (f.contentWindow === e.source) f.style.height = Math.min(Math.max(e.data.sp_h + 6, 220), 900) + "px";
      });
    });
    document.addEventListener("toggle", function (e) {
      var d = e.target;
      if (!d || d.tagName !== "DETAILS" || !d.classList.contains("cm-ex") || !d.open) return;
      renderCardPreview(d.closest(".cm-card"));
    }, true);
  }

  function argChanged(input) {
    var card = input.closest(".cm-card");
    if (!card) return;
    var name = card.getAttribute("data-method");
    ARGS[name] = readArgs(card);
    cardsOf(name).forEach(function (c) { if (c !== card) fillArgs(c); });
    scheduleCard(card);
  }

  function boot() {
    var bars = document.querySelectorAll("[data-sp-method-explorer]");
    if (!bars.length) return;
    wire();
    createLauncher();
    bars.forEach(mountBar);
    load(function (sp) {
      if (!sp) {
        document.querySelectorAll(".cm-ex-status").forEach(function (s) { s.textContent = "WebAssembly unavailable"; });
        return;
      }
      document.querySelectorAll(".cm-ex-target").forEach(function (s) {
        s.innerHTML = "<option value=\"\">" + (isFr() ? "Toutes les méthodes" : "All methods") + "</option>" +
          families().map(function (f) { return "<option value=\"" + esc(f) + "\">" + esc(f) + "</option>"; }).join("");
        s.value = TARGET;
      });
      fx().request(function (st) {
        document.querySelectorAll(".cm-ex-status").forEach(function (s) {
          s.textContent = st.map ? "" : (isFr() ? "Mesure de la compatibilité… " : "Measuring compatibility… ") + st.done + " / " + st.total;
        });
        if (st.map && !ready) {
          ready = true;
          onMapReady();
        }
      });
    });
  }

  var ready = false;

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", boot);
  } else {
    boot();
  }
})();
