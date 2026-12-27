(() => {
  const SETTLE_LIMIT = 3000;

  const probe = {
    first: null,
    started: 0,
    stamps: null,
  };

  window.__frames = probe;

  const nextFrame = () => new Promise(requestAnimationFrame);

  const record = (now) => {
    if (probe.stamps !== null) {
      probe.stamps.push(now);
      requestAnimationFrame(record);
    }
  };

  probe.start = () => {
    probe.started = performance.now();
    probe.stamps = [];
    requestAnimationFrame(record);
  };

  probe.stop = async () => {
    await nextFrame();

    const stamps = probe.stamps;
    const ended = performance.now();

    probe.stamps = null;

    const edges = [probe.started, ...stamps, ended];
    const gaps = edges.slice(1).map((stamp, index) => stamp - edges[index]);
    const span = Math.max(ended - probe.started, 1);

    return [(1000 * stamps.length) / span, Math.max(...gaps)];
  };

  probe.settle = async () => {
    const deadline = performance.now() + SETTLE_LIMIT;
    let previous = await nextFrame();
    let calm = 0;

    while (calm < 6 && performance.now() < deadline) {
      const now = await nextFrame();

      calm = now - previous < 25 ? calm + 1 : 0;
      previous = now;
    }
  };

  const sized = (element) => {
    const box = element.getBoundingClientRect();
    const left = Math.max(box.left, 0);
    const top = Math.max(box.top, 0);
    const width = Math.min(box.right, innerWidth) - left;
    const height = Math.min(box.bottom, innerHeight) - top;

    return width > 40 && height > 40 ? [left, top, width, height] : null;
  };

  probe.area = () =>
    [...document.querySelectorAll("svg, canvas, iframe")]
      .map(sized)
      .filter(Boolean)
      .reduce((best, box) => (best && best[2] * best[3] >= box[2] * box[3] ? best : box), null);

  window.addEventListener("load", async () => {
    await nextFrame();
    probe.first = await nextFrame();
  });
})();
