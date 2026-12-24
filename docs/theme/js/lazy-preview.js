(function () {
    var queue = [];
    var draining = false;
    var MARGIN = 300;

    function buildTag() {
        if (typeof window.SeraPlotWasmBuildTag === 'function') return window.SeraPlotWasmBuildTag();
        var own = document.querySelector('script[src*="lazy-preview"]');
        return own ? own.getAttribute('src').split('/').pop() : 'static';
    }

    function withTag(src) {
        return src + (src.indexOf('?') === -1 ? '?' : '&') + 'v=' + encodeURIComponent(buildTag());
    }

    function reallyActivate(el) {
        var src = el.getAttribute('data-src');
        if (!src || el.getAttribute('src')) return;
        el.setAttribute('src', withTag(src));
        el.removeAttribute('data-src');
    }

    function drainQueue() {
        if (draining) return;
        draining = true;
        function step() {
            var el = queue.shift();
            if (!el) {
                draining = false;
                return;
            }
            reallyActivate(el);
            if (queue.length) {
                setTimeout(step, 140);
            } else {
                draining = false;
            }
        }
        step();
    }

    function enqueue(el) {
        if (!el || el.getAttribute('src') || queue.indexOf(el) !== -1) return;
        queue.push(el);
        drainQueue();
    }

    function nearViewport(el) {
        if (el.offsetParent === null) return false;
        var r = el.getBoundingClientRect();
        var vh = window.innerHeight || document.documentElement.clientHeight;
        return r.bottom > -MARGIN && r.top < vh + MARGIN;
    }

    function activateVisible() {
        document.querySelectorAll('iframe.sp-preview-frame[data-src]').forEach(function (el) {
            if (nearViewport(el)) reallyActivate(el);
        });
    }

    function startVideo(v) {
        var src = v.getAttribute('data-src');
        if (src) {
            v.setAttribute('src', src);
            v.removeAttribute('data-src');
            v.setAttribute('preload', 'auto');
        }
        if (v.hasAttribute('autoplay') && v.paused) {
            var p = v.play();
            if (p && p.catch) p.catch(function () {});
        }
    }

    function stopVideo(v) {
        if (v.hasAttribute('autoplay') && !v.paused) v.pause();
    }

    function bootVideos() {
        var videos = document.querySelectorAll('video[data-src]');
        if (!videos.length) return;
        if (typeof IntersectionObserver !== 'function') {
            videos.forEach(startVideo);
            return;
        }
        var vio = new IntersectionObserver(function (entries) {
            entries.forEach(function (entry) {
                if (entry.isIntersecting) startVideo(entry.target);
                else stopVideo(entry.target);
            });
        }, { rootMargin: '200px 0px', threshold: 0 });
        videos.forEach(function (v) { vio.observe(v); });
    }

    function boot() {
        bootVideos();
        document.addEventListener('click', function (e) {
            var t = e.target;
            var btn = t && t.closest ? t.closest('.sp-cls-tab, .sp-var-tab, [data-sp-tab]') : null;
            if (!btn) return;
            setTimeout(activateVisible, 0);
        }, true);
        if (typeof IntersectionObserver !== 'function') {
            document.querySelectorAll('iframe.sp-preview-frame[data-src]').forEach(reallyActivate);
            return;
        }
        var io = new IntersectionObserver(function (entries) {
            entries.forEach(function (entry) {
                if (entry.isIntersecting) {
                    enqueue(entry.target);
                    io.unobserve(entry.target);
                }
            });
        }, { rootMargin: MARGIN + 'px 0px', threshold: 0.01 });
        document.querySelectorAll('iframe.sp-preview-frame[data-src]').forEach(function (el) { io.observe(el); });
    }

    if (document.readyState === 'loading') {
        document.addEventListener('DOMContentLoaded', boot);
    } else {
        boot();
    }
})();
