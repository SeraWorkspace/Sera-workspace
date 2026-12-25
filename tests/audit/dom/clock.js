(() => {
  const FRAME_MS = 16;
  const SHORT_MS = 2;

  let now = 1_700_000_000_000;
  let seed = 42;
  let nextFrame = 1;
  let frames = new Map();

  const nativeTimeout = window.setTimeout.bind(window);
  const NativeDate = Date;

  const random = () => {
    seed = (seed * 1664525 + 1013904223) % 4294967296;

    return seed / 4294967296;
  };

  class FrozenDate extends NativeDate {
    constructor(...args) {
      super(...(args.length ? args : [now]));
    }

    static now() {
      return now;
    }
  }

  const start = now;

  Math.random = random;
  window.Date = FrozenDate;
  performance.now = () => now - start;

  window.setTimeout = (run, delay, ...args) =>
    nativeTimeout(run, Math.min(delay || 0, SHORT_MS), ...args);

  window.requestAnimationFrame = (run) => {
    const id = nextFrame++;

    frames.set(id, run);

    return id;
  };

  window.cancelAnimationFrame = (id) => frames.delete(id);

  window.__pump = (count) => {
    for (let step = 0; step < count && frames.size; step++) {
      const due = [...frames.values()];

      frames = new Map();
      now += FRAME_MS;

      due.forEach((run) => run(now - start));
    }
  };

  window.__pause = (ms) => new Promise((done) => nativeTimeout(done, ms));
})();
