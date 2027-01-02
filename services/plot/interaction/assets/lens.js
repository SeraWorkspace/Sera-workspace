function lens(groups, hidden, box, unit, cv, scale, moved) {
  var ROWS = 5;
  var home = [[0, box[2] * unit], [0, box[3] * unit]];
  var base = home;
  var view = home;

  function range(full, axis) {
    var low = Infinity;
    var high = -Infinity;

    groups.forEach(function (points, group) {
      if (hidden[group]) return;

      for (var i = axis; i < points.length; i += 2) {
        if (points[i] < low) low = points[i];
        if (points[i] > high) high = points[i];
      }
    });

    return high > low ? [low, high] : full;
  }

  function place(value, axis) {
    var from = view[axis][0];
    var span = view[axis][1] - from;

    return box[axis] + Math.floor((value - from) * box[axis + 2] / span);
  }

  function share(part, axis) {
    return (view[axis][0] + part * (view[axis][1] - view[axis][0])) / home[axis][1];
  }

  function across(part) {
    return view === home ? part : share(part, 0);
  }

  function up(part) {
    return view === home ? part : 1 - share(1 - part, 1);
  }

  function tell(name) {
    cv.dispatchEvent(new CustomEvent(name));
  }

  function even(axis) {
    var part = axis ? up : across;

    return Array.apply(null, { length: ROWS + 1 }).map(function (_, i) {
      var value = scale[axis * 2] + part(i / ROWS) * scale[axis * 2 + 1];

      return {
        at: i / ROWS,
        value: value,
        text: value >= 1000 ? Math.round(value) + '' : value.toFixed(2)
      };
    });
  }

  function round(axis) {
    var part = axis ? up : across;
    var ends = [0, 1].map(function (at) {
      return scale[axis * 2] + part(at) * scale[axis * 2 + 1];
    });
    var spots = window.__spTicks.rounded(ends[0], ends[1], ROWS);
    var exact = window.__spTicks.digits(spots.length > 1 ? spots[1] - spots[0] : spots[0]);

    return spots.map(function (value) {
      return {
        at: (value - ends[0]) / (ends[1] - ends[0]),
        value: value,
        text: value.toFixed(exact)
      };
    });
  }

  function ticks(axis) {
    return view === base ? even(axis) : round(axis);
  }

  function rule(ctx, from, to) {
    ctx.beginPath();
    ctx.moveTo(from[0], from[1]);
    ctx.lineTo(to[0], to[1]);
    ctx.stroke();
  }

  var self = {
    cv: cv,
    box: box,
    unit: unit,
    groups: groups,
    hidden: hidden,
    x: function (value) { return place(value, 0); },
    y: function (value) { return place(value, 1); },
    across: across,
    up: up,
    base: function () { return base; },
    view: function () { return view; },
    rest: function () { return view === base; },
    ticks: ticks,
    rule: rule,
    stale: function () {},

    look: function (wanted) {
      view = wanted || base;
      moved();
    },

    fit: function () {
      var partial = groups.some(function (points, group) { return hidden[group]; });

      tell('sp-flow-before');
      base = partial ? home.map(range) : home;
      view = base;
      tell('sp-flow-end');
    },

    holds: function (x, y) {
      return view === home || (x >= box[0] && x <= box[0] + box[2]
        && y >= box[1] && y <= box[1] + box[3]);
    },

    clip: function (ctx) {
      if (view === home) return;
      ctx.beginPath();
      ctx.rect(box[0], box[1], box[2], box[3]);
      ctx.clip();
    },

    axes: function (ctx, grid) {
      var left = box[0];
      var right = box[0] + box[2];
      var top = box[1];
      var bottom = box[1] + box[3];
      var rows = ticks(1);

      function level(tick) {
        return top + Math.round((1 - tick.at) * box[3]);
      }

      if (grid) {
        ctx.strokeStyle = '#e2e8f0';
        ctx.lineWidth = 0.5;
        rows.filter(function (tick) { return tick.at > 0; }).forEach(function (tick) {
          rule(ctx, [left, level(tick)], [right, level(tick)]);
        });
      }

      ctx.strokeStyle = '#cbd5e1';
      ctx.lineWidth = 1;
      rule(ctx, [left, top], [left, bottom]);
      rule(ctx, [left, bottom], [right, bottom]);

      ctx.fillStyle = '#6b7280';
      ctx.font = '9px Arial';
      ctx.textAlign = 'end';
      rows.forEach(function (tick) { ctx.fillText(tick.text, left - 4, level(tick) + 3); });

      ctx.textAlign = 'center';
      ticks(0).forEach(function (tick) {
        ctx.fillText(tick.text, left + Math.round(tick.at * box[2]), bottom + 14);
      });
    },

    points: function (ctx, colours) {
      if (view !== base) {
        self.stamp(ctx, colours);
        return;
      }

      groups.forEach(function (points, group) {
        if (hidden[group]) return;
        ctx.fillStyle = colours[group] || colours[0];

        for (var i = 0; i < points.length; i += 2) {
          ctx.fillRect(place(points[i], 0), place(points[i + 1], 1), 2, 2);
        }
      });
    }
  };

  window.__spSheet = self;
  return self;
}
