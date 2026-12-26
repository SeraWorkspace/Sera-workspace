(() => {
  const probe = {
    longTasks: [],
    frames: [],
    recording: false,
    latencies: [],
    timingInput: false,
    pending: null,
    ready: null,
  };

  window.__spAudit = probe;

  try {
    new PerformanceObserver((list) => {
      for (const entry of list.getEntries()) {
        probe.longTasks.push([entry.startTime, entry.duration]);
      }
    }).observe({ type: "longtask", buffered: true });
  } catch (error) {
    probe.longTasks = null;
  }

  const tick = (now) => {
    if (probe.recording) {
      probe.frames.push(now);
    }

    requestAnimationFrame(tick);
  };

  requestAnimationFrame(tick);

  const afterNextPaint = (callback) => {
    requestAnimationFrame(() => requestAnimationFrame(callback));
  };

  window.addEventListener(
    "mousemove",
    (event) => {
      if (probe.timingInput) {
        probe.pending = event.timeStamp;
      }
    },
    true
  );

  new MutationObserver(() => {
    if (probe.pending === null) {
      return;
    }

    const start = probe.pending;

    probe.pending = null;

    afterNextPaint(() => probe.latencies.push(performance.now() - start));
  }).observe(document, {
    subtree: true,
    childList: true,
    attributes: true,
    characterData: true,
  });

  window.addEventListener("load", () => {
    afterNextPaint(() => {
      probe.ready = performance.now();
    });
  });
})();
