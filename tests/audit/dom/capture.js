(() => {
  const HIDDEN = new Set(["SCRIPT", "STYLE", "HEAD", "META", "TITLE", "LINK", "TEMPLATE"]);

  const PAINT = [
    "fill",
    "fillOpacity",
    "stroke",
    "strokeWidth",
    "strokeDasharray",
    "opacity",
    "color",
    "backgroundColor",
    "backgroundImage",
    "borderRadius",
    "rx",
    "boxShadow",
    "filter",
    "clipPath",
    "mixBlendMode",
    "fontSize",
    "fontFamily",
    "fontWeight",
    "textAnchor",
    "cursor",
    "pointerEvents",
    "userSelect",
    "animationName",
    "animationDuration",
  ];

  const MARKUP = ["role", "aria-label", "aria-labelledby", "aria-describedby", "onclick", "onmouseover"];

  const plain = (text) => (text || "").replace(/\d+(?=$|[^\d.])/g, (n) => (n.length > 6 ? "#" : n));

  const unnumbered = (text) => (text || "").replace(/(sp[a-z_-]*|c3d|c3w)\d+/g, "$1#");

  const ownText = (el) =>
    [...el.childNodes]
      .filter((node) => node.nodeType === Node.TEXT_NODE)
      .map((node) => node.nodeValue.trim())
      .filter(Boolean)
      .join(" ");

  const windows = (root = window) => {
    const frames = [...root.document.querySelectorAll("iframe")]
      .map((frame) => frame.contentWindow)
      .filter((inner) => inner && inner.document);

    return [root, ...frames.flatMap((inner) => windows(inner))];
  };

  const finish = (view) =>
    view.document.getAnimations().forEach((animation) => {
      const timing = animation.effect?.getComputedTiming?.();

      if (timing && Number.isFinite(timing.endTime)) {
        animation.finish();
      } else {
        animation.pause();
        animation.currentTime = 0;
      }
    });

  const pixels = (canvas) => {
    try {
      const url = canvas.toDataURL();
      let hash = 0;

      for (let i = 0; i < url.length; i++) {
        hash = (hash * 31 + url.charCodeAt(i)) | 0;
      }

      return String(hash);
    } catch {
      return "unreadable";
    }
  };

  const describe = (el, view, scope) => {
    const style = view.getComputedStyle(el);

    if (style.display === "none" || style.visibility === "hidden") {
      return null;
    }

    const box = el.getBoundingClientRect();
    const text = plain(ownText(el));

    const key = [
      scope,
      el.tagName.toLowerCase(),
      unnumbered(el.getAttribute("class")),
      el.getAttribute("data-idx"),
      el.getAttribute("data-series"),
      text,
    ].join("|");

    const props = {
      box: [box.x, box.y, box.width, box.height].map((v) => Math.round(v * 2) / 2).join(","),
    };

    PAINT.forEach((name) => {
      props[name] = unnumbered(style[name]);
    });

    MARKUP.forEach((name) => {
      props[name] = unnumbered(el.getAttribute(name));
    });

    if (el.tagName === "path") {
      props.shape = el.getAttribute("d");
    }

    if (el.tagName === "CANVAS") {
      props.pixels = pixels(el);
    }

    return { key, props };
  };

  const walk = (el, view, scope, out) => {
    if (HIDDEN.has(el.tagName)) {
      return;
    }

    const found = describe(el, view, scope);

    if (!found) {
      return;
    }

    out.push(found);

    [...el.children].forEach((child) => walk(child, view, scope, out));
  };

  window.__settle = async () => {
    for (let round = 0; round < 3; round++) {
      for (const view of windows()) {
        finish(view);
        view.__pump?.(24);
      }

      await window.__pause(6);
    }
  };

  window.__capture = () => {
    const out = [];

    windows().forEach((view, scope) => walk(view.document.documentElement, view, scope, out));

    const seen = new Map();

    return out.map(({ key, props }) => {
      const nth = seen.get(key) ?? 0;

      seen.set(key, nth + 1);

      return [`${key}|${nth}`, props];
    });
  };

  window.__target = () => {
    const visible = (el) => {
      const box = el.getBoundingClientRect();

      return box.width > 0 && box.height > 0;
    };

    const marks = [...document.querySelectorAll("svg [data-idx], canvas, svg")];
    const mark = marks.find(visible);

    if (!mark) {
      return null;
    }

    const box = mark.getBoundingClientRect();

    return [box.x + box.width / 2, box.y + box.height / 2];
  };
})();
