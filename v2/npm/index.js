'use strict';

const fs = require('fs');
const sp = require('./pkg/seraplot.js');

const PNG_MARGIN = 16;

function load(source) {
  return new Promise((resolve, reject) => {
    const image = new Image();

    image.onload = () => resolve(image);
    image.onerror = () => reject(new Error('the browser could not read the SVG of the chart'));
    image.src = source;
  });
}

function rasterize(image, scale) {
  const canvas = document.createElement('canvas');
  const context = canvas.getContext('2d');

  canvas.width = Math.round((image.width + 2 * PNG_MARGIN) * scale);
  canvas.height = Math.round((image.height + 2 * PNG_MARGIN) * scale);

  if (!context) {
    throw new Error('exportPng() needs a 2D canvas');
  }

  context.fillStyle = '#ffffff';
  context.fillRect(0, 0, canvas.width, canvas.height);

  context.drawImage(
    image,
    PNG_MARGIN * scale,
    PNG_MARGIN * scale,
    image.width * scale,
    image.height * scale,
  );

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

class Chart {
  constructor(html) {
    this.html = html;
  }

  call(name, argsJson) {
    this.html = sp.applyChartMethod(this.html, name, argsJson === undefined ? '{}' : argsJson);
    return this;
  }

  exportSvg() {
    return sp.call('export_svg', JSON.stringify({ html: this.html }));
  }

  toSvg() {
    return this.exportSvg();
  }

  async exportPng(scale = 2) {
    if (typeof document === 'undefined') {
      throw new Error('exportPng() needs a browser, use exportSvg() in Node');
    }

    const svg = this.exportSvg();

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

  chartInfo() {
    return sp.call('chart_info', JSON.stringify({ html: this.html }));
  }

  save(path) {
    fs.writeFileSync(path, this.html);
    return this;
  }

  toString() {
    return this.html;
  }
}

function call(name, json) {
  return new Chart(sp.call(name, json));
}

module.exports = Object.assign({}, sp, { Chart, call });
