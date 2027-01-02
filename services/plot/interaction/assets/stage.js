(function (win) {
  if (win.__spStage) return;

  var FADE = 200;
  var MOVE = 320;
  var EVEN = 2.5;
  var GEOMETRY = [
    'd', 'points', 'x', 'y', 'width', 'height', 'cx', 'cy',
    'x1', 'x2', 'y1', 'y2', 'transform', 'data-kv-Part'
  ];

  function number(text) {
    var plain = String(text).trim().replace(/[,\s]/g, '');
    var parts = /^(-?\d*\.?\d+)([kM%]?)$/.exec(plain);

    return parts ? parts[1] * ({ k: 1e3, M: 1e6 }[parts[2]] || 1) : NaN;
  }

  function digits(text) {
    var parts = /\.(\d+)/.exec(text);

    return parts ? parts[1].length : 0;
  }

  function blend(from, to, part) {
    if (typeof to === 'number') return typeof from === 'number' ? from + (to - from) * part : to;
    if (Array.isArray(to)) {
      return to.map(function (v, i) { return blend(from && from[i], v, part); });
    }

    return Object.keys(to).reduce(function (mixed, key) {
      mixed[key] = blend(from && from[key], to[key], part);
      return mixed;
    }, {});
  }

  function ease(part) {
    return part < 0.5 ? 4 * part * part * part : 1 - Math.pow(-2 * part + 2, 3) / 2;
  }

  function whole(step, exact, spots) {
    var scaled = step * Math.pow(10, exact);

    return spots ? Math.abs(scaled - Math.round(scaled)) < 1e-6 && scaled >= 1 : scaled >= 1;
  }

  function clamp(part) {
    return Math.max(0, Math.min(1, part));
  }

  function Ruler(svg, along, frame) {
    this.svg = svg;
    this.along = along;
    this.start = along === 'x' ? frame[0] : frame[1] + frame[3];
    this.reach = along === 'x' ? frame[2] : -frame[3];
    this.home = this.marks().map(function (el) {
      var seat = svg.ownerDocument.createTextNode('');

      el.parentNode.insertBefore(seat, el);
      return { el: el, seat: seat };
    });
  }

  Ruler.prototype = {
    marks: function () {
      var along = this.along;
      var kind = along === 'x' ? '.sp-xt' : '.sp-yt';

      var found = this.svg.querySelectorAll(kind + ',.sp-gl');

      return Array.prototype.filter.call(found, function (el) {
        if (el.closest('[data-item],[data-series],[data-ring]')) return false;
        if (el.tagName === 'text') return true;

        return el.tagName === 'line'
          && el.getAttribute(along + '1') === el.getAttribute(along + '2');
      });
    },

    clear: function () {
      this.marks().forEach(function (el) { el.remove(); });
    },

    restore: function () {
      this.clear();
      this.home.forEach(function (mark) {
        mark.seat.parentNode.insertBefore(mark.el, mark.seat.nextSibling);
      });
    },

    named: function (tag) {
      return this.home.map(function (mark) { return mark.el; }).filter(function (el) {
        return el.tagName === tag;
      });
    },

    offset: function () {
      var along = this.along;
      var tick = this.named('text')[0];
      var spot = +tick.getAttribute(along);
      var start = this.start;
      var near = this.named('line').map(function (line) {
        return spot - line.getAttribute(along + '1');
      }).concat(spot - start).filter(function (gap) { return Math.abs(gap) < 8; });

      return near.length ? near[0] : along === 'x' ? 0 : 3.5;
    },

    span: function () {
      var along = this.along;
      var ticks = this.named('text').map(function (el) {
        return { at: +el.getAttribute(along), value: number(el.textContent) };
      });
      var first = ticks[0];
      var last = ticks[ticks.length - 1];

      if (ticks.length < 2 || first.at === last.at) return null;
      if (ticks.some(function (tick) { return isNaN(tick.value); })) return null;

      var slope = (last.value - first.value) / (last.at - first.at);
      var origin = first.value + (this.start + this.offset() - first.at) * slope;

      return [origin, origin + this.reach * slope];
    },

    even: function (span) {
      var gap = this.offset();

      return this.named('text').every(function (tick) {
        var part = (number(tick.textContent) - span[0]) / (span[1] - span[0]);
        var spot = this.start + part * this.reach + gap;

        return Math.abs(spot - tick.getAttribute(this.along)) < EVEN;
      }, this);
    },

    read: function () {
      if (this.named('text').length < 2) return null;

      var span = this.span();
      return { fixed: !span || !this.even(span), span: span };
    },

    unit: function () {
      var parts = /\d([kM%])$/.exec(this.named('text').map(function (el) {
        return el.textContent.trim();
      }).join(' '));
      var name = parts ? parts[1] : '';

      return { name: name, size: { k: 1e3, M: 1e6 }[name] || 1 };
    },

    release: function () {
      this.home.forEach(function (mark) { mark.seat.remove(); });
    },

    rounded: function (range) {
      var rows = Math.max(2, Math.min(8, this.named('text').length - 1));

      return win.__spTicks.rounded(Math.min.apply(null, range), Math.max.apply(null, range), rows);
    },

    draw: function (range, count, spots) {
      var along = this.along;
      var ticks = this.named('text');
      var tick = ticks[0];
      var line = this.named('line')[0];

      this.clear();
      if (!tick) return;

      var hooks = win.__spAxis || [];
      var shift = this.offset();
      var rows = count || (hooks.length ? 6 : ticks.length - 1);
      var unit = this.unit();
      var gap = spots && spots.length > 1 ? spots[1] - spots[0] : (range[1] - range[0]) / rows;
      var step = Math.abs(gap) / unit.size;
      var least = Math.max.apply(null, ticks.map(function (el) { return digits(el.textContent); }));
      var exact = hooks.length ? 6 : least;
      var anchor = spots
        ? this.home[0].seat
        : this.svg.querySelector('.sp-ax-y,[data-item],[data-series]:not([data-legend])');

      while (exact < 6 && step > 0 && !whole(step, exact, spots)) exact += 1;

      var values = spots || Array.apply(null, { length: rows + 1 }).map(function (_, i) {
        return range[0] + i / rows * (range[1] - range[0]);
      });

      for (var i = 0; i < values.length; i++) {
        var part = (values[i] - range[0]) / (range[1] - range[0]);
        var spot = along === 'x'
          ? this.start + Math.trunc(part * this.reach)
          : this.start + this.reach + Math.trunc(-(1 - part) * this.reach);
        var text = tick.cloneNode(true);

        if ((i || spots) && line) {
          var rule = line.cloneNode(true);
          rule.setAttribute(along + '1', spot);
          rule.setAttribute(along + '2', spot);
          anchor.parentNode.insertBefore(rule, anchor);
        }

        text.setAttribute(along, spot + shift);
        text.textContent = (values[i] / unit.size).toFixed(exact) + unit.name;
        anchor.parentNode.insertBefore(text, anchor);
      }

      hooks.forEach(function (restyle) { restyle(this.svg); }, this);
    }
  };

  function remember(el) {
    return {
      el: el,
      text: el.tagName === 'text' && !el.childElementCount ? el.textContent : null,
      attrs: GEOMETRY.map(function (name) { return [name, el.getAttribute(name)]; })
    };
  }

  function recall(saved) {
    saved.attrs.forEach(function (pair) {
      if (pair[1] === null) saved.el.removeAttribute(pair[0]);
      else saved.el.setAttribute(pair[0], pair[1]);
    });

    if (saved.text !== null) saved.el.textContent = saved.text;
  }

  function Stage(svg, model) {
    this.svg = svg;
    this.model = model;
    this.off = {};
    this.items = null;
    this.saved = [];
    this.ticket = 0;
  }

  Stage.prototype = {
    capture: function () {
      this.items = this.model.capture();

      var goals = this.model.goals(this.items);

      this.items.forEach(function (item) {
        item.now = goals[item.id];
        item.alpha = 1;
        item.parts.forEach(function (part) {
          part.small = part.el.style.display === 'none';
          part.el.style.animation = 'none';
          this.saved.push(remember(part.el));
        }, this);
      }, this);
    },

    gone: function (item) {
      var needs = item.needs || [item.id];
      var off = needs.filter(function (id) { return this.off[id]; }, this).length;

      return item.any ? off === needs.length : off > 0;
    },

    shown: function () {
      return this.items.filter(function (item) { return !this.gone(item); }, this);
    },

    draw: function (item, goal) {
      this.model.draw(item, goal);
      item.now = goal;
    },

    fade: function (item, value) {
      item.alpha = value;
      item.parts.forEach(function (part) {
        part.el.style.transition = 'none';
        part.el.style.opacity = value >= 1 ? '' : +(part.el.getAttribute('opacity') || 1) * value;
        part.el.style.display = value <= 0 || part.small ? 'none' : '';
      });
    },

    finish: function () {
      var shown = this.shown();
      var goals = this.model.goals(shown);

      this.items.forEach(function (item) {
        var gone = this.gone(item);
        if (!gone) this.draw(item, goals[item.id]);
        this.fade(item, gone ? 0 : 1);
        item.parts.forEach(function (part) { part.el.style.transition = ''; });
      }, this);

      if (shown.length === this.items.length) this.saved.forEach(recall);
      this.svg.dispatchEvent(new CustomEvent('sp-flow-end'));
    },

    run: function () {
      cancelAnimationFrame(this.ticket);

      var self = this;
      var shown = this.shown();
      var goals = this.model.goals(shown);
      var calm = win.matchMedia && win.matchMedia('(prefers-reduced-motion: reduce)').matches;
      var still = calm || this.svg.__spStill;
      var starts = this.items.map(function (item) {
        var gone = self.gone(item);
        if (!gone && item.alpha === 0) self.draw(item, goals[item.id]);
        return { item: item, gone: gone, now: item.now, alpha: item.alpha };
      });
      var wait = starts.some(function (s) { return s.gone && s.alpha > 0; }) ? FADE : 0;
      var moved = false;
      var begun = null;

      function settle() {
        moved = true;
        if (shown.length % self.items.length) self.model.axis(shown);
        else self.model.home();
      }

      function step(now) {
        if (begun === null) begun = now;

        var time = now - begun;
        var shift = ease(clamp((time - wait) / MOVE));

        if (!moved && time >= wait) settle();

        starts.forEach(function (s) {
          if (s.gone) {
            self.fade(s.item, s.alpha * clamp(1 - time / FADE));
            return;
          }

          self.draw(s.item, blend(s.now, goals[s.item.id], shift));
          self.fade(s.item, s.alpha + (1 - s.alpha) * clamp((time - wait - MOVE) / FADE));
        });

        if (time < wait + MOVE + FADE) self.ticket = requestAnimationFrame(step);
        else self.finish();
      }

      if (still) {
        settle();
        this.finish();
      } else {
        this.ticket = requestAnimationFrame(step);
      }
    },

    toggle: function (id) {
      this.svg.dispatchEvent(new CustomEvent('sp-flow-before'));
      if (!this.items) this.capture();

      id = String(id);
      if (this.off[id]) delete this.off[id];
      else this.off[id] = true;

      this.run();
      this.svg.dispatchEvent(new CustomEvent('sp-flow'));

      return !!this.off[id];
    },

    press: function (key, id) {
      var off = this.toggle(id);

      key.style.opacity = off ? '0.3' : '';
      key.setAttribute('aria-pressed', String(off));
    },

    hidden: function (id) {
      return !!this.off[String(id)];
    },

    refresh: function () {
      if (this.items) this.finish();
    }
  };

  win.__spStage = { Stage: Stage, Ruler: Ruler, number: number, digits: digits };
})(window);
