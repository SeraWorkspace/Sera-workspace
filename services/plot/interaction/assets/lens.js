function lens(groups, hidden, box, unit) {
  var home = [[0, box[2] * unit], [0, box[3] * unit]];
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

  return {
    x: function (value) { return place(value, 0); },
    y: function (value) { return place(value, 1); },
    across: function (part) { return view === home ? part : share(part, 0); },
    up: function (part) { return view === home ? part : 1 - share(1 - part, 1); },
    fit: function () {
      var partial = groups.some(function (points, group) { return hidden[group]; });
      view = partial ? home.map(range) : home;
    },
    clip: function (ctx) {
      if (view === home) return;
      ctx.beginPath();
      ctx.rect(box[0], box[1], box[2], box[3]);
      ctx.clip();
    }
  };
}
