const SCENE = JSON.stringify({
  title: 'cube',
  x: [1, 2],
  y: [1, 2],
  z: [1, 2],
});

async function refusal(action) {
  try {
    await action();
    return '';
  } catch (error) {
    return error.message;
  }
}

async function measured(chart, scale) {
  const blob = await chart.exportPng(scale);
  const image = await createImageBitmap(blob);

  return {
    type: blob.type,
    bytes: blob.size,
    width: image.width,
    height: image.height,
  };
}

async function report() {
  const { default: init, call } = await import('/package/browser.mjs');

  await init();

  const bar = await (await fetch('/bar.json')).text();
  const chart = call('bar', bar);

  return {
    svg: chart.exportSvg(),
    info: chart.chartInfo(),
    small: await measured(chart, 1),
    large: await measured(chart, 3),
    scene: await refusal(() => call('scatter3d', SCENE).exportPng()),
  };
}

const answer = await report().catch((error) => ({ error: String(error) }));

await fetch('/answer', { method: 'POST', body: JSON.stringify(answer) });
