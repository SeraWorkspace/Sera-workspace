(function () {
  var SOURCE = {
    owner: "SeraWorkspace",
    repo: "notebook-sera",
    branch: "main",
    folder: "methods",
    prefix: "notebook_",
    ext: ".ipynb"
  };
  var CACHE_KEY = "sp-nb-index-v1";
  var CACHE_TTL = 10 * 60 * 1000;
  var MODAL_ID = "sp-nb-modal";
  var FIT = "<style>html,body{margin:0}body{display:flow-root}svg{max-width:100%;height:auto}</style>" +
    "<script>(function(){var last=0;function h(){var b=document.body;if(!b)return;" +
    "var v=Math.ceil(Math.max(b.scrollHeight,b.getBoundingClientRect().height));" +
    "if(v&&v!==last){last=v;parent.postMessage({sp_nb_h:v},\"*\")}}" +
    "addEventListener(\"load\",h);addEventListener(\"resize\",h);" +
    "if(window.ResizeObserver)new ResizeObserver(h).observe(document.body);" +
    "setTimeout(h,250);setTimeout(h,1000);setTimeout(h,2500);})();</script>";

  var TEXT = {
    en: {
      button: "Notebook",
      loading: "Loading notebook…",
      failed: "This notebook could not be loaded.",
      github: "Open on GitHub",
      colab: "Open in Colab",
      cells: " cells",
      close: "Close"
    },
    fr: {
      button: "Notebook",
      loading: "Chargement du notebook…",
      failed: "Impossible de charger ce notebook.",
      github: "Ouvrir sur GitHub",
      colab: "Ouvrir dans Colab",
      cells: " cellules",
      close: "Fermer"
    }
  };

  function t(l) { return TEXT[l === "fr" ? "fr" : "en"]; }

  function esc(s) {
    return String(s == null ? "" : s)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  var GROUPS = {
    no_axes: ["no_x_axis", "no_y_axis"],
    show_grid: ["grid_x", "grid_y", "sparse_grid", "hide_grid", "gridlines"],
    legend: ["legend_position", "show_legend", "no_legend", "legend_offset"],
    title: ["title_size", "title_offset", "no_title", "show_title"],
    axis_label_angle: ["y_labels_rotation"],
    size: ["width_px", "height_px", "scale"],
    palette: ["color_hex", "set_opacity", "set_font_size"],
    export_png: ["export_svg", "save", "to_svg", "png_button", "export_button"],
    crosshair: ["zoom", "no_hover", "hover", "no_select"],
    lasso: ["select"],
    config: ["reset_config"],
    config_aliases: ["save_config", "load_config"],
    bind_colors: ["clear_color_bindings"],
    set_global_background: ["reset_global_background"],
    theme: ["themes", "reset_theme", "set_theme"]
  };

  var NOTEBOOK_OF = Object.keys(GROUPS).reduce(function (acc, notebook) {
    GROUPS[notebook].forEach(function (member) { acc[member] = notebook; });
    return acc;
  }, {});

  function notebookOf(name) { return NOTEBOOK_OF[name] || name; }

  function fileOf(name) { return SOURCE.prefix + notebookOf(name) + SOURCE.ext; }

  function pathOf(name) { return SOURCE.folder + "/" + fileOf(name); }

  var URLS = {
    raw: function (name) {
      return "https://raw.githubusercontent.com/" + SOURCE.owner + "/" + SOURCE.repo + "/" + SOURCE.branch + "/" + pathOf(name);
    },
    github: function (name) {
      return "https://github.com/" + SOURCE.owner + "/" + SOURCE.repo + "/blob/" + SOURCE.branch + "/" + pathOf(name);
    },
    colab: function (name) {
      return "https://colab.research.google.com/github/" + SOURCE.owner + "/" + SOURCE.repo + "/blob/" + SOURCE.branch + "/" + pathOf(name);
    },
    listing: function () {
      return "https://api.github.com/repos/" + SOURCE.owner + "/" + SOURCE.repo + "/contents/" + SOURCE.folder + "?ref=" + SOURCE.branch;
    }
  };

  var NAME_RE = new RegExp("^" + SOURCE.prefix + "(.+)\\" + SOURCE.ext + "$");

  function namesFromListing(entries) {
    var names = {};
    (entries || []).forEach(function (e) {
      var m = e && e.type === "file" && NAME_RE.exec(e.name || "");
      if (m) names[m[1]] = true;
    });
    return names;
  }

  function readCache() {
    try {
      var c = JSON.parse(sessionStorage.getItem(CACHE_KEY) || "null");
      return c && Date.now() - c.at < CACHE_TTL ? c.names : null;
    } catch (e) { return null; }
  }

  function writeCache(names) {
    try { sessionStorage.setItem(CACHE_KEY, JSON.stringify({ at: Date.now(), names: names })); } catch (e) {}
  }

  var INDEX = { names: readCache(), state: null, waiting: [], probes: {} };

  function settleIndex(names) {
    INDEX.names = names;
    INDEX.state = "done";
    INDEX.waiting.splice(0).forEach(function (cb) { cb(); });
  }

  function withIndex(cb) {
    if (INDEX.names || INDEX.state === "done") return cb();
    INDEX.waiting.push(cb);
    if (INDEX.state) return;
    INDEX.state = "loading";
    fetch(URLS.listing(), { headers: { Accept: "application/vnd.github+json" } })
      .then(function (r) { return r.ok ? r.json() : Promise.reject(r.status); })
      .then(function (entries) {
        var names = namesFromListing(entries);
        writeCache(names);
        settleIndex(names);
      })
      .catch(function () { settleIndex(null); });
  }

  function probe(name, cb) {
    var key = notebookOf(name);
    var p = INDEX.probes[key];
    if (!p) {
      p = INDEX.probes[key] = fetch(URLS.raw(name), { method: "HEAD" })
        .then(function (r) { return r.ok; })
        .catch(function () { return false; });
    }
    p.then(cb);
  }

  var RESOLVERS = [
    function (name, cb) { return INDEX.names ? (cb(!!INDEX.names[notebookOf(name)]), true) : false; },
    function (name, cb) { probe(name, cb); return true; }
  ];

  function availability(name, cb) {
    withIndex(function () {
      RESOLVERS.some(function (r) { return r(name, cb); });
    });
  }

  function reveal(btn) {
    if (btn.getAttribute("data-nb-checked")) return;
    btn.setAttribute("data-nb-checked", "1");
    availability(btn.getAttribute("data-nb-method"), function (ok) {
      btn.hidden = !ok;
    });
  }

  function buttonsIn(el) {
    return Array.prototype.slice.call(el.querySelectorAll(".cm-nb-btn[data-nb-method]"));
  }

  function anchorOf(btn) {
    return btn.closest(".cm-card") || btn.parentNode;
  }

  var observer = "IntersectionObserver" in window ? new IntersectionObserver(function (items) {
    items.forEach(function (it) {
      if (!it.isIntersecting) return;
      observer.unobserve(it.target);
      buttonsIn(it.target).forEach(reveal);
    });
  }, { rootMargin: "200px" }) : null;

  function scan(root) {
    buttonsIn(root || document).forEach(function (btn) {
      if (btn.getAttribute("data-nb-checked")) return;
      if (observer) observer.observe(anchorOf(btn));
      else reveal(btn);
    });
  }

  function safeUrl(u) {
    var s = String(u || "").trim();
    return /^(javascript|vbscript):/i.test(s) || /^data:(?!image\/)/i.test(s) ? "#" : s;
  }

  var INLINE = [
    [/!\[([^\]]*)\]\(([^)\s]+)\)/g, function (_, alt, src) { return "<img alt=\"" + alt + "\" src=\"" + safeUrl(src) + "\">"; }],
    [/\[([^\]]+)\]\(([^)\s]+)\)/g, function (_, txt, href) { return "<a href=\"" + safeUrl(href) + "\" target=\"_blank\" rel=\"noopener\">" + txt + "</a>"; }],
    [/\*\*([^*]+)\*\*/g, function (_, x) { return "<strong>" + x + "</strong>"; }],
    [/(^|[^*\w])\*([^*\s][^*]*?)\*(?!\w)/g, function (_, pre, x) { return pre + "<em>" + x + "</em>"; }],
    [/(^|[^\w])_([^_\s][^_]*?)_(?!\w)/g, function (_, pre, x) { return pre + "<em>" + x + "</em>"; }]
  ];

  function inline(text) {
    var codes = [];
    var src = String(text).replace(/`([^`]+)`/g, function (_, c) {
      codes.push(c);
      return "\u0000" + (codes.length - 1) + "\u0000";
    });
    return INLINE.reduce(function (acc, rule) { return acc.replace(rule[0], rule[1]); }, esc(src))
      .replace(/\u0000(\d+)\u0000/g, function (_, i) { return "<code>" + esc(codes[+i]) + "</code>"; });
  }

  function highlightCode(code, lang) {
    return "<pre><code class=\"language-" + esc(lang || "python") + "\">" + esc(code) + "</code></pre>";
  }

  var LIST_RE = /^(\s*)([-*+]|\d+\.)\s+(.*)$/;
  var TABLE_SEP_RE = /^\s*\|?\s*:?-{2,}:?\s*(\|\s*:?-{2,}:?\s*)*\|?\s*$/;

  function cellsOf(row) {
    return row.trim().replace(/^\|/, "").replace(/\|$/, "").split("|").map(function (c) { return c.trim(); });
  }

  var BLOCKS = [
    {
      test: function (lines, i) { return /^\s*```/.test(lines[i]); },
      take: function (lines, i) {
        var lang = lines[i].trim().slice(3).trim();
        var body = [];
        i++;
        while (i < lines.length && !/^\s*```/.test(lines[i])) body.push(lines[i++]);
        return { html: highlightCode(body.join("\n"), lang), next: i + 1 };
      }
    },
    {
      test: function (lines, i) { return /^#{1,6}\s/.test(lines[i]); },
      take: function (lines, i) {
        var m = /^(#{1,6})\s+(.*)$/.exec(lines[i]);
        var n = Math.min(m[1].length + 1, 6);
        return { html: "<h" + n + ">" + inline(m[2]) + "</h" + n + ">", next: i + 1 };
      }
    },
    {
      test: function (lines, i) { return /^\s*(-{3,}|\*{3,}|_{3,})\s*$/.test(lines[i]); },
      take: function (lines, i) { return { html: "<hr>", next: i + 1 }; }
    },
    {
      test: function (lines, i) { return /^\s*>/.test(lines[i]); },
      take: function (lines, i) {
        var body = [];
        while (i < lines.length && /^\s*>/.test(lines[i])) body.push(lines[i++].replace(/^\s*>\s?/, ""));
        return { html: "<blockquote>" + markdown(body.join("\n")) + "</blockquote>", next: i };
      }
    },
    {
      test: function (lines, i) { return lines[i].indexOf("|") !== -1 && i + 1 < lines.length && TABLE_SEP_RE.test(lines[i + 1]); },
      take: function (lines, i) {
        var head = cellsOf(lines[i]);
        var rows = [];
        i += 2;
        while (i < lines.length && lines[i].indexOf("|") !== -1 && lines[i].trim()) rows.push(cellsOf(lines[i++]));
        return {
          html: "<table><thead><tr>" + head.map(function (c) { return "<th>" + inline(c) + "</th>"; }).join("") + "</tr></thead><tbody>" +
            rows.map(function (r) { return "<tr>" + r.map(function (c) { return "<td>" + inline(c) + "</td>"; }).join("") + "</tr>"; }).join("") +
            "</tbody></table>",
          next: i
        };
      }
    },
    {
      test: function (lines, i) { return LIST_RE.test(lines[i]); },
      take: function (lines, i) {
        var ordered = /\d/.test(LIST_RE.exec(lines[i])[2]);
        var items = [];
        while (i < lines.length && lines[i].trim()) {
          var m = LIST_RE.exec(lines[i]);
          if (m) items.push(m[3]);
          else items[items.length - 1] += " " + lines[i].trim();
          i++;
        }
        var tag = ordered ? "ol" : "ul";
        return { html: "<" + tag + ">" + items.map(function (x) { return "<li>" + inline(x) + "</li>"; }).join("") + "</" + tag + ">", next: i };
      }
    }
  ];

  function blockAt(lines, i) {
    return BLOCKS.filter(function (b) { return b.test(lines, i); })[0];
  }

  function markdown(src) {
    var lines = String(src || "").replace(/\r\n?/g, "\n").split("\n");
    var out = [];
    var i = 0;
    while (i < lines.length) {
      if (!lines[i].trim()) { i++; continue; }
      var b = blockAt(lines, i);
      if (b) {
        var r = b.take(lines, i);
        out.push(r.html);
        i = r.next;
        continue;
      }
      var para = [];
      while (i < lines.length && lines[i].trim() && !blockAt(lines, i)) para.push(lines[i++].trim());
      out.push("<p>" + inline(para.join(" ")) + "</p>");
    }
    return out.join("");
  }

  function joined(v) { return Array.isArray(v) ? v.join("") : String(v == null ? "" : v); }

  function stripAnsi(s) { return joined(s).replace(/\u001b\[[0-9;]*m/g, ""); }

  function htmlFrame(html) {
    var f = document.createElement("iframe");
    f.className = "sp-nb-frame";
    f.setAttribute("sandbox", "allow-scripts allow-popups");
    f.srcdoc = html + FIT;
    return f;
  }

  function textNode(cls, s) {
    var pre = document.createElement("pre");
    pre.className = cls;
    pre.textContent = s;
    return pre;
  }

  function imageNode(src) {
    var img = document.createElement("img");
    img.className = "sp-nb-img";
    img.src = src;
    return img;
  }

  var MIMES = [
    ["text/html", function (v) { return htmlFrame(joined(v)); }],
    ["image/svg+xml", function (v) { return imageNode("data:image/svg+xml;charset=utf-8," + encodeURIComponent(joined(v))); }],
    ["image/png", function (v) { return imageNode("data:image/png;base64," + joined(v).trim()); }],
    ["image/jpeg", function (v) { return imageNode("data:image/jpeg;base64," + joined(v).trim()); }],
    ["text/markdown", function (v) {
      var d = document.createElement("div");
      d.className = "sp-nb-md";
      d.innerHTML = markdown(joined(v));
      return d;
    }],
    ["text/plain", function (v) { return textNode("sp-nb-text", joined(v)); }]
  ];

  function richOutput(o) {
    var data = o.data || {};
    var hit = MIMES.filter(function (m) { return data[m[0]] !== undefined; })[0];
    return hit ? hit[1](data[hit[0]]) : null;
  }

  var OUTPUTS = {
    stream: function (o) {
      var s = joined(o.text);
      return s.trim() ? textNode("sp-nb-text" + (o.name === "stderr" ? " sp-nb-err" : ""), s) : null;
    },
    display_data: richOutput,
    execute_result: richOutput,
    error: function (o) {
      return textNode("sp-nb-text sp-nb-err", (o.traceback || []).map(stripAnsi).join("\n") || (o.ename + ": " + o.evalue));
    }
  };

  function outputNode(o) {
    var fn = OUTPUTS[o.output_type];
    return fn ? fn(o) : null;
  }

  function prompt(label) {
    var p = document.createElement("div");
    p.className = "sp-nb-prompt";
    p.textContent = label;
    return p;
  }

  function codeCell(cell, lang) {
    var wrap = document.createElement("div");
    wrap.className = "sp-nb-cell sp-nb-code";
    var n = cell.execution_count;
    var input = document.createElement("div");
    input.className = "sp-nb-in";
    input.appendChild(prompt("[" + (n == null ? " " : n) + "]"));
    var src = document.createElement("div");
    src.className = "sp-nb-src";
    src.innerHTML = highlightCode(joined(cell.source), lang);
    input.appendChild(src);
    wrap.appendChild(input);
    var outs = (cell.outputs || []).map(outputNode).filter(Boolean);
    if (outs.length) {
      var box = document.createElement("div");
      box.className = "sp-nb-out";
      outs.forEach(function (node) { box.appendChild(node); });
      wrap.appendChild(box);
    }
    return wrap;
  }

  function markdownCell(cell) {
    var wrap = document.createElement("div");
    wrap.className = "sp-nb-cell sp-nb-md";
    wrap.innerHTML = markdown(joined(cell.source));
    return wrap;
  }

  var CELLS = {
    code: codeCell,
    markdown: markdownCell,
    raw: function (cell) { return textNode("sp-nb-text", joined(cell.source)); }
  };

  function highlightAll(root) {
    if (!window.hljs) return;
    root.querySelectorAll("pre code").forEach(function (c) {
      try { (hljs.highlightElement || hljs.highlightBlock).call(hljs, c); } catch (e) {}
    });
  }

  function renderNotebook(nb, body) {
    var lang = ((nb.metadata || {}).language_info || {}).name || "python";
    body.innerHTML = "";
    (nb.cells || []).forEach(function (cell) {
      var fn = CELLS[cell.cell_type];
      if (fn) body.appendChild(fn(cell, lang));
    });
    highlightAll(body);
  }

  function closeModal() {
    var m = document.getElementById(MODAL_ID);
    if (m) m.remove();
    document.removeEventListener("keydown", onKey);
    document.documentElement.classList.remove("sp-nb-lock");
  }

  function onKey(e) {
    if (e.key === "Escape") closeModal();
  }

  function link(href, label) {
    return "<a class=\"sp-nb-link\" href=\"" + esc(href) + "\" target=\"_blank\" rel=\"noopener\">" + esc(label) + " ↗</a>";
  }

  function openModal(name, l) {
    closeModal();
    var tx = t(l);
    var backdrop = document.createElement("div");
    backdrop.id = MODAL_ID;
    backdrop.className = "sp-fx-backdrop sp-nb-backdrop";
    backdrop.innerHTML =
      "<div class=\"sp-nb-modal\" role=\"dialog\" aria-modal=\"true\" aria-label=\"" + esc(fileOf(name)) + "\">" +
        "<div class=\"sp-nb-head\">" +
          "<span class=\"sp-nb-badge\">ipynb</span>" +
          "<code>" + esc(fileOf(name)) + "</code>" +
          "<span class=\"sp-nb-count\"></span>" +
          "<span class=\"sp-nb-links\">" + link(URLS.github(name), tx.github) + link(URLS.colab(name), tx.colab) + "</span>" +
          "<button type=\"button\" class=\"sp-fx-close\" aria-label=\"" + esc(tx.close) + "\">×</button>" +
        "</div>" +
        "<div class=\"sp-nb-body\"><p class=\"sp-nb-msg\">" + esc(tx.loading) + "</p></div>" +
      "</div>";
    backdrop.addEventListener("click", function (e) { if (e.target === backdrop) closeModal(); });
    backdrop.querySelector(".sp-fx-close").addEventListener("click", closeModal);
    document.body.appendChild(backdrop);
    document.addEventListener("keydown", onKey);
    document.documentElement.classList.add("sp-nb-lock");
    var body = backdrop.querySelector(".sp-nb-body");
    fetch(URLS.raw(name))
      .then(function (r) { return r.ok ? r.json() : Promise.reject(r.status); })
      .then(function (nb) {
        if (!document.body.contains(backdrop)) return;
        backdrop.querySelector(".sp-nb-count").textContent = (nb.cells || []).length + tx.cells;
        renderNotebook(nb, body);
      })
      .catch(function () {
        body.innerHTML = "<p class=\"sp-nb-msg\">" + esc(tx.failed) + "</p>";
      });
  }

  function button(name, l) {
    return "<button type=\"button\" class=\"cm-nb-btn\" data-nb-method=\"" + esc(name) + "\" hidden>" + esc(t(l).button) + "</button>";
  }

  document.addEventListener("click", function (e) {
    var b = e.target.closest && e.target.closest(".cm-nb-btn[data-nb-method]");
    if (!b) return;
    e.stopPropagation();
    openModal(b.getAttribute("data-nb-method"), b.closest(".lang-fr") ? "fr" : "en");
  });

  window.addEventListener("message", function (e) {
    if (!e.data || typeof e.data.sp_nb_h !== "number") return;
    document.querySelectorAll("iframe.sp-nb-frame").forEach(function (f) {
      if (f.contentWindow === e.source) f.style.height = Math.min(Math.max(e.data.sp_nb_h + 4, 60), 1400) + "px";
    });
  });

  window.SeraPlotMethodNotebooks = {
    button: button,
    scan: scan,
    open: openModal,
    urls: URLS
  };
})();
