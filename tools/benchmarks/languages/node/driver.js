'use strict';

const fs = require('node:fs');
const path = require('node:path');
const seraplot = require('./npm');

const [folder, warmup, repeat] = process.argv.slice(2);

function timed(run) {
  const started = performance.now();
  const result = run();

  return [performance.now() - started, result];
}

function one(chart, values) {
  const [encode, text] = timed(() => JSON.stringify(values));
  const [call] = timed(() => seraplot.call(chart, text).html);

  return { encode, call };
}

function measure(file) {
  const values = JSON.parse(fs.readFileSync(path.join(folder, file), 'utf8'));
  const chart = file.split('-')[0];
  const stages = { encode: [], call: [] };

  for (let turn = -Number(warmup); turn < Number(repeat); turn += 1) {
    const run = one(chart, values);

    if (turn >= 0) {
      Object.keys(stages).forEach((stage) => stages[stage].push(run[stage]));
    }
  }

  return [path.basename(file, '.json'), stages];
}

const files = fs.readdirSync(folder).filter((name) => name.endsWith('.json'));

console.log(JSON.stringify(Object.fromEntries(files.map(measure))));
