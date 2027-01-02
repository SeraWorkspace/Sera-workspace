function thin(points, count, sight) {
  var FAR = Number.MAX_VALUE;
  var kept = [];
  var round = sight.whole ? Math.floor : Number;
  var least = sight.left - 1 / sight.across;
  var most = sight.left + (sight.width + 1) / sight.across;
  var i = 0;

  function level(at) {
    return round((points[2 * at + 1] - sight.top) * sight.down);
  }

  function keep(at) {
    kept.push(round((points[2 * at] - sight.left) * sight.across), level(at));
  }

  function ends(x) {
    if (x < least) return [-FAR, least];
    if (x >= most) return [most, FAR];

    var column = Math.floor((x - sight.left) * sight.across);

    return [column, column + 1].map(function (at) { return sight.left + at / sight.across; });
  }

  while (i < count) {
    var from = i;
    var x = points[2 * i];
    var side = ends(x);
    var start = Math.min(x, side[0]);
    var stop = Math.max(x + 1e-9, side[1]);
    var away = x < least || x >= most;
    var low = i;
    var high = i;
    var bottom = points[2 * i + 1];
    var top = bottom;

    for (i++; i < count; i++) {
      x = points[2 * i];
      if (x < start || x >= stop) break;

      var y = points[2 * i + 1];

      if (y < bottom) {
        bottom = y;
        low = i;
      } else if (y > top) {
        top = y;
        high = i;
      }
    }

    var last = i - 1;

    keep(from);
    if (!away && level(low) !== level(from)) keep(low);
    if (!away && level(high) !== level(low)) keep(high);
    if (last !== from && (away || level(last) !== level(high))) keep(last);
  }

  return kept;
}
