const HINT = [
  'drag',
  'scroll',
  'dblclick reset',
  'WASD/arrows',
  'Q/E zoom',
  'Space=auto',
  'shift+drag=pan'
].join(' \xb7 ');

const LEGEND = { width: 140, row: 22, margin: 16, top: 36 };

const LEGEND_LEFT = {
  left: () => LEGEND.margin,
  top: width => width / 2 - LEGEND.width / 2,
  bottom: width => width / 2 - LEGEND.width / 2,
  right: width => width - 150
};

const escaped = text => String(text).replace(/&/g, '&amp;').replace(/</g, '&lt;');

const MEDIA_STYLE = 'max-width:100%;border-radius:6px;margin-top:4px';

const fact = (name, value) => [
  '<span>' + escaped(name) + ':</span>',
  '<span class="tv">' + escaped(value) + '</span>'
].join(' ');

const clip = source => [
  '<video src="' + escaped(source) + '"',
  'controls muted playsinline',
  'style="' + MEDIA_STYLE + '"></video>'
].join(' ');

const SLOT_PARTS = {
  title: text => '<b>' + escaped(text) + '</b>',
  kv: pairs => pairs.map(pair => fact(...pair) + '<br>').join(''),
  image: source => '<img src="' + escaped(source) + '" alt="" style="' + MEDIA_STYLE + '">',
  video: clip,
  html: markup => '<div>' + markup + '</div>'
};

const NO_EMPHASIS = { tone: ink => ink, growth: () => 1 };

const SETTINGS = {
  exportBtn: stage => stage.part('x').classList.add('v'),
  titleColor: (stage, ink) => { stage.titleInk = ink; },
  frame: (stage, ink) => stage.sheet.dress(ink || 'transparent'),
  legend: stage => { stage.legend.shown = true; },
  legendPos: (stage, side) => { if (stage.legend.shown) stage.legend.side = side; },
  noLegend: stage => { stage.legend.shown = false; },
  noTitle: stage => { stage.titled = false; },
  noAxes: stage => { stage.measured = false; },
  title: (stage, text) => { stage.title = text; stage.canvas.setAttribute('aria-label', text); },
  xLabel: (stage, text) => { stage.axes[0] = text; },
  yLabel: (stage, text) => { stage.axes[1] = text; },
  zLabel: (stage, text) => { stage.axes[2] = text; },
  a11yLabel: (stage, text) => stage.canvas.setAttribute('aria-label', text),
  a11yDesc: (stage, text) => { stage.canvas.title = text; },
  hoverSlots: (stage, slots) => { window['_hs3d_' + stage.id] = slots; },
  palette: (stage, inks) => { if (inks.length) stage.repaint(inks.slice()); },
  colorHex: (stage, ink) => stage.repaint([ink]),
  width: (stage, width) => stage.resize(width, stage.height),
  height: (stage, height) => stage.resize(stage.width, height)
};

const SWITCHES = new Set([
  'exportBtn',
  'titleColor',
  'legend',
  'legendPos',
  'noLegend',
  'noTitle',
  'noAxes',
  'width',
  'height'
]);

class Stage {
  constructor(spec) {
    const { id, width, height, frame, view, fit, scene, marks } = spec;
    const { title, axes, series, palette, ramp } = spec;

    Object.assign(this, { id, title, axes, series, palette, fit, ramp, width, height });

    this.wrap = this.part('');
    this.canvas = this.part('c');
    this.tip = this.part('t');

    this.staged = scene !== 'default';
    this.room = new Room(fit);
    this.camera = new Camera(...view);
    this.sheet = new Sheet(this.canvas, this.camera);
    this.sheet.resize(width, height);
    this.sheet.dress(frame);

    if (fit) {
      const whole = this.camera.frame(this.room.corners, width, height);

      this.camera.home.zoom = Math.max(fit.zoom, whole);
    }

    this.camera.reset();

    this.hidden = new Set();
    this.legend = { shown: false, side: 'right', rows: [] };
    this.titled = true;
    this.measured = true;
    this.titleInk = null;
    this.hovered = -1;
    this.pinned = false;
    this.moving = false;
    this.serial = 0;

    this.marks = marks.map(mark => Mark.of(this, mark));

    this.draw();
    this.controls = new Controls(this);

    window['__sp3dCfg_' + id] = settings => this.configure(settings || {});
  }

  part(suffix) {
    return document.getElementById(this.id + suffix);
  }

  get emphasis() {
    return window.__spEmphasis || NO_EMPHASIS;
  }

  lit(at) {
    return at === this.hovered;
  }

  configure(settings) {
    Object.entries(SETTINGS).forEach(([name, apply]) => {
      const value = settings[name];

      if (SWITCHES.has(name) ? value : value !== undefined) apply(this, value);
    });

    this.controls.wake();
  }

  repaint(palette) {
    this.palette = palette;
    this.marks.forEach(mark => mark.paint());
  }

  resize(width, height) {
    Object.assign(this, { width, height });

    this.wrap.style.width = width + 'px';
    this.wrap.style.aspectRatio = width + '/' + height;
    this.sheet.resize(width, height);
  }

