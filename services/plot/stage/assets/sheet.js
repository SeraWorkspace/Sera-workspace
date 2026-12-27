const isDark = frame => {
  if (frame === 'transparent' || frame === '#0e1117') return true;

  return frame.charAt(0) === '#' && parseInt(frame.slice(1, 3), 16) < 60;
};

const BACKDROP = [
  {
    at: [0.5, 0.42],
    to: [0.5, 0.5],
    reach: (width, height) => Math.max(width, height) * 0.75,
    stops: [[0, '#131c2e'], [0.55, '#0d1117'], [1, '#060810']]
  },
  {
    at: [0.1, 0.88],
    to: [0.1, 0.88],
    reach: width => width * 0.48,
    stops: [[0, 'rgba(99,102,241,0.04)'], [1, 'rgba(0,0,0,0)']]
  },
  {
    at: [0.9, 0.1],
    to: [0.9, 0.1],
    reach: width => width * 0.4,
    stops: [[0, 'rgba(20,184,166,0.03)'], [1, 'rgba(0,0,0,0)']]
  }
];

class Sheet {
  constructor(canvas, camera) {
    this.canvas = canvas;
    this.camera = camera;
    this.pen = canvas.getContext('2d');
    this.ratio = window.devicePixelRatio || 1;
  }

  resize(width, height) {
    this.width = width;
    this.height = height;
    this.canvas.width = width * this.ratio;
    this.canvas.height = height * this.ratio;
    this.pen.scale(this.ratio, this.ratio);
  }

  dress(frame) {
    this.frame = frame;
    this.dark = isDark(frame);
  }

  clear() {
    const { pen, width, height } = this;

    pen.clearRect(0, 0, width, height);

    if (this.frame === 'transparent') return;

    if (!this.dark) return this.flood(this.frame);

    BACKDROP.forEach(({ at, to, reach, stops }) => {
      const light = pen.createRadialGradient(
        width * at[0],
        height * at[1],
        0,
        width * to[0],
        height * to[1],
        reach(width, height)
      );

      stops.forEach(stop => light.addColorStop(...stop));

      this.flood(light);
    });
  }

  flood(ink) {
    this.pen.fillStyle = ink;
    this.pen.fillRect(0, 0, this.width, this.height);
  }

  wireInk(strong) {
    return this.dark
      ? `rgba(148,163,184,${strong ? 0.26 : 0.1})`
      : `rgba(0,0,0,${strong ? 0.13 : 0.05})`;
  }

  place(spot) {
    return this.camera.project(spot[0], spot[1], spot[2]);
  }

  trace(spots) {
    const { pen } = this;

    pen.beginPath();
    spots.forEach((spot, at) => at ? pen.lineTo(spot.x, spot.y) : pen.moveTo(spot.x, spot.y));
  }

  wire(from, to, strong) {
    const ends = [this.place(from), this.place(to)];

    if (!ends.every(Boolean)) return;

    this.pen.strokeStyle = this.wireInk(strong);
    this.pen.lineWidth = strong ? 0.85 : 0.55;
    this.trace(ends);
    this.pen.stroke();
  }

  polygon(corners, ink) {
    const spots = corners.map(corner => this.place(corner));

    if (!spots.every(Boolean)) return;

    this.trace(spots);
    this.pen.closePath();
    this.pen.fillStyle = ink;
    this.pen.fill();
  }

  arrow(from, to, ink) {
    const { pen } = this;
    const [start, end] = [this.place(from), this.place(to)];

    if (!start || !end) return;

    pen.strokeStyle = ink;
    pen.lineWidth = 1.1;
    pen.globalAlpha = 0.55;
    this.trace([start, end]);
    pen.stroke();

    const heading = Math.atan2(end.y - start.y, end.x - start.x);
    const wing = turn => ({
      x: end.x - 7 * Math.cos(heading + turn),
      y: end.y - 7 * Math.sin(heading + turn)
    });

    pen.fillStyle = ink;
    pen.globalAlpha = 0.7;
    this.trace([end, wing(-0.42), wing(0.42)]);
    pen.closePath();
    pen.fill();
    pen.globalAlpha = 1;
  }

  card(left, top, wide, tall, round) {
    const { pen } = this;
    const [right, bottom] = [left + wide, top + tall];

    pen.beginPath();
    pen.moveTo(left + round, top);
    pen.arcTo(right, top, right, bottom, round);
    pen.arcTo(right, bottom, left, bottom, round);
    pen.arcTo(left, bottom, left, top, round);
    pen.arcTo(left, top, right, top, round);
    pen.closePath();
  }

  text(words, spot, style) {
    const at = this.place(spot);

    if (at) this.write(words, at.x + style.shift[0], at.y + style.shift[1], style);
  }

  write(words, x, y, { font, ink, align, base }) {
    const { pen } = this;

    pen.font = font;
    pen.textAlign = align;
    pen.textBaseline = base;
    pen.fillStyle = ink;
    pen.fillText(words, x, y);
  }

  badge(words, x, y) {
    const { pen } = this;

    pen.save();
    pen.font = '600 9px ' + SMALL_TEXT;
    pen.textAlign = 'center';
    pen.textBaseline = 'bottom';
    pen.strokeStyle = 'rgba(15,23,42,0.9)';
    pen.lineWidth = 3;
    pen.strokeText(words, x, y);
    pen.fillStyle = '#e2e8f0';
    pen.fillText(words, x, y);
    pen.restore();
  }
}
