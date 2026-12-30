'use strict';

const fs = require('fs');
const sp = require('./pkg/seraplot.js');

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
    const png = await import('./png.mjs');

    return png.exportPng(this.exportSvg(), scale);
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

async function init() {
  return sp;
}

module.exports = Object.assign({}, sp, { Chart, call, default: init });
