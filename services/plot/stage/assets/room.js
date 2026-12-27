const SMALL_TEXT = '-apple-system,sans-serif';

const TITLE_FONT = '600 15px -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,sans-serif';

const MARGIN = 0.03;

const ARROW = 0.06;

const AXES = [
  { ink: '#f472b6', soft: 'rgba(244,114,182,0.55)' },
  { ink: '#22d3ee', soft: 'rgba(34,211,238,0.55)' },
  { ink: '#fbbf24', soft: 'rgba(251,191,36,0.55)' }
];

const EDGES = [
  [0, 1], [1, 2], [2, 3], [3, 0],
  [4, 5], [5, 6], [6, 7], [7, 4],
  [0, 4], [1, 5], [2, 6], [3, 7]
];

const cube = half => [[-half, half], [-half, half], [-half, half]];

const span = ([low, high]) => high - low;

const between = ([low, high], step, steps) => low + (high - low) * step / steps;

class Room {
  constructor(fit) {
    const [x, y, z] = fit ? fit.dims.map(size => size / 2) : [];

    this.walls = fit
      ? [[-x - MARGIN, x + MARGIN], [-y - MARGIN, y + MARGIN], [-z, z + MARGIN]]
      : cube(0.5);
    this.ticks = fit ? fit.data.map(size => [-size / 2, size / 2]) : cube(0.5);
    this.values = fit ? fit.extents : [[0, 1], [0, 1], [0, 1]];

    this.longest = Math.max(...this.walls.map(span));
    this.divisions = this.walls.map(wall => {
      return Math.max(2, Math.round(10 * span(wall) / this.longest));
    });

    const [[x0, x1], [y0, y1], heights] = this.walls;

    this.corners = heights.flatMap(z => [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]]);
  }

  draw(sheet) {
    const [x, y, z] = this.walls;

    this.grid(sheet, [0, 2, 1], y[1]);
    this.fill(sheet, [3, 2, 6, 7]);

    this.grid(sheet, [1, 2, 0], x[0]);
    this.fill(sheet, [0, 3, 7, 4]);

    this.grid(sheet, [0, 1, 2], z[0]);
    this.glow(sheet, [0, 1, 2, 3]);

    EDGES.forEach(([from, to]) => sheet.wire(this.corners[from], this.corners[to], false));
  }

  grid(sheet, [across, along, fixed], level) {
    [[across, along], [along, across]].forEach(([axis, other]) => {
      const steps = this.divisions[axis];

      for (let step = 0; step <= steps; step++) {
        const [from, to] = this.walls[other].map(end => {
          const spot = [];

          spot[axis] = between(this.walls[axis], step, steps);
          spot[other] = end;
          spot[fixed] = level;

          return spot;
        });

        sheet.wire(from, to, step % 5 === 0);
      }
    });
  }

  fill(sheet, corners) {
    const ink = sheet.dark ? 'rgba(148,163,184,0.025)' : 'rgba(0,0,0,0.012)';

    sheet.polygon(corners.map(at => this.corners[at]), ink);
  }

  glow(sheet, corners) {
    const { pen, camera } = sheet;
    const [x, y] = [camera.width / 2, camera.height / 2];
    const reach = camera.scale * 0.6 * Math.max(span(this.walls[0]), span(this.walls[1]));
    const light = pen.createRadialGradient(x, y, 0, x, y, reach);

    light.addColorStop(0, sheet.wireInk(false));
    light.addColorStop(1, 'rgba(0,0,0,0)');

    sheet.polygon(corners.map(at => this.corners[at]), light);
  }

  drawAxes(sheet, names) {
    const [[x0, x1], [y0, y1], [z0, z1]] = this.walls;
    const [middleX, middleY, middleZ] = this.walls.map(([low, high]) => (low + high) / 2);
    const origin = [x0, y0, z0];

    sheet.arrow(origin, [x1 + ARROW, y0, z0], AXES[0].ink);
    sheet.arrow(origin, [x0, y1 + ARROW, z0], AXES[1].ink);
    sheet.arrow(origin, [x0, y0, z1 + ARROW], AXES[2].ink);

    const below = { tick: [0, 5], title: [0, 17], align: ['center', 'center'] };
    const beside = { tick: [6, 0], title: [-10, 0], align: ['left', 'right'] };

    const lanes = [
      { spot: at => [at, y0, z0], name: [middleX, y0, z0], ...below },
      { spot: at => [x1, at, z0], name: [x1, middleY, z0], ...below },
      { spot: at => [x1, y0, at], name: [x0, y0, middleZ], ...beside }
    ];

    for (let step = 0; step <= 4; step++) {
      lanes.forEach((lane, axis) => {
        const text = (this.values[axis][0] + this.reach(axis) * step / 4).toFixed(1);

        sheet.text(text, lane.spot(between(this.ticks[axis], step, 4)), {
          font: '8.5px ' + SMALL_TEXT,
          ink: sheet.dark ? AXES[axis].soft : '#6b7280',
          align: lane.align[0],
          base: axis === 2 ? 'middle' : 'top',
          shift: lane.tick
        });
      });
    }

    lanes.forEach((lane, axis) => sheet.text(names[axis], lane.name, {
      font: '700 10.5px ' + SMALL_TEXT,
      ink: AXES[axis].ink,
      align: lane.align[1],
      base: axis === 2 ? 'middle' : 'top',
      shift: lane.title
    }));
  }

  reach(axis) {
    return span(this.values[axis]) || 1;
  }
}
