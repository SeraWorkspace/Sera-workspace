'use strict';

const assert = require('node:assert');
const { test } = require('node:test');
const path = require('node:path');

const seraplot = require(path.resolve(process.env.SERAPLOT_NPM || 'v2/npm'));

const DATA = { labels: ['a', 'b'], values: [1, 2] };

const FAMILIES = Object.keys(JSON.parse(seraplot.chartVariants()));

const FIELDS = [
  'code',
  'name',
  'function',
  'argument',
  'problem',
  'received',
  'expected',
  'fix',
];

const draw = (name, extra) => seraplot.call(name, JSON.stringify({ ...DATA, ...extra }));

const refused = (work) => {
  try {
    work();
  } catch (error) {
    return error;
  }

  return assert.fail('the call was accepted');
};

const CASES = [
  ['unknown_argument', 'palete', () => draw('bar', { palete: [1] })],
  ['wrong_type', 'width', () => draw('bar', { width: 'wide' })],
  ['invalid_color', 'color_hex', () => draw('bar', { color_hex: 'no colour' })],
  ['out_of_range', 'height', () => draw('bar', { height: -5 })],
  ['unknown_value', 'variant', () => draw('bar', { variant: 'grouppped' })],
  ['unknown_value', 'theme', () => draw('bar', { theme: 'aurorra' })],
  ['unknown_value', 'name', () => seraplot.setTheme('dakr')],
  ['length_mismatch', 'values', () => draw('bar', { values: [1] })],
  ['missing_argument', 'series', () => seraplot.call('bar', '{"variant":"grouped","labels":["a"]}')],
  ['empty_data', 'values', () => seraplot.call('bar', '{"labels":["a"],"values":[]}')],
  ['missing_argument', 'value', () => draw('bar').call('hline')],
  ['wrong_type', 'value', () => draw('bar').call('hline', '{"value":"high"}')],
  ['unknown_argument', 'palete', () => seraplot.buildBar('{"labels":["a"],"values":[1],"palete":[1]}')],
];

for (const [code, argument, work] of CASES) {
  test(`${code} names ${argument}`, () => {
    const error = refused(work);

    assert.ok(error instanceof Error);
    assert.strictEqual(error.code, code);
    assert.strictEqual(error.argument, argument);
    assert.ok(error.name.endsWith('Error'));
    assert.ok(error.message.includes(error.fix));

    for (const field of FIELDS) {
      assert.ok(error[field], `${field} is empty`);
    }
  });
}

for (const family of FAMILIES) {
  test(`${family} explains a misspelled keyword`, () => {
    const error = refused(() => draw(family, { widht: 3 }));

    assert.ok(error instanceof TypeError);
    assert.strictEqual(error.code, 'unknown_argument');
    assert.ok(error.fix.includes('width'), error.message);
  });
}

test('a refused method leaves the chart unchanged', () => {
  const chart = draw('bar');
  const before = chart.html;

  refused(() => chart.call('hlin'));

  assert.strictEqual(chart.html, before);
});

test('missing values are data', () => {
  assert.ok(draw('bar', { values: [1, null] }).html.includes('<svg'));
});
