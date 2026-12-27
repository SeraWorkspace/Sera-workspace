(function (win, doc) {
  var note = doc.querySelector('svg [data-flow]');
  var svg = note && note.ownerSVGElement;
  if (!svg || svg.__spFlow || note.dataset.flow === 'drawn') return;

  var spec = note.dataset;
  var whole = +spec.whole || 100;
  var frame = (spec.frame || svg.getAttribute('data-sp') || '0,0,1,1').split(',').map(Number);
  var left = frame[0];
  var top = frame[1];
  var width = frame[2];
  var height = frame[3];
  var lying = spec.lying === '1';
  var reach = lying ? width : height;
  var ring = spec.ring && spec.ring.split(',').map(Number);

  var OWNER = '[data-item],[data-series]';

  var ruler = null;
  var rings = [];
  var count = 0;
  var columns = [];

  function list(selector) {
    return Array.prototype.slice.call(svg.querySelectorAll(selector));
  }

  function zeros() {
    return columns.map(function () { return 0; });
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

  function across(count) {
    return columns.map(function (_, i) {
      var x = left + i * width / Math.max(count - 1, 1);
      return spec.snap ? Math.trunc(x) : x;
    });
  }

  function slot(rank, count) {
    if (!spec.cells) return { from: 0, size: 0 };

    var room = (lying ? height : width) / spec.cells;
    var piled = spec.flow !== 'overlay';
    var fill = +spec.fill || (piled ? 0.62 : 0.88);
    var size = piled ? room * fill : room / (count + 0.8) * fill;

    var margin = (room - size * (piled ? 1 : count)) / 2;

    return { from: margin + (piled ? 0 : rank * size), size: size };
  }

  function at(x, y) {
    return x.toFixed(2) + ',' + y.toFixed(2);
  }

  var CURVES = {
    linear: function (path) {
      return path.map(function (p) { return ' L' + at(p[0], p[1]); }).join('');
    },

    step: function (path) {
      return path.map(function (p, i) {
        var before = path[i - 1];
        var middle = before && (before[0] + p[0]) / 2;
        var bend = before ? ' L' + at(middle, before[1]) + ' L' + at(middle, p[1]) : '';
        return bend + ' L' + at(p[0], p[1]);
      }).join('');
    },

    spline: function (path) {
      if (path.length < 3) return CURVES.linear(path.slice(1));

      return path.slice(1).map(function (next, i) {
        var from = path[i];
        var before = path[i - 1] || from;
        var after = path[i + 2] || next;
        return ' C' + at(from[0] + (next[0] - before[0]) / 6, from[1] + (next[1] - before[1]) / 6)
          + ' ' + at(next[0] - (after[0] - from[0]) / 6, next[1] - (after[1] - from[1]) / 6)
          + ' ' + at(next[0], next[1]);
      }).join('');
    }
  };

  CURVES.smooth = function (path) {
    if (path.length < 3) return CURVES.linear(path.slice(1));

    var end = path[path.length - 1];
    return path.slice(1, -1).map(function (p, i) {
      var next = path[i + 2];
      return ' Q' + at(p[0], p[1]) + ' ' + at((p[0] + next[0]) / 2, (p[1] + next[1]) / 2);
    }).join('') + ' L' + at(end[0], end[1]);
  };

  function spoke(value, i) {
    var turn = -Math.PI / 2 + 2 * Math.PI * i / count;

    return [ring[0] + value * Math.cos(turn), ring[1] + value * Math.sin(turn)];
  }

  function points(values) {
    return ring ? values.map(spoke) : across(count).map(function (x, i) { return [x, values[i]]; });
  }

  function loop(values) {
    return 'M' + points(values).map(function (p) { return at(p[0], p[1]); }).join(' L') + ' Z';
  }

  function outline(goal, run) {
    if (ring) return loop(goal.high) + ' ' + loop(goal.low);

    var curve = CURVES[spec.curve] || CURVES.linear;
    var high = points(goal.high).slice(run[0], run[1]);
    var low = points(goal.low).slice(run[0], run[1]).reverse();
    var flat = spec.flow === 'overlay';

    return 'M' + at(high[0][0], high[0][1]) + curve(high)
      + ' L' + at(low[0][0], low[0][1])
      + (flat ? ' L' + at(low[low.length - 1][0], low[low.length - 1][1]) : curve(low)) + ' Z';
  }

  function set(el, attrs) {
    Object.keys(attrs).forEach(function (name) { el.setAttribute(name, attrs[name].toFixed(2)); });
  }

  function drawCells(item, goal) {
    var room = (lying ? height : width) / spec.cells;

    item.parts.forEach(function (part) {
      var from = (lying ? top : left) + part.at * room + goal.from;
      var low = goal.low[part.at];
      var high = goal.high[part.at];
      var long = Math.abs(high - low);

      if (part.label) {
        part.small = long < part.label;
        set(part.el, lying
          ? { x: high + 3, y: from + goal.size / 2 + 4 }
          : { x: from + goal.size / 2, y: high - 2 });
      } else {
        set(part.el, lying
          ? { x: low, width: long, y: from, height: goal.size }
          : { x: from, width: goal.size, y: high, height: long });
      }
    });
  }

  function drawCurve(item, goal) {
    item.parts.forEach(function (part) {
      if (part.el.tagName === 'circle') {
        set(part.el, { cy: goal.high[part.at] });
      } else if (part.el.tagName === 'path') {
        part.el.setAttribute('d', outline(goal, part.run));
      } else {
        var line = points(goal.high).slice(part.run[0], part.run[1]);

        part.el.setAttribute('points', line.map(function (p) { return at(p[0], p[1]); }).join(' '));
      }
    });
  }

  function identity(el) {
    return el.closest('[data-item]')
      ? el.closest('[data-item]').getAttribute('data-item')
      : el.closest('[data-series]').getAttribute('data-series');
  }

  function runs(values) {
    if (spec.flow !== 'overlay' || ring) return [[0, values.length]];

    return values.reduce(function (found, value, i) {
      var last = found[found.length - 1];

      if (isNaN(value)) return found;
      if (last && last[1] === i) last[1] = i + 1;
      else found.push([i, i + 1]);
      return found;
    }, []);
  }

  function traced(id, tag) {
    return list(tag).filter(function (el) {
      return el.closest(OWNER) && !el.closest('[data-legend]') && identity(el) === id;
    });
  }

  function parted(shapes, values) {
    var spans = runs(values);

    return shapes.map(function (el, i) {
      var run = spans[i] || [0, values.length];
      return { el: el, run: run, at: run[0] };
    });
  }

  function drawnBy(id, shape, values) {
    if (shape.tagName !== 'metadata') {
      return [shape].concat(list('polyline[data-item="' + id + '"]').filter(function (el) {
        return el !== shape;
      })).map(function (el) { return { el: el, run: [0, values.length] }; });
    }

    var alone = 'circle:not([data-idx])';

    var kinds = ['path', 'polyline'].filter(function (tag) { return traced(id, tag).length; });

    return (kinds.length ? kinds : [alone]).reduce(function (parts, tag) {
      return parts.concat(parted(traced(id, tag + ',' + alone), values));
    }, []);
  }

  function curves() {
    return list('[data-vals]').map(function (shape) {
      var id = identity(shape);
      var values = shape.getAttribute('data-vals').split(',').map(function (v) {
        return v === '' ? NaN : +v;
      });
      var dots = list('circle[data-idx][data-series="' + id + '"]').map(function (el) {
        return { el: el, at: +el.getAttribute('data-idx') - id * values.length };
      });

      return { id: id, values: values, parts: drawnBy(id, shape, values).concat(dots) };
    });
  }

  function cells() {
    var found = {};

    list('rect[data-idx][data-series]').forEach(function (el) {
      var id = identity(el);
      var index = +el.getAttribute('data-idx');
      var place = Math.floor(index / spec.per);
      var item = found[id] = found[id] || { id: id, values: [], parts: [] };

      item.values[place] = +el.getAttribute('data-v');
      item.parts.push({ el: el, at: place });
      list('[data-of="' + index + '"]').forEach(function (text) {
        item.parts.push({ el: text, at: place, label: +text.getAttribute('data-least') || 1 });
      });
    });

    return Object.keys(found).map(function (id) { return found[id]; });
  }

  function bandsOf(shown) {
    return PILES[spec.flow](shown);
  }

  function place(range) {
    return function (value) {
      var part = ((isFinite(value) ? value : range[0]) - range[0]) / (range[1] - range[0]);
      var held = Math.max(0, Math.min(1, part));
      if (ring) return ring[2] + held * (ring[3] - ring[2]);

      var spot = lying ? left + held * reach : top + (1 - held) * reach;
      return spec.snap ? Math.trunc(spot) : spot;
    };
  }

  var model = {
    capture: function () {
      var items = (spec.cells ? cells() : curves()).sort(function (a, b) { return a.id - b.id; });

      count = items.reduce(function (most, item) { return Math.max(most, item.values.length); }, 0);
      columns = Array.apply(null, { length: count });
      rings = list('[data-ring]').map(function (el) { return { el: el, text: el.textContent }; });
      ruler = ring ? null : new win.__spStage.Ruler(svg, lying ? 'x' : 'y', frame);

      return items;
    },

    goals: function (shown) {
      var bands = bandsOf(shown);
      var spot = place(domain(bands));

      return bands.reduce(function (goals, band, rank) {
        goals[band.item.id] = Object.assign(slot(rank, bands.length), {
          low: band.low.map(spot),
          high: band.high.map(spot)
        });
        return goals;
      }, {});
    },

    draw: spec.cells ? drawCells : drawCurve,

    axis: function (shown) {
      var range = domain(bandsOf(shown));

      if (ruler) ruler.draw(range, +spec.rows);
      rings.forEach(function (mark) {
        var part = mark.el.getAttribute('data-ring');

        mark.el.textContent = (range[0] + part * (range[1] - range[0])).toFixed(2);
      });
    },

    home: function () {
      if (ruler) ruler.restore();
      rings.forEach(function (mark) { mark.el.textContent = mark.text; });
    }
  };

  svg.__spFlow = new win.__spStage.Stage(svg, model);
})(window, document);
