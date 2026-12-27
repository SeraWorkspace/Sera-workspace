const NEAR_PLANE = 0.02;

const FAR_PLANE = 60;

const SOFTWARE = /swiftshader|llvmpipe|softpipe|software|basic render/i;

class Gpu {
  static shared() {
    const kept = window.__spStageGpu;

    if (kept === null || (kept && !kept.context.isContextLost())) return kept;

    window.__spStageGpu = Gpu.open();

    return window.__spStageGpu;
  }

  static open() {
    const canvas = document.createElement('canvas');

    const context = canvas.getContext('webgl2', {
      antialias: true,
      failIfMajorPerformanceCaveat: true,
      powerPreference: 'high-performance'
    });

    if (!context) return null;

    const details = context.getExtension('WEBGL_debug_renderer_info');
    const field = details ? details.UNMASKED_RENDERER_WEBGL : context.RENDERER;
    const maker = context.getParameter(field);

    return SOFTWARE.test(maker) ? null : new Gpu(canvas, context);
  }

  constructor(canvas, context) {
    this.canvas = canvas;
    this.context = context;
    this.programs = new Map();
    this.users = new Set();
  }

  leave(mark) {
    this.users.delete(mark);

    if (this.users.size) return;

    const release = this.context.getExtension('WEBGL_lose_context');

    if (release) release.loseContext();
  }

  program(key, sources) {
    if (this.programs.has(key)) return this.programs.get(key);

    const { context } = this;
    const program = context.createProgram();

    [context.VERTEX_SHADER, context.FRAGMENT_SHADER].forEach((kind, at) => {
      const shader = context.createShader(kind);

      context.shaderSource(shader, '#version 300 es\nprecision highp float;\n' + sources[at]);
      context.compileShader(shader);
      context.attachShader(program, shader);
    });

    context.linkProgram(program);

    const places = cached(name => context.getUniformLocation(program, name));
    const made = { program, places };

    this.programs.set(key, made);

    return made;
  }

  buffer(bytes) {
    const { context } = this;
    const buffer = context.createBuffer();

    context.bindBuffer(context.ARRAY_BUFFER, buffer);
    context.bufferData(context.ARRAY_BUFFER, bytes, context.DYNAMIC_DRAW);

    return buffer;
  }

  view(camera, places) {
    const { context } = this;
    const { eye, right, up, forward, width, height } = camera;

    context.uniform3fv(places('eye'), eye);
    context.uniform3fv(places('right'), right);
    context.uniform3fv(places('up'), up);
    context.uniform3fv(places('forward'), forward);

    context.uniform4f(
      places('lens'),
      camera.spanX * 2 / width,
      camera.spanY * 2 / height,
      camera.midX * 2 / width - 1,
      1 - camera.midY * 2 / height
    );

    context.uniform2f(places('planes'), NEAR_PLANE, FAR_PLANE);
  }

  draw(sheet, mark) {
    const { canvas, context } = this;
    const [wide, high] = [sheet.canvas.width, sheet.canvas.height];

    if (canvas.width < wide || canvas.height < high) {
      canvas.width = Math.max(canvas.width, wide);
      canvas.height = Math.max(canvas.height, high);
    }

    context.viewport(0, canvas.height - high, wide, high);
    context.clearColor(0, 0, 0, 0);
    context.clear(context.COLOR_BUFFER_BIT | context.DEPTH_BUFFER_BIT);

    const Painter = PAINTERS.get(mark.spec.kind);

    if (mark.painted.gpu !== this) mark.painted = { gpu: this, by: new Painter(this, mark) };

    this.users.add(mark);
    mark.painted.by.draw(sheet);
    sheet.pen.drawImage(canvas, 0, 0, wide, high, 0, 0, sheet.width, sheet.height);
  }
}
