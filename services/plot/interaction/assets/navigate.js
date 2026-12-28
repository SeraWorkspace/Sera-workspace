(function (win, doc) {
  if (win.__spNavigate) return;

  var sheet = win.__spSheet;
  var svg = sheet ? sheet.cv : doc.querySelector('svg');
  if (!svg) return;

  var IN = 0.88;
  var OUT = 1.14;
  var DEEPEST = 500;

  var views = win.__spViews || [];
  var view = null;
  var box = null;
  var held = null;
  var kept = null;
  var ticket = 0;

  function free() {
    return !!(win.__spNavigation && win.__spNavigation.unlimited);
  }

  function deepest() {
    return view.deepest || DEEPEST;
  }

  function number(name, fallback) {
    return parseFloat(svg.getAttribute(name)) || fallback;
  }

  function Picture(svg) {
    this.svg = svg;
    this.text = svg.getAttribute('viewBox');
    this.full = this.text
      ? this.text.trim().split(/[\s,]+/).map(Number)
      : [0, 0, number('width', 800), number('height', 600)];
  }

  Picture.prototype = {
    show: function (box) {
      this.svg.setAttribute('viewBox', box.join(' '));
    },

    seat: function () {
      return box;
    },

    restore: function () {
      if (this.text === null) this.svg.removeAttribute('viewBox');
      else this.svg.setAttribute('viewBox', this.text);
    },

    at: function (event) {
      var area = this.svg.getBoundingClientRect();

      return [(event.clientX - area.left) / area.width, (event.clientY - area.top) / area.height];
    }
  };

  function open() {
    if (view) return view;

    view = sheet || views.reduce(function (found, source) { return found || source(svg); }, null);
    view = view || new Picture(svg);
    box = view.full.slice();
    return view;
  }

  function between(value, low, high) {
    return Math.max(low, Math.min(high, value));
  }

  function bounded(wanted) {
    var full = view.full;
    if (free()) return wanted;

    var size = [2, 3].map(function (i) {
      return between(wanted[i], full[i] / deepest(), full[i]);
    });

    return [0, 1].map(function (i) {
      return between(wanted[i], full[i], full[i] + full[i + 2] - size[i]);
    }).concat(size);
  }

  function paint() {
    ticket = 0;
    if (view) view.show(box);
  }

  function show(wanted) {
    box = bounded(wanted);
    if (!ticket) ticket = requestAnimationFrame(paint);
  }

  function scale(event) {
    var wanted = event.deltaY < 0 ? IN : OUT;
    var full = [2, 3].map(function (i) { return view.full[i] / box[i]; });

    return free() ? [wanted, wanted] : full.map(function (most) {
      return between(wanted, most / deepest(), most);
    });
  }

  function wheel(event) {
    event.preventDefault();
    if (!event.deltaY) return;

    var at = open().at(event);
    var by = scale(event);

    show([
      box[0] + at[0] * box[2] * (1 - by[0]),
      box[1] + at[1] * box[3] * (1 - by[1]),
      box[2] * by[0],
      box[3] * by[1]
    ]);
  }

  function hold(event) {
    if (event.button !== 0 || event.shiftKey) return;

    held = { at: open().at(event), box: box, moved: false };
    svg.style.cursor = 'grabbing';
    event.preventDefault();
  }

  function drag(event) {
    if (!held) return;

    var at = view.at(event);

    held.moved = true;
    show([
      held.box[0] - (at[0] - held.at[0]) * held.box[2],
      held.box[1] - (at[1] - held.at[1]) * held.box[3],
      held.box[2],
      held.box[3]
    ]);
  }

  function mute() {
    function stop(event) { event.stopPropagation(); }

    win.addEventListener('click', stop, true);
    setTimeout(function () { win.removeEventListener('click', stop, true); }, 0);
  }

  function release() {
    if (held && held.moved) mute();
    held = null;
    svg.style.cursor = 'grab';
  }

  function reset() {
    cancelAnimationFrame(ticket);
    ticket = 0;
    held = null;
    if (view) view.restore();
    view = null;
    svg.dispatchEvent(new CustomEvent('sp-view-reset'));
  }

  function escape(event) {
    if (event.key === 'Escape') reset();
  }

  function pause() {
    svg.__spStill = !!view;
    if (!view) return;

    cancelAnimationFrame(ticket);
    ticket = 0;
    view.show(box);
    kept = view.hold ? view.hold() : box;
    view.restore();
  }

  function resume() {
    if (!kept) return;

    show(view.resume ? view.resume(kept) : kept);
    kept = null;
  }

  function exits() {
    if (win.__spNavigate.exits) return;

    win.__spNavigate.exits = true;
    svg.addEventListener('dblclick', reset);
    doc.addEventListener('keydown', escape);
    svg.addEventListener('sp-flow-before', pause);
    svg.addEventListener('sp-flow-end', resume);
  }

  win.__spNavigate = {
    surface: svg,
    open: open,
    show: show,
    reset: reset,
    mute: mute,
    listen: exits,
    box: function () { return view && box; },

    start: function () {
      if (win.__spNavigate.started) return;

      win.__spNavigate.started = true;
      svg.style.cursor = 'grab';
      svg.addEventListener('wheel', wheel, { passive: false });
      svg.addEventListener('mousedown', hold);
      exits();
      win.addEventListener('mousemove', drag);
      win.addEventListener('mouseup', release);
    }
  };
})(window, document);
