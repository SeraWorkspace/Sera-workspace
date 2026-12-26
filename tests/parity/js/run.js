'use strict';

const fs = require('fs');
const path = require('path');

const npm = process.env.SERA_NPM || path.join(__dirname, '..', '..', '..', 'v2', 'npm', 'index.js');
const { Chart, charts, call } = require(npm);

const CHART_REF = '$chart';

function camel(name) {
  return name
    .split('_')
    .filter(Boolean)
    .map((word, index) => (index === 0 ? word : word[0].toUpperCase() + word.slice(1)))
    .join('');
}

function specs(manifest) {
  const byName = new Map();

  for (const spec of manifest.chart_methods) {
    for (const name of [spec.name, ...spec.aliases]) {
      byName.set(name, spec);
    }
  }

  return byName;
}

function resolve(value, outputs) {
  if (value && typeof value === 'object' && CHART_REF in value) {
    return new Chart(outputs.get(value[CHART_REF]));
  }

  return value;
}

const renderers = {
  family(context, item) {
    return charts[item.name](item.args).html;
  },

  method(context, item) {
    const spec = context.specs.get(item.name);
    const chart = new Chart(context.outputs.get(item.base));
    const values = spec.params.map((param) => resolve(item.args[param.name], context.outputs));

    return chart[camel(item.name)](...values).html;
  },
};

function typed(manifest) {
  const names = manifest.chart_methods
    .filter((spec) => spec.dispatch)
    .flatMap((spec) => [spec.name, ...spec.aliases])
    .flatMap((name) => [name, camel(name)]);

  const unique = [...new Set(names)];
  const missing = unique.filter((name) => typeof Chart.prototype[name] !== 'function');

  return { expected: unique.length, missing };
}

function main(referencePath, resultsPath) {
  const reference = JSON.parse(fs.readFileSync(referencePath, 'utf8'));

  const context = {
    specs: specs(reference.manifest),
    outputs: new Map(),
  };

  const errors = {};

  for (const item of reference.cases) {
    if (item.panic) {
      continue;
    }

    try {
      context.outputs.set(item.id, renderers[item.kind](context, item));
    } catch (error) {
      errors[item.id] = String(error);
    }
  }

  const results = {
    language: 'js',
    manifest: JSON.parse(call('api_manifest', '{}').html),
    typed: typed(reference.manifest),
    outputs: Object.fromEntries(context.outputs),
    errors,
  };

  fs.writeFileSync(resultsPath, JSON.stringify(results));
  console.log(`js: ${context.outputs.size} rendered, ${Object.keys(errors).length} errors`);
}

main(process.argv[2], process.argv[3]);
