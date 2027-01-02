(function (nav) {
  var TAP = 320;
  var SHOWN = 2200;
  var held = null;
  var tapped = 0;

  function middle(touches) {
    var all = Array.prototype.slice.call(touches);

    return ['clientX', 'clientY'].reduce(function (found, name) {
      found[name] = all.reduce(function (sum, touch) {
        return sum + touch[name];
      }, 0) / all.length;
      return found;
    }, {});
  }

  function spread(touches) {
    return touches.length < 2 ? 0 : Math.hypot(
      touches[0].clientX - touches[1].clientX,
      touches[0].clientY - touches[1].clientY
    );
  }

  function hold(event) {
    event.preventDefault();

    held = {
      at: nav.open().at(middle(event.touches)),
      box: nav.box(),
      size: spread(event.touches),
      moved: held ? held.moved : false
    };
  }

  function move(event) {
    event.preventDefault();
    if (!held) return;

    var at = nav.open().at(middle(event.touches));
    var by = held.size ? held.size / spread(event.touches) : 1;

    held.moved = true;
    nav.show([0, 1].map(function (i) {
      return held.box[i] + held.box[i + 2] * (held.at[i] - at[i] * by);
    }).concat([held.box[2] * by, held.box[3] * by]));
  }

  function end(event) {
    var still = held && !held.moved;

    if (event.touches.length) {
      hold(event);
      return;
    }

    held = null;
    if (!still) return;

    event.preventDefault();

    if (Date.now() - tapped < TAP) {
      tapped = 0;
      nav.reset();
      return;
    }

    tapped = Date.now();
    hover(point(event.changedTouches[0]));
    setTimeout(off, SHOWN);
  }

  cv.addEventListener('touchstart', hold, { passive: false });
  cv.addEventListener('touchmove', move, { passive: false });
  cv.addEventListener('touchend', end);
})(window.__spNavigate);
