'use strict';

const fs = require('fs');
const sp = require('./pkg/seraplot.js');
const { SeraPlotError, guard } = require('./errors.js');

class Chart {
  constructor(html) {
    this.html = html;
  }

  call(name, argsJson) {
    const args = argsJson === undefined ? '{}' : argsJson;

    this.html = guard(sp, `chart.${name}`, () => sp.applyChartMethod(this.html, name, args));
    return this;
  }

  toSvg() {
    const start = this.html.indexOf('<svg');
    const end = this.html.lastIndexOf('</svg>');
    return start === -1 || end === -1 ? '' : this.html.slice(start, end + 6);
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
  return new Chart(guard(sp, name, () => sp.call(name, json)));
}

module.exports = Object.assign({}, sp, { Chart, SeraPlotError, call });
