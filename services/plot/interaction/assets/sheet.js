(function (win, doc) {
  var sheet = win.__spSheet;
  if (!sheet || sheet.seat) return;

  var box = sheet.box;
  var picture = null;
  var frame = null;
  var cells = null;

  function shade(text) {
    var value = parseInt(text.slice(1), 16);

    return (0xff000000 | (value & 255) << 16 | value & 0xff00 | value >> 16) >>> 0;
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

  sheet.stamp = function (ctx, colours) {
    var view = sheet.view();
    var width = box[2];
    var height = box[3];
    var left = view[0][0];
    var top = view[1][0];
    var across = width / (view[0][1] - left);
    var down = height / (view[1][1] - top);

    blank();

    sheet.groups.forEach(function (points, group) {
      if (sheet.hidden[group]) return;

      var ink = shade(colours[group] || colours[0]);

      for (var i = 0; i < points.length; i += 2) {
        var x = (points[i] - left) * across;
        var y = (points[i + 1] - top) * down;

        if (x < 0 || y < 0 || x >= width || y >= height) continue;

        var at = (y | 0) * width + (x | 0);
        var last = (x | 0) === width - 1;

        cells[at] = ink;
        if (!last) cells[at + 1] = ink;
        cells[at + width] = ink;
        if (!last) cells[at + width + 1] = ink;
      }
    });

    picture.getContext('2d').putImageData(frame, 0, 0);
    ctx.drawImage(picture, box[0], box[1]);
  };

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
