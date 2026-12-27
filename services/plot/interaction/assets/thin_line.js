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
