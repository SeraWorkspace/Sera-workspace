const GLIDE = 0.95;

const PACE = 0.03;

const SETTLED = 160;

const KEY_MOVES = {
  arrowleft: camera => { camera.yaw -= PACE; },
  arrowright: camera => { camera.yaw += PACE; },
  arrowup: camera => camera.turn(0, PACE),
  arrowdown: camera => camera.turn(0, -PACE),
  q: camera => camera.scaled(1.015),
  e: camera => camera.scaled(0.985)
};

const KEY_TWINS = { a: 'arrowleft', d: 'arrowright', w: 'arrowup', s: 'arrowdown' };

Object.entries(KEY_TWINS).forEach(([key, twin]) => {
  KEY_MOVES[key] = KEY_MOVES[twin];
});

const KEY_PRESSES = {
  escape: controls => controls.stage.pin(null),
  ' ': (controls, event) => { controls.spinning = !controls.spinning; event.preventDefault(); },
  '=': controls => controls.camera.scaled(1.1),
  '+': controls => controls.camera.scaled(1.1),
  '-': controls => controls.camera.scaled(0.9),
  r: controls => controls.home()
};

const apart = ([first, second]) => Math.hypot(
  second.clientX - first.clientX,
  second.clientY - first.clientY
);

class Controls {
  constructor(stage) {
    this.stage = stage;
    this.camera = stage.camera;
    this.keys = new Set();
    this.glide = [0, 0];
    this.drag = null;
    this.pinch = 0;
    this.spinning = false;
    this.seen = true;
    this.due = false;
    this.frame = 0;

    this.listenPointer(stage.wrap);
    this.listenTouch(stage.wrap);
    this.listenKeys();
    this.listenButtons();
    this.watch();
  }

  wake() {
    this.due = true;

    if (!this.frame && this.seen) this.frame = requestAnimationFrame(now => this.tick(now));
  }

  tick(now) {
    const moves = [...this.keys].filter(key => KEY_MOVES[key]);
    const gliding = this.glide.some(speed => Math.abs(speed) > 0.0003);
    const moving = moves.length > 0 || gliding || this.spinning;

    this.frame = 0;

    if (this.stage.moving && this.beat) {
      this.stage.marks.forEach(mark => mark.pace(now - this.beat));
    }

    this.beat = now;

    if (this.spinning && !this.drag) this.camera.yaw += 0.004;

    if (gliding) {
      this.camera.turn(...this.glide);
      this.glide = this.glide.map(speed => speed * GLIDE);
    }

    moves.forEach(key => KEY_MOVES[key](this.camera));

    if (this.due || moving) this.stage.draw();

    this.due = false;

    if (moving) this.move();
  }

  move() {
    this.stage.moving = true;
    clearTimeout(this.settling);
    this.settling = setTimeout(() => this.settle(), SETTLED);
    this.wake();
  }

  settle() {
    this.stage.moving = false;
    this.beat = 0;
    this.stage.marks.forEach(mark => mark.settle());
    this.wake();
  }

  home() {
    this.camera.reset();
    this.glide = [0, 0];
  }

  locate(clientX, clientY) {
    const { wrap, width } = this.stage;
    const box = wrap.getBoundingClientRect();
    const share = width / box.width;

    return [(clientX - box.left) * share, (clientY - box.top) * share];
  }

  grab({ clientX, clientY }, panning) {
    this.drag = { x: clientX, y: clientY, from: [clientX, clientY], panning, moved: false };

    if (!panning) this.glide = [0, 0];
  }

  pull({ clientX, clientY }) {
    const { drag, camera } = this;
    const [dx, dy] = [clientX - drag.x, clientY - drag.y];

    Object.assign(drag, { x: clientX, y: clientY });

    if (drag.panning) {
      camera.panX += dx;
      camera.panY += dy;
    } else {
      const [farX, farY] = [clientX - drag.from[0], clientY - drag.from[1]].map(Math.abs);

      drag.moved = drag.moved || Math.max(farX, farY) > 3;
      this.glide = [dx * 0.008, dy * 0.008];
      camera.turn(...this.glide);
    }

    this.move();
  }