  draw() {
    const { sheet, width, height } = this;

    this.serial++;
    this.camera.aim(width, height);
    sheet.clear();

    if (this.title && this.titled) {
      const ink = this.titleInk || (sheet.dark ? '#ffffff' : '#1f2937');

      sheet.write(this.title, width / 2, 10, {
        font: TITLE_FONT,
        ink,
        align: 'center',
        base: 'top'
      });
    }

    this.room.draw(sheet);

    if (this.measured) this.room.drawAxes(sheet, this.axes);

    this.marks.forEach(mark => mark.draw(sheet));

    this.drawLegend();
    this.drawHint();
  }

  drawHint() {
    const { sheet, width, height } = this;
    const style = { font: '9.5px ' + SMALL_TEXT, align: 'center', base: 'bottom' };

    sheet.write(HINT, width / 2, height - 5, {
      ...style,
      ink: sheet.dark ? 'rgba(100,116,139,0.4)' : 'rgba(0,0,0,0.18)'
    });

    if (!this.controls || !this.controls.spinning) return;

    sheet.pen.globalAlpha = 0.55;
    sheet.write('\u27f3 auto', width - 45, height - 5, { ...style, ink: '#6366F1' });
    sheet.pen.globalAlpha = 1;
  }

  drawLegend() {
    const { legend, series, sheet, width, height } = this;
    const { pen } = sheet;

    legend.rows = [];

    if (!series.length || !legend.shown) return;

    const tall = series.length * LEGEND.row + 16;
    const left = (LEGEND_LEFT[legend.side] || LEGEND_LEFT.right)(width) - 6;
    const top = (legend.side === 'bottom' ? height - tall - LEGEND.margin : LEGEND.top) - 6;

    sheet.card(left, top, LEGEND.width, tall, 8);
    pen.fillStyle = sheet.dark ? 'rgba(14,18,30,0.88)' : 'rgba(249,250,251,0.94)';
    pen.fill();
    pen.strokeStyle = sheet.dark ? 'rgba(255,255,255,0.07)' : 'rgba(0,0,0,0.06)';
    pen.lineWidth = 1;
    pen.stroke();

    series.forEach((name, at) => {
      const row = top + at * LEGEND.row;

      pen.globalAlpha = this.hidden.has(at) ? 0.35 : 1;
      this.dot(left + 15, row + 13, 5, this.palette[at % this.palette.length]);
      this.dot(left + 13.5, row + 11.5, 1.8, 'rgba(255,255,255,0.5)');

      sheet.write(name, left + 26, row + 13, {
        font: '11px ' + SMALL_TEXT,
        ink: sheet.dark ? '#e2e8f0' : '#374151',
        align: 'left',
        base: 'middle'
      });

      pen.globalAlpha = 1;
      legend.rows.push({
        at,
        left,
        top: row,
        right: left + LEGEND.width,
        bottom: row + LEGEND.row
      });
    });
  }

  dot(x, y, radius, ink) {
    const { pen } = this.sheet;

    pen.fillStyle = ink;
    pen.beginPath();
    pen.arc(x, y, radius, 0, TAU);
    pen.fill();
  }

  legendRow(x, y) {
    return this.legend.rows.find(({ left, right, top, bottom }) => {
      return x >= left && x <= right && y >= top && y <= bottom;
    });
  }

  toggle(series) {
    if (!this.hidden.delete(series)) this.hidden.add(series);
  }

  hit(x, y) {
    for (const mark of this.marks) {
      const at = mark.hit(x, y);

      if (at >= 0) return { mark, at };
    }

    return null;
  }

  light(at) {
    if (this.hovered === at) return;

    this.hovered = at;

    if (window.__spEmphasis) this.controls.wake();
  }

  card({ mark, at }) {
    const slot = (window['_hs3d_' + this.id] || {})[at];

    if (slot) {
      const parts = Object.keys(SLOT_PARTS).filter(part => slot[part]);

      return parts.map(part => SLOT_PARTS[part](slot[part])).join('');
    }

    const { series } = this;
    const name = series.length ? series[mark.series[at] % series.length] : 'Block ' + (at + 1);
    const facts = mark.facts(at).map((value, axis) => {
      return fact(this.axes[axis] || 'XYZ'[axis], value.toFixed(3));
    });

    return `<b>${escaped(name)}</b>` + facts.join('<br>');
  }

  tell(found, clientX, clientY) {
    const { tip, wrap } = this;
    const box = wrap.getBoundingClientRect();
    const [x, y] = [clientX - box.left, clientY - box.top];

    this.light(found.at);

    tip.innerHTML = this.card(found);
    tip.className = 'c3t v' + (this.pinned ? ' p' : '');
    tip.style.left = (x + 191 > this.width ? x - 182 : x + 16) + 'px';
    tip.style.top = (y < 14 ? y + 22 : y - 14) + 'px';
  }

  hush() {
    if (this.pinned) return;

    this.tip.className = 'c3t';
    this.light(-1);
  }

  pin(found, clientX, clientY) {
    this.pinned = Boolean(found);

    if (found) this.tell(found, clientX, clientY);
    else this.hush();
  }
}
