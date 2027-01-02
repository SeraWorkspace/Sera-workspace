(window.__spAxis = window.__spAxis || []).push(function () {
  var o = window.__sp_nice_y__ || {};
  var svg = document.querySelector("svg");
  if (!svg) return;

  var ts = Array.prototype.slice.call(svg.querySelectorAll(".sp-yt"));
  if (ts.length < 2) return;

  var val = function (t) {
    var s = t.textContent.trim().replace(/,/g, "");
    var k = /k$/i.test(s) ? 1e3 : /m$/i.test(s) ? 1e6 : 1;
    return parseFloat(s) * k;
  };
  if (ts.some(function (t) { return isNaN(val(t)); })) return;

  var yOf = function (t) { return parseFloat(t.getAttribute("y")); };
  ts.sort(function (a, b) { return val(a) - val(b); });

  var a = ts[0];
  var b = ts[ts.length - 1];
  var ya = yOf(a);
  var yb = yOf(b);
  var va = val(a);
  var vb = val(b);
  if (!(vb > va) || !(ya > yb)) return;

  var step = +o.step;
  if (!(step > 0)) {
    var raw = (vb - va) / (ts.length - 1);
    var mag = Math.pow(10, Math.floor(Math.log10(raw)));
    var f = raw / mag;
    step = (f < 1.5 ? 1 : f < 3 ? 2 : f < 7 ? 5 : 10) * mag;
  }

  var vs = [];
  var v = Math.ceil(va / step - 1e-9) * step;
  for (; v <= vb + step * 1e-9 && vs.length <= 60; v += step) vs.push(+v.toFixed(10));
  if (vs.length < 2 || vs.length > 60) return;

  var d = Math.max(0, Math.min(6, -Math.floor(Math.log10(step) + 1e-9)));
  var fmt = function (v) {
    if (d === 0 && Math.abs(v) >= 1e6) return +(v / 1e6).toFixed(1) + "M";
    if (d === 0 && Math.abs(v) >= 1e4) return +(v / 1e3).toFixed(1) + "k";
    return d === 0 ? v.toLocaleString("en-US") : v.toFixed(d);
  };
  var py = function (v) { return ya + (v - va) * (yb - ya) / (vb - va); };

  var flat = function (l) { return l.getAttribute("y1") === l.getAttribute("y2"); };
  var lines = Array.prototype.slice.call(svg.querySelectorAll(".sp-gl")).filter(flat);
  var near = function (y) {
    return lines.filter(function (l) {
      return Math.abs(parseFloat(l.getAttribute("y1")) - y) < 6;
    })[0];
  };

  var anchor = near(ya) || near(yb);
  var off = anchor ? parseFloat(anchor.getAttribute("y1")) - (near(ya) ? ya : yb) : 0;

  var ax = svg.querySelector(".sp-ax-x");
  var axY = ax ? parseFloat(ax.getAttribute("y1")) : NaN;

  var old = ts.map(yOf);
  var gl = lines.filter(function (l) {
    var y = parseFloat(l.getAttribute("y1")) - off;
    return old.some(function (q) { return Math.abs(q - y) < 1.5; });
  });

  var tpl = gl[0];
  var mark = document.createComment("");
  if (tpl) tpl.parentNode.insertBefore(mark, tpl);
  gl.forEach(function (l) { l.remove(); });

  vs.forEach(function (v, i) {
    var t = ts[i] || b.parentNode.insertBefore(a.cloneNode(true), b.nextSibling);
    t.setAttribute("y", py(v).toFixed(1));
    t.textContent = fmt(v);

    var y = (py(v) + off).toFixed(1);
    if (!tpl || Math.abs(y - axY) < 1.5) return;

    var l = tpl.cloneNode(true);
    l.setAttribute("y1", y);
    l.setAttribute("y2", y);
    mark.parentNode.insertBefore(l, mark);
  });

  for (var i = vs.length; i < ts.length; i++) ts[i].remove();
});
window.__spAxis[window.__spAxis.length - 1]();
