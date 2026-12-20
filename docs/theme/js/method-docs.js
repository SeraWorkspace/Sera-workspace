(function () {
  function esc(s) {
    return String(s == null ? "" : s)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function reg() {
    return window.SeraPlotMethodRegistry || { docs: [] };
  }

  function elemLang(el) {
    return el.closest && el.closest(".lang-fr") ? "fr" : "en";
  }

  function byName(a, b) {
    return String(a.name || "").localeCompare(String(b.name || ""));
  }

  function textFor(d, l) {
    return l === "fr" ? (d.fr || d.en || "") : (d.en || d.fr || "");
  }

  function paramTextFor(p, l) {
    return l === "fr" ? (p.fr || p.en || "") : (p.en || p.fr || "");
  }

  function attrList(el, name) {
    return (el.getAttribute(name) || "")
      .split(",")
      .map(function (s) { return s.trim(); })
      .filter(Boolean);
  }

  function docsFor(el) {
    var r = reg();
    var files = attrList(el, "data-file");
    var names = attrList(el, "data-names");
    return (r.docs || []).filter(function (d) {
      if (files.length && files.indexOf(d.file) === -1) return false;
      if (names.length && names.indexOf(d.name) === -1) return false;
      return true;
    }).sort(byName);
  }

  function signature(d) {
    var params = (d.params || []).map(function (p) { return p.name; }).join(", ");
    return d.name + "(" + params + ")";
  }

  var DEFAULT_RE = /(^|[.;)]\s*)(?:Default|Défaut|Defaut)\s*:?\s+(.+?)\.?\s*$/;
  var CHOICE_RE = /'([^']+)'/g;

  function splitDefault(text) {
    var m = DEFAULT_RE.exec(text);
    if (!m) return { text: text, def: "" };
    return { text: text.slice(0, m.index + m[1].length).trim(), def: m[2] };
  }

  function choicesOf(p) {
    if (!/^str/i.test(String(p.ty || ""))) return [];
    var seen = {}, out = [], m;
    CHOICE_RE.lastIndex = 0;
    while ((m = CHOICE_RE.exec(p.en || ""))) {
      if (!seen[m[1]]) { seen[m[1]] = true; out.push(m[1]); }
    }
    return out.length > 1 ? out : [];
  }

  var HINTS = [
    [/^bool/, ""],
    [/^list\[/, "a, b, c"],
    [/^dict/, "{\"key\": \"value\"}"],
    [/^(int|i64|u64)/, "0"],
    [/^float/, "0.0"]
  ];

  function hintFor(ty, def) {
    if (def) return def;
    var t = String(ty || "").toLowerCase();
    var hit = HINTS.filter(function (h) { return h[0].test(t); })[0];
    return hit ? hit[1] : "";
  }

  function paramInput(d, p, l) {
    var ty = String(p.ty || "").toLowerCase();
    var split = splitDefault(paramTextFor(p, l));
    var attrs = " class=\"cm-ex-in\" data-param=\"" + esc(p.name) + "\" data-ty=\"" + esc(p.ty) + "\"";
    if (/^bool/.test(ty)) return "<input type=\"checkbox\"" + attrs + ">";
    var num = /^(int|float|i64|u64)/.test(ty);
    var choices = choicesOf(p);
    var listId = choices.length ? "cm-ex-dl-" + l + "-" + d.name + "-" + p.name : "";
    return "<input type=\"" + (num ? "number" : "text") + "\" step=\"any\"" + attrs +
      " placeholder=\"" + esc(hintFor(ty, split.def)) + "\"" +
      (listId ? " list=\"" + esc(listId) + "\"" : "") + ">" +
      (listId ? "<datalist id=\"" + esc(listId) + "\">" + choices.map(function (c) {
        return "<option value=\"" + esc(c) + "\">";
      }).join("") + "</datalist>" : "");
  }

  function renderParams(d, l) {
    var params = d.params || [];
    if (!params.length) return "";
    return "<div class=\"cm-params\">" + params.map(function (p) {
      var split = splitDefault(paramTextFor(p, l));
      return "<div class=\"cm-param\"><code>" + esc(p.name) + "</code>" +
        "<span class=\"cm-param-ty\">" + esc(p.ty) + "</span>" +
        "<span class=\"cm-param-desc\">" + esc(split.text) + "</span>" +
        (split.def ? "<span class=\"cm-param-def\" title=\"" + (l === "fr" ? "Défaut" : "Default") + "\">= " + esc(split.def) + "</span>" : "") +
        "</div>";
    }).join("") + "</div>";
  }

  function renderConfig(d, l) {
    var params = d.params || [];
    if (!params.length) return "";
    return "<details class=\"cm-ex-cfg\"><summary>" +
      "<span>" + (l === "fr" ? "Configurer les paramètres" : "Configure parameters") + "</span>" +
      "<span class=\"cm-ex-cfg-count\">" + params.length + "</span></summary>" +
      "<div class=\"cm-ex-grid\">" + params.map(function (p) {
        return "<label class=\"cm-ex-field\" title=\"" + esc(splitDefault(paramTextFor(p, l)).text) + "\">" +
          "<span class=\"cm-ex-field-head\"><code>" + esc(p.name) + "</code><span class=\"cm-param-ty\">" + esc(p.ty) + "</span></span>" +
          paramInput(d, p, l) + "</label>";
      }).join("") + "</div>" +
      "<div class=\"cm-ex-cfg-foot\"><button type=\"button\" class=\"cm-ex-reset\" data-method=\"" + esc(d.name) + "\">" +
      (l === "fr" ? "Réinitialiser" : "Reset") + "</button></div></details>";
  }

  function renderAliases(d) {
    return (d.aliases || []).map(function (a) {
      return "<span class=\"cm-tag cm-tag-alias\">" + esc(a) + "</span>";
    }).join("");
  }

  function renderEffectsBadge(d) {
    var fx = window.SeraPlotMethodEffects;
    if (d.category !== "chart_method" || !fx) return "";
    return fx.badge(d.name);
  }

  function renderNotebookButton(d, l) {
    var nb = window.SeraPlotMethodNotebooks;
    if (d.category !== "chart_method" || !nb) return "";
    return nb.button(d.name, l);
  }

  function renderActions(d, l) {
    var inner = renderNotebookButton(d, l) + renderEffectsBadge(d);
    return inner ? "<span class=\"cm-actions\">" + inner + "</span>" : "";
  }

  function renderExplorerFoot(d, l) {
    if (d.category !== "chart_method") return "";
    return "<div class=\"cm-ex-foot\"><label class=\"cm-ex-pick\"><input type=\"checkbox\" class=\"cm-ex-pick-in\" data-method=\"" + esc(d.name) + "\">" +
      "<span>" + (l === "fr" ? "Ajouter au composeur" : "Add to composer") + "</span></label></div>" +
      "<details class=\"cm-ex\"><summary>" + (l === "fr" ? "Voir le graphique avec cette méthode" : "See the chart with this method") + "</summary>" +
      renderConfig(d, l) +
      "<div class=\"cm-ex-body\" data-ex-method=\"" + esc(d.name) + "\"></div></details>";
  }

  function renderCard(d, l, explorer) {
    return "<div class=\"cm-card\" data-method=\"" + esc(d.name) + "\">" +
      "<div class=\"cm-name\"><code class=\"cm-fn\">" + esc(signature(d)) + "</code>" + renderAliases(d) + renderActions(d, l) + "</div>" +
      "<div class=\"cm-desc\">" + esc(textFor(d, l)) + "</div>" +
      renderParams(d, l) +
      (explorer ? renderExplorerFoot(d, l) : "") +
      "</div>";
  }

  function renderTable(el, l) {
    var rows = docsFor(el);
    var explorer = el.getAttribute("data-explorer") === "true";
    if (!rows.length) {
      el.innerHTML = "<p class=\"cm-desc\">" + (l === "fr" ? "Aucune methode enregistree pour cette page." : "No registered method for this page.") + "</p>";
      return;
    }
    el.innerHTML = rows.map(function (d) { return renderCard(d, l, explorer); }).join("");
  }

  var MODULE_ORDER = ["license", "streaming", "anomaly", "alerts", "bookmarks", "remote", "rate_limit", "history", "health", "secure", "report", "studio"];

  var MODULE_LABELS = {
    license: { en: "Licensing", fr: "Licence" },
    streaming: { en: "Streaming", fr: "Streaming" },
    anomaly: { en: "Anomaly detection", fr: "Détection d'anomalies" },
    alerts: { en: "Alerts", fr: "Alertes" },
    bookmarks: { en: "Bookmarks", fr: "Repères" },
    remote: { en: "Remote push", fr: "Push distant" },
    rate_limit: { en: "Rate limiting", fr: "Limitation de débit" },
    history: { en: "History & reports", fr: "Historique & rapports" },
    health: { en: "Health & metrics", fr: "Santé & métriques" },
    secure: { en: "Sera Secure", fr: "Sera Secure" },
    report: { en: "SeraReport (PDF)", fr: "SeraReport (PDF)" },
    studio: { en: "SeraStudio (GIF)", fr: "SeraStudio (GIF)" }
  };

  function moduleLabel(mod, l) {
    var e = MODULE_LABELS[mod];
    if (!e) return mod;
    return l === "fr" ? e.fr : e.en;
  }

  function groupByModule(rows) {
    var groups = {};
    var order = [];
    rows.forEach(function (d) {
      var m = d.module || "";
      if (!groups[m]) {
        groups[m] = [];
        order.push(m);
      }
      groups[m].push(d);
    });
    order.sort(function (a, b) {
      var ia = MODULE_ORDER.indexOf(a);
      var ib = MODULE_ORDER.indexOf(b);
      if (ia === -1 && ib === -1) return a.localeCompare(b);
      if (ia === -1) return 1;
      if (ib === -1) return -1;
      return ia - ib;
    });
    return { groups: groups, order: order };
  }

  function ensureSpTab() {
    if (window.spTab) return;
    window.spTab = function (g, id, btn) {
      var r = document.getElementById(g);
      if (!r) return;
      r.querySelectorAll(".sp-tc").forEach(function (e) { e.classList.remove("sp-on"); });
      r.querySelectorAll(".sp-tb").forEach(function (b) { b.classList.remove("sp-act"); });
      var p = document.getElementById(id);
      if (p) p.classList.add("sp-on");
      btn.classList.add("sp-act");
      if (window.hljs && p) {
        p.querySelectorAll("code").forEach(function (c) {
          try { (hljs.highlightElement || hljs.highlightBlock).call(hljs, c); } catch (err) {}
        });
      }
    };
  }

  var groupSeq = 0;

  function renderGroupedTable(el, l) {
    var rows = docsFor(el);
    if (!rows.length) {
      el.innerHTML = "<p class=\"cm-desc\">" + (l === "fr" ? "Aucune methode enregistree pour cette page." : "No registered method for this page.") + "</p>";
      return;
    }
    if (!rows.some(function (d) { return d.module; })) {
      renderTable(el, l);
      return;
    }
    ensureSpTab();
    var g = groupByModule(rows);
    var gid = "sp-modnav-" + (l === "fr" ? "fr" : "en") + "-" + (groupSeq++);
    var allId = gid + "-all";
    var btns = ["<button class=\"sp-tb sp-act\" onclick=\"spTab('" + gid + "','" + allId + "',this)\">" +
      (l === "fr" ? "Tout" : "All") + " <span class=\"cm-modcount\">" + rows.length + "</span></button>"];
    var panels = ["<div id=\"" + allId + "\" class=\"sp-tc sp-on\">" + rows.map(function (d) { return renderCard(d, l); }).join("") + "</div>"];
    g.order.forEach(function (mod, i) {
      var pid = gid + "-m" + i;
      var label = mod ? moduleLabel(mod, l) : (l === "fr" ? "Autres" : "Other");
      btns.push("<button class=\"sp-tb\" onclick=\"spTab('" + gid + "','" + pid + "',this)\">" +
        esc(label) + " <span class=\"cm-modcount\">" + g.groups[mod].length + "</span></button>");
      panels.push("<div id=\"" + pid + "\" class=\"sp-tc\">" + g.groups[mod].map(function (d) { return renderCard(d, l); }).join("") + "</div>");
    });
    el.innerHTML = "<div class=\"sp-tabs cm-modnav\" id=\"" + gid + "\">" +
      "<div class=\"sp-tab-btns\">" + btns.join("") + "</div>" +
      panels.join("") +
      "</div>";
  }

  function render(root) {
    (root || document).querySelectorAll("[data-sp-registry-table]").forEach(function (el) {
      var l = elemLang(el);
      if (el.getAttribute("data-group-by") === "module") {
        renderGroupedTable(el, l);
      } else {
        renderTable(el, l);
      }
    });
    if (window.SeraPlotMethodNotebooks) window.SeraPlotMethodNotebooks.scan(root);
  }

  document.addEventListener("DOMContentLoaded", function () {
    render(document);
  });
  window.SeraPlotRenderMethodRegistry = render;
})();
