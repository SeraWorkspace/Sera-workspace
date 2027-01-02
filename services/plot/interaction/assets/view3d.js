var UNBOUND = false;

function zoomBy(factor) {
  var near = Math.min(0.3, zoom0);
  var far = zoom0 * (UNBOUND ? 5 : 1);

  zoom = Math.max(near, Math.min(far, zoom * factor));
  wake();
}

function kept(pan, low, high, size) {
  var ends = [-size / 2 - low, size / 2 - high];

  return Math.max(Math.min(0, ends[0], ends[1]), Math.min(Math.max(0, ends[0], ends[1]), pan));
}

function holdPan() {
  if (UNBOUND) return;

  var spots = cV.map(function (corner) {
    return pj(corner[0], corner[1], corner[2]);
  });

  var shut = spots.some(function (spot) {
    return !spot;
  });

  var across = shut ? [-2 * W, 2 * W] : spots.map(function (spot) {
    return spot.x * sc;
  });

  var down = shut ? [-2 * H, 2 * H] : spots.map(function (spot) {
    return -spot.y * sc;
  });

  panX = kept(panX, Math.min.apply(null, across), Math.max.apply(null, across), W);
  panY = kept(panY, Math.min.apply(null, down), Math.max.apply(null, down), H);
}

function reframe(resize) {
  var away = zoom / zoom0;
  var before = frameZoom();

  resize();

  zoom0 *= Math.max(1, frameZoom() / before);
  zoom = zoom0 * away;
}

function tinted() {
  return BG === 'transparent' ? window.__spHost.dark(cv) : darkBg(BG);
}

function retint() {
  var now = tinted();

  if (now === isDark) return;

  isDark = now;
  wake();
}
