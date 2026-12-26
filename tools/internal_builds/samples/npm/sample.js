'use strict';

const assert = require('node:assert');
const seraplot = require('seraplot');

const { SMOKE_VERSION, SMOKE_BAR, SMOKE_HOVER } = process.env;

const EXPECTED = [
  '<svg',
  'data-sp-skin="ledger"',
  'window.__sp_unified__',
];

assert.strictEqual(seraplot.version(), SMOKE_VERSION);

seraplot.setTheme('ledger');

const chart = seraplot
  .call('bar', SMOKE_BAR)
  .call('hover_unified', SMOKE_HOVER);

for (const mark of EXPECTED) {
  assert.ok(chart.html.includes(mark), `${mark} is missing`);
}

console.log('ok', SMOKE_VERSION);
