(function (win, doc) {
  var nav = win.__spNavigate;
  if (!nav || win.__spSelect) return;

  var svg = nav.surface;
  var SPACE = 'http://www.w3.org/2000/svg';
  var LEAST = 5;
  var THIN = 10;
  var ROOM = 0.06;
  var PICKS = '[data-idx]';
  var LAYERS = [
    ['rect', { fill: 'transparent' }],
    ['path', { fill: '#64748b', 'fill-opacity': '0.18', 'fill-rule': 'evenodd' }],
    ['rect', { fill: 'none', stroke: '#64748b', 'vector-effect': 'non-scaling-stroke' }]
  ];

  var drag = null;
  var absent = [];

  function write(el, attrs) {
    Object.keys(attrs).forEach(function (name) { el.setAttribute(name, attrs[name]); });
    return el;
  }

  function area(box) {
    return { x: box[0], y: box[1], width: box[2], height: box[3] };
  }

  function outline(box) {
    return 'M' + box[0] + ',' + box[1] + 'h' + box[2] + 'v' + box[3] + 'h' + -box[2] + 'z';
  }

  function cover(canvas) {
    var over = write(doc.createElementNS(SPACE, 'svg'), {
      viewBox: [0, 0, canvas.width, canvas.height].join(' ')
    });
    var place = {
      position: 'absolute',
      left: canvas.offsetLeft + 'px',
      top: canvas.offsetTop + 'px',
      width: canvas.offsetWidth + 'px',
      height: canvas.offsetHeight + 'px'
    };

    Object.keys(place).forEach(function (name) { over.style[name] = place[name]; });
    canvas.parentNode.appendChild(over);
    return over;
  }

  function Veil(seat) {
    this.seat = seat;
    this.over = svg.tagName === 'CANVAS' ? cover(svg) : null;
    this.group = doc.createElementNS(SPACE, 'g');
    this.layers = LAYERS.map(function (layer) {
      var el = write(doc.createElementNS(SPACE, layer[0]), layer[1]);

      return this.group.appendChild(el);
    }, this);
    this.group.style.cursor = 'crosshair';
    write(this.layers[0], area(seat));
    (this.over || svg).appendChild(this.group);
  }

  Veil.prototype = {
    draw: function (box) {
      this.layers[1].setAttribute('d', outline(this.seat) + outline(box));
      write(this.layers[2], area(box));
    },

    remove: function () {
      (this.over || this.group).remove();
    }
  };

  function inner(event, view) {
    return view.at(event).map(function (part) { return Math.max(0, Math.min(1, part)); });
  }

  function part(event) {
    var to = inner(event, drag.view);
    var pixels = [event.clientX - drag.spot[0], event.clientY - drag.spot[1]].map(Math.abs);
    var ends = [0, 1].map(function (i) {
      var full = drag.view.hold && pixels[i] < THIN && pixels[1 - i] >= THIN;

      return full ? [0, 1] : [Math.min(drag.from[i], to[i]), Math.max(drag.from[i], to[i])];
    });

    return { ends: ends, size: Math.max(pixels[0], pixels[1]) };
  }

  function within(ends, box) {
    return [0, 1].map(function (i) { return box[i] + ends[i][0] * box[i + 2]; })
      .concat([0, 1].map(function (i) { return (ends[i][1] - ends[i][0]) * box[i + 2]; }));
  }

  function picks(box) {
    var frame = svg.getScreenCTM();

    return Array.prototype.filter.call(svg.querySelectorAll(PICKS), function (el) {
      if (el.closest('[data-legend],.sp-leg-grp')) return false;

      var own = el.getBoundingClientRect();
      var x = ((own.left + own.right) / 2 - frame.e) / frame.a;
      var y = ((own.top + own.bottom) / 2 - frame.f) / frame.d;

      return x >= box[0] && x <= box[0] + box[2] && y >= box[1] && y <= box[1] + box[3];
    });
  }

  function tell(marks) {
    var found = marks.map(function (mark) {
      return typeof mark === 'number' ? mark : +mark.getAttribute('data-idx');
    });

    doc.dispatchEvent(new CustomEvent('sp:select', { detail: Array.from(new Set(found)) }));
  }

  function extent(marks) {
    var frame = svg.getScreenCTM();
    var boxes = marks.map(function (el) { return el.getBoundingClientRect(); });
    var side = function (name, pick) {
      return pick.apply(null, boxes.map(function (box) { return box[name]; }));
    };
    var left = (side('left', Math.min) - frame.e) / frame.a;
    var top = (side('top', Math.min) - frame.f) / frame.d;
    var right = (side('right', Math.max) - frame.e) / frame.a;
    var bottom = (side('bottom', Math.max) - frame.f) / frame.d;

    return [left, top, right - left, bottom - top];
  }

  function roomy(box, full) {
    var by = Math.max(box[2] / full[2], box[3] / full[3]) * (1 + 2 * ROOM);
    var size = [full[2] * by, full[3] * by];

    return [
      box[0] + box[2] / 2 - size[0] / 2,
      box[1] + box[3] / 2 - size[1] / 2,
      size[0],
      size[1]
    ];
  }

  function unload(kept) {
    Array.prototype.slice.call(svg.querySelectorAll(PICKS)).forEach(function (el) {
      var needed = kept.some(function (mark) { return mark === el || el.contains(mark); });
      if (needed || !svg.contains(el)) return;

      var spot = doc.createTextNode('');

      el.parentNode.replaceChild(spot, el);
      absent.push({ el: el, spot: spot });
    });
  }

  function reload() {
    while (absent.length) {
      var gone = absent.pop();

      gone.spot.parentNode.replaceChild(gone.el, gone.spot);
    }
  }

  function begin(event) {
    if (event.button !== 0 || (nav.started && !event.shiftKey)) return;
    if (event.target.closest('[data-legend],.sp-leg-grp')) return;

    var view = nav.open();

    drag = {
      view: view,
      from: inner(event, view),
      spot: [event.clientX, event.clientY],
      veil: null
    };
    event.preventDefault();
  }

  function move(event) {
    if (!drag) return;

    var wanted = part(event);
    if (wanted.size < LEAST) return;

    var seat = drag.view.seat();

    drag.veil = drag.veil || new Veil(seat);
    drag.veil.draw(within(wanted.ends, seat));
  }

  function end(event) {
    if (!drag) return;

    var view = drag.view;
    var veil = drag.veil;
    var wanted = part(event);

    drag = null;
    if (!veil) return;

    veil.remove();
    nav.mute();

    var picked = within(wanted.ends, view.seat());
    var marks = view.picks ? view.picks(picked) : picks(picked);

    tell(marks);

    if (view.hold || !marks.length) {
      nav.show(within(wanted.ends, nav.box()));
      return;
    }

    nav.show(roomy(extent(marks), view.full));
    unload(marks);
  }

  function clear() {
    reload();
    tell([]);
  }

  win.__spSelect = { clear: nav.reset };
  nav.listen();
  if (!nav.started) svg.style.cursor = 'crosshair';
  svg.addEventListener('mousedown', begin);
  svg.addEventListener('sp-view-reset', clear);
  win.addEventListener('mousemove', move);
  win.addEventListener('mouseup', end);
})(window, document);
