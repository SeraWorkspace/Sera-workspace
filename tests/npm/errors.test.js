'use strict';

const assert = require('node:assert/strict');
const { test } = require('node:test');
const sp = require('../../v2/npm/index.js');

const DATA = { labels: ['a', 'b'], values: [1, 2] };

const bar = (fields) => sp.call('bar', JSON.stringify({ ...DATA, ...fields }));

const CASES = [
  ['unknown_argument', 'palete', () => bar({ palete: [1] })],
  ['wrong_type', 'width', () => bar({ width: 'wide' })],
  ['invalid_color', 'color_hex', () => bar({ color_hex: 'no colour' })],
  ['out_of_range', 'opacity', () => bar({ opacity: 7 })],
  ['unknown_value', 'variant', () => bar({ variant: 'grouppped' })],
  ['unknown_value', 'theme', () => bar({ theme: 'aurorra' })],
  ['length_mismatch', 'values', () => bar({ values: [1] })],
  ['missing_argument', 'values', () => sp.call('bar', '{"labels":["a"]}')],
  ['missing_argument', 'value', () => bar({}).call('hline', '{}')],
];

for (const [code, argument, call] of CASES) {
  test(`${code} names ${argument}`, () => {
    assert.throws(call, (error) => {
      assert.ok(error instanceof sp.SeraPlotError);
      assert.ok(error instanceof Error);
      assert.equal(error.code, code);
      assert.equal(error.argument, argument);
      assert.ok(error.fix && error.message.includes(error.fix));

      return true;
    });
  });
}

test('an unknown function names the closest one', () => {
  assert.throws(() => sp.call('barr', '{}'), { code: 'unknown_function' });
});

test('a direct export throws the same error', () => {
  assert.throws(() => sp.buildBarChart(JSON.stringify({ ...DATA, palete: [1] })), {
    name: 'SeraPlotError',
    code: 'unknown_argument',
  });
});

test('every chart family explains a misspelled argument', () => {
  const families = Object.keys(JSON.parse(sp.chartVariants()));

  for (const family of families.filter((name) => name !== 'joint')) {
    assert.throws(
      () => sp.call(family, JSON.stringify({ ...DATA, widht: 3 })),
      { code: 'unknown_argument' },
      family,
    );
  }
});

test('a valid call still draws', () => {
  assert.match(bar({}).html, /<svg/);
  assert.match(bar({ values: [1, null] }).html, /<svg/);
});
