import init, * as sp from './pkg/seraplot.web.mjs';
import { exportPng } from './png.mjs';

export * from './pkg/seraplot.web.mjs';
export default init;

export class Chart {
  constructor(html) {
    this.html = html;
  }

  call(name, argsJson = '{}') {
    this.html = sp.applyChartMethod(this.html, name, argsJson);
    return this;
  }

  exportSvg() {
    return sp.call('export_svg', JSON.stringify({ html: this.html }));
  }

  toSvg() {
    return this.exportSvg();
  }

  exportPng(scale = 2) {
    return exportPng(this.exportSvg(), scale);
  }

  chartInfo() {
    return sp.call('chart_info', JSON.stringify({ html: this.html }));
  }

  toString() {
    return this.html;
  }
}

export function call(name, json) {
  return new Chart(sp.call(name, json));
}
