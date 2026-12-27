const TOWER_SIDES = 10;

const towerInks = cached(hex => {
  const rgb = rgbOf(hex);

  return { side: shaded(rgb, -35), top: shaded(rgb, 55) };
});

class Tower extends Solid {
  ring(sheet, at, height) {
    const { x, y, halfX, halfY } = this.at;
    const radius = Math.max(halfX[at], halfY[at]);

    return Array.from({ length: TOWER_SIDES }, (_, side) => {
      const turn = side / TOWER_SIDES * TAU;

      return sheet.place([
        x[at] + Math.cos(turn) * radius,
        y[at] + Math.sin(turn) * radius,
        height
      ]);
    });
  }

  drawOne(sheet, { at }) {
    const { pen } = sheet;
    const { low, high } = this.at;
    const [foot, head] = [low, high].map(height => this.ring(sheet, at, height[at]));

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
}

Mark.register('tower', Tower);
