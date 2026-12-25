(() => {
  const probe = {
    longTasks: [],
    frames: [],
    recording: false,
    latencies: [],
    timingInput: false,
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
      if (!probe.timingInput) {
        return;
      }

      const start = event.timeStamp;

      afterNextPaint(() => probe.latencies.push(performance.now() - start));
    },
    true
  );

  window.addEventListener("load", () => {
    afterNextPaint(() => {
      probe.ready = performance.now();
    });
  });
})();
