(function () {
  var cfg = window.__sp_unified__;
  var svg = document.querySelector("svg[data-sp]") || document.querySelector("svg");

  if (!cfg || !svg || svg.__spUnified || cfg.x.length < 1) {
    return;
  }

  svg.__spUnified = true;

  var ns = "http://www.w3.org/2000/svg";
  var frame = (svg.getAttribute("data-sp") || "").split(",").map(Number);
  var view = (svg.getAttribute("viewBox") || "0 0 900 480").split(/[\s,]+/).map(Number);
  var left = frame[0] || 50;
  var top = frame[1] || 40;
  var width = frame[2] || view[2] - left - 20;
  var height = frame[3] || view[3] - top - 40;
  var count = cfg.x.length;
  var step = count > 1 ? width / (count - 1) : width;
  var current = -1;

  var numbers = window.__sp_number_format__ || {};
  var format = new Intl.NumberFormat(numbers.locale || undefined, {
    maximumFractionDigits: 2
  });

  function paintOf(index) {
    var swatch = svg.querySelector('g[data-legend][data-series="' + index + '"] rect');

    if (swatch) {
      return swatch.getAttribute("fill");
    }

    var mark = svg.querySelector('[data-series="' + index + '"]');

    if (!mark) {
      return "#94a3b8";
    }

    var stroke = mark.getAttribute("stroke");

    return stroke && stroke !== "none" ? stroke : mark.getAttribute("fill");
  }

  var series = cfg.series.map(function (item, index) {
    return {
      name: item.name,
      values: item.values,
      note: item.note,
      paint: paintOf(index)
    };
  });

  function node(tag, className, text) {
    var element = document.createElement(tag);

    if (className) {
      element.className = className;
    }

    if (text !== undefined) {
      element.textContent = text;
    }

    return element;
  }

  function svgNode(tag, attributes) {
    var element = document.createElementNS(ns, tag);

    Object.keys(attributes).forEach(function (key) {
      element.setAttribute(key, attributes[key]);
    });

    return element;
  }

  var hairline = svgNode("line", {
    class: "sp-uline",
    y1: top,
    y2: top + height,
    "stroke-width": 1,
    "pointer-events": "none",
    visibility: "hidden"
  });

  var hit = svgNode("rect", {
    class: "sp-uhit",
    x: left - step / 2,
    y: top,
    width: width + step,
    height: height,
    fill: "transparent",
    tabindex: 0,
    role: "img",
    "aria-label": "Values per point. Use the arrow keys to move."
  });

  svg.appendChild(hairline);
  svg.appendChild(hit);

  var tip = node("div", "sp-utip");

  tip.setAttribute("role", "status");
  tip.setAttribute("aria-live", "polite");
  document.body.appendChild(tip);

  function rows(index) {
    var list = series
      .filter(function (item, position) {
        return !svg.__spFlow || !svg.__spFlow.hidden(position);
      })
      .map(function (item) {
        return { item: item, value: item.values[index] };
      })
      .filter(function (row) {
        return typeof row.value === "number" && isFinite(row.value);
      });

    if (cfg.sort === "desc") {
      list.sort(function (a, b) {
        return b.value - a.value;
      });
    }

    if (cfg.sort === "asc") {
      list.sort(function (a, b) {
        return a.value - b.value;
      });
    }

    return list;
  }

  function render(index) {
    var list = rows(index);
    var head = node("div", "sp-head sp-uhead");
    var body = node("div", "sp-body");

    head.appendChild(node("span", "", cfg.x[index]));

    if (cfg.total) {
      var sum = list.reduce(function (acc, row) {
        return acc + row.value;
      }, 0);

      head.appendChild(node("span", "sp-utot", "Total " + format.format(sum)));
    }

    list.forEach(function (row) {
      var line = node("div", "sp-row");
      var key = node("span", "sp-key");
      var swatch = node("i", "sp-ukey");

      swatch.style.background = row.item.paint;
      key.appendChild(swatch);
      key.appendChild(document.createTextNode(row.item.name));
      line.appendChild(key);
      line.appendChild(node("span", "sp-val", format.format(row.value)));
      body.appendChild(line);

      if (row.item.note) {
        body.appendChild(node("div", "sp-note", row.item.note));
      }
    });

    tip.replaceChildren(head, body);
  }

  function place(clientX, clientY) {
    var scrollX = window.scrollX || 0;
    var scrollY = window.scrollY || 0;
    var tipWidth = tip.offsetWidth || 220;
    var tipHeight = tip.offsetHeight || 120;
    var x = clientX + scrollX + 16;
    var y = clientY + scrollY - tipHeight / 2;

    if (x + tipWidth > scrollX + window.innerWidth - 6) {
      x = clientX + scrollX - tipWidth - 16;
    }

    y = Math.max(scrollY + 6, Math.min(y, scrollY + window.innerHeight - tipHeight - 6));
    tip.style.left = Math.max(scrollX + 4, x) + "px";
    tip.style.top = y + "px";
  }

  function show(index, clientX, clientY) {
    index = Math.max(0, Math.min(count - 1, index));

    var x = left + index * (count > 1 ? step : 0);

    hairline.setAttribute("x1", x);
    hairline.setAttribute("x2", x);
    hairline.setAttribute("visibility", "visible");

    if (index !== current) {
      current = index;
      render(index);
    }

    tip.classList.add("sp-vis");
    place(clientX, clientY);
  }

  function hide() {
    hairline.setAttribute("visibility", "hidden");
    tip.classList.remove("sp-vis");
  }

  function indexAt(clientX, clientY) {
    var matrix = svg.getScreenCTM();

    if (!matrix || count < 2) {
      return 0;
    }

    var point = svg.createSVGPoint();

    point.x = clientX;
    point.y = clientY;

    var local = point.matrixTransform(matrix.inverse());

    return Math.round((local.x - left) / step);
  }

  function anchor(index) {
    var matrix = svg.getScreenCTM();
    var point = svg.createSVGPoint();

    point.x = left + index * (count > 1 ? step : 0);
    point.y = top + height / 3;

    return matrix ? point.matrixTransform(matrix) : { x: 0, y: 0 };
  }

  hit.addEventListener("pointermove", function (event) {
    show(indexAt(event.clientX, event.clientY), event.clientX, event.clientY);
  });

  svg.addEventListener("sp-flow", function () {
    if (current >= 0) {
      render(current);
    }
  });

  hit.addEventListener("pointerleave", hide);
  hit.addEventListener("blur", hide);

  hit.addEventListener("keydown", function (event) {
    var moves = {
      ArrowLeft: current - 1,
      ArrowRight: current + 1,
      Home: 0,
      End: count - 1
    };

    if (!(event.key in moves)) {
      return;
    }

    event.preventDefault();

    var index = Math.max(0, Math.min(count - 1, moves[event.key]));
    var spot = anchor(index);

    show(index, spot.x, spot.y);
  });

  hit.addEventListener("focus", function () {
    var index = current < 0 ? count - 1 : current;
    var spot = anchor(index);

    show(index, spot.x, spot.y);
  });
})();
