const MARGIN = 16;

function load(source) {
  return new Promise((resolve, reject) => {
    const image = new Image();

    image.onload = () => resolve(image);
    image.onerror = () => reject(new Error('the browser could not read the SVG of the chart'));
    image.src = source;
  });
}

function encode(canvas) {
  return new Promise((resolve, reject) => {
    canvas.toBlob((blob) => {
      if (blob) {
        resolve(blob);
        return;
      }

      reject(new Error(`the browser cannot draw a ${canvas.width} x ${canvas.height} PNG`));
    }, 'image/png');
  });
}

function rasterize(image, scale) {
  const canvas = document.createElement('canvas');
  const context = canvas.getContext('2d');

  if (!context) {
    throw new Error('exportPng() needs a 2D canvas');
  }

  canvas.width = Math.round((image.width + 2 * MARGIN) * scale);
  canvas.height = Math.round((image.height + 2 * MARGIN) * scale);

  context.fillStyle = '#ffffff';
  context.fillRect(0, 0, canvas.width, canvas.height);

  context.drawImage(
    image,
    MARGIN * scale,
    MARGIN * scale,
    image.width * scale,
    image.height * scale,
  );

  return encode(canvas);
}

export async function exportPng(svg, scale) {
  if (typeof document === 'undefined') {
    throw new Error('exportPng() needs a browser, use exportSvg() in Node');
  }

  if (!svg) {
    throw new Error('this chart has no SVG to export, 3D charts are drawn on a canvas');
  }

  const source = URL.createObjectURL(new Blob([svg], { type: 'image/svg+xml' }));

  try {
    return await rasterize(await load(source), scale);
  } finally {
    URL.revokeObjectURL(source);
  }
}
