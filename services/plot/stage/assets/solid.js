const SHADES = {
  front: 0,
  right: -45,
  back: -14,
  left: -30,
  top: 45,
  bottom: -60
};

const FACES = [
  { shade: 'front', corners: [0, 1, 5, 4] },
  { shade: 'back', corners: [2, 3, 7, 6] },
  { shade: 'right', corners: [1, 2, 6, 5] },
  { shade: 'left', corners: [3, 0, 4, 7] },
  { shade: 'top', corners: [4, 5, 6, 7] },
  { shade: 'bottom', corners: [0, 3, 2, 1] }
];

const SIGNS = [[-1, -1], [1, -1], [1, 1], [-1, 1]];

const FINE_EDGES = 2500;

const SOFT_SHADOWS = 500;

const THINNEST = 0.6;

const faceInks = cached(hex => {
  const rgb = rgbOf(hex);

  return Object.fromEntries(Object.entries(SHADES).map(([side, offset]) => [side, shaded(rgb, offset)]));
});

const outward = spots => {
  let area = 0;

  spots.forEach((spot, at) => {
    const next = spots[(at + 1) % spots.length];

    area += spot.x * next.y - next.x * spot.y;
  });

  return area > 0;
};

class Solid extends Mark {
  static columns = ['x', 'y', 'low', 'high', 'endLow', 'endHigh', 'halfX', 'halfY', 'series', 'tone', 'taper'];

  constructor(stage, spec) {
    super(stage, spec);

    if (spec.endLow === undefined) Object.assign(this, { endLow: this.low, endHigh: this.high });

    this.settle(stage.fit);
  }

  settle(fit) {
    const [sizeX, sizeY, sizeZ] = fit ? fit.scale : [1, 1, 1];
    const [middleX, middleY] = fit ? fit.centre : [0, 0];
    const [floor, sunk] = fit ? [fit.extents[2][0], fit.dims[2] / 2] : [0, 0];

    const wide = value => (value - middleX) / sizeX;
    const deep = value => (value - middleY) / sizeY;
    const tall = value => (value - floor) / sizeZ - sunk;
    const placed = (name, move) => Float64Array.from(this[name], move);

    this.at = {
      x: placed('x', wide),
      y: placed('y', deep),
      low: placed('low', tall),
      high: placed('high', tall),
      endLow: placed('endLow', tall),
      endHigh: placed('endHigh', tall),
      halfX: placed('halfX', size => size / sizeX),
      halfY: placed('halfY', size => size / sizeY)
    };
  }

  summit(at) {
    const { x, y, high, endHigh } = this.at;

    return [x[at], y[at], (high[at] + endHigh[at]) / 2];
  }

  get grain() {
    return this.count > SOFT_SHADOWS ? THINNEST / this.stage.camera.spanX : 0;
  }

  weight(at) {
    const { low, high, halfX, halfY } = this.at;

    return Math.abs(high[at] - low[at]) * (halfX[at] + halfY[at]) + halfX[at] * halfY[at];
  }

  drawOne(sheet, { at, depth }) {
    const { pen } = sheet;
    const { opacity } = this.spec;

    if (opacity !== undefined) {
      pen.save();
      pen.globalAlpha = opacity;
    }

    this.drawBox(sheet, at, depth * this.grain);

    if (opacity !== undefined) pen.restore();
  }

  corners(at, thin) {
    const place = this.at;
    const taper = this.taper[at];
    const [halfX, halfY] = [place.halfX, place.halfY].map(half => Math.max(half[at], thin) * this.growth(at));

    return [[place.low, place.endLow, taper < 0], [place.high, place.endHigh, taper > 0]].flatMap(
      ([start, end, pointed]) => SIGNS.map(([signX, signY]) => [
        place.x[at] + (pointed ? 0 : signX * halfX),
        place.y[at] + (pointed ? 0 : signY * halfY),
        signX < 0 ? start[at] : end[at]
      ])
    );
  }

  drawBox(sheet, at, thin) {
    const { pen } = sheet;
    const spots = this.corners(at, thin).map(corner => sheet.place(corner));

    if (!spots.every(Boolean)) return;

    this.shadow(sheet, at);

    const inks = faceInks(this.ink(at));

    FACES.forEach(({ shade, corners }) => {
      const outline = corners.map(corner => spots[corner]);

      if (!outward(outline)) return;

      sheet.trace(outline);
      pen.closePath();
      pen.fillStyle = inks[shade];
      pen.fill();

      if (this.count <= FINE_EDGES) this.edge(pen, 0.18);
    });
  }

  edge(pen, strength) {
    pen.strokeStyle = `rgba(0,0,0,${strength})`;
    pen.lineWidth = 0.5;
    pen.stroke();
  }

  shadow(sheet, at) {
    const { pen, camera } = sheet;
    const place = this.at;
    const floor = this.stage.room.walls[2][0];

    if (this.stage.staged || this.count > SOFT_SHADOWS || this.taper[at]) return;

    if (Math.min(place.low[at], place.endLow[at]) - floor >= 1e-6) return;

    const spot = sheet.place([place.x[at], place.y[at], floor]);

    if (!spot) return;

    const [wide, deep] = [place.halfX[at] * camera.scale * 1.25, place.halfY[at] * camera.scale * 0.55];

    pen.save();
    pen.globalAlpha = sheet.dark ? 0.28 : 0.16;
    pen.fillStyle = '#000';
    pen.beginPath();
    pen.ellipse(spot.x, spot.y + 2, wide, deep, 0, 0, TAU);
    pen.fill();
    pen.restore();
  }

  meet({ from, to }, at) {
    const place = this.at;
    const [x, y, halfX, halfY] = [place.x[at], place.y[at], place.halfX[at], place.halfY[at]];
    const slope = [place.endLow[at] - place.low[at], place.endHigh[at] - place.high[at]].map(rise => rise / (2 * halfX || 1));
    const upright = place.low[at] + place.endLow[at] <= place.high[at] + place.endHigh[at];
    const [floor, roof] = upright ? [place.low[at], place.high[at]] : [place.high[at], place.low[at]];
    const [floorSlope, roofSlope] = upright ? slope : [slope[1], slope[0]];

    const start = [from[0] - x + halfX, from[1] - y + halfY, from[2]];

    const limits = [
      [start[0], to[0]],
      [2 * halfX - start[0], -to[0]],
      [start[1], to[1]],
      [2 * halfY - start[1], -to[1]],
      [start[2] - floor - floorSlope * start[0], to[2] - floorSlope * to[0]],
      [roof + roofSlope * start[0] - start[2], roofSlope * to[0] - to[2]]
    ];

    let [enter, leave] = [0, Infinity];

    for (const [room, pace] of limits) {
      if (pace > 0) enter = Math.max(enter, -room / pace);
      else if (pace < 0) leave = Math.min(leave, -room / pace);
      else if (room < 0) return Infinity;
    }

    return enter <= leave ? enter : Infinity;
  }

  facts(at) {
    return [this.x[at], this.y[at], this.high[at]];
  }
}

Mark.register('solid', Solid);
