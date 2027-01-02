(function (win) {
  if (win.__spHost) return;

  var SETTLE = 400;
  var listeners = [];
  var due = 0;
  var swatch = null;

  function frameOf(doc) {
    try {
      return doc.defaultView.frameElement;
    } catch (blocked) {
      return null;
    }
  }

  function outer(el) {
    return el.parentElement || frameOf(el.ownerDocument);
  }

  function styleOf(el) {
    return el.ownerDocument.defaultView.getComputedStyle(el);
  }

  function channels(color) {
    if (!swatch) {
      var canvas = win.document.createElement('canvas');

      canvas.width = canvas.height = 1;
      swatch = canvas.getContext('2d', { willReadFrequently: true });
    }

    swatch.clearRect(0, 0, 1, 1);
    swatch.fillStyle = color;
    swatch.fillRect(0, 0, 1, 1);

    return Array.prototype.slice.call(swatch.getImageData(0, 0, 1, 1).data);
  }

  function light(color) {
    var weights = [0.2126, 0.7152, 0.0722];

    return channels(color).slice(0, 3).reduce(function (sum, part, at) {
      return sum + weights[at] * Math.pow(part / 255, 2.2);
    }, 0);
  }

  function dark(el) {
    var last = el;

    for (var at = el; at; at = outer(at)) {
      var css = styleOf(at);

      if (channels(css.backgroundColor)[3] > 127) return light(css.backgroundColor) < 0.18;

      if (css.backgroundImage !== 'none') return light(css.color) > 0.4;

      last = at;
    }

    return light(styleOf(last).color) > 0.4;
  }

  function tell() {
    due = 0;

    listeners.forEach(function (listener) {
      listener();
    });
  }

  function changed() {
    if (due) return;

    due = win.requestAnimationFrame(tell);
    win.setTimeout(tell, SETTLE);
  }

  function follow(doc) {
    var observer = new MutationObserver(changed);

    [doc.documentElement, doc.body].filter(Boolean).forEach(function (el) {
      observer.observe(el, { attributes: true });
    });

    doc.defaultView.addEventListener('load', changed);
  }

  function watch(listener) {
    if (!listeners.length) {
      for (var doc = win.document; doc; doc = (frameOf(doc) || {}).ownerDocument) follow(doc);
    }

    listeners.push(listener);
  }

  win.__spHost = { dark: dark, watch: watch };
})(window);
