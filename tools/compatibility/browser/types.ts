import init, { call } from '../../../v2/npm';

await init();

const chart = call('bar', '{}');

export const svg: string = chart.exportSvg();
export const info: string = chart.chartInfo();
export const png: Blob = await chart.exportPng(2);
