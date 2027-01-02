export * from './pkg/seraplot';

export declare class Chart {
  html: string;
  constructor(html: string);
  call(name: string, argsJson?: string): Chart;
  toSvg(): string;
  exportSvg(): string;
  exportPng(scale?: number): Promise<Blob>;
  chartInfo(): string;
  save(path: string): Chart;
  toString(): string;
}

export declare function call(name: string, json: string): Chart;

export interface InitOptions {
  module_or_path?:
    | string
    | URL
    | Request
    | Response
    | ArrayBuffer
    | ArrayBufferView;
}

export default function init(options?: InitOptions): Promise<unknown>;
