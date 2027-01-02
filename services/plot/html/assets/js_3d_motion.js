var FACES_IN_MOTION = 4000;
var QUADS_PER_DRAW = 16384;
var REST_DELAY = 160;
var SPRITES_IN_MOTION = 600;
var SPRITE_REACH = 1.4;
var SPRITE_SHEET = 2048;

var FACE_CONTEXT = {
  antialias: true,
  depth: false,
  failIfMajorPerformanceCaveat: true
};

var SOFTWARE_RENDERER = /swiftshader|llvmpipe|softpipe|software|basic render/i;

var FACE_VERTEX = [
  "attribute vec2 at;",
  "attribute vec4 tint;",
  "uniform vec2 scale;",
  "varying vec4 color;",
  "void main() {",
  "  gl_Position = vec4(at * scale, 0.0, 1.0);",
  "  color = vec4(tint.rgb * tint.a, tint.a);",
  "}"
].join("\n");

var FACE_FRAGMENT = [
  "precision mediump float;",
  "varying vec4 color;",
  "void main() {",
  "  gl_FragColor = color;",
  "}"
].join("\n");


function FaceBatch(canvas, gl) {
  this.canvas = canvas;
  this.gl = gl;
  this.alpha = 1;
  this.tints = {};
  this.program = this.link();
  this.scale = gl.getUniformLocation(this.program, "scale");
  this.reserve(QUADS_PER_DRAW);
  this.attach();
}

function rendererName(gl) {
  var named = gl.getExtension("WEBGL_debug_renderer_info");

  return String(gl.getParameter(named ? named.UNMASKED_RENDERER_WEBGL : gl.RENDERER));
}

FaceBatch.open = function () {
  var canvas = document.createElement("canvas");
  var gl = canvas.getContext("webgl", FACE_CONTEXT);

  if (!gl || SOFTWARE_RENDERER.test(rendererName(gl))) {
    return null;
  }

  return new FaceBatch(canvas, gl);
};

FaceBatch.prototype.link = function () {
  var gl = this.gl;
  var program = gl.createProgram();

  [[gl.VERTEX_SHADER, FACE_VERTEX], [gl.FRAGMENT_SHADER, FACE_FRAGMENT]].forEach(function (part) {
    var shader = gl.createShader(part[0]);

    gl.shaderSource(shader, part[1]);
    gl.compileShader(shader);
    gl.attachShader(program, shader);
  });

  gl.linkProgram(program);

  return program;
};

FaceBatch.prototype.attach = function () {
  var gl = this.gl;
  var corners = new Uint16Array(QUADS_PER_DRAW * 6);

  for (var q = 0; q < QUADS_PER_DRAW; q++) {
    corners.set([q * 4, q * 4 + 1, q * 4 + 2, q * 4, q * 4 + 2, q * 4 + 3], q * 6);
  }

  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, corners, gl.STATIC_DRAW);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());

  this.at = gl.getAttribLocation(this.program, "at");
  this.tint = gl.getAttribLocation(this.program, "tint");

  gl.enableVertexAttribArray(this.at);
  gl.enableVertexAttribArray(this.tint);
  gl.enable(gl.BLEND);
  gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
};

FaceBatch.prototype.reserve = function (quads) {
  var bytes = new ArrayBuffer(quads * 48);
  var points = new Float32Array(bytes);

  if (this.points) {
    points.set(this.points);
  }

  this.quads = quads;
  this.points = points;
  this.colors = new Uint32Array(bytes);
};

FaceBatch.prototype.begin = function () {
  this.count = 0;
  this.alpha = 1;
};

FaceBatch.prototype.pack = function (css) {
  var rgb = css.charAt(0) === "#" ? hx2rgb(css) : css.match(/\d+/g).map(Number);
  var bytes = new Uint8Array([rgb[0], rgb[1], rgb[2], Math.round(this.alpha * 255)]);

  return new Uint32Array(bytes.buffer)[0];
};

FaceBatch.prototype.add = function (a, b, c, d, css) {
  if (this.count === this.quads) {
    this.reserve(this.quads * 2);
  }

  var tints = this.tints[this.alpha] || (this.tints[this.alpha] = {});
  var tint = tints[css];

  if (tint === undefined) {
    tint = tints[css] = this.pack(css);
  }

  var points = this.points;
  var colors = this.colors;
  var o = this.count++ * 12;

  points[o] = a.x;
  points[o + 1] = a.y;
  colors[o + 2] = tint;

  points[o + 3] = b.x;
  points[o + 4] = b.y;
  colors[o + 5] = tint;

  points[o + 6] = c.x;
  points[o + 7] = c.y;
  colors[o + 8] = tint;

  points[o + 9] = d.x;
  points[o + 10] = d.y;
  colors[o + 11] = tint;
};

FaceBatch.prototype.fit = function () {
  var width = Math.round(W * dpr);
  var height = Math.round(H * dpr);

  if (this.canvas.width !== width || this.canvas.height !== height) {
    this.canvas.width = width;
    this.canvas.height = height;
  }

  this.gl.viewport(0, 0, width, height);
};

