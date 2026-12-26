export * from './pkg/seraplot';

export declare class SeraPlotError extends Error {
  code: string;
  function: string;
  variant?: string | null;
  argument?: string | null;
  problem: string;
  received?: string;
  expected?: string;
  fix?: string;
  choices: string[];
  others: Partial<SeraPlotError>[];
}

export declare class Chart {
  html: string;
  constructor(html: string);
  call(name: string, argsJson?: string): Chart;
  toSvg(): string;
  save(path: string): Chart;
  toString(): string;
}

export declare function call(name: string, json: string): Chart;
