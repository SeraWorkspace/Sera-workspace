(function (win, doc) {
  if (win.__spEmphasis) return;

  var MARKS = '[data-idx],rect.bar';
  var FLOOR = 100;
  var DIM = 0.78;
  var LIFT = [1.25, 0.75];

  var bases = new WeakMap();
  var held = [];
  var current = null;
  var spot = null;

  function setting(name) {
    return getComputedStyle(doc.documentElement).getPropertyValue(name).trim();
  }

  function effect() {
    return setting('--sp-hover') || 'darken';
  }

  function growth() {
    return parseFloat(setting('--sp-dot')) || 1;
  }

  function lifts(peak, mode) {
    return mode === 'lighten' || peak < FLOOR;
  }

  function channels(color) {
    if (color.charAt(0) === '#') {
      var n = parseInt(color.slice(1), 16);
      return [n >> 16 & 255, n >> 8 & 255, n & 255];
    }
    var parts = (color.match(/[\d.]+/g) || []).map(Number);
    return parts.length > 2 && parts[3] !== 0 ? parts.slice(0, 3) : null;
  }

  function hex(rgb) {
    return '#' + rgb.map(function (c) {
      return (256 + Math.round(Math.max(0, Math.min(255, c)))).toString(16).slice(1);
    }).join('');
  }

  function tone(color) {
    var mode = effect();
    var rgb = channels(color);
    if (mode === 'none' || !rgb) return color;

    var lift = lifts(Math.max.apply(null, rgb), mode);
    return hex(rgb.map(function (c) {
      return lift ? c * LIFT[0] * LIFT[1] + 127.5 * (1 - LIFT[1]) : c * DIM;
    }));
  }

  function paint(el) {
    var css = getComputedStyle(el);
    var value = css.fill !== 'none' && css.fillOpacity !== '0' ? css.fill : css.stroke;
    var ref = /url\("?#([^")]+)/.exec(value);
    var stops = ref && doc.getElementById(ref[1]);

    if (!stops) return channels(value);

    var peak = 0;
    stops.querySelectorAll('stop').forEach(function (stop) {
      var rgb = channels(getComputedStyle(stop).stopColor);
      if (rgb) peak = Math.max(peak, rgb[0], rgb[1], rgb[2]);
    });
    return [peak || 255, 0, 0];
  }

  function peakOf(el) {
    var shape = el.tagName === 'g' ? el.querySelector('path,rect,circle,polygon,polyline,line') : el;
    var rgb = shape && paint(shape);
    return rgb ? Math.max.apply(null, rgb) : 255;
  }

  function release() {
    held.forEach(function (h) {
      if (h.el.style.filter === h.on) h.el.style.filter = h.off;
    });
    held = [];
    current = null;
  }

  function twins(el) {
    var idx = el.getAttribute('data-idx');
    var svg = el.ownerSVGElement;
    if (idx === null || !svg) return [el];

    var series = el.getAttribute('data-series');
    return Array.prototype.filter.call(
      svg.querySelectorAll('[data-idx="' + idx + '"]'),
      function (t) { return t.getAttribute('data-series') === series; }
    );
  }

  function baseOf(el) {
    if (!bases.has(el)) {
      var filter = getComputedStyle(el).filter;
      bases.set(el, filter && filter !== 'none' ? filter + ' ' : '');
    }
    return bases.get(el);
  }

  function hold(el) {
    if (el === current) return;
    release();
    if (!el) return;

    current = el;
    var mode = effect();
    if (mode === 'none') return;

    twins(el).forEach(function (t) {
      var shift = lifts(peakOf(t), mode)
        ? 'brightness(' + LIFT[0] + ') contrast(' + LIFT[1] + ')'
        : 'brightness(' + DIM + ')';
      var off = t.style.filter;

      t.style.filter = baseOf(t) + shift;
      held.push({ el: t, off: off, on: t.style.filter });
    });
  }

  function markAt(target, event) {
    var hit = target.closest && target.closest(MARKS);
    if (hit || !target.closest || !target.closest('svg') || event.clientX === undefined) return hit;

    return doc.elementsFromPoint(event.clientX, event.clientY)
      .map(function (el) { return el.closest(MARKS); })
      .filter(Boolean)[0];
  }

  function dot(canvas, x, y, radius, color) {
    if (!spot) {
      spot = doc.createElement('div');
      spot.className = 'sp-spot';
    }
    if (!canvas || effect() === 'none') {
      spot.style.display = 'none';
      return;
    }
    if (spot.parentNode !== canvas.parentNode) canvas.parentNode.appendChild(spot);

    var size = radius * growth();
    spot.style.cssText = 'position:absolute;pointer-events:none;border-radius:50%;'
      + 'left:' + (canvas.offsetLeft + x - size) + 'px;top:' + (canvas.offsetTop + y - size) + 'px;'
      + 'width:' + 2 * size + 'px;height:' + 2 * size + 'px;background:' + tone(color);
  }

  doc.addEventListener('pointerover', function (e) { hold(markAt(e.target, e) || null); });
  doc.addEventListener('focusin', function (e) { hold(markAt(e.target, e) || null); });
  doc.addEventListener('focusout', release);
  doc.documentElement.addEventListener('pointerleave', release);

  win.__spEmphasis = { growth: growth, tone: tone, dot: dot };
})(window, document);