FaceBatch.prototype.paint = function (target) {
  var gl = this.gl;

  this.fit();

  gl.clearColor(0, 0, 0, 0);
  gl.clear(gl.COLOR_BUFFER_BIT);
  gl.useProgram(this.program);
  gl.uniform2f(this.scale, 2 * sc / W, 2 * sc / H);
  gl.bufferData(gl.ARRAY_BUFFER, this.points.subarray(0, this.count * 12), gl.STREAM_DRAW);

  for (var from = 0; from < this.count; from += QUADS_PER_DRAW) {
    var quads = Math.min(QUADS_PER_DRAW, this.count - from);

    gl.vertexAttribPointer(this.at, 2, gl.FLOAT, false, 12, from * 48);
    gl.vertexAttribPointer(this.tint, 4, gl.UNSIGNED_BYTE, true, 12, from * 48 + 8);
    gl.drawElements(gl.TRIANGLES, quads * 6, gl.UNSIGNED_SHORT, 0);
  }

  target.drawImage(this.canvas, 0, 0, W, H);
};


function BubbleSprites(hollow) {
  this.hollow = hollow;
  this.sheet = document.createElement("canvas");
  this.sheet.width = this.sheet.height = SPRITE_SHEET;
  this.pen = this.sheet.getContext("2d");
  this.clear();
}

BubbleSprites.prototype.clear = function () {
  this.pen.setTransform(1, 0, 0, 1, 0, 0);
  this.pen.clearRect(0, 0, SPRITE_SHEET, SPRITE_SHEET);
  this.cells = {};
  this.x = this.y = this.row = 0;
};

BubbleSprites.prototype.place = function (side) {
  if (this.x + side > SPRITE_SHEET) {
    this.x = 0;
    this.y += this.row;
    this.row = 0;
  }

  if (this.y + side > SPRITE_SHEET) {
    this.clear();
  }

  var cell = { x: this.x, y: this.y, side: side };

  this.x += side;
  this.row = Math.max(this.row, side);

  return cell;
};

BubbleSprites.prototype.cell = function (size, color) {
  var key = size + color;

  if (this.cells[key]) {
    return this.cells[key];
  }

  var radius = Math.pow(2, size / 2);
  var middle = radius * SPRITE_REACH;
  var cell = this.place(Math.ceil(middle * 2 * dpr));
  var scale = cell.side / middle / 2;

  this.pen.setTransform(scale, 0, 0, scale, cell.x, cell.y);
  drawBubble(this.pen, middle, middle, radius, color, this.hollow);
  this.cells[key] = cell;

  return cell;
};

BubbleSprites.prototype.draw = function (target, x, y, radius, color) {
  var cell = this.cell(Math.ceil(Math.log2(radius) * 2), color);
  var reach = radius * SPRITE_REACH;

  target.drawImage(
    this.sheet,
    cell.x, cell.y, cell.side, cell.side,
    x - reach, y - reach, reach * 2, reach * 2
  );
};

function bubbleSprites(hollow) {
  if (!MOTION.bubbles || MOTION.bubbles.hollow !== hollow) {
    MOTION.bubbles = new BubbleSprites(hollow);
  }

  return MOTION.bubbles;
}


function markCount() {
  if (typeof BN !== "undefined") {
    return BN;
  }

  return typeof A0 === "undefined" ? 0 : A0.length;
}


var MOTION = {
  active: false,
  camera: "",
  faces: markCount() * 3,
  batch: null,
  bubbles: null,
  open: null,
  rest: 0,
  rested: false
};

function cameraKey() {
  return [yaw, pitch, zoom, panX, panY, zvAnim ? zvAnim.t0 : ""].join();
}

function faceBatch() {
  if (MOTION.batch && !MOTION.batch.gl.isContextLost()) {
    return MOTION.batch;
  }

  MOTION.batch = MOTION.batch === false ? false : FaceBatch.open() || false;

  return MOTION.batch;
}

function chooseBatch() {
  return MOTION.active && MOTION.faces > FACES_IN_MOTION ? faceBatch() || null : null;
}

function beginFaces() {
  MOTION.open = chooseBatch();
  MOTION.faces = 0;

  if (MOTION.open) {
    MOTION.open.begin();
  }
}

function endFaces() {
  if (MOTION.open) {
    MOTION.open.paint(g);
  }

  MOTION.open = null;
}

function settle() {
  MOTION.rested = true;
  wake();
}

function held() {
  return dg && !MOTION.rested;
}

function drawFrame() {
  var camera = cameraKey();
  var started = performance.now();

  MOTION.active = zvAnim !== null || camera !== MOTION.camera || held();
  MOTION.rested = false;
  MOTION.camera = camera;

  R();

  if (!MOTION.active) {
    return;
  }

  adapt(performance.now() - started);
  clearTimeout(MOTION.rest);
  MOTION.rest = setTimeout(settle, REST_DELAY);
}
