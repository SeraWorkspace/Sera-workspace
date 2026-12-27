export * from './pkg/seraplot';

export declare class Chart {
  html: string;
  constructor(html: string);
  call(name: string, argsJson?: string): Chart;
  toSvg(): string;
  save(path: string): Chart;
  toString(): string;
}

export interface SeraPlotFault {
  code: string;
  class: string;
  function: string;
  variant: string | null;
  argument: string | null;
  problem: string;
  received: string;
  expected: string;
  fix: string;
  choices: string[];
}

export interface SeraPlotError extends Error, SeraPlotFault {
  others: SeraPlotFault[];
}

export declare function call(name: string, json: string): Chart;