  release() {
    const { drag, stage } = this;

    this.drag = null;
    this.wake();

    if (drag.panning || drag.moved) return;

    const spot = this.locate(...drag.from);
    const row = stage.legendRow(...spot);

    if (row) stage.toggle(row.at);
    else stage.pin(stage.hit(...spot), ...drag.from);
  }

  point({ clientX, clientY }) {
    const { stage } = this;

    if (stage.pinned) return;

    const [x, y] = this.locate(clientX, clientY);
    const inside = x >= 0 && y >= 0 && x <= stage.width && y <= stage.height;
    const row = inside && stage.legendRow(x, y);
    const found = inside && !row && stage.hit(x, y);

    if (inside) stage.wrap.style.cursor = row ? 'pointer' : 'grab';

    if (found) stage.tell(found, clientX, clientY);
    else stage.hush();
  }

  listenPointer(wrap) {
    wrap.addEventListener('mousedown', event => {
      this.grab(event, event.shiftKey || event.button > 0);
      event.preventDefault();
    });

    window.addEventListener('mousemove', event => this.drag ? this.pull(event) : this.point(event));

    window.addEventListener('mouseup', () => {
      if (this.drag) this.release();
    });

    wrap.addEventListener('wheel', event => {
      this.camera.scaled(event.deltaY > 0 ? 1.08 : 0.93);
      this.move();
      event.preventDefault();
    }, { passive: false });

    wrap.addEventListener('dblclick', () => {
      this.home();
      this.stage.pin(null);
      this.wake();
    });

    wrap.addEventListener('mouseleave', () => this.stage.hush());
    wrap.addEventListener('contextmenu', event => event.preventDefault());
  }

  listenTouch(wrap) {
    const active = { passive: false };

    wrap.addEventListener('touchstart', event => {
      if (event.touches.length === 2) this.pinch = apart(event.touches);
      else if (event.touches.length === 1) this.grab(event.touches[0], false);

      event.preventDefault();
    }, active);

    wrap.addEventListener('touchmove', event => {
      if (event.touches.length === 2 && this.pinch > 0) {
        const wide = apart(event.touches);

        this.camera.scaled(wide / this.pinch);
        this.pinch = wide;
        this.move();
      } else if (this.drag && event.touches.length === 1) {
        this.pull(event.touches[0]);
      }

      event.preventDefault();
    }, active);

    wrap.addEventListener('touchend', event => {
      if (event.touches.length) return;

      this.pinch = 0;

      if (this.drag) this.release();
    });
  }

  listenKeys() {
    document.addEventListener('keydown', event => {
      const key = event.key.toLowerCase();

      this.keys.add(key);

      if (KEY_PRESSES[key]) KEY_PRESSES[key](this, event);

      this.wake();
    });

    document.addEventListener('keyup', event => this.keys.delete(event.key.toLowerCase()));
  }

  listenButtons() {
    const { stage } = this;
    const button = stage.part('x');

    button.addEventListener('mousedown', event => event.stopPropagation());

    button.addEventListener('click', event => {
      const link = document.createElement('a');

      event.stopPropagation();
      link.download = (stage.title || 'sera-chart-3d') + '.png';
      link.href = stage.canvas.toDataURL('image/png');
      link.click();
    });
  }

  watch() {
    const show = seen => {
      this.seen = seen;

      if (!seen) this.stage.marks.forEach(mark => mark.rest());
      else if (this.due) this.wake();
    };

    if (typeof IntersectionObserver !== 'undefined') {
      const observer = new IntersectionObserver(entries => {
        show(entries[entries.length - 1].isIntersecting);
      });

      observer.observe(this.stage.wrap);
    }

    document.addEventListener('visibilitychange', () => show(!document.hidden));
  }
}
