(function (win, doc) {
  var views = win.__spViews = win.__spViews || [];
  if (views.axes) return;

  var shape = win.__spShape;
  var stage = win.__spStage;

  var STILL = [
    'defs', 'clipPath', '[data-legend]', '.sp-leg-grp', '.sp-ttl', '.sp-subtitle', '.sp-bg',
    '.sp-xl', '.sp-yl', '.sp-ax-x', '.sp-ax-y', '.sp-cbar', '.sp-cbar-x', '.sp-xt', '.sp-yt'
  ].join(',');
  var OWN = ['x', 'y', 'width', 'height', 'cx', 'cy', 'd', 'points', 'x1', 'x2', 'y1', 'y2',
    'transform', 'clip-path'];
  var CURVED = /[AST]/;
  var OPEN = /^(line|polyline)$/;
  var CLIP = 'sp-window';
  var ALONG = 'sp-window-x';
  var CALM = 'sp-calm';
  var EDGE = 2;
  var FAR = 1e5;
  var LINEAR = 2.5;
  var SMALL = 1;

  function list(svg, selector) {
    return Array.prototype.slice.call(svg.querySelectorAll(selector));
  }

  function get(el, name) {
    return +el.getAttribute(name);
  }

  function screen(svg) {
    var back = svg.getScreenCTM().inverse();

    return function (el) {
      var area = el.getBoundingClientRect();

      return [
        area.left * back.a + back.e,
        area.top * back.d + back.f,
        area.right * back.a + back.e,
        area.bottom * back.d + back.f
      ];
    };
  }

  function groups(ticks, name) {
    return ticks.reduce(function (found, el) {
      var at = get(el, name);
      var own = found.filter(function (group) { return Math.abs(group.at - at) < EDGE; })[0];

      if (own) own.ticks.push(el);
      else found.push({ at: at, ticks: [el] });
      return found;
    }, []);
  }

  function row(svg, axis) {
    var found = groups(list(svg, axis ? '.sp-yt' : '.sp-xt'), axis ? 'x' : 'y');
    var most = axis ? 2 : 1;
    var regular = found.length <= most && found.every(function (group) {
      return group.ticks.length > 1;
    });

    return regular ? (found[0] || { ticks: [] }).ticks : null;
  }

  function settle() {
    if (doc.getElementById(CALM)) return;

    var style = doc.createElement('style');

    style.id = CALM;
    style.textContent = 'svg *{animation:none!important}';
    doc.head.appendChild(style);
  }

  function declared(svg) {
    var text = svg.getAttribute('data-sp');

    return text && text.split(',').map(Number);
  }

  function lined(svg) {
    var x = svg.querySelector('.sp-ax-x');
    var y = svg.querySelector('.sp-ax-y');
    if (!x || !y) return null;

    var across = shape.extent([get(x, 'x1'), get(x, 'x2')]);
    var up = shape.extent([get(y, 'y1'), get(y, 'y2')]);

    return [across[0], up[0], across[1] - across[0], up[1] - up[0]];
  }

  function filled(svg) {
    var boxes = list(svg, 'rect[data-idx],polygon[data-idx],path[data-idx]').map(screen(svg));
    if (!boxes.length) return null;

    var ends = [0, 1, 2, 3].map(function (i) {
      return shape.extent(boxes.map(function (box) { return box[i]; }))[i > 1 ? 1 : 0];
    });

    return [ends[0], ends[1], ends[2] - ends[0], ends[3] - ends[1]];
  }

  function framed(svg) {
    return [declared, lined, filled].reduce(function (frame, source) {
      return frame || source(svg);
    }, null);
  }

  function Mark(el, frame, bounds, rigid) {
    var kind = shape.kinds[el.tagName];
    var turned = el.hasAttribute('transform');

    this.el = el;
    this.kind = kind;
    this.steps = el.tagName === 'path' ? shape.steps(el) : null;
    this.box = bounds(el);
    this.centre = [(this.box[0] + this.box[2]) / 2, (this.box[1] + this.box[3]) / 2];
    this.slides = turned || !kind || el.tagName === 'text' || this.curved();
    this.turned = turned || !kind;
    this.points = this.turned ? [] : kind.read(el);
    this.pinned = !!el.closest('[data-rigid]') || (rigid && !OPEN.test(el.tagName));
    this.axes = [0, 1];
    this.frame = frame;
    this.away = false;
    this.saved = OWN.map(function (name) { return [name, el.getAttribute(name)]; });
  }

  Mark.prototype = {
    curved: function () {
      return !!this.steps && this.steps.some(function (step) { return CURVED.test(step.op); });
    },

    only: function (axis) {
      this.axes = [axis];
      this.slides = true;
      return this;
    },

    within: function (axis) {
      var at = this.centre[axis];
      var frame = this.frame;

      return at >= frame[axis] - EDGE && at <= frame[axis] + frame[axis + 2] + EDGE;
    },

    follows: function () {
      if (!this.within(0)) return false;
      if (this.within(1)) return true;
      if (!this.el.hasAttribute('data-idx')) return false;

      this.axes = [0];
      return true;
    },

    placed: function (place) {
      var axes = this.axes;

      return axes.length > 1 ? place : function (p) {
        return place(p).map(function (at, i) { return axes.indexOf(i) < 0 ? p[i] : at; });
      };
    },

    seat: function () {
      if (this.spot) return;
      this.spot = doc.createTextNode('');
      this.el.parentNode.insertBefore(this.spot, this.el);
    },

    leave: function () {
      if (this.away) return;
      this.away = true;
      this.el.remove();
    },

    enter: function () {
      if (!this.away) return;
      this.away = false;
      this.spot.parentNode.insertBefore(this.el, this.spot.nextSibling);
    },

    slide: function (place) {
      var centre = this.centre;
      var axes = this.axes;
      var by = place(centre).map(function (at, i) {
        return axes.indexOf(i) < 0 ? 0 : at - centre[i];
      });

      if (this.turned) {
        var own = this.saved.filter(function (pair) { return pair[0] === 'transform'; })[0][1];
        var shift = 'translate(' + by.map(shape.two).join(',') + ')';

        this.el.setAttribute('transform', own ? shift + ' ' + own : shift);
      } else {
        this.kind.write(this.el, this.points.map(function (p) {
          return [p[0] + by[0], p[1] + by[1]];
        }), this);
      }

      return [this.box[0] + by[0], this.box[1] + by[1], this.box[2] + by[0], this.box[3] + by[1]];
    },

    stretch: function (place) {
      var from = place([this.box[0], this.box[1]]);
      var to = place([this.box[2], this.box[3]]);

      this.kind.write(this.el, this.points.map(place), this);
      return from.concat(to);
    },

    rides: function () {
      return this.slides || this.pinned || this.points.length === 1;
    },

    show: function (around) {
      var place = this.placed(around);
      var rides = this.rides();
      var now = rides ? this.slide(place) : this.stretch(place);
      var frame = this.frame;
      var reach = rides ? [0, 1].map(function (i) {
        var at = (now[i] + now[i + 2]) / 2;
        return [at, at];
      }) : [[now[0], now[2]], [now[1], now[3]]];
      var axes = this.axes;

      var seen = axes.every(function (i) {
        return reach[i][1] >= frame[i] - SMALL && reach[i][0] <= frame[i] + frame[i + 2] + SMALL;
      });

      if (!seen) {
        this.leave();
        return;
      }

      var over = axes.some(function (i) {
        return now[i] < frame[i] - SMALL || now[i + 2] > frame[i] + frame[i + 2] + SMALL;
      });

      if (over && !this.turned && this.el.tagName !== 'text') {
        this.el.setAttribute('clip-path', 'url(#' + (axes.length > 1 ? CLIP : ALONG) + ')');
      }

      this.enter();
    },

    back: function () {
      this.enter();
      this.saved.forEach(function (pair) {
        if (pair[1] === null) this.el.removeAttribute(pair[0]);
        else if (this.el.getAttribute(pair[0]) !== pair[1]) this.el.setAttribute(pair[0], pair[1]);
      }, this);
      if (this.spot) this.spot.remove();
      this.spot = null;
    }
  };

  function measured(ruler) {
    var span = ruler.home.length ? ruler.span() : null;
    if (!span) return null;

    var gap = ruler.offset();
    var straight = ruler.named('text').every(function (tick) {
      var part = (stage.number(tick.textContent) - span[0]) / (span[1] - span[0]);
      var spot = ruler.start + part * ruler.reach + gap;

      return Math.abs(spot - tick.getAttribute(ruler.along)) < LINEAR;
    });

    return straight ? span : null;
  }

  function Axes(svg, frame, rows) {
    this.svg = svg;
    this.rows = rows;
    this.full = frame;
    this.marks = null;
    this.rulers = [];
  }

  Axes.prototype = {
    capture: function () {
      if (this.marks) return;

      var svg = this.svg;
      var frame = this.full;
      var bounds = screen(svg);
      var rigid = !!svg.querySelector('[data-flow][data-rigid]');
      var rows = this.rows;
      var ruled = [];

      this.rulers = ['x', 'y'].map(function (along, axis) {
        var ruler = new stage.Ruler(svg, along, frame);

        return { axis: axis, ruler: ruler, span: measured(ruler) };
      });
      this.rulers.filter(function (entry) { return !entry.span; }).forEach(function (entry) {
        entry.ruler.release();
      });

      this.rulers.filter(function (entry) { return entry.span; }).forEach(function (entry) {
        entry.ruler.home.forEach(function (mark) { ruled.push(mark.el); });
      });

      var names = this.rulers.reduce(function (found, entry) {
        if (entry.span) return found;

        return found.concat(rows[entry.axis].map(function (el) {
          return new Mark(el, frame, bounds).only(entry.axis);
        }));
      }, []);

      var units = list(svg, shape.MARKS + ',image,use,foreignObject,g[transform]');

      this.marks = units.filter(function (el) {
        var held = el.parentNode.closest('g[transform]');

        return ruled.indexOf(el) < 0 && !el.closest(STILL) && (!held || !svg.contains(held));
      }).map(function (el) {
        return new Mark(el, frame, bounds, rigid);
      }).filter(function (mark) {
        return mark.follows();
      }).concat(names);

      this.marks.forEach(function (mark) { mark.seat(); });
      this.holes = [
        this.hole(CLIP, frame),
        this.hole(ALONG, [frame[0], -FAR, frame[2], 2 * FAR])
      ];
    },

    hole: function (id, box) {
      var svg = this.svg;
      var names = ['x', 'y', 'width', 'height'];
      var hole = doc.createElementNS(svg.namespaceURI, 'clipPath');
      var area = doc.createElementNS(svg.namespaceURI, 'rect');

      names.forEach(function (name, i) { area.setAttribute(name, box[i]); });
      hole.id = id;
      hole.appendChild(area);
      return svg.appendChild(hole);
    },

    show: function (box) {
      var full = this.full;
      var whole = full.every(function (at, i) { return Math.abs(at - box[i]) < 1e-6; });
      if (whole) return this.restore();

      this.capture();

      var place = function (p) {
        return [0, 1].map(function (i) {
          return full[i] + (p[i] - box[i]) / box[i + 2] * full[i + 2];
        });
      };

      this.marks.forEach(function (mark) { mark.show(place); });
      this.label(box);
      this.box = box;
    },

    range: function (entry, box) {
      var full = this.full;
      var axis = entry.axis;
      var ends = [box[axis], box[axis] + box[axis + 2]].map(function (at) {
        return (at - full[axis]) / full[axis + 2];
      });
      var parts = axis ? [1 - ends[1], 1 - ends[0]] : ends;

      return parts.map(function (part) {
        return entry.span[0] + part * (entry.span[1] - entry.span[0]);
      });
    },

    hold: function () {
      var box = this.box || this.full;

      this.capture();

      return {
        box: box,
        ranges: this.rulers.map(function (entry) {
          return entry.span && this.range(entry, box);
        }, this)
      };
    },

    resume: function (kept) {
      var full = this.full;
      var box = kept.box.slice();

      this.capture();
      this.rulers.forEach(function (entry) {
        var range = kept.ranges[entry.axis];
        if (!entry.span || !range) return;

        var span = entry.span;
        var axis = entry.axis;
        var parts = range.map(function (value) { return (value - span[0]) / (span[1] - span[0]); });
        var ends = axis ? [1 - parts[1], 1 - parts[0]] : parts;

        box[axis] = full[axis] + ends[0] * full[axis + 2];
        box[axis + 2] = (ends[1] - ends[0]) * full[axis + 2];
      });

      return box;
    },

    seat: function () {
      return this.full;
    },

    label: function (box) {
      this.rulers.filter(function (entry) { return entry.span; }).forEach(function (entry) {
        var range = this.range(entry, box);

        entry.ruler.draw(range, 0, entry.ruler.rounded(range));
      }, this);
    },

    restore: function () {
      if (!this.marks) return;

      this.rulers.filter(function (entry) { return entry.span; }).forEach(function (entry) {
        entry.ruler.restore();
        entry.ruler.release();
      });
      this.marks.forEach(function (mark) { mark.back(); });
      this.holes.forEach(function (hole) { hole.remove(); });
      this.marks = null;
      this.box = null;
    },

    at: function (event) {
      var point = this.svg.createSVGPoint();

      point.x = event.clientX;
      point.y = event.clientY;
      point = point.matrixTransform(this.svg.getScreenCTM().inverse());

      return [
        Math.max(0, Math.min(1, (point.x - this.full[0]) / this.full[2])),
        Math.max(0, Math.min(1, (point.y - this.full[1]) / this.full[3]))
      ];
    }
  };

  views.axes = function (svg) {
    var rows = [0, 1].map(function (axis) { return row(svg, axis); });
    var ruled = rows.every(Boolean) && rows.some(function (ticks) { return ticks.length > 1; });
    if (!ruled) return null;

    settle();

    var frame = framed(svg);

    return frame && frame[2] > 0 && frame[3] > 0 ? new Axes(svg, frame, rows) : null;
  };

  views.push(views.axes);
})(window, document);
