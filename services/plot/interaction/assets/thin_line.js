function thin(points, count) {
  var kept = [];
  var i = 0;

  while (i < count) {
    var x = points[2 * i];
    var first = points[2 * i + 1];
    var low = first;
    var high = first;
    var last = first;

    for (i++; i < count && points[2 * i] === x; i++) {
      last = points[2 * i + 1];
      if (last < low) low = last;
      if (last > high) high = last;
    }

    kept.push(x, first);
    if (low !== first) kept.push(x, low);
    if (high !== low) kept.push(x, high);
    if (last !== high) kept.push(x, last);
  }

  return kept;
}

function side(x, left, right) {
  return x < left ? -1 : x > right ? 1 : 0;
}

function trace(ctx, points, left, right) {
  var before = 0;
  var here = side(points[0], left, right);

  for (var i = 0; i < points.length; i += 2) {
    var after = i + 2 < points.length ? side(points[i + 2], left, right) : 0;
    var hidden = here !== 0 && before === here && after === here;

    if (!hidden) ctx.lineTo(points[i], points[i + 1]);

    before = here;
    here = after;
  }
}
