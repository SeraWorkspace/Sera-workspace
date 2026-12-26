'use strict';

const fs = require('node:fs');
const path = require('node:path');
const seraplot = require('seraplot');

const CASES = 'cases.tsv';
const OUTPUTS = 'sortie été 東京';
const SVG = '@svg';

function draw(name, args, steps) {
  const chart = seraplot.call(name, args);

  for (let at = 0; at < steps.length; at += 2) {
    const [method, options] = steps.slice(at, at + 2);

    if (method === SVG) {
      return new seraplot.Chart(chart.exportSvg());
    }

    chart.call(method, options);
  }

  return chart;
}

function write(id, name, args, ...steps) {
  const target = path.join(OUTPUTS, id);

  try {
    draw(name, args, steps).save(`${target}.html`);
  } catch (error) {
    fs.writeFileSync(`${target}.error`, String(error));
  }
}

const lines = fs.readFileSync(CASES, 'utf8').split('\n').filter(Boolean);

for (const line of lines) {
  write(...line.split('\t'));
}
