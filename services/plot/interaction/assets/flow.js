(function (win, doc) {
  var svg = doc.querySelector('svg [data-flow]');
  svg = svg && svg.ownerSVGElement;
  if (!svg || svg.__spFlow) return;

  var FADE = 200;
  var MOVE = 320;

  var spec = svg.querySelector('[data-flow]').dataset;
  var whole = +spec.whole || 100;
  var frame = svg.getAttribute('data-sp').split(',').map(Number);
  var left = frame[0];
  var top = frame[1];
  var width = frame[2];
  var height = frame[3];

  var still = win.matchMedia && win.matchMedia('(prefers-reduced-motion: reduce)');
  var hidden = {};
  var home = null;
  var frameId = 0;

  function list(selector) {
    return Array.prototype.slice.call(svg.querySelectorAll(selector));
  }

  function zeros() {
    return home.series[0].values.map(function () { return 0; });
  }

  function extent(rows) {
    return rows.reduce(function (range, row) {
      return row.reduce(function (r, v) {
        return isFinite(v) ? [Math.min(r[0], v), Math.max(r[1], v)] : r;
      }, range);
    }, [0, 0]);
  }

  function piled(shown, start, scale) {
    var level = start;

    return shown.map(function (item) {
      var low = level;
      level = low.map(function (v, i) { return v + (item.values[i] || 0) * scale(i); });
      return { item: item, low: low, high: level };
    });
  }

  function totals(shown) {
    return zeros().map(function (_, i) {
      return shown.reduce(function (sum, item) { return sum + (item.values[i] || 0); }, 0);
    });
  }

  function one() {
    return 1;
  }

  var PILES = {
    overlay: function (shown) {
      return shown.map(function (item) {
        return { item: item, low: zeros(), high: item.values };
      });
    },

    stack: function (shown) {
      return piled(shown, zeros(), one);
    },

    percent: function (shown) {
      var sums = totals(shown);
      return piled(shown, zeros(), function (i) { return sums[i] > 0 ? whole / sums[i] : 0; });
    },

    stream: function (shown) {
      return piled(shown, totals(shown).map(function (sum) { return -sum / 2; }), one);
    }
  };

  function domain(bands) {
    if (spec.flow === 'percent') return [0, whole];

    var range = extent(bands.reduce(function (rows, band) {
      return rows.concat([band.low, band.high]);
    }, []));
    var high = Math.max(range[1], +spec.floor || 0);

    return [range[0], high - range[0] < 1e-9 ? range[0] + 1 : high];
  }

  function xs() {
    var count = home.series[0].values.length;

    return home.series[0].values.map(function (_, i) {
      var x = left + i * width / Math.max(count - 1, 1);
      return spec.snap ? Math.trunc(x) : x;
    });
  }

  function at(x, y) {
    return x.toFixed(2) + ',' + y.toFixed(2);
  }

  var CURVES = {
    linear: function (points) {
      return points.map(function (p) { return ' L' + at(p[0], p[1]); }).join('');
    },

    step: function (points) {
      return points.map(function (p, i) {
        var before = points[i - 1];
        var middle = before && (before[0] + p[0]) / 2;
        var bend = before ? ' L' + at(middle, before[1]) + ' L' + at(middle, p[1]) : '';
        return bend + ' L' + at(p[0], p[1]);
      }).join('');
    },

    spline: function (points) {
      if (points.length < 3) return CURVES.linear(points.slice(1));

      return points.slice(1).map(function (next, i) {
        var from = points[i];
        var before = points[i - 1] || from;
        var after = points[i + 2] || next;
        return ' C' + at(from[0] + (next[0] - before[0]) / 6, from[1] + (next[1] - before[1]) / 6)
          + ' ' + at(next[0] - (after[0] - from[0]) / 6, next[1] - (after[1] - from[1]) / 6)
          + ' ' + at(next[0], next[1]);
      }).join('');
    }
  };

  CURVES.smooth = function (points) {
    if (points.length < 3) return CURVES.linear(points.slice(1));

    var end = points[points.length - 1];
    return points.slice(1, -1).map(function (p, i) {
      var next = points[i + 2];
      return ' Q' + at(p[0], p[1]) + ' ' + at((p[0] + next[0]) / 2, (p[1] + next[1]) / 2);
    }).join('') + ' L' + at(end[0], end[1]);
  };

  function points(ys) {
    return home.xs.map(function (x, i) { return [x, ys[i]]; });
  }

  function outline(band) {
    var curve = CURVES[spec.curve] || CURVES.linear;
    var high = points(band.high);
    var low = points(band.low).reverse();
    var flat = spec.flow === 'overlay';

    return 'M' + at(high[0][0], high[0][1]) + curve(high)
      + ' L' + at(low[0][0], low[0][1])
      + (flat ? ' L' + at(low[low.length - 1][0], low[low.length - 1][1]) : curve(low)) + ' Z';
  }

  function draw(item, band) {
    if (item.shape.tagName === 'polyline') {
      item.shape.setAttribute('points', points(band.high).map(function (p) {
        return at(p[0], p[1]);
      }).join(' '));
    } else {
      item.shape.setAttribute('d', outline(band));
    }

    item.dots.forEach(function (dot) { dot.el.setAttribute('cy', band.high[dot.at].toFixed(2)); });
    item.band = band;
  }

  function remember(el, names) {
    return { el: el, attrs: names.map(function (name) { return [name, el.getAttribute(name)]; }) };
  }

  function recall(saved) {
    saved.attrs.forEach(function (pair) {
      if (pair[1] === null) saved.el.removeAttribute(pair[0]);
      else saved.el.setAttribute(pair[0], pair[1]);
    });
  }

  function capture() {
    var shapes = list('[data-vals]').sort(function (a, b) {
      return a.getAttribute('data-series') - b.getAttribute('data-series');
    });

    home = { saved: [], ticks: axis().map(function (el) {
      return { el: el, parent: el.parentNode, next: el.nextSibling };
    }) };
    home.series = shapes.map(function (shape) {
      var id = shape.getAttribute('data-series');
      var values = shape.getAttribute('data-vals').split(',').map(function (v) {
        return v === '' ? NaN : +v;
      });
      var dots = list('circle[data-series="' + id + '"]').map(function (el) {
        home.saved.push(remember(el, ['cy']));
        return { el: el, at: +el.getAttribute('data-idx') - id * values.length };
      });

      home.saved.push(remember(shape, ['d', 'points']));
      return { id: id, values: values, shape: shape, dots: dots };
    });

    home.xs = xs();
    settle(home.series.map(function () { return 1; }));
    home.series.forEach(function (item) { item.band = home.goal[item.id]; });
  }

  function axis() {
    return list('.sp-yt,.sp-gl').filter(function (el) {
      return el.tagName === 'text' || el.getAttribute('y1') === el.getAttribute('y2');
    });
  }

  function clearAxis() {
    axis().forEach(function (el) { el.remove(); });
  }

  function homeAxis() {
    clearAxis();
    home.ticks.slice().reverse().forEach(function (tick) {
      var next = tick.next && tick.next.parentNode === tick.parent ? tick.next : null;
      tick.parent.insertBefore(tick.el, next);
    });
  }

  function plainAxis(range) {
    var tick = home.ticks.filter(function (t) { return t.el.tagName === 'text'; })[0];
    var line = home.ticks.filter(function (t) { return t.el.tagName === 'line'; })[0];
    var anchor = svg.querySelector('.sp-ax-y') || home.series[0].shape;
    var rows = +spec.rows || 6;

    clearAxis();
    if (!tick) return;

    for (var i = 0; i <= rows; i++) {
      var part = i / rows;
      var y = top + Math.trunc((1 - part) * height);
      var text = tick.el.cloneNode(true);

      if (i && line) {
        var rule = line.el.cloneNode(true);
        rule.setAttribute('y1', y);
        rule.setAttribute('y2', y);
        anchor.parentNode.insertBefore(rule, anchor);
      }

      text.setAttribute('y', y + 3);
      text.textContent = (range[0] + part * (range[1] - range[0])).toFixed(2);
      anchor.parentNode.insertBefore(text, anchor);
    }

    (win.__spAxis || []).forEach(function (restyle) { restyle(svg); });
  }

  function settle() {
    var shown = home.series.filter(function (item) { return !hidden[item.id]; });
    var bands = PILES[spec.flow](shown);
    var range = domain(bands);
    var place = function (v) {
      var part = ((isFinite(v) ? v : range[0]) - range[0]) / (range[1] - range[0]);
      var y = top + (1 - Math.max(0, Math.min(1, part))) * height;
      return spec.snap ? Math.trunc(y) : y;
    };

    home.range = range;
    home.goal = {};
    bands.forEach(function (band) {
      home.goal[band.item.id] = { low: band.low.map(place), high: band.high.map(place) };
    });
  }

  function blend(from, to, part) {
    return from.map(function (v, i) { return v + (to[i] - v) * part; });
  }

  function ease(part) {
    return part < 0.5 ? 4 * part * part * part : 1 - Math.pow(-2 * part + 2, 3) / 2;
  }

  function every(item, apply) {
    [item.shape].concat(item.dots.map(function (dot) { return dot.el; })).forEach(apply);
  }

  function alpha(item, value) {
    item.alpha = value;
    every(item, function (el) {
      el.style.transition = 'none';
      el.style.opacity = value >= 1 ? '' : +(el.getAttribute('opacity') || 1) * value;
      el.style.display = value <= 0 ? 'none' : '';
    });
  }

  function finish() {
    home.series.forEach(function (item) {
      var gone = !!hidden[item.id];
      if (!gone) draw(item, home.goal[item.id]);
      alpha(item, gone ? 0 : 1);
      every(item, function (el) { el.style.transition = ''; });
    });

    if (!Object.keys(hidden).length) home.saved.forEach(recall);
  }

  function run() {
    cancelAnimationFrame(frameId);
    settle();

    var empty = Object.keys(hidden).length === home.series.length;
    var whole = !Object.keys(hidden).length;
    var starts = home.series.map(function (item) {
      var entering = !hidden[item.id] && item.alpha === 0;
      if (entering) draw(item, home.goal[item.id]);
      return { item: item, band: item.band, alpha: item.alpha === undefined ? 1 : item.alpha };
    });
    var leaving = starts.some(function (s) { return hidden[s.item.id] && s.alpha > 0; });
    var wait = leaving ? FADE : 0;
    var moved = false;
    var begun = null;

    function move() {
      moved = true;
      if (whole) homeAxis();
      else if (!empty) plainAxis(home.range);
    }

    function step(now) {
      if (begun === null) begun = now;
      var time = now - begun;
      var shift = ease(Math.max(0, Math.min(1, (time - wait) / MOVE)));

      if (!moved && time >= wait) move();

      starts.forEach(function (s) {
        if (hidden[s.item.id]) {
          alpha(s.item, s.alpha * Math.max(0, 1 - time / FADE));
          return;
        }

        var goal = home.goal[s.item.id];
        draw(s.item, {
          low: blend(s.band.low, goal.low, shift),
          high: blend(s.band.high, goal.high, shift)
        });
        alpha(s.item, s.alpha + (1 - s.alpha) * Math.max(0, Math.min(1, (time - wait - MOVE) / FADE)));
      });

      if (time < wait + MOVE + FADE) frameId = requestAnimationFrame(step);
      else finish();
    }

    if (still && still.matches) {
      move();
      finish();
    } else {
      frameId = requestAnimationFrame(step);
    }
  }

  function toggle(id) {
    if (!home) capture();

    id = String(id);
    if (hidden[id]) delete hidden[id];
    else hidden[id] = true;

    run();
    svg.dispatchEvent(new CustomEvent('sp-flow'));
    return !!hidden[id];
  }

  svg.__spFlow = {
    toggle: toggle,
    hidden: function (id) { return !!hidden[String(id)]; }
  };
})(window, document);
