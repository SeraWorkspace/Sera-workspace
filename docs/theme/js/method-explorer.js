(function () {
  var SP = null;
  var RAW = {};
  var DIM = 380;

  function esc(s) {
    return String(s == null ? "" : s)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function fx() { return window.SeraPlotMethodEffects; }

  function isFr(el) { return !!(el && el.closest && el.closest(".lang-fr")); }

  function scopeOf(el) { return (el.closest && el.closest(".lang-en, .lang-fr")) || document; }

  function load(cb) {
    if (SP) return cb(SP);
    var tries = 0;
    (function tick() {
      var sp = window.SeraplotWASM;
      if (sp && sp.__ready) {
        SP = sp;
        try { RAW = JSON.parse(sp.chartVariants()) || {}; } catch (e) { RAW = {}; }
        return cb(SP);
      }
      if (++tries > 200) return cb(null);
      setTimeout(tick, 150);
    })();
  }

  function families() {
    return Object.keys(RAW).sort();
  }

  function firstVariant(family) {
    var keys = fx().variantKeysOf(RAW[family]);
    return keys[0] || "basic";
  }

  function hasFamily(name, family) {
    return fx().entries(name).some(function (e) { return e.family === family; });
  }

  function pickEntry(name, family, variant) {
    var list = fx().entries(name).filter(function (e) { return e.family === family; });
    var exact = list.filter(function (e) { return e.variant === variant; })[0];
    return exact || list[0] || null;
  }

  function buildChain(family, variant, names) {
    var snippet = SP.demo(JSON.stringify({ family: family, variant: variant }));
    var parsed = window.SeraPlotParseDemoInput ? window.SeraPlotParseDemoInput(snippet) : null;
    if (!parsed || !parsed.input) return null;
    var html = SP.call(family, JSON.stringify(parsed.input));
    var chain = [];
    names.forEach(function (name) {
      var entry = pickEntry(name, family, variant);
      if (!entry) return;
      var args = entry.args || {};
      html = SP.applyChartMethod(html, name, JSON.stringify(args));
      chain.push({ name: name, args: args });
    });
    return { html: html, chain: chain };
  }

  function chainText(family, chain) {
    return family + chain.map(function (c) { return "." + c.name + "(" + JSON.stringify(c.args) + ")"; }).join("");
  }

  function frameFor(html) {
    var f = document.createElement("iframe");
    f.className = "cm-ex-frame";
    f.setAttribute("sandbox", "allow-scripts");
    f.style.height = DIM + "px";
    f.srcdoc = html;
    return f;
  }

  function safeChain(family, variant, names) {
    try { return buildChain(family, variant, names); } catch (e) { return null; }
  }

  function onceMapReady(fn) {
    var done = false, off = null;
    off = fx().request(function (st) {
      if (done || !st.map) return;
      done = true;
      if (off) off();
      fn();
    });
    if (done && off) off();
  }

  function targetOf(el) {
    var ex = scopeOf(el).querySelector("[data-sp-method-explorer] .cm-ex-target");
    return ex ? ex.value : "";
  }

  function renderCardPreview(body) {
    var fr = isFr(body);
    var name = body.getAttribute("data-ex-method");
    var target = targetOf(body);
    var list = fx().entries(name);
    if (!list.length) {
      body.innerHTML = "<p class=\"cm-ex-msg\">" + (fr ? "Aucun graphique compatible." : "No compatible chart.") + "</p>";
      return;
    }
    var pick = list.filter(function (e) { return e.family === target; })[0] || list[0];
    var built = safeChain(pick.family, pick.variant, [name]);
    if (!built || !built.html) {
      body.innerHTML = "<p class=\"cm-ex-msg\">" + (fr ? "Rendu indisponible pour cette combinaison." : "Rendering unavailable for this combination.") + "</p>";
      return;
    }
    body.innerHTML = "<div class=\"cm-ex-cap\"><code>" + esc(chainText(pick.family, built.chain)) + "</code></div>";
    body.appendChild(frameFor(built.html));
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

  function baseFamily(ctx) {
    return ctx.select.value || bestFamily();
  }

  function renderLive(ctx) {
    var fr = ctx.fr;
    var checked = ctx.labels.filter(function (l) { return l.input.checked; }).map(function (l) { return l.name; });
    var family = baseFamily(ctx);
    var built = safeChain(family, firstVariant(family), checked);
    ctx.live.innerHTML = "";
    if (!built || !built.html) {
      ctx.live.innerHTML = "<p class=\"cm-ex-msg\">" + (fr ? "Rendu indisponible pour cette combinaison." : "Rendering unavailable for this combination.") + "</p>";
      return;
    }
    var caption = built.chain.length
      ? chainText(family, built.chain)
      : family + (fr ? "  (graphique de base)" : "  (base chart)");
    ctx.live.innerHTML = "<div class=\"cm-ex-cap\"><code>" + esc(caption) + "</code></div>";
    ctx.live.appendChild(frameFor(built.html));
  }

  function applyFilter(ctx) {
    var target = ctx.select.value;
    var base = baseFamily(ctx);
    ctx.cards.forEach(function (card) {
      var n = card.getAttribute("data-method");
      card.style.display = !target || hasFamily(n, target) ? "" : "none";
    });
    ctx.labels.forEach(function (l) {
      var ok = hasFamily(l.name, base);
      l.label.style.display = !target || ok ? "" : "none";
      l.input.disabled = !ok;
      if (!ok) l.input.checked = false;
    });
    renderLive(ctx);
  }

  function statusText(ctx, st) {
    if (st.map) return "";
    var pct = st.total ? st.done + " / " + st.total : "";
    return (ctx.fr ? "Mesure de la compatibilité… " : "Measuring compatibility… ") + pct;
  }

  function mount(el) {
    var fr = isFr(el);
    var scope = scopeOf(el);
    var cards = Array.prototype.slice.call(scope.querySelectorAll(".cm-card[data-method]"));
    var names = [];
    cards.forEach(function (c) {
      var n = c.getAttribute("data-method");
      if (names.indexOf(n) === -1) names.push(n);
    });
    el.innerHTML =
      "<div class=\"cm-ex-bar\">" +
        "<label class=\"cm-ex-label\">" + (fr ? "Graphique cible" : "Target chart") +
        " <select class=\"cm-ex-target\"><option value=\"\">" + (fr ? "Toutes les méthodes" : "All methods") + "</option></select></label>" +
        "<span class=\"cm-ex-status\"></span>" +
      "</div>" +
      "<details class=\"cm-ex-menu\"><summary>" + (fr ? "Composer un graphique avec plusieurs méthodes" : "Compose a chart with several methods") + "</summary>" +
        "<div class=\"cm-ex-checks\"></div>" +
        "<div class=\"cm-ex-live\"></div>" +
      "</details>";
    var ctx = {
      fr: fr,
      cards: cards,
      select: el.querySelector(".cm-ex-target"),
      status: el.querySelector(".cm-ex-status"),
      checks: el.querySelector(".cm-ex-checks"),
      live: el.querySelector(".cm-ex-live"),
      labels: []
    };
    load(function (sp) {
      if (!sp) {
        ctx.status.textContent = fr ? "Moteur WebAssembly indisponible." : "WebAssembly engine unavailable.";
        return;
      }
      families().forEach(function (f) {
        var o = document.createElement("option");
        o.value = f;
        o.textContent = f;
        ctx.select.appendChild(o);
      });
      names.forEach(function (n) {
        var label = document.createElement("label");
        label.className = "cm-ex-check";
        var input = document.createElement("input");
        input.type = "checkbox";
        label.appendChild(input);
        label.appendChild(document.createTextNode(" " + n));
        ctx.checks.appendChild(label);
        ctx.labels.push({ name: n, label: label, input: input });
      });
      ctx.select.addEventListener("change", function () { applyFilter(ctx); });
      ctx.checks.addEventListener("change", function () { renderLive(ctx); });
      fx().request(function (st) {
        ctx.status.textContent = statusText(ctx, st);
        if (st.map) applyFilter(ctx);
      });
    });
  }

  document.addEventListener("toggle", function (e) {
    var d = e.target;
    if (!d || d.tagName !== "DETAILS" || !d.open || !d.classList.contains("cm-ex")) return;
    var body = d.querySelector("[data-ex-method]");
    if (!body || body.getAttribute("data-ex-done")) return;
    body.setAttribute("data-ex-done", "1");
    body.innerHTML = "<p class=\"cm-ex-msg\">" + (isFr(body) ? "Chargement…" : "Loading…") + "</p>";
    load(function (sp) {
      if (!sp) return;
      onceMapReady(function () { renderCardPreview(body); });
    });
  }, true);

  function boot() {
    document.querySelectorAll("[data-sp-method-explorer]").forEach(mount);
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", boot);
  } else {
    boot();
  }
})();
