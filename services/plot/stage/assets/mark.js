const MARKS = new Map();

const PAINTERS = new Map();

const NEAR = 16;

const SPARSE = 500;

const CROWD = 20000;

const FRAME = 1000 / 60;

const LATE = 1.3;

const FEWEST = 150;

const OPENING = 600;

class Mark {
  constructor(stage, spec) {
    this.stage = stage;
    this.spec = spec;
    this.count = spec.count;
    this.steps = spec.steps || 127;
    this.gpu = PAINTERS.has(spec.kind);

    this.constructor.columns.forEach(name => {
      this[name] = column(spec[name] === undefined ? 0 : spec[name], this.count);
    });

    this.quota = Math.min(this.count, OPENING);
    this.strained = false;
    this.paint();
  }

  static register(kind, type) {
    MARKS.set(kind, type);
  }

  static of(stage, spec) {
    return new (MARKS.get(spec.kind))(stage, spec);
  }

  paint() {
    const { palette, ramp } = this.stage;
    const tone = cached(step => rampHex(step / this.steps, ramp));

    this.inks = Array.from({ length: this.count }, (_, at) => {
      if (this.spec.tone !== undefined && this.tone[at] >= 0) {
        return tone(Math.round(this.tone[at] * this.steps));
      }

      return palette[this.series[at] % palette.length];
    });

    this.painted = {};
  }

  hidden(at) {
    return this.stage.hidden.has(this.series[at] % this.stage.palette.length);
  }

  ink(at) {
    return this.stage.lit(at) ? this.stage.emphasis.tone(this.inks[at]) : this.inks[at];
  }

  growth(at) {
    return this.stage.lit(at) ? this.stage.emphasis.growth() : 1;
  }

  ordered() {
    const { camera } = this.stage;
    const [marginX, marginY] = [camera.width / 4, camera.height / 4];
    const seen = [];

    for (let at = 0; at < this.count; at++) {
      if (this.hidden(at) || !this.kept(at)) continue;

      const spot = camera.project(...this.summit(at));

      if (!spot || spot.x < -marginX || spot.x > camera.width + marginX) continue;

      if (spot.y < -marginY || spot.y > camera.height + marginY) continue;

      seen.push({ at, x: spot.x, y: spot.y, depth: spot.depth });
    }

    return seen.sort((a, b) => b.depth - a.depth);
  }

  draw(sheet) {
    const painter = this.gpu && Gpu.shared();

    if (painter) painter.draw(sheet, this);
    else this.sketch(sheet);
  }

  sketch(sheet) {
    this.ordered().forEach(spot => {
      this.drawOne(sheet, spot);
      this.name(sheet, spot);
    });
  }

  pace(gap) {
    const late = gap > FRAME * LATE;
    const change = late ? Math.max(0.5, FRAME / gap) : 1.1;

    if (!late && this.strained) return;

    this.strained = this.strained || late;
    this.quota = Math.round(clamp(this.quota * change, Math.min(FEWEST, this.count), this.count));
  }

  settle() {
    this.strained = false;
  }

  kept(at) {
    if (!this.stage.moving || this.quota >= this.count) return true;

    this.ranks = this.ranks || this.ranked();

    return this.ranks[at] < this.quota;
  }

  ranked() {
    const weights = Float64Array.from({ length: this.count }, (_, at) => this.weight(at));
    const order = Uint32Array.from(weights, (_, at) => at).sort((a, b) => weights[b] - weights[a]);
    const ranks = new Uint32Array(this.count);

    order.forEach((at, rank) => { ranks[at] = rank; });

    return ranks;
  }

  weight(at) {
    return -at;
  }

  rest() {
    if (this.painted.gpu) this.painted.gpu.leave(this);
  }

  name(sheet, { at, x, y }) {
    const { names } = this.spec;

    if (names && names[at] !== undefined) sheet.badge(names[at], x, y - 6);
  }

  front(x, y) {
    const ray = this.stage.camera.ray(x, y);
    const painted = this.painted.gpu ? null : this.peaks().depth;
    let best = -1;
    let nearest = Infinity;

    for (let at = 0; at < this.count; at++) {
      if (this.hidden(at)) continue;

      const met = this.meet(ray, at);
      const reached = painted && met < Infinity ? painted[at] : met;

      if (painted ? reached <= nearest && met < Infinity : reached < nearest) {
        best = at;
        nearest = reached;
      }
    }

    return best;
  }

  peaks() {
    const { camera, serial } = this.stage;

    if (this.seen && this.seen.serial === serial) return this.seen;

    const [across, down, depth] = [0, 1, 2].map(() => new Float64Array(this.count));

    for (let at = 0; at < this.count; at++) {
      const spot = this.hidden(at) ? null : camera.project(...this.summit(at));

      across[at] = spot ? spot.x : Infinity;
      down[at] = spot ? spot.y : Infinity;
      depth[at] = spot ? spot.depth : Infinity;
    }

    this.seen = { serial, across, down, depth };

    return this.seen;
  }

  closest(x, y) {
    const { across, down } = this.peaks();
    let best = -1;
    let nearest = NEAR * NEAR;

    for (let at = 0; at < this.count; at++) {
      const away = (across[at] - x) ** 2 + (down[at] - y) ** 2;

      if (away < NEAR * NEAR && away <= nearest) {
        best = at;
        nearest = away;
      }
    }

    return best < 0 ? null : { at: best, x: across[best], y: down[best] };
  }

  hit(x, y) {
    if (this.spec.silent) return -1;

    const front = this.front(x, y);

    if (front >= 0 || this.count > CROWD) return front;

    const beside = this.closest(x, y);

    if (!beside) return -1;

    const over = this.front(beside.x, beside.y);

    const { depth } = this.peaks();

    if (over < 0 || depth[over] >= depth[beside.at]) return beside.at;

    return this.count > SPARSE ? over : -1;
  }
}
