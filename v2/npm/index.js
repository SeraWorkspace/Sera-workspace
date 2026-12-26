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
  return new Chart(sp.call(name, json));
}

const manifest = JSON.parse(sp.call('api_manifest', '{}'));

function camel(name) {
  return name
    .split('_')
    .filter(Boolean)
    .map((word, index) => (index === 0 ? word : word[0].toUpperCase() + word.slice(1)))
    .join('');
}

function argument(value) {
  return value instanceof Chart ? value.html : value;
}

function typedMethod(name, params) {
  return function (...values) {
    const args = {};

    params.forEach((param, index) => {
      const value = values[index];

      if (value !== undefined && value !== null) {
        args[param.name] = argument(value);
      }
    });

    return this.call(name, JSON.stringify(args));
  };
}

function install(spec) {
  for (const name of [spec.name, ...spec.aliases]) {
    for (const key of new Set([camel(name), name])) {
      if (!(key in Chart.prototype)) {
        Chart.prototype[key] = typedMethod(name, spec.params);
      }
    }
  }
}

manifest.chart_methods.filter((spec) => spec.dispatch).forEach(install);

const charts = Object.fromEntries(
  Object.keys(manifest.families).map((family) => [
    family,
    (args) => call(family, JSON.stringify(args === undefined ? {} : args)),
  ]),
);

module.exports = Object.assign({}, sp, { Chart, call, charts });
