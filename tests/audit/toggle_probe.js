window.__spToggle = (function () {
  var ITEMS = 'g.sp-leg-grp [data-leg-se],g[data-legend][data-series]';
  var CHROME = 'defs,clipPath,mask,pattern,marker,g[data-legend],g.sp-leg-grp,.sp-ttl,.sp-bg,.sp-uline,.sp-uhit';
  var SHAPES = 'rect,circle,ellipse,path,polygon,polyline,line,text';
  var GEOMETRY = ['x', 'y', 'width', 'height', 'cx', 'cy', 'r', 'd', 'points', 'x1', 'x2', 'y1', 'y2', 'transform'];

  var NUMBER = /^-?\d+(\.\d+)?$/;
  var DOT = 6;

  var painted = [];
  var keys = [];

  function wrap(name, record) {
    var context = CanvasRenderingContext2D.prototype;
    var paint = context[name];

    context[name] = function () {
      record(this, Array.prototype.slice.call(arguments));
      return paint.apply(this, arguments);
    };
  }

  wrap('fillRect', function (context, box) {
    if (box[2] === context.canvas.width) {
      painted = [];
      keys = [];
      return;
    }
    painted.push(['mark', context.fillStyle, box.join('|'), '']);
  });

  wrap('fillText', function (context, text) {
    if (NUMBER.test(text[0])) painted.push(['tick', null, text.slice(1).join('|'), text[0]]);
  });

  wrap('arc', function (context, circle) {
    if (circle[2] === DOT) keys.push({ canvas: context.canvas, x: circle[0], y: circle[1] });
  });

  function shown(el) {
    for (var n = el; n && n.tagName !== 'svg'; n = n.parentNode) {
      var css = getComputedStyle(n);
      if (css.display === 'none' || css.visibility === 'hidden') return false;
    }
    return true;
  }

  function role(el) {
    if (el.matches('.sp-xt,.sp-yt')) return 'tick';
    if (el.matches('.sp-gl,.sp-ax-x,.sp-ax-y')) return 'axis';
    return 'mark';
  }

  function owner(el) {
    var held = el.closest('[data-item],[data-series]');
    return held ? held.getAttribute('data-item') || held.getAttribute('data-series') : null;
  }

  function state() {
    if (painted.length) return painted;

    return Array.prototype.filter.call(document.querySelectorAll('svg ' + SHAPES.split(',').join(',svg ')), function (el) {
      return !el.closest(CHROME) && shown(el);
    }).map(function (el) {
      var shape = GEOMETRY.map(function (name) { return el.getAttribute(name); }).join('|');
      return [role(el), owner(el), shape, el.tagName === 'text' ? el.textContent : ''];
    });
  }

  function items() {
    return Array.prototype.filter.call(document.querySelectorAll(ITEMS), shown);
  }

  function names() {
    if (keys.length) return keys.map(function (key) { return key.x + ',' + key.y; });

    return items().map(function (el) { return (el.getAttribute('aria-label') || el.textContent).trim(); });
  }

  function press(key) {
    var box = key.canvas.getBoundingClientRect();

    key.canvas.dispatchEvent(new MouseEvent('click', {
      bubbles: true,
      clientX: box.left + key.x,
      clientY: box.top + key.y
    }));
  }

  function click(index) {
    if (keys.length) {
      press(keys[index]);
      return;
    }

    items()[index].dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
  }

  return { state: state, names: names, click: click };
})();
