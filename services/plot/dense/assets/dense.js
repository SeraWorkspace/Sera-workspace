(function (doc) {
  var data = doc.currentScript.previousElementSibling;
  var svg = data.previousElementSibling;
  var frame = svg.querySelector(".sp-dense");
  var canvas = frame.firstElementChild;
  var hits = svg.querySelector(".sp-dense-hits");
  var cursor = svg.querySelector(".sp-dense-cursor").firstElementChild;
  var probe = doc.createElement("canvas").getContext("2d");
  var native = svg.querySelectorAll.bind(svg);

  var SPLIT = "\x1e";
  var SLICE = 8;
  var REST = 120;
  var FADED = 340;
  var BLOCK = 64;
  var STACK = 100;
  var GEOMETRY = /^(x|y|width|height|rx|ry|cx|cy|r|x1|x2|y1|y2|d|points)$/;
  var ATTRIBUTE = /([\w:-]+)="([^"]*)"/g;
  var ENTITY = /&(amp|lt|gt|quot|#39);/g;
  var LETTERS = { amp: "&", lt: "<", gt: ">", quot: "\"", "#39": "'" };
  var ALIGN = { start: "left", middle: "center", end: "right" };
  var BASE = { central: "middle", middle: "middle", hanging: "hanging" };

  var view = null;
  var marks = null;
  var turn = 0;
  var pause = 0;
  var shown = "";


  function plain(text) {
    return text.replace(ENTITY, function (whole, name) { return LETTERS[name]; });
  }

  function numbers(text) {
    return (text.match(/-?[\d.]+/g) || []).map(Number);
  }


  function Box() {
    this.x0 = this.y0 = Infinity;
    this.x1 = this.y1 = -Infinity;
  }

  Box.prototype.add = function (x, y, reach) {
    this.x0 = Math.min(this.x0, x - reach);
    this.y0 = Math.min(this.y0, y - reach);
    this.x1 = Math.max(this.x1, x + reach);
    this.y1 = Math.max(this.y1, y + reach);

    return this;
  };

  Box.prototype.pairs = function (values) {
    for (var i = 0; i + 1 < values.length; i += 2) this.add(values[i], values[i + 1], 0);

    return this;
  };

  Box.prototype.arcs = function (values, from) {
    for (var i = 0; i + 6 < values.length; i += 7) {
      var to = [values[i + 5], values[i + 6]];

      this.arc(new Arc(from, values.slice(i, i + 5), to));
      this.add(to[0], to[1], 0);
      from = to;
    }

    return this;
  };

  Box.prototype.arc = function (arc) {
    for (var quarter = -6; quarter <= 6; quarter++) {
      var angle = quarter * Math.PI / 2;

      if (!arc.passes(angle)) continue;

      this.add(arc.x + arc.rx * Math.cos(angle), arc.y + arc.ry * Math.sin(angle), 0);
    }
  };


  function Arc(from, shape, to) {
    var dx = (from[0] - to[0]) / 2 / shape[0];
    var dy = (from[1] - to[1]) / 2 / shape[1];
    var half = dx * dx + dy * dy;
    var grow = Math.max(1, Math.sqrt(half));
    var off = Math.sqrt(Math.max(0, 1 / half - 1)) * (shape[3] === shape[4] ? -1 : 1);

    this.rx = shape[0] * grow;
    this.ry = shape[1] * grow;
    this.x = (from[0] + to[0]) / 2 + off * dy * shape[0];
    this.y = (from[1] + to[1]) / 2 - off * dx * shape[1];
    this.start = this.angle(from);

    var turn = 2 * Math.PI;
    var swept = (this.angle(to) - this.start + turn) % turn;

    this.sweep = shape[4] ? swept : swept - turn;
  }

  Arc.prototype.angle = function (at) {
    return Math.atan2((at[1] - this.y) / this.ry, (at[0] - this.x) / this.rx);
  };

  Arc.prototype.passes = function (angle) {
    var gone = (angle - this.start) / this.sweep;

    return gone >= 0 && gone <= 1;
  };


  function polygon(close) {
    return {
      box: function (box, a) { box.pairs(numbers(a.points)); },
      path: function (a) { return new Path2D("M" + a.points + close); }
    };
  }

  var SHAPES = {
    path: {
      box: function (box, a) {
        var from = [0, 0];

        a.d.replace(/([A-Z])([^A-Z]*)/g, function (whole, letter, rest) {
          var values = numbers(rest);

          box[letter === "A" ? "arcs" : "pairs"](values, from);
          if (values.length > 1) from = values.slice(-2);
        });
      },
      path: function (a) { return new Path2D(a.d); }
    },
    rect: {
      box: function (box, a) {
        box.add(+a.x || 0, +a.y || 0, 0);
        box.add((+a.x || 0) + +a.width, (+a.y || 0) + +a.height, 0);
      },
      path: function (a) {
        var path = new Path2D();
        var place = [+a.x || 0, +a.y || 0, +a.width, +a.height];
        var radius = Math.min(+a.rx || +a.ry || 0, place[2] / 2, place[3] / 2);

        if (radius) path.roundRect.apply(path, place.concat(radius));
        else path.rect.apply(path, place);

        return path;
      }
    },
    circle: {
      box: function (box, a) { box.add(+a.cx || 0, +a.cy || 0, +a.r); },
      path: function (a) {
        var path = new Path2D();

        path.arc(+a.cx || 0, +a.cy || 0, +a.r, 0, 2 * Math.PI);

        return path;
      }
    },
    ellipse: {
      box: function (box, a) { box.add(+a.cx || 0, +a.cy || 0, Math.max(+a.rx, +a.ry)); },
      path: function (a) {
        var path = new Path2D();

        path.ellipse(+a.cx || 0, +a.cy || 0, +a.rx, +a.ry, 0, 0, 2 * Math.PI);

        return path;
      }
    },
    line: {
      box: function (box, a) { box.pairs([+a.x1, +a.y1, +a.x2, +a.y2]); },
      path: function (a) {
        var path = new Path2D();

        path.moveTo(+a.x1, +a.y1);
        path.lineTo(+a.x2, +a.y2);

        return path;
      }
    },
    polygon: polygon("Z"),
    polyline: polygon(""),
    text: {
      box: function (box, a) { box.add(+a.x, +a.y, 200); }
    }
  };


  function Look(node) {
    var css = getComputedStyle(node);
    var alpha = +css.opacity;

    this.text = node.tagName === "text";
    this.fill = css.fill === "none" ? null : css.fill;
    this.fillAlpha = alpha * css.fillOpacity;
    this.stroke = css.stroke === "none" ? null : css.stroke;
    this.strokeAlpha = alpha * css.strokeOpacity;
    this.width = parseFloat(css.strokeWidth);
    this.dash = numbers(css.strokeDasharray);
    this.join = css.strokeLinejoin;
    this.cap = css.strokeLinecap;
    this.font = [css.fontStyle, css.fontWeight, css.fontSize, css.fontFamily].join(" ");
    this.align = ALIGN[css.textAnchor] || "left";
    this.base = BASE[css.dominantBaseline] || "alphabetic";
    this.hidden = css.display === "none" || css.visibility === "hidden" || alpha === 0;
  }

  Look.prototype.set = function (pen) {
    pen.fillStyle = this.fill;
    pen.strokeStyle = this.stroke;
    pen.lineWidth = this.width;
    pen.lineJoin = this.join;
    pen.lineCap = this.cap;
    pen.setLineDash(this.dash);

    if (this.text) {
      pen.font = this.font;
      pen.textAlign = this.align;
      pen.textBaseline = this.base;
    }
  };

  Look.prototype.ink = function (pen, path) {
    if (this.fill) {
      pen.globalAlpha = this.fillAlpha;
      pen.fill(path);
    }

    if (this.stroke && this.width) {
      pen.globalAlpha = this.strokeAlpha;
      pen.stroke(path);
    }
  };


  function Looks() {
    this.known = {};
    this.stage = doc.createElementNS("http://www.w3.org/2000/svg", "g");
    svg.appendChild(this.stage);
  }

  Looks.prototype.of = function (tag, attributes) {
    var key = tag;

    for (var name in attributes) {
      if (!GEOMETRY.test(name) && name.slice(0, 5) !== "data-") {
        key += " " + name + "=\"" + attributes[name] + "\"";
      }
    }

    return this.known[key] || (this.known[key] = this.read(key));
  };

  Looks.prototype.read = function (key) {
    this.stage.innerHTML = "<" + key + " data-idx=\"-1\"/>";

    var node = this.stage.firstElementChild;

    node.style.animation = node.style.transition = "none";

    return new Look(node);
  };


  function Mark(text) {
    var head = text.slice(0, text.indexOf(">") + 1);
    var found = this.attributes = {};

    this.text = text;
    this.tag = /^<(\w+)/.exec(text)[1];

    head.replace(ATTRIBUTE, function (whole, name, value) { found[name] = value; });
  }

  Mark.prototype.path = function () {
    return this.drawn || (this.drawn = SHAPES[this.tag].path(this.attributes));
  };

  Mark.prototype.words = function () {
    return plain(this.text.slice(this.text.indexOf(">") + 1, this.text.lastIndexOf("<")));
  };

  Mark.prototype.getAttribute = function (name) {
    var value = this.attributes[name];

    return value === undefined ? null : plain(value);
  };

  Mark.prototype.hasAttribute = function (name) {
    return name in this.attributes;
  };

  Mark.prototype.name = function () {
    var a = this.attributes;

    return "data-idx" in a ? a["data-idx"] + " " + (a["data-series"] || "") : "";
  };

  Mark.prototype.ownerSVGElement = svg;

  Mark.prototype.setAttribute = function () {};

  Mark.prototype.removeAttribute = function () {};

  Mark.prototype.getBBox = function () {
    var box = this.box;

    return { x: box.x0, y: box.y0, width: box.x1 - box.x0, height: box.y1 - box.y0 };
  };

  Mark.prototype.getBoundingClientRect = function () {
    var from = new DOMPoint(this.box.x0, this.box.y0).matrixTransform(svg.getScreenCTM());
    var to = new DOMPoint(this.box.x1, this.box.y1).matrixTransform(svg.getScreenCTM());

    return new DOMRect(from.x, from.y, to.x - from.x, to.y - from.y);
  };

  Mark.prototype.paint = function (pen) {
    var look = this.look;
    var style = this.style;

    if (look.text) {
      pen.globalAlpha = look.fillAlpha;
      pen.fillText(this.words(), +this.attributes.x, +this.attributes.y);
      return;
    }

    look.ink(pen, this.path());

    if (style && style.stroke) {
      pen.globalAlpha = 1;
      pen.strokeStyle = style.stroke;
      pen.lineWidth = parseFloat(style.strokeWidth) || look.width;
      pen.stroke(this.path());
      look.set(pen);
    }
  };

  Mark.prototype.gone = function () {
    var style = this.style;

    return this.look.hidden || style && (style.display === "none" || style.opacity === "0");
  };

  Mark.prototype.holds = function (x, y) {
    var look = this.look;

    if (look.text || this.gone()) return false;
    if (look.fill && probe.isPointInPath(this.path(), x, y)) return true;

    probe.lineWidth = look.width;

    return !!look.stroke && look.width > 0 && probe.isPointInStroke(this.path(), x, y);
  };


  function Marks(texts) {
    var looks = new Looks();

    this.all = texts.map(function (text) {
      var mark = new Mark(text);
      var box = new Box();

      SHAPES[mark.tag].box(box, mark.attributes);

      mark.look = looks.of(mark.tag, mark.attributes);
      mark.box = box;

      return mark;
    });

    looks.stage.remove();
    this.index();
  }

  Marks.prototype.index = function () {
    var all = this.all;
    var edges = this.edges = new Float32Array(all.length * 4);
    var blocks = this.blocks = new Float32Array(Math.ceil(all.length / BLOCK) * 4);
    var kin = this.kin = {};

    for (var b = 0; b < blocks.length; b += 4) {
      blocks[b] = blocks[b + 1] = Infinity;
      blocks[b + 2] = blocks[b + 3] = -Infinity;
    }

    all.forEach(function (mark, i) {
      var reach = mark.look.stroke ? mark.look.width / 2 : 0;
      var o = i * 4;
      var at = (i / BLOCK | 0) * 4;
      var name = mark.name();

      if (name) (kin[name] = kin[name] || []).push(i);

      edges[o] = mark.box.x0 - reach;
      edges[o + 1] = mark.box.y0 - reach;
      edges[o + 2] = mark.box.x1 + reach;
      edges[o + 3] = mark.box.y1 + reach;

      blocks[at] = Math.min(blocks[at], edges[o]);
      blocks[at + 1] = Math.min(blocks[at + 1], edges[o + 1]);
      blocks[at + 2] = Math.max(blocks[at + 2], edges[o + 2]);
      blocks[at + 3] = Math.max(blocks[at + 3], edges[o + 3]);
    });
  };

  Marks.prototype.whole = function (found) {
    var kin = found.length ? this.kin[this.all[found[0]].name()] || [] : [];

    return found.concat(kin.filter(function (i) {
      return found.indexOf(i) < 0;
    })).sort(function (a, b) { return b - a; });
  };

  function covers(edges, o, x, y) {
    return x >= edges[o] && y >= edges[o + 1] && x <= edges[o + 2] && y <= edges[o + 3];
  }

  Marks.prototype.at = function (x, y) {
    var found = [];

    for (var b = this.blocks.length / 4 - 1; b >= 0; b--) {
      if (!covers(this.blocks, b * 4, x, y)) continue;

      for (var i = Math.min(this.all.length, (b + 1) * BLOCK) - 1; i >= b * BLOCK; i--) {
        if (!covers(this.edges, i * 4, x, y) || !this.all[i].holds(x, y)) continue;
        if (found.push(i) === STACK) return found;
      }
    }

    return found;
  };

  Marks.prototype.first = function (i) {
    return this.all.filter(function (mark) {
      return mark.attributes["data-idx"] === String(i);
    })[0] || null;
  };

  Marks.prototype.series = function (name) {
    return this.all.filter(function (mark) {
      return name === undefined
        ? mark.hasAttribute("data-idx")
        : mark.attributes["data-series"] === name;
    }).map(function (mark) {
      mark.style = mark.style || {};

      return mark;
    });
  };


  function visible() {
    var back = svg.getScreenCTM().inverse();
    var box = svg.getBoundingClientRect();
    var from = new DOMPoint(box.left, box.top).matrixTransform(back);
    var to = new DOMPoint(box.right, box.bottom).matrixTransform(back);

    return {
      x: from.x,
      y: from.y,
      width: to.x - from.x,
      height: to.y - from.y,
      scale: devicePixelRatio * box.width / (to.x - from.x)
    };
  }

  function swap(sheet, area) {
    canvas.width = sheet.width;
    canvas.height = sheet.height;
    canvas.getContext("2d").drawImage(sheet, 0, 0);
    canvas.style.cssText = "display:block;max-width:none;width:100%;height:100%";

    frame.setAttribute("width", sheet.width);
    frame.setAttribute("height", sheet.height);
    frame.setAttribute("transform", [
      "translate(" + area.x + " " + area.y + ")",
      "scale(" + area.width / sheet.width + " " + area.height / sheet.height + ")"
    ].join(" "));
  }

  function paint() {
    var mine = ++turn;
    var area = view = visible();
    var sheet = doc.createElement("canvas");
    var all = marks.all;
    var edges = marks.edges;
    var look = null;
    var next = 0;

    sheet.width = Math.max(1, Math.round(area.width * area.scale));
    sheet.height = Math.max(1, Math.round(area.height * area.scale));

    var pen = sheet.getContext("2d");

    pen.setTransform(
      area.scale, 0, 0, area.scale,
      -area.x * area.scale, -area.y * area.scale
    );

    function seen(o) {
      return edges[o] <= area.x + area.width && edges[o + 2] >= area.x
        && edges[o + 1] <= area.y + area.height && edges[o + 3] >= area.y;
    }

    function step() {
      if (mine !== turn) return;

      var end = performance.now() + SLICE;

      for (; next < all.length; next++) {
        if (next % BLOCK === 0 && performance.now() > end) break;
        if (!seen(next * 4) || all[next].gone()) continue;

        if (all[next].look !== look) {
          look = all[next].look;
          look.set(pen);
        }

        all[next].paint(pen);
      }

      if (next < all.length) requestAnimationFrame(step);
      else swap(sheet, area);
    }

    step();
  }

  function refresh(delay) {
    clearTimeout(pause);
    pause = setTimeout(paint, delay);
  }


  function still(node) {
    node.style.animation = node.style.transition = "none";
  }

  function show(found) {
    var key = found.join();

    if (key === shown) return;

    shown = key;
    hits.innerHTML = found.slice().reverse().map(function (i) {
      return marks.all[i].text;
    }).join("");
    Array.prototype.forEach.call(hits.children, still);
  }

  function point(event) {
    return new DOMPoint(event.clientX, event.clientY).matrixTransform(svg.getScreenCTM().inverse());
  }

  function hover(event) {
    if (!marks || event.buttons) return;

    var at = point(event);

    show(marks.whole(marks.at(at.x, at.y)));
  }


  function Keyboard() {
    this.at = 0;
    this.stops = marks.all.filter(function (mark) {
      return mark.tag === cursor.tagName && mark.hasAttribute("data-idx");
    });
  }

  var KEYS = {
    ArrowRight: function (at) { return at + 1; },
    ArrowDown: function (at) { return at + 1; },
    ArrowLeft: function (at, n) { return at - 1 + n; },
    ArrowUp: function (at, n) { return at - 1 + n; },
    Home: function () { return 0; },
    End: function (at, n) { return n - 1; }
  };

  Keyboard.prototype.press = function (event) {
    var go = KEYS[event.key];

    if (!go || event.target !== cursor) return;

    event.preventDefault();
    event.stopImmediatePropagation();
    this.at = go(this.at, this.stops.length) % this.stops.length;
    this.stand(this.stops[this.at]);
  };

  Keyboard.prototype.stand = function (mark) {
    for (var name in mark.attributes) cursor.setAttribute(name, mark.getAttribute(name));

    var value = mark.getAttribute("data-v");

    cursor.setAttribute(
      "aria-label",
      (mark.getAttribute("data-lbl") || "") + (value === null ? "" : " " + value)
    );
    show(marks.whole([marks.all.indexOf(mark)]));
    cursor.dispatchEvent(new FocusEvent("focus"));
    cursor.dispatchEvent(new FocusEvent("focusin", { bubbles: true }));
  };


  function choose(query) {
    var series = /^\[data-series="([^"]*)"\]:not\(\[data-legend\]\)$/.exec(query);

    if (!marks || query !== "[data-idx]" && !series) return native(query);

    show([]);
    refresh(0);
    setTimeout(paint, FADED);

    return marks.series(series ? series[1] : undefined);
  }

  function start(text) {
    marks = new Marks(text.split(SPLIT).filter(function (piece) {
      return piece.charAt(0) === "m";
    }).map(function (piece) { return piece.slice(1); }));

    paint();

    var keyboard = new Keyboard();

    svg.addEventListener("keydown", keyboard.press.bind(keyboard), true);
    svg.querySelectorAll = choose;
    doc.__spMark = doc.__spMark || function (i) { return marks.first(i); };

    new MutationObserver(function () { refresh(REST); })
      .observe(svg, { attributes: true, attributeFilter: ["viewBox"] });
    new ResizeObserver(function () {
      if (Math.abs(visible().scale / view.scale - 1) > 0.01) refresh(REST);
    }).observe(svg);
  }

  function inflate(base) {
    var bytes = Uint8Array.from(atob(base), function (c) { return c.charCodeAt(0); });
    var stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream("deflate-raw"));

    return new Response(stream).text();
  }

  still(cursor);
  cursor.style.opacity = 0;
  cursor.style.pointerEvents = "none";
  cursor.addEventListener("focus", function () { cursor.style.opacity = 1; });
  cursor.addEventListener("blur", function () { cursor.style.opacity = 0; });

  svg.parentNode.addEventListener("mousemove", hover, true);
  svg.parentNode.addEventListener("mouseleave", function () { show([]); });

  inflate(data.textContent).then(start);
})(document);
