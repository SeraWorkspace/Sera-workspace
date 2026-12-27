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

const TOWER_SIDES = 10;

const FINE_EDGES = 2500;

const SOFT_SHADOWS = 500;

const faceInks = cached(hex => {
  const rgb = rgbOf(hex);

  return Object.fromEntries(Object.entries(SHADES).map(([side, offset]) => [side, shaded(rgb, offset)]));
});

const towerInks = cached(hex => {
  const rgb = rgbOf(hex);

  return { side: shaded(rgb, -35), top: shaded(rgb, 55) };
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

  drawOne(sheet, { at }) {
    const { pen } = sheet;
    const { opacity, shape } = this.spec;

    if (opacity !== undefined) {
      pen.save();
      pen.globalAlpha = opacity;
    }

    if (shape === 'tower') this.drawTower(sheet, at);
    else this.drawBox(sheet, at);

    if (opacity !== undefined) pen.restore();
  }

  corners(at) {
    const place = this.at;
    const taper = this.taper[at];
    const [halfX, halfY] = [place.halfX, place.halfY].map(half => half[at] * this.growth(at));

    return [[place.low, place.endLow, taper < 0], [place.high, place.endHigh, taper > 0]].flatMap(
      ([start, end, pointed]) => SIGNS.map(([signX, signY]) => [
        place.x[at] + (pointed ? 0 : signX * halfX),
        place.y[at] + (pointed ? 0 : signY * halfY),
        signX < 0 ? start[at] : end[at]
      ])
    );
  }

  drawBox(sheet, at) {
    const { pen } = sheet;
    const spots = this.corners(at).map(corner => sheet.place(corner));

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

  drawTower(sheet, at) {
    const { pen } = sheet;
    const place = this.at;
    const radius = Math.max(place.halfX[at], place.halfY[at]);

    const ring = height => Array.from({ length: TOWER_SIDES }, (_, side) => {
      const turn = side / TOWER_SIDES * TAU;

      return sheet.place([place.x[at] + Math.cos(turn) * radius, place.y[at] + Math.sin(turn) * radius, height]);
    });

    const [foot, head] = [ring(place.low[at]), ring(place.high[at])];

    if (!foot.concat(head).every(Boolean)) return;

    const inks = towerInks(this.ink(at));

    [[foot.concat([...head].reverse()), inks.side], [head, inks.top]].forEach(([outline, ink]) => {
      sheet.trace(outline);
      pen.closePath();
      pen.fillStyle = ink;
      pen.fill();
      this.edge(pen, 0.15);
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

    if (this.stage.staged || this.count > SOFT_SHADOWS) return;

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
