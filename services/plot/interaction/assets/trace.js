function fmt(value) {
  return Math.abs(value) >= 1000
    ? Math.round(value).toLocaleString()
    : (Math.round(value * 100) / 100).toString();
}

function sight() {
  var range = view.view();
  var left = range[0][0];
  var top = range[1][0];

  return {
    left: left,
    top: top,
    across: pW / (range[0][1] - left),
    down: pH / (range[1][1] - top),
    width: pW,
    whole: view.rest()
  };
}

function label(tick) {
  return view.rest() ? fmt(tick.value) : tick.text;
}

function frame() {
  ctx.strokeStyle = '#e2e8f0';
  ctx.fillStyle = '#6b7280';
  ctx.font = '9px Arial,sans-serif';
  ctx.textAlign = 'center';

  view.ticks(0).forEach(function (tick) {
    var x = pL + tick.at * pW;

    if (GL) view.rule(ctx, [x, pT], [x, pT + pH]);
    ctx.fillText(label(tick), x, pT + pH + 14);
  });

  ctx.textAlign = 'right';

  view.ticks(1).forEach(function (tick) {
    var y = pT + pH - tick.at * pH;

    if (GL) view.rule(ctx, [pL, y], [pL + pW, y]);
    ctx.fillText(label(tick), pL - 6, y + 3);
  });

  ctx.strokeStyle = '#64748b';
  ctx.beginPath();
  ctx.moveTo(pL, pT);
  ctx.lineTo(pL, pT + pH);
  ctx.lineTo(pL + pW, pT + pH);
  ctx.stroke();
}

function names() {
  ctx.textAlign = 'center';
  ctx.fillStyle = '#374151';
  if (XL) ctx.fillText(XL, pL + pW / 2, H - 6);
  if (!YL) return;

  ctx.save();
  ctx.translate(14, pT + pH / 2);
  ctx.rotate(-Math.PI / 2);
  ctx.fillText(YL, 0, 0);
  ctx.restore();
}

function line() {
  THIN = THIN || thin(PTS, N, {
    left: 0,
    top: 0,
    across: 1,
    down: 1,
    width: Number.MAX_VALUE,
    whole: true
  });

  var spots = thin(THIN, THIN.length / 2, sight());

  ctx.strokeStyle = COLOR;
  ctx.lineWidth = 1.6;
  ctx.beginPath();
  for (var i = 0; i < spots.length; i += 2) ctx.lineTo(spots[i], spots[i + 1]);
  ctx.stroke();
}

function dots() {
  var from = sight();

  ctx.fillStyle = COLOR;

  for (var i = 0; i < N; i++) {
    var x = (PTS[i * 2] - from.left) * from.across;
    var y = (PTS[i * 2 + 1] - from.top) * from.down;

    if (x < -3 || x > pW + 3 || y < -3 || y > pH + 3) continue;
    ctx.beginPath();
    ctx.arc(x, y, 2.2, 0, 6.2832);
    ctx.fill();
  }
}

function draw() {
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.fillStyle = '#ffffff';
  ctx.fillRect(0, 0, W, H);
  ctx.lineWidth = 1;
  ctx.textAlign = 'center';
  ctx.fillStyle = '#1a202c';
  ctx.font = '700 15px -apple-system,Arial,sans-serif';
  if (TITLE) ctx.fillText(TITLE, W / 2, 22);

  frame();
  names();

  ctx.save();
  ctx.beginPath();
  ctx.rect(pL, pT, pW, pH);
  ctx.clip();
  ctx.translate(pL, pT);
  if (MODE === 1) line();
  else dots();
  ctx.restore();
}

function point(event) {
  var area = cv.getBoundingClientRect();

  return [event.clientX - area.left, event.clientY - area.top];
}

function hover(at) {
  var outside = at[0] < pL || at[0] > pL + pW || at[1] < pT || at[1] > pT + pH;
  var found = outside ? -1 : nearest(at[0], at[1]);

  if (found < 0) {
    off();
    return;
  }

  var x = view.x(PTS[found * 2]);
  var y = view.y(PTS[found * 2 + 1]);
  var value = [
    minX + PTS[found * 2] / (pW * view.unit) * rX,
    maxY - PTS[found * 2 + 1] / (pH * view.unit) * rY
  ];

  tip.innerHTML = '<b>' + fmt(value[0]) + '</b>, ' + fmt(value[1]);
  tip.style.left = at[0] + 12 + 'px';
  tip.style.top = at[1] - 8 + 'px';
  tip.style.opacity = 1;
  if (window.__spEmphasis) window.__spEmphasis.dot(cv, x, y, 2.2, COLOR);
}

cv.addEventListener('mousemove', function (event) {
  if (!event.buttons) hover(point(event));
});
cv.addEventListener('mouseleave', off);
