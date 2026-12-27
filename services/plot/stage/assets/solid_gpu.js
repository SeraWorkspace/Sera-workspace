const SOLID_VERTEX = `
layout(location=0) in vec4 seat;
layout(location=1) in vec4 rise;
layout(location=2) in vec4 paint;
layout(location=3) in float point;
uniform vec3 eye, right, up, forward;
uniform vec4 lens;
uniform vec2 planes;
uniform int lit;
uniform float growth, grain;
uniform vec3 glow;
flat out vec4 ink;
out vec2 spread;
const int LOOP[6] = int[6](0, 1, 2, 0, 2, 3);
const vec2 CORNER[4] = vec2[4](vec2(-1, -1), vec2(1, -1), vec2(1, 1), vec2(-1, 1));
const float SHADE[6] = float[6](-30., -45., 0., -14., -60., 45.);
vec3 corner(vec3 side) {
  float share = side.x * .5 + .5;
  float level = side.z < 0. ? mix(rise.x, rise.y, share) : mix(rise.z, rise.w, share);
  float reach = side.z * point > 0. ? 0. : 1.;
  float size = gl_InstanceID == lit ? growth : 1.;
  float thin = grain * dot(vec3(seat.xy, (rise.z + rise.w) * .5) - eye, forward);
  return vec3(seat.xy + side.xy * max(seat.zw, thin) * reach * size, level);
}
vec3 facing(int axis, float side, vec2 at) {
  vec2 turn = vec2(at.x * side, at.y);
  return axis == 0 ? vec3(side, turn) : axis == 1 ? vec3(-turn.x, side, turn.y) : vec3(turn, side);
}
bool seen(int axis, float side) {
  vec3 a = corner(facing(axis, side, CORNER[0]));
  vec3 b = corner(facing(axis, side, CORNER[1]));
  vec3 c = corner(facing(axis, side, CORNER[2]));
  vec3 d = corner(facing(axis, side, CORNER[3]));
  return dot(cross(c - a, d - b), eye - a) > 0.;
}
void main() {
  int axis = gl_VertexID / 6;
  float side = seen(axis, 1.) ? 1. : -1.;
  gl_Position = vec4(2, 2, 2, 1);
  if (paint.a == 0. || (side < 0. && !seen(axis, -1.))) return;
  vec2 at = CORNER[LOOP[gl_VertexID % 6]];
  vec3 away = corner(facing(axis, side, at)) - eye;
  float depth = dot(away, forward);
  float middle = dot(vec3(seat.xy, (rise.z + rise.w) * .5) - eye, forward);
  float span = planes.y - planes.x;
  gl_Position = vec4(
    dot(away, right) * lens.x + depth * lens.z,
    dot(away, up) * lens.y + depth * lens.w,
    (depth * (planes.y + planes.x) - 2. * planes.x * planes.y) / span + middle * 2e-5 * depth,
    depth
  );
  vec3 base = gl_InstanceID == lit ? glow : paint.rgb;
  ink = vec4(clamp(base + SHADE[axis * 2 + (side > 0. ? 1 : 0)] / 255., 0., 1.), paint.a);
  spread = at;
}`;

const SOLID_FRAGMENT = `
flat in vec4 ink;
in vec2 spread;
uniform float edge, opacity;
out vec4 colour;
void main() {
  vec2 away = (1. - abs(spread)) / fwidth(spread);
  float line = edge * clamp(1. - min(away.x, away.y), 0., 1.);
  colour = vec4(ink.rgb * (1. - line), 1.) * opacity;
}`;

const SOLID_STRIDE = 40;

class SolidPainter {
  constructor(gpu, mark) {
    this.gpu = gpu;
    this.mark = mark;
    this.made = gpu.program('solid', [SOLID_VERTEX, SOLID_FRAGMENT]);
    this.bytes = new ArrayBuffer(mark.count * SOLID_STRIDE);
    this.order = Uint32Array.from({ length: mark.count }, (_, at) => at);

    this.fill();
    this.wire();
  }

  fill() {
    const { mark, order, bytes } = this;
    const numbers = new Float32Array(bytes);
    const paints = new Uint8Array(bytes);
    const { x, y, halfX, halfY, low, endLow, high, endHigh } = mark.at;
    const columns = [x, y, halfX, halfY, low, endLow, high, endHigh];

    order.forEach((at, slot) => {
      const start = slot * SOLID_STRIDE / 4;

      columns.forEach((values, part) => { numbers[start + part] = values[at]; });
      numbers[start + 9] = mark.taper[at];
      paints.set(rgbOf(mark.inks[at]), start * 4 + 32);
      paints[start * 4 + 35] = mark.hidden(at) ? 0 : 255;
    });

    this.concealed = [...mark.stage.hidden].join();
  }

  wire() {
    const { gpu: { context }, gpu, bytes } = this;

    this.array = context.createVertexArray();
    context.bindVertexArray(this.array);
    this.buffer = gpu.buffer(bytes);

    const slots = [
      [4, context.FLOAT, false, 0],
      [4, context.FLOAT, false, 16],
      [4, context.UNSIGNED_BYTE, true, 32],
      [1, context.FLOAT, false, 36]
    ];

    slots.forEach(([size, kind, scaled, offset], slot) => {
      context.enableVertexAttribArray(slot);
      context.vertexAttribPointer(slot, size, kind, scaled, SOLID_STRIDE, offset);
      context.vertexAttribDivisor(slot, 1);
    });
  }

  send() {
    const { context } = this.gpu;

    this.fill();
    context.bindBuffer(context.ARRAY_BUFFER, this.buffer);
    context.bufferSubData(context.ARRAY_BUFFER, 0, this.bytes);
  }

  sort() {
    const { mark, order } = this;
    const { eye, forward } = mark.stage.camera;
    const { x, y, high, endHigh } = mark.at;

    const depths = Float64Array.from(x, (across, at) => {
      const roof = (high[at] + endHigh[at]) / 2;

      return (across - eye[0]) * forward[0]
        + (y[at] - eye[1]) * forward[1]
        + (roof - eye[2]) * forward[2];
    });

    order.sort((a, b) => depths[b] - depths[a]);
  }

  draw(sheet) {
    const { gpu, mark, made: { program, places } } = this;
    const { context } = gpu;
    const { stage, spec: { opacity = 1 } } = mark;
    const clear = opacity < 1;

    if (clear) this.sort();

    if (clear || this.concealed !== [...stage.hidden].join()) this.send();

    const glow = rgbOf(stage.hovered < 0 ? '#000000' : mark.ink(stage.hovered));

    context.useProgram(program);
    context.bindVertexArray(this.array);
    gpu.view(stage.camera, places);

    context.uniform1i(places('lit'), stage.hovered < 0 ? -1 : this.order.indexOf(stage.hovered));
    context.uniform1f(places('grain'), mark.grain);
    context.uniform1f(places('growth'), stage.emphasis.growth());
    context.uniform3fv(places('glow'), glow.map(part => part / 255));
    context.uniform1f(places('edge'), mark.count <= FINE_EDGES ? 0.09 : 0);
    context.uniform1f(places('opacity'), opacity);

    context[clear ? 'disable' : 'enable'](context.DEPTH_TEST);
    context[clear ? 'enable' : 'disable'](context.BLEND);
    context.blendFunc(context.ONE, context.ONE_MINUS_SRC_ALPHA);
    context.drawArraysInstanced(context.TRIANGLES, 0, 18, mark.count);
  }
}

PAINTERS.set('solid', SolidPainter);
