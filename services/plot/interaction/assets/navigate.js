(function (win, doc) {
  if (win.__spNavigate) return;

  var svg = doc.querySelector('svg');
  if (!svg) return;

  var IN = 0.88;
  var OUT = 1.14;
  var DEEPEST = 500;

  var home = null;
  var view = null;
  var held = null;

  function free() {
    return !!(win.__spNavigation && win.__spNavigation.unlimited);
  }

  function number(name, fallback) {
    return parseFloat(svg.getAttribute(name)) || fallback;
  }

  function open() {
    if (home) return;

    var text = svg.getAttribute('viewBox');
    var box = text
      ? text.trim().split(/[\s,]+/).map(Number)
      : [0, 0, number('width', 800), number('height', 600)];

    home = { text: text, box: box };
    view = box.slice();
  }

  function between(value, low, high) {
    return Math.max(low, Math.min(high, value));
  }

  function bounded(box) {
    if (free()) return box;

    var full = home.box;

    return [
      between(box[0], full[0], full[0] + full[2] - box[2]),
      between(box[1], full[1], full[1] + full[3] - box[3]),
      box[2],
      box[3]
    ];
  }

  function show(box) {
    view = bounded(box);
    svg.setAttribute('viewBox', view.join(' '));
  }

  function share(event) {
    var area = svg.getBoundingClientRect();

    return [(event.clientX - area.left) / area.width, (event.clientY - area.top) / area.height];
  }

  function scale(event) {
    var wanted = event.deltaY < 0 ? IN : OUT;
    var full = home.box[2] / view[2];

    return free() ? wanted : between(wanted, full / DEEPEST, full);
  }

  function wheel(event) {
    event.preventDefault();
    if (!event.deltaY) return;

    open();

    var at = share(event);
    var by = scale(event);

    show([
      view[0] + at[0] * view[2] * (1 - by),
      view[1] + at[1] * view[3] * (1 - by),
      view[2] * by,
      view[3] * by
    ]);
  }

  function hold(event) {
    if (event.button !== 0 || event.shiftKey) return;

    open();
    held = { at: share(event), box: view };
    svg.style.cursor = 'grabbing';
    event.preventDefault();
  }

  function drag(event) {
    if (!held) return;

    var at = share(event);

    show([
      held.box[0] - (at[0] - held.at[0]) * held.box[2],
      held.box[1] - (at[1] - held.at[1]) * held.box[3],
      held.box[2],
      held.box[3]
    ]);
  }

  function release() {
    held = null;
    svg.style.cursor = 'grab';
  }

  function reset() {
    release();
    if (!home) return;

    if (home.text === null) svg.removeAttribute('viewBox');
    else svg.setAttribute('viewBox', home.text);

    home = null;
  }

  svg.style.cursor = 'grab';
  svg.addEventListener('wheel', wheel, { passive: false });
  svg.addEventListener('mousedown', hold);
  svg.addEventListener('dblclick', reset);
  win.addEventListener('mousemove', drag);
  win.addEventListener('mouseup', release);

  win.__spNavigate = { reset: reset };
})(window, document);
