const FIXED = 1e4;

const LAYOUTS = {
  b: Uint8Array,
  h: Uint16Array,
  i: Int32Array,
  d: Float64Array
};

const unpacked = text => {
  const raw = atob(text.slice(1));
  const bytes = new Uint8Array(raw.length);

  for (let at = 0; at < raw.length; at++) bytes[at] = raw.charCodeAt(at);

  const values = new LAYOUTS[text[0]](bytes.buffer);

  return text[0] === 'i' ? Float64Array.from(values, value => value / FIXED) : values;
};

const column = (source, count) => {
  if (typeof source === 'string') return unpacked(source);

  if (Array.isArray(source)) return Float64Array.from(source);

  return new Float64Array(count).fill(source);
};
