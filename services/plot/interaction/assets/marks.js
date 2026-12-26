(function (win, doc) {
  if (win.__spMarks) return;

  var MARK = '[data-idx]';
  var BUDGET = 400;
  var SPREAD = 650;

  var STEPS = {
    ArrowRight: function (i) { return i + 1; },
    ArrowDown: function (i) { return i + 1; },
    ArrowLeft: function (i) { return i - 1; },
    ArrowUp: function (i) { return i - 1; },
    Home: function () { return 0; },
    End: function () { return -1; }
  };

  function caption(el, i) {
    var name = el.getAttribute('data-lbl');
    var value = el.getAttribute('data-v');
    if (name != null || value != null) {
      return (name || '') + (value != null ? ' ' + value : '');
    }

    var x = el.getAttribute('data-x');
    var y = el.getAttribute('data-y');
    if (x != null || y != null) return 'x ' + (x || '') + ', y ' + (y || '');

    return 'Data point ' + (i + 1);
  }

  function describe(el, i) {
    if (!el.hasAttribute('role')) el.setAttribute('role', 'img');
    el.setAttribute('aria-label', caption(el, i).trim());
  }

  function indexOf(el) {
    return parseInt(el.getAttribute('data-idx'), 10);
  }

  function Marks(svg) {
    this.svg = svg;
    this.all = Array.prototype.slice.call(svg.querySelectorAll(MARK));
    this.many = this.all.length > BUDGET;

    svg.classList.toggle('sp-many', this.many);

    if (this.many) {
      this.reach(0);
    } else {
      this.all.forEach(function (el, i) {
        el.setAttribute('tabindex', i ? '-1' : '0');
        describe(el, i);
      });
    }

    svg.addEventListener('keydown', this.step.bind(this));
  }

  Marks.prototype.reach = function (i) {
    this.all[i].setAttribute('tabindex', '0');
    describe(this.all[i], i);
  };

  Marks.prototype.step = function (event) {
    var move = STEPS[event.key];
    var from = move ? this.all.indexOf(doc.activeElement) : -1;
    if (from < 0) return;

    var count = this.all.length;
    var to = (move(from) + count) % count;

    event.preventDefault();
    this.all[from].setAttribute('tabindex', '-1');
    this.reach(to);
    this.all[to].focus();
  };

  Marks.prototype.onFocus = function (enter, leave) {
    function own(handler) {
      return function (event) {
        if (event.target.hasAttribute('data-idx')) handler(event.target, indexOf(event.target));
      };
    }

    this.svg.addEventListener('focusin', own(enter));
    this.svg.addEventListener('focusout', own(leave));
  };

  Marks.prototype.stagger = function (longest) {
    if (this.many) return;

    var step = Math.min(longest, SPREAD / Math.max(this.all.length, 1));
    this.all.forEach(function (el, i) { el.style.animationDelay = i * step + 'ms'; });
  };

  Marks.prototype.replay = function () {
    var marks = this;
    marks.all.forEach(function (el) { el.style.filter = ''; });
    if (marks.many) return;

    marks.all.forEach(function (el) { el.style.animation = 'none'; });
    requestAnimationFrame(function () {
      requestAnimationFrame(function () {
        marks.all.forEach(function (el) { el.style.animation = ''; });
        marks.stagger(14);
      });
    });
  };

  Marks.prototype.under = function (wrap, x, y) {
    var found = [];

    doc.elementsFromPoint(x, y).forEach(function (el) {
      var mark = wrap.contains(el) && el.closest(MARK);
      if (!mark || !wrap.contains(mark)) return;

      var idx = indexOf(mark);
      if (found.indexOf(idx) < 0) found.push(idx);
    });

    return found;
  };

  win.__spMarks = { of: function (svg) { return new Marks(svg); } };
})(window, document);
