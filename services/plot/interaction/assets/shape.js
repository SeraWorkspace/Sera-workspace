(function (win) {
  if (win.__spShape) return;

  var RELATIVE = /[a-z]/;
  var STEP = /[MLHVCSQTAZ][^MLHVCSQTAZ]*/gi;
  var HIGHEST = Infinity;
  var LOWEST = -Infinity;
  var WIDTHS = { M: 2, L: 2, H: 1, V: 1, C: 6, S: 4, Q: 4, T: 2, A: 7, Z: 0 };

  function numbers(text) {
    return (String(text).match(/-?\d*\.?\d+(?:e-?\d+)?/g) || []).map(Number);
  }

  function pairs(values) {
    return values.reduce(function (found, v, i) {
      if (i % 2) found[found.length - 1].push(v);
      else found.push([v]);
      return found;
    }, []);
  }

  function two(value) {
    return value.toFixed(2);
  }

  function joined(points) {
    return points.map(function (p) { return two(p[0]) + ',' + two(p[1]); }).join(' ');
  }

  function get(el, names) {
    return names.map(function (name) { return +el.getAttribute(name) || 0; });
  }

  function write(el, attrs) {
    Object.keys(attrs).forEach(function (name) { el.setAttribute(name, two(attrs[name])); });
  }

  function box(from, to) {
    return {
      x: Math.min(from[0], to[0]),
      y: Math.min(from[1], to[1]),
      width: Math.abs(to[0] - from[0]),
      height: Math.abs(to[1] - from[1])
    };
  }

  function centred(names) {
    return {
      read: function (el) { return [get(el, names)]; },
      write: function (el, points) {
        el.setAttribute(names[0], two(points[0][0]));
        el.setAttribute(names[1], two(points[0][1]));
      }
    };
  }

  function listed(el) {
    return pairs(numbers(el.getAttribute('points')));
  }

  function scribble(el, points) {
    el.setAttribute('points', joined(points));
  }

  function chunks(values, size) {
    var found = [];

    for (var i = 0; i < values.length && size; i += size) found.push(values.slice(i, i + size));
    return found.length ? found : [[]];
  }

  function placed(name, values, pen, relative) {
    var from = relative ? pen : [0, 0];

    if (name === 'H') return [values[0] + from[0], pen[1]];
    if (name === 'V') return [pen[0], values[0] + from[1]];

    var lead = name === 'A' ? 5 : 0;

    return values.map(function (v, i) { return i < lead ? v : v + from[(i - lead) % 2]; });
  }

  function steps(el) {
    var parts = el.getAttribute('d').match(STEP) || [];
    var pen = [0, 0];
    var start = [0, 0];

    return parts.reduce(function (found, text) {
      var name = text[0].toUpperCase();
      var relative = RELATIVE.test(text[0]);

      chunks(numbers(text.slice(1)), WIDTHS[name]).forEach(function (own, i) {
        var values = placed(name, own, pen, relative);
        var lead = name === 'A' ? 5 : 0;
        var op = name === 'H' || name === 'V' || (name === 'M' && i) ? 'L' : name;
        var step = { op: op, lead: values.slice(0, lead), points: pairs(values.slice(lead)) };

        pen = step.points.length ? step.points[step.points.length - 1] : start;
        if (name === 'M' && !i) start = pen;
        found.push(step);
      });

      return found;
    }, []);
  }

  var KINDS = {
    circle: centred(['cx', 'cy']),
    ellipse: centred(['cx', 'cy']),
    text: centred(['x', 'y']),
    polyline: { read: listed, write: scribble },
    polygon: { read: listed, write: scribble },

    line: {
      read: function (el) { return pairs(get(el, ['x1', 'y1', 'x2', 'y2'])); },
      write: function (el, p) { write(el, { x1: p[0][0], y1: p[0][1], x2: p[1][0], y2: p[1][1] }); }
    },

    rect: {
      read: function (el) {
        var at = get(el, ['x', 'y', 'width', 'height']);
        return [[at[0], at[1]], [at[0] + at[2], at[1] + at[3]]];
      },
      write: function (el, p) { write(el, box(p[0], p[1])); }
    },

    path: {
      read: function (el) {
        return steps(el).reduce(function (all, step) { return all.concat(step.points); }, []);
      },
      write: function (el, points, leaf) {
        var used = 0;

        el.setAttribute('d', leaf.steps.map(function (step) {
          var own = points.slice(used, used + step.points.length);
          used += own.length;
          return step.op + step.lead.concat(own.length ? joined(own) : []).join(' ');
        }).join(' '));
      }
    }
  };

  function extent(values) {
    return values.reduce(function (range, v) {
      return [Math.min(range[0], v), Math.max(range[1], v)];
    }, [HIGHEST, LOWEST]);
  }

  win.__spShape = {
    MARKS: Object.keys(KINDS).join(','),
    kinds: KINDS,
    steps: steps,
    numbers: numbers,
    joined: joined,
    two: two,
    extent: extent
  };
})(window);
