const TAU = 6.2832;

const RAMPS = {
  jet: [[0, 0, 0, 143], [0.25, 0, 255, 255], [0.5, 0, 255, 0], [0.75, 255, 255, 0], [1, 255, 0, 0]],
  viridis: [
    [0, 68, 1, 84],
    [0.25, 59, 82, 139],
    [0.5, 33, 145, 140],
    [0.75, 94, 201, 98],
    [1, 253, 231, 37]
  ],
  inferno: [
    [0, 0, 0, 4],
    [0.25, 87, 16, 110],
    [0.5, 187, 55, 84],
    [0.75, 249, 142, 9],
    [1, 252, 255, 164]
  ],
  mono: [
    [0, 46, 20, 6],
    [0.3, 138, 53, 15],
    [0.6, 214, 99, 18],
    [0.8, 247, 147, 30],
    [1, 255, 200, 90]
  ],
  cyber: [
    [0, 8, 247, 222],
    [0.3, 33, 180, 255],
    [0.6, 130, 90, 255],
    [0.8, 225, 60, 235],
    [1, 255, 30, 170]
  ],
  updown: [[0, 239, 68, 68], [0.5, 250, 204, 21], [1, 34, 197, 94]],
  bullet: [
    [0, 220, 38, 38],
    [0.1, 217, 119, 6],
    [0.2, 22, 163, 74],
    [0.3, 71, 85, 105],
    [0.4, 100, 116, 139],
    [0.5, 148, 163, 184],
    [0.6, 51, 65, 85],
    [0.7, 56, 189, 248],
    [0.8, 203, 213, 225],
    [0.9, 250, 204, 21],
    [1, 239, 68, 68]
  ],
  dial: [
    [0, 22, 163, 74],
    [0.1, 217, 119, 6],
    [0.2, 220, 38, 38],
    [0.3, 100, 116, 139],
    [0.4, 15, 23, 42],
    [0.5, 56, 189, 248],
    [1, 56, 189, 248]
  ]
};

const clamp = (value, low, high) => Math.max(low, Math.min(high, value));

const cached = make => {
  const kept = new Map();

  return key => {
    if (!kept.has(key)) kept.set(key, make(key));

    return kept.get(key);
  };
};

const rgbOf = cached(hex => [1, 3, 5].map(at => parseInt(hex.slice(at, at + 2), 16)));

const hexOf = rgb => '#' + rgb.map(part => part.toString(16).padStart(2, '0')).join('');

const shaded = (rgb, offset) => {
  const parts = rgb.map(part => clamp(part + offset, 0, 255));

  return 'rgb(' + parts.join(',') + ')';
};

const rampHex = (tone, name) => {
  const stops = RAMPS[name] || RAMPS.jet;
  const at = clamp(tone, 0, 1);
  const next = Math.max(1, stops.findIndex(stop => at <= stop[0]));
  const [from, to] = [stops[next - 1], stops[next]];
  const share = (at - from[0]) / (to[0] - from[0] || 1);

  return hexOf([1, 2, 3].map(part => Math.round(from[part] + (to[part] - from[part]) * share)));
};
