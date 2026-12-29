(function (win, doc) {
  var sheet = win.__spSheet;
  if (!sheet || sheet.seat) return;

  var SIDE = 64;

  var box = sheet.box;
  var sorted = null;
  var picture = null;
  var frame = null;
  var cells = null;

  function shade(text) {
    var value = parseInt(text.slice(1), 16);

    return (0xff000000 | (value & 255) << 16 | value & 0xff00 | value >> 16) >>> 0;
  }

  function tile(value, axis) {
    var at = Math.floor(value * SIDE / (box[axis + 2] * sheet.unit));

    return at < 0 ? 0 : Math.min(at, SIDE - 1);
  }

  function gather(points) {
    var count = points.length / 2;
    var cell = new Uint16Array(count);
    var starts = new Uint32Array(SIDE * SIDE + 1);
    var tidy = new Int16Array(points.length);
    var i;

    for (i = 0; i < count; i++) {
      cell[i] = tile(points[2 * i + 1], 1) * SIDE + tile(points[2 * i], 0);
      starts[cell[i] + 1]++;
    }

    for (i = 0; i < SIDE * SIDE; i++) starts[i + 1] += starts[i];

    var next = starts.slice();

    for (i = 0; i < count; i++) {
      var to = next[cell[i]]++;

      tidy[2 * to] = points[2 * i];
      tidy[2 * to + 1] = points[2 * i + 1];
    }

    return { points: tidy, starts: starts };
  }

  function blank() {
    if (picture) {
      cells.fill(0);
      return;
    }

    picture = doc.createElement('canvas');
    picture.width = box[2];
    picture.height = box[3];
    frame = picture.getContext('2d').createImageData(box[2], box[3]);
    cells = new Uint32Array(frame.data.buffer);
  }

  function within(range) {
    var base = sheet.base();

    return [0, 1].map(function (axis) {
      var span = base[axis][1] - base[axis][0];

      return box[axis] + (range[axis][0] - base[axis][0]) / span * box[axis + 2];
    }).concat([0, 1].map(function (axis) {
      return (range[axis][1] - range[axis][0]) / (base[axis][1] - base[axis][0]) * box[axis + 2];
    }));
  }

  function range(wanted, of) {
    return [0, 1].map(function (axis) {
      var span = (of[axis][1] - of[axis][0]) / box[axis + 2];
      var from = of[axis][0] + (wanted[axis] - box[axis]) * span;

      return [from, from + wanted[axis + 2] * span];
    });
  }

  function whole(wanted) {
    return wanted.every(function (at, i) { return Math.abs(at - box[i]) < 1e-6; });
  }

  sheet.full = box;
  sheet.deepest = 2 * sheet.unit;

  function pixels(axis) {
    var size = box[axis + 2];
    var ends = sheet.view()[axis];
    var scale = size / (ends[1] - ends[0]);
    var table = new Int32Array(size * sheet.unit + 1);

    for (var value = 0; value < table.length; value++) {
      var at = Math.floor((value - ends[0]) * scale);

      table[value] = at >= 0 && at < size ? at : -1;
    }

    return table;
  }

  function stamp(points, start, end, ink, columns, rows) {
    var out = cells;
    var width = box[2];

    for (var i = start; i < end; i += 2) {
      var x = columns[points[i]];
      var y = rows[points[i + 1]];

      if (!(x >= 0 && y >= 0)) continue;

      var at = y * width + x;

      out[at] = ink;
      out[at + width] = ink;
      if (x + 1 === width) continue;
      out[at + 1] = ink;
      out[at + width + 1] = ink;
    }
  }

  function seen(axis) {
    return sheet.view()[axis].map(function (value) { return tile(value, axis); });
  }

  sheet.stamp = function (ctx, colours) {
    var across = seen(0);
    var down = seen(1);
    var columns = pixels(0);
    var rows = pixels(1);

    blank();
    sorted = sorted || Array.prototype.map.call(sheet.groups, gather);

    sorted.forEach(function (group, index) {
      if (sheet.hidden[index]) return;

      var ink = shade(colours[index] || colours[0]);

      for (var row = down[0]; row <= down[1]; row++) {
        var start = group.starts[row * SIDE + across[0]];
        var end = group.starts[row * SIDE + across[1] + 1];

        stamp(group.points, 2 * start, 2 * end, ink, columns, rows);
      }
    });

    picture.getContext('2d').putImageData(frame, 0, 0);
    ctx.drawImage(picture, box[0], box[1]);
  };

  sheet.stale = function () { sorted = null; };

  sheet.seat = function () { return box; };

  sheet.show = function (wanted) {
    sheet.look(whole(wanted) ? null : range(wanted, sheet.base()));
  };

  sheet.restore = function () { sheet.look(null); };

  sheet.hold = function () { return sheet.view(); };

  sheet.resume = function (kept) { return within(kept); };

  sheet.at = function (event) {
    var area = sheet.cv.getBoundingClientRect();
    var spot = [
      (event.clientX - area.left) * sheet.cv.width / area.width,
      (event.clientY - area.top) * sheet.cv.height / area.height
    ];

    return [0, 1].map(function (axis) {
      return Math.max(0, Math.min(1, (spot[axis] - box[axis]) / box[axis + 2]));
    });
  };

  sheet.picks = function (wanted) {
    var ends = range(wanted, sheet.view());
    var found = [];
    var alone = sheet.groups.length === 1;

    sheet.groups.forEach(function (points, group) {
      if (sheet.hidden[group]) return;

      for (var i = 0; i < points.length; i += 2) {
        var inside = points[i] >= ends[0][0] && points[i] <= ends[0][1]
          && points[i + 1] >= ends[1][0] && points[i + 1] <= ends[1][1];

        if (inside && alone) found.push(i / 2);
      }
    });

    return found;
  };
})(window, document);
