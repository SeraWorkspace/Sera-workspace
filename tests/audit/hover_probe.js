window.__spHover = (function () {
  var SHAPES = 'path,rect,circle,ellipse,polygon,polyline,line';
  var MARKS = '[data-idx],rect.bar,[data-series]:not([data-legend])';

  function hide() {
    var style = document.createElement('style');
    style.textContent = '#sp-tip,.c3t,div[id^="sptip"]{visibility:hidden!important}'
      + '*{transition:none!important;animation-duration:0s!important;animation-delay:0s!important}';
    document.head.appendChild(style);
  }

  function solid(el) {
    var css = getComputedStyle(el);
    return css.pointerEvents !== 'none' && css.display !== 'none' && +css.opacity > 0.05;
  }

  function markAt(x, y) {
    return document.elementsFromPoint(x, y)
      .map(function (el) { return el.closest(MARKS); })
      .filter(function (el) { return el && el.closest('svg') && solid(el); })[0];
  }

  function spot(el) {
    var shape = el.tagName === 'g' ? el.querySelector(SHAPES) : el;
    if (!shape || !solid(shape)) return null;

    if (shape.getPointAtLength && shape.getTotalLength()) {
      var on = shape.getPointAtLength(shape.getTotalLength() * 0.4).matrixTransform(shape.getScreenCTM());
      if (markAt(on.x, on.y) === el) return [on.x, on.y];
    }

    var box = shape.getBoundingClientRect();
    for (var i = 1; i < 12; i++) {
      for (var j = 1; j < 12; j++) {
        var x = box.x + box.width * i / 12;
        var y = box.y + box.height * j / 12;
        if (markAt(x, y) === el) return [x, y];
      }
    }
    return null;
  }

  function targets(limit) {
    var marks = Array.prototype.filter.call(document.querySelectorAll(MARKS), function (el) {
      return el.closest('svg');
    });
    var step = Math.max(1, Math.floor(marks.length / 40));
    var found = [];

    for (var i = 0; i < marks.length && found.length < limit; i += step) {
      var at = spot(marks[i]);
      if (at) found.push(at);
    }
    return found;
  }

  function tipped() {
    var tips = document.querySelectorAll('div[id^="sptip"]');

    return !!document.querySelector('.c3t.v')
      || Array.prototype.some.call(tips, function (tip) { return tip.style.opacity === '1'; });
  }

  function canvas() {
    var el = Array.prototype.filter.call(document.querySelectorAll('canvas'), function (c) {
      return c.getBoundingClientRect().width > 60;
    })[0];
    if (!el) return null;

    var box = el.getBoundingClientRect();
    return [box.x, box.y, box.width, box.height];
  }

  function scan() {
    var frame = canvas();
    if (!frame) return null;

    for (var row = 2; row < 23; row++) {
      for (var column = 2; column < 31; column++) {
        var x = frame[0] + frame[2] * column / 32;
        var y = frame[1] + frame[3] * row / 24;
        var target = document.elementFromPoint(x, y);
        if (!target) continue;

        target.dispatchEvent(new MouseEvent('mousemove', { bubbles: true, clientX: x, clientY: y }));
        if (tipped()) return [x, y];
      }
    }
    return null;
  }

  function box(x, y) {
    var mark = markAt(x, y);
    if (!mark) return null;

    var idx = mark.getAttribute('data-idx');
    var parts = idx === null ? [mark] : Array.prototype.filter.call(
      mark.closest('svg').querySelectorAll('[data-idx="' + idx + '"]'),
      function (el) { return el.getAttribute('data-series') === mark.getAttribute('data-series'); }
    );
    var edges = parts.filter(solid).map(function (el) {
      var r = el.getBoundingClientRect();
      var pad = parseFloat(getComputedStyle(el).strokeWidth) / 2 + 1;
      return [r.left - pad, r.top - pad, r.right + pad, r.bottom + pad];
    });
    var pick = function (at, choose) {
      return choose.apply(null, edges.map(function (e) { return e[at]; }));
    };
    var left = pick(0, Math.min);
    var top = pick(1, Math.min);

    return [left, top, pick(2, Math.max) - left, pick(3, Math.max) - top];
  }

  return { hide: hide, targets: targets, tipped: tipped, canvas: canvas, scan: scan, box: box };
})();
