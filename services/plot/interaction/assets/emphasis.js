(function (win, doc) {
  if (win.__spEmphasis) return;

  var MARKS = '[data-idx],rect.bar,[data-series]:not([data-legend])';
  var VEIL = 'rgba(127,127,127,.22)';
  var FLOOR = 100;
  var DIM = 0.78;
  var PALE = 200;
  var LIFT = [1.25, 0.75];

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

  function painted(css) {
    return css.fill !== 'none' && css.fillOpacity !== '0' ? 'fill' : 'stroke';
  }

  function inks(el, css) {
    if (el.tagName === 'line') return ['stroke'];

    var name = painted(css);
    var outlined = name === 'fill' && css.stroke !== 'none'
      && (css.stroke === css.fill || +css.fillOpacity < 0.5);
    return outlined ? ['fill', 'stroke'] : [name];
  }

  function stopsOf(value) {
    var ref = /url\("?#([^")]+)/.exec(value);
    var source = ref && doc.getElementById(ref[1]);
    return source ? Array.prototype.slice.call(source.querySelectorAll('stop')) : [];
  }

  function peakOf(el) {
    var shape = el.tagName === 'g' ? el.querySelector('path,rect,circle,polygon,polyline,line') : el;
    var css = shape && getComputedStyle(shape);
    var value = css ? css[painted(css)] : '';
    var colors = stopsOf(value).map(function (stop) {
      return channels(getComputedStyle(stop).stopColor);
    });

    var inked = colors.concat([channels(value)]).filter(Boolean);

    return inked.length ? Math.max.apply(null, [].concat.apply([], inked)) : 255;
  }

  function put(el, name, value) {
    held.push({
      el: el,
      name: name,
      value: el.style.getPropertyValue(name),
      rank: el.style.getPropertyPriority(name)
    });
    el.style.setProperty(name, value, 'important');
  }

  function release() {
    held.splice(0).reverse().forEach(function (h) {
      h.el.style.setProperty(h.name, h.value, h.rank);
    });
    current = null;
  }

  function clarify(el, css, names) {
    names.forEach(function (name) {
      var clear = +css[name + 'Opacity'];
      if (clear < 0.5) put(el, name + '-opacity', Math.min(1, clear + 0.25));
    });
  }

  function shade(el, mode) {
    var css = getComputedStyle(el);
    var names = inks(el, css);
    var plain = el.tagName !== 'g' && css.filter === 'none';

    if (plain && css.fill === 'rgba(0, 0, 0, 0)' && css.stroke === 'none') {
      put(el, 'fill', VEIL);
      return;
    }
    if (plain && channels(css[names[0]])) {
      names.map(function (name) { return [name, tone(css[name])]; })
        .forEach(function (ink) { put(el, ink[0], ink[1]); });
      clarify(el, css, names);
      return;
    }

    var shift = lifts(peakOf(el), mode)
      ? 'brightness(' + LIFT[0] + ') contrast(' + LIFT[1] + ')'
      : 'brightness(' + DIM + ')';
    if (Math.min.apply(null, channels(css.stroke) || [0]) > PALE) put(el, 'stroke', 'transparent');
    var base = css.filter === 'none' ? '' : css.filter + ' ';
    var halo = base.indexOf('drop-shadow');
    var at = halo < 0 ? base.length : halo;
    put(el, 'filter', base.slice(0, at) + shift + ' ' + base.slice(at));
    if (el.tagName !== 'g') clarify(el, css, names);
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

  function hold(el) {
    if (el === current) return;
    release();
    if (!el) return;

    current = el;
    var mode = effect();
    if (mode === 'none') return;

    twins(el).forEach(function (t) { shade(t, mode); });
  }

  function seen(el) {
    return el && getComputedStyle(el).opacity !== '0';
  }

  function markAt(target, event) {
    if (!target.closest || !target.closest('svg')) return null;

    var under = event.clientX === undefined
      ? [target]
      : doc.elementsFromPoint(event.clientX, event.clientY);
    return under.map(function (el) { return el.closest(MARKS); }).filter(seen)[0] || null;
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

  doc.addEventListener('pointerover', function (e) { hold(markAt(e.target, e)); });
  doc.addEventListener('focusin', function (e) { hold(markAt(e.target, e)); });
  doc.addEventListener('focusout', release);
  doc.documentElement.addEventListener('pointerleave', release);

  win.__spEmphasis = { growth: growth, tone: tone, dot: dot };
})(window, document);
