'use strict';

const FIELDS = [
  'code',
  'function',
  'variant',
  'argument',
  'problem',
  'received',
  'expected',
  'fix',
  'choices',
  'others',
];

class SeraPlotError extends Error {
  constructor(message, fields) {
    super(message);
    this.name = 'SeraPlotError';

    for (const field of FIELDS) {
      this[field] = fields[field];
    }
  }
}

function describe(sp, name, error) {
  if (error && error.code) {
    return new SeraPlotError(error.message, error);
  }

  if (!(error instanceof WebAssembly.RuntimeError)) {
    return error;
  }

  const reason = sp.lastPanic() || error.message;
  const problem = `the chart could not be drawn: ${reason}`;

  return new SeraPlotError(`${name}(): ${problem}`, {
    code: 'internal',
    function: name,
    problem,
    choices: [],
    others: [],
  });
}

function guard(sp, name, work) {
  try {
    return work();
  } catch (error) {
    throw describe(sp, name, error);
  }
}

module.exports = { SeraPlotError, guard };
