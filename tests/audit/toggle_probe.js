window.__spToggle = (function () {
  var ITEMS = 'g.sp-leg-grp [data-leg-se],g[data-legend][data-series]';
  var CHROME = 'defs,clipPath,mask,pattern,marker,g[data-legend],g.sp-leg-grp,.sp-ttl,.sp-bg,.sp-uline,.sp-uhit';
  var SHAPES = 'rect,circle,ellipse,path,polygon,polyline,line,text';
  var GEOMETRY = ['x', 'y', 'width', 'height', 'cx', 'cy', 'r', 'd', 'points', 'x1', 'x2', 'y1', 'y2', 'transform'];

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
    return items().map(function (el) { return (el.getAttribute('aria-label') || el.textContent).trim(); });
  }

  function click(index) {
    items()[index].dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
  }

  return { state: state, names: names, click: click };
})();
