(function (win, doc) {
  var note = doc.querySelector('svg [data-flow="drawn"]');
  var svg = note && note.ownerSVGElement;
  if (!svg || svg.__spFlow) return;

  var FULL = 2 * Math.PI;
  var LIFT = 3.5;
  var ROUNDING = 1.5;
  var HIGHEST = Infinity;
  var LOWEST = -Infinity;
  var MARKS = 'rect,circle,ellipse,line,polyline,polygon,path,text';
  var CHROME = 'defs,[data-legend],.sp-leg-grp,.sp-ttl,.sp-bg';
  var OWNER = '[data-item],[data-series]';

  var spec = note.dataset;
  var frame = (spec.frame || '0,0,1,1').split(',').map(Number);
  var scaled = (spec.scale || '').split('').map(function (name) { return 'xy'.indexOf(name); });
  var slotted = { x: 0, y: 1 }[spec.slots];
  var along = { x: 0, y: 1 }[spec.pile];
  var base = spec.base === undefined ? undefined : +spec.base;
  var ground = along === undefined ? scaled[0] : along;
  var hub = spec.hub && spec.hub.split(',').map(Number);

  var leaves = [];
  var rulers = [];
  var rails = [];
  var rings = [];
  var stops = [];
  var home = {};

  function list(selector) {
    return Array.prototype.slice.call(svg.querySelectorAll(selector));
  }

  function attribute(el, name) {
    var held = el.closest('[' + name + ']');
    return held && held.getAttribute(name);
  }

  function numbers(text) {
    return (String(text).match(/-?\d*\.?\d+(?:e-?\d+)?/g) || []).map(Number);
  }

  function pairs(values) {
    return values.reduce(function (found, v, i) {
      if (i % 2) found[found.length - 1].push(v);
      else found.push([v]);
      return found;
    }, []);
  }

  function near(value, options) {
    return options.reduce(function (best, option) {
      return Math.abs(option - value) < Math.abs(best - value) ? option : best;
    }, options[0]);
  }

  function two(value) {
    return value.toFixed(2);
  }

  function write(el, attrs) {
    Object.keys(attrs).forEach(function (name) { el.setAttribute(name, two(attrs[name])); });
  }

  function joined(points) {
    return points.map(function (p) { return two(p[0]) + ',' + two(p[1]); }).join(' ');
  }

  function get(el, names) {
    return names.map(function (name) { return +el.getAttribute(name) || 0; });
  }

  function box(from, to) {
    return {
      x: Math.min(from[0], to[0]),
      y: Math.min(from[1], to[1]),
      width: Math.abs(to[0] - from[0]),
      height: Math.abs(to[1] - from[1])
    };
  }

  function centred(names) {
    return {
      read: function (el) { return [get(el, names)]; },
      write: function (el, points) {
        el.setAttribute(names[0], two(points[0][0]));
        el.setAttribute(names[1], two(points[0][1]));
      }
    };
  }

  function listed(el) {
    return pairs(numbers(el.getAttribute('points')));
  }

  function scribble(el, points) {
    el.setAttribute('points', joined(points));
  }

  function steps(el) {
    return (el.getAttribute('d').match(/[a-zA-Z][^a-zA-Z]*/g) || []).map(function (text) {
      var values = numbers(text);
      var lead = text[0] === 'A' ? 5 : 0;

      return { op: text[0], lead: values.slice(0, lead), points: pairs(values.slice(lead)) };
    });
  }

  var KINDS = {
    circle: centred(['cx', 'cy']),
    ellipse: centred(['cx', 'cy']),
    text: centred(['x', 'y']),
    polyline: { read: listed, write: scribble },
    polygon: { read: listed, write: scribble },

    line: {
      read: function (el) { return pairs(get(el, ['x1', 'y1', 'x2', 'y2'])); },
      write: function (el, p) { write(el, { x1: p[0][0], y1: p[0][1], x2: p[1][0], y2: p[1][1] }); }
    },

    rect: {
      read: function (el) {
        var at = get(el, ['x', 'y', 'width', 'height']);
        return [[at[0], at[1]], [at[0] + at[2], at[1] + at[3]]];
      },
      write: function (el, p) { write(el, box(p[0], p[1])); }
    },

    path: {
      read: function (el) {
        return steps(el).reduce(function (all, step) { return all.concat(step.points); }, []);
      },
      write: function (el, points, leaf) {
        var used = 0;

        el.setAttribute('d', leaf.steps.map(function (step) {
          var own = points.slice(used, used + step.points.length);
          used += own.length;
          return step.op + step.lead.concat(own.length ? joined(own) : []).join(' ');
        }).join(' '));
      }
    }
  };

  function extent(values) {
    return values.reduce(function (range, v) {
      return [Math.min(range[0], v), Math.max(range[1], v)];
    }, [HIGHEST, LOWEST]);
  }

  function middle(range) {
    return (range[0] + range[1]) / 2;
  }

  function slotOf(el) {
    var text = attribute(el, 'data-slot');
    if (!text) return null;

    var parts = text.split(' ');
    return { key: text, region: parts[0], from: +parts[1], size: +parts[2] };
  }

  function wedgeOf(el) {
    var text = attribute(el, 'data-wedge');
    if (!text) return null;

    var at = text.split(' ').map(Number);
    return { x: at[0], y: at[1], pull: at[2], inner: at[3], outer: at[4] };
  }

  function leafOf(el, order) {
    var leaf = {
      el: el,
      order: order,
      kind: KINDS[el.tagName],
      word: el.tagName === 'text',
      still: !!(el.matches('.sp-xt,.sp-yt') || el.closest('[data-still]')),
      rigid: +(attribute(el, 'data-rigid') || spec.rigid || 0) > 0,
      slot: slotOf(el),
      wedge: wedgeOf(el),
      steps: el.tagName === 'path' ? steps(el) : null,
      text: el.childElementCount ? '' : el.textContent
    };

    leaf.points = leaf.kind.read(el);
    leaf.centre = [0, 1].map(function (axis) {
      return middle(extent(leaf.points.map(function (p) { return p[axis]; })));
    });

    return leaf;
  }

  function solid(items) {
    var parts = items.reduce(function (all, item) { return all.concat(item.parts); }, []);

    return parts.filter(function (part) {
      return !part.leaf.word && !part.leaf.still;
    });
  }

  function reaches(part) {
    if (part.leaf.rigid) return [part.leaf.centre];

    return part.leaf.points.filter(function (_, i) {
      return !part.leaf.anchors || part.leaf.anchors[i];
    });
  }

  function stopped(x) {
    return stops.length ? near(x, stops) : 0;
  }

  function heap(leaf) {
    var ends = [leaf.points[0][ground] - base, leaf.points[1][ground] - base];
    var side = ends[0] + ends[1] < 0 ? -1 : 1;
    var range = extent([ends[0] * side, ends[1] * side]);

    return { leaf: leaf, side: side, from: range[0], size: range[1] - range[0] };
  }

  function heaps() {
    return solid(home.items).reduce(function (found, part) {
      var pile = heap(part.leaf);
      var name = part.leaf.points[0][1 - along] + ':' + pile.side;

      (found[name] = found[name] || []).push(pile);
      return found;
    }, {});
  }

  function agree(a, b) {
    return Math.abs(a - b) <= ROUNDING;
  }

  function piles() {
    if (along === undefined) {
      return solid(home.items).filter(function (part) {
        return part.el.tagName === 'rect';
      }).map(function (part) { return [heap(part.leaf)]; });
    }

    var found = heaps();
    return Object.keys(found).map(function (name) { return found[name]; });
  }

  function settle(pile, from, size, zero) {
    var ends = [zero + pile.side * from, zero + pile.side * (from + size)].sort(function (a, b) {
      return a - b;
    });

    ends.forEach(function (end, i) { pile.leaf.points[i][ground] = end; });
  }

  function sharpen() {
    var entry = rulers.filter(function (known) { return known.axis === ground; })[0];
    if (base === undefined || !entry) return;

    var unit = entry.ruler.reach / (entry.span[1] - entry.span[0]);
    var zero = entry.ruler.start - entry.span[0] * unit;
    if (!agree(zero, base)) return;

    var groups = piles();
    base = zero;

    groups.forEach(function (group) {
      var level = 0;

      group.sort(function (a, b) { return a.from - b.from; }).forEach(function (pile) {
        var value = pile.leaf.el.tagName === 'rect' ? pile.leaf.el.getAttribute('data-v') : null;
        var size = value === null ? NaN : Math.abs(value * unit);
        var exact = agree(pile.from, level) && agree(pile.size, size);

        if (exact) settle(pile, level, size, zero);
        level = exact ? level + size : pile.from + pile.size;
      });
    });
  }

  function drops(items) {
    var fallen = {};
    if (along === undefined) return fallen;

    var visible = solid(items).reduce(function (all, part) {
      all[part.leaf.order] = true;
      return all;
    }, {});
    var measure = function (group) {
      return group.reduce(function (sum, pile) { return sum + pile.size; }, 0);
    };

    Object.keys(home.heaps).forEach(function (name) {
      var all = home.heaps[name];
      var shown = all.filter(function (pile) { return visible[pile.leaf.order]; });
      var grown = spec.full ? measure(all) / (measure(shown) || 1) : 1;
      var level = Math.min.apply(null, all.map(function (pile) { return pile.from; }));

      shown.sort(function (a, b) { return a.from - b.from; }).forEach(function (pile) {
        fallen[pile.leaf.order] = {
          side: pile.side,
          from: pile.from,
          to: level,
          grown: grown
        };
        level += pile.size * grown;
      });
    });

    return fallen;
  }

  function sunk(value, drop) {
    if (!drop) return value;

    return base + drop.side * (drop.to + ((value - base) * drop.side - drop.from) * drop.grown);
  }

  function hosted(leaf) {
    return leaf.host === undefined ? leaf.order : leaf.host;
  }

  function windows(items, fallen) {
    var seen = {};

    scaled.forEach(function (axis) {
      solid(items).forEach(function (part) {
        reaches(part).forEach(function (p) {
          var name = axis + ':' + (axis ? stopped(p[0]) : 0);
          var at = axis === along ? sunk(p[axis], fallen[part.leaf.order]) : p[axis];
          var range = seen[name] = seen[name] || [HIGHEST, LOWEST];

          range[0] = Math.min(range[0], at);
          range[1] = Math.max(range[1], at);
        });
      });
    });

    Object.keys(seen).forEach(function (name) {
      if (base === undefined || +name[0] !== ground) return;
      seen[name] = extent(seen[name].concat(base));
    });

    return seen;
  }

  function lens(items, fallen) {
    var seen = windows(items, fallen);
    var full = home.windows;

    return Object.keys(full).reduce(function (views, name) {
      var range = seen[name];
      views[name] = range && range[1] - range[0] > 0.5 ? range : full[name];
      return views;
    }, {});
  }

  function regions() {
    var found = {};

    home.items.forEach(function (item) {
      item.parts.forEach(function (part) {
        var slot = part.leaf.slot;
        if (slot) (found[slot.region] = found[slot.region] || {})[slot.key] = slot;
      });
    });

    return found;
  }

  function layout(items) {
    var all = regions();
    var open = {};
    var goal = {};

    items.forEach(function (item) {
      item.parts.forEach(function (part) { if (part.leaf.slot) open[part.leaf.slot.key] = true; });
    });

    Object.keys(all).forEach(function (region) {
      var slots = Object.keys(all[region]).map(function (key) { return all[region][key]; });
      var shown = slots.filter(function (slot) { return open[slot.key]; });
      var measure = function (group) {
        return group.reduce(function (sum, slot) { return sum + slot.size; }, 0);
      };
      var room = measure(slots);
      var grown = room / (measure(shown) || 1);
      var from = Math.min.apply(null, slots.map(function (slot) { return slot.from; }));

      shown.sort(function (a, b) { return a.from - b.from; }).forEach(function (slot) {
        goal[slot.key] = { from: from, size: slot.size * grown, share: slot.size * grown / room };
        from += slot.size * grown;
      });
    });

    return goal;
  }

  function headroom(items, slots) {
    if (slotted !== 1) return 1;

    return solid(items).reduce(function (least, part) {
      var slot = part.leaf.slot;
      if (!slot) return least;

      var top = extent(part.leaf.points.map(function (p) { return p[1]; }))[0];
      var peak = slot.from + slot.size - top;
      var goal = slots[slot.key];

      var room = goal.from + goal.size - home.peak;
      var grown = goal.size / slot.size;

      return Math.min(least, room / Math.max(peak, 1e-6) / grown);
    }, 1);
  }

  function radius(items) {
    if (!hub) return 1;

    return solid(items).reduce(function (most, part) {
      var reach = part.leaf.wedge ? [part.leaf.wedge.outer] : part.leaf.points.map(function (p) {
        return Math.hypot(p[0] - hub[0], p[1] - hub[1]);
      });

      return Math.max(most, Math.max.apply(null, reach));
    }, 0);
  }

  function state(items) {
    var fallen = drops(items);
    var slots = layout(items);
    var far = radius(items);

    return {
      fallen: fallen,
      views: lens(items, fallen),
      slots: slots,
      ease: headroom(items, slots),
      grown: hub && far > 0 ? home.radius / far : 1
    };
  }

  function seen(value, axis, x, views) {
    var name = axis + ':' + (axis ? stopped(x) : 0);
    var view = views[name];
    var full = home.windows[name];

    return view ? full[0] + (value - view[0]) / (view[1] - view[0]) * (full[1] - full[0]) : value;
  }

  function slid(value, leaf, goal) {
    var slot = leaf.slot;
    var to = goal.slot;
    var grown = to.size / slot.size;

    if (slotted === 1) {
      return to.from + to.size - (slot.from + slot.size - value) * grown * goal.ease;
    }

    return to.from + (value - slot.from) * grown;
  }

  function moved(p, leaf, goal, x) {
    var lift = leaf.word ? LIFT : 0;
    var at = [p[0], p[1] - lift];

    if (along !== undefined) at[along] = sunk(at[along], goal.fallen);

    if (!leaf.still) {
      scaled.forEach(function (axis) { at[axis] = seen(at[axis], axis, x, goal.views); });
    }

    if (leaf.slot && slotted !== undefined) at[slotted] = slid(at[slotted], leaf, goal);

    if (hub) {
      at = [hub[0] + (at[0] - hub[0]) * goal.grown, hub[1] + (at[1] - hub[1]) * goal.grown];
    }

    return [at[0], at[1] + lift];
  }

  function polar(x, y, reach, turn) {
    return [x + reach * Math.cos(turn), y + reach * Math.sin(turn)];
  }

  function hubOf(wedge, turn) {
    return polar(wedge.x, wedge.y, wedge.pull, turn);
  }

  function arc(at, reach, from, to) {
    var size = Math.abs(to - from);
    var flag = to > from ? 1 : 0;
    var halves = size > FULL - 1e-6 ? [(from + to) / 2, to] : [to];

    return halves.map(function (turn) {
      var end = polar(at[0], at[1], reach, turn);
      var large = halves.length < 2 && size > Math.PI ? 1 : 0;
      var radii = two(reach) + ',' + two(reach);

      return ' A' + radii + ' 0 ' + large + ',' + flag + ' ' + joined([end]);
    }).join('');
  }

  function wedge(leaf, goal) {
    var shape = leaf.wedge;
    var from = goal.slot.from;
    var to = from + goal.slot.size;
    var at = hubOf(shape, (from + to) / 2);
    var full = goal.slot.size > FULL - 1e-6;
    var outer = shape.outer * goal.grown;
    var rim = joined([polar(at[0], at[1], outer, from)]) + arc(at, outer, from, to);

    if (!shape.inner) return 'M' + (full ? '' : joined([at]) + ' L') + rim + ' Z';

    return 'M' + rim + (full ? ' Z M' : ' L')
      + joined([polar(at[0], at[1], shape.inner, to)]) + arc(at, shape.inner, to, from) + ' Z';
  }

  function turned(p, leaf, goal) {
    var slot = leaf.slot;
    var was = hubOf(leaf.wedge, slot.from + slot.size / 2);
    var now = hubOf(leaf.wedge, goal.slot.from + goal.slot.size / 2);
    var lift = leaf.el.getAttribute('dominant-baseline') || !leaf.word ? 0 : LIFT;
    var turn = Math.atan2(p[1] - lift - was[1], p[0] - was[0]);

    while (turn < slot.from - 1e-3) turn += FULL;

    var part = (turn - slot.from) / slot.size;
    if (part > 1.001) part = 0.5;

    var far = Math.hypot(p[0] - was[0], p[1] - lift - was[1]);
    var at = polar(now[0], now[1], far, goal.slot.from + part * goal.slot.size);
    return [at[0], at[1] + lift];
  }

  function share(leaf, goal) {
    if (!/^\d+(\.\d+)?%$/.test(leaf.text)) return;

    leaf.el.textContent = (goal.slot.share * 100).toFixed(win.__spStage.digits(leaf.text)) + '%';
  }

  function drawTurned(leaf, goal) {
    if (leaf.el.tagName === 'path') {
      leaf.el.setAttribute('d', wedge(leaf, goal));
      if (leaf.el.hasAttribute('data-kv-Part')) {
        leaf.el.setAttribute('data-kv-Part', two(goal.slot.share * 100) + '%');
      }
      return;
    }

    leaf.kind.write(leaf.el, leaf.points.map(function (p) { return turned(p, leaf, goal); }), leaf);
    if (leaf.word) share(leaf, goal);
  }

  function drawPlain(leaf, goal) {
    var points = leaf.points;

    if (leaf.rigid) {
      var to = moved(leaf.centre, leaf, goal, leaf.centre[0]);
      points = points.map(function (p) {
        return [p[0] + to[0] - leaf.centre[0], p[1] + to[1] - leaf.centre[1]];
      });
    } else {
      points = points.map(function (p, i) {
        return moved(p, leaf, goal, leaf.stops ? leaf.stops[i] : p[0]);
      });
    }

    leaf.kind.write(leaf.el, points, leaf);
  }

  function bends(leaf) {
    leaf.anchors = [];
    leaf.stops = [];

    leaf.steps.forEach(function (step) {
      var before = leaf.points[leaf.stops.length - 1];

      step.points.forEach(function (p, i) {
        var end = step.points[step.points.length - 1];
        leaf.anchors.push(p === end);
        leaf.stops.push(p !== end && i === 0 && before ? before[0] : end[0]);
      });
    });
  }

  function house(item) {
    var blocks = solid([item]);

    item.parts.filter(function (part) { return part.leaf.word; }).forEach(function (word) {
      var at = word.leaf.points[0];
      var host = blocks.filter(function (part) {
        var p = part.leaf.points;
        return at[0] >= p[0][0] && at[0] <= p[1][0] && at[1] >= p[0][1] - 6 && at[1] <= p[1][1] + 6;
      })[0];

      if (host) word.leaf.host = host.leaf.order;
    });
  }

  function measure() {
    scaled = scaled.filter(function (axis) {
      var ruler = new win.__spStage.Ruler(svg, 'xy'[axis], frame);
      var scale = ruler.read();
      var fixed = !!scale && scale.fixed;

      if (scale && !fixed) rulers.push({ axis: axis, ruler: ruler, span: scale.span });
      return !fixed;
    });
  }

  function capture() {
    var found = {};

    list(MARKS).filter(function (el) {
      return !el.closest(CHROME) && el.closest(OWNER);
    }).forEach(function (el, order) {
      var id = attribute(el, 'data-item') || attribute(el, 'data-series');
      var leaf = leafOf(el, order);
      var item = found[id] = found[id] || {
        id: id,
        needs: id.split(/[\s|]/),
        any: /\|/.test(id),
        parts: []
      };

      leaves.push(leaf);
      item.parts.push({ el: el, leaf: leaf });
    });

    rails = list('[data-rail]').map(function (el) {
      return {
        el: el,
        text: el.textContent,
        at: +el.getAttribute('x'),
        end: el.getAttribute('data-end') === 'high' ? 0 : 1
      };
    });
    stops = rails.map(function (rail) { return rail.at; });
    rings = list('[data-ring]').map(function (el) { return { el: el, text: el.textContent }; });
    leaves.filter(function (leaf) { return leaf.steps && stops.length; }).forEach(bends);

    home.items = Object.keys(found).map(function (id) { return found[id]; });
    if (!stops.length) measure();

    if (along !== undefined) home.items.forEach(house);
    sharpen();
    home.heaps = along === undefined ? {} : heaps();
    home.windows = windows(home.items, {});
    home.radius = radius(home.items);
    home.peak = extent(leaves.filter(function (leaf) { return !leaf.word; }).map(function (leaf) {
      return extent(leaf.points.map(function (p) { return p[1]; }))[0];
    }))[0];

    return home.items;
  }

  function goals(shown) {
    var now = state(shown);

    return shown.reduce(function (all, item) {
      all[item.id] = item.parts.map(function (part) {
        return {
          fallen: now.fallen[hosted(part.leaf)] || 0,
          views: now.views,
          slot: part.leaf.slot ? now.slots[part.leaf.slot.key] : 0,
          ease: now.ease,
          grown: now.grown
        };
      });
      return all;
    }, {});
  }

  function draw(item, goal) {
    item.parts.forEach(function (part, i) {
      (spec.slots === 'turn' && part.leaf.wedge ? drawTurned : drawPlain)(part.leaf, goal[i]);
    });
  }

  function origin(pixel, view, full) {
    return view[0] + (pixel - full[0]) / (full[1] - full[0]) * (view[1] - view[0]);
  }

  function relabel(shown) {
    var now = state(shown);

    rulers.forEach(function (entry) {
      var name = entry.axis + ':0';
      var ruler = entry.ruler;
      var span = entry.span;

      ruler.draw([0, 1].map(function (end) {
        var pixel = origin(ruler.start + end * ruler.reach, now.views[name], home.windows[name]);
        return span[0] + (pixel - ruler.start) / ruler.reach * (span[1] - span[0]);
      }), 0);
    });

    rings.forEach(function (ring) {
      var value = win.__spStage.number(ring.text) / now.grown;
      ring.el.textContent = value.toFixed(value % 1 ? 2 : 0);
    });

    rails.forEach(function (rail) {
      var pair = rails.filter(function (other) { return other.at === rail.at; });
      var values = [0, 1].map(function (end) {
        var rail = pair.filter(function (other) { return other.end === end; })[0];

        return +rail.el.getAttribute('data-rail');
      });
      var name = '1:' + rail.at;
      var full = home.windows[name];
      var pixel = origin(full[rail.end], now.views[name], full);
      var value = values[0] + (pixel - full[0]) / (full[1] - full[0]) * (values[1] - values[0]);

      rail.el.textContent = value.toFixed(win.__spStage.digits(rail.text));
    });
  }

  function original(mark) {
    mark.el.textContent = mark.text;
  }

  svg.__spFlow = new win.__spStage.Stage(svg, {
    capture: capture,
    goals: goals,
    draw: draw,
    axis: relabel,
    home: function () {
      rulers.forEach(function (entry) { entry.ruler.restore(); });
      rings.concat(rails).forEach(original);
    }
  });
})(window, document);
