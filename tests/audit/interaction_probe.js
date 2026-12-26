window.__spProbe = (function () {
  var SHAPES = 'rect,circle,ellipse,path,polygon,polyline,line,text,use,image';
  var CHROME = 'defs,clipPath,mask,pattern,marker,g[data-legend],g.sp-leg-grp,.sp-ttl,.sp-bg';
  var ITEMS = 'g.sp-leg-grp [data-leg-se],g[data-legend]';

  var tracked = [];

  function svg() {
    return Array.prototype.filter.call(document.querySelectorAll('svg'), function (s) {
      return s.getBoundingClientRect().width > 60;
    })[0];
  }

  function track() {
    tracked = Array.prototype.filter.call(svg().querySelectorAll(SHAPES), function (el) {
      return !el.closest(CHROME);
    });
    return tracked.length;
  }

  function shown(el) {
    if (!el.isConnected) return false;
    for (var n = el; n && n.tagName !== 'svg'; n = n.parentNode) {
      var css = getComputedStyle(n);
      if (css.display === 'none' || css.visibility === 'hidden' || +css.opacity < 0.02) return false;
    }
    return true;
  }

  function kind(el) {
    var cls = el.getAttribute('class') || '';
    if (/sp-xt|sp-yt/.test(cls)) return 'tick';
    if (/sp-gl|sp-ax/.test(cls)) return 'axis';
    if (el.closest('[data-idx],[data-series]')) return 'mark';
    return el.tagName === 'text' ? 'label' : 'shape';
  }

  function snapshot() {
    return tracked.map(function (el) {
      if (!shown(el)) return [kind(el), 0];
      var r = el.getBoundingClientRect();
      var shape = el.getAttribute('d') || el.getAttribute('points') || '';
      return [kind(el), 1, r.x, r.y, r.width, r.height, el.textContent, shape];
    });
  }

  function items() {
    return Array.prototype.filter.call(document.querySelectorAll(ITEMS), shown).map(function (el) {
      return (el.getAttribute('aria-label') || el.textContent || '').trim();
    });
  }

  function click(index) {
    var el = Array.prototype.filter.call(document.querySelectorAll(ITEMS), function (item) {
      return getComputedStyle(item).display !== 'none';
    })[index];
    el.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
  }

  return { track: track, snapshot: snapshot, items: items, click: click };
})();
