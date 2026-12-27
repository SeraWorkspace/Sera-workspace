class Trend extends Mark {
  static columns = ['x', 'y', 'z', 'series'];

  spots(sheet) {
    const { fit } = this.stage;
    const [sizeX, sizeY, sizeZ] = fit.scale;

    return Array.from(this.z, (value, at) => sheet.place([
      (this.x[at] - fit.centre[0]) / sizeX,
      (this.y[at] - fit.centre[1]) / sizeY,
      (value - fit.extents[2][0]) / sizeZ - fit.dims[2] / 2
    ])).filter(Boolean);
  }

  draw(sheet) {
    const { pen } = sheet;
    const spots = this.spots(sheet);

    if (spots.length < 2) return;

    [[0.3, 7, '#ffffff'], [1, 2.4, '#f59e0b']].forEach(([opacity, width, ink]) => {
      pen.save();
      pen.globalAlpha = opacity;
      pen.lineJoin = 'round';
      pen.lineCap = 'round';
      pen.lineWidth = width;
      pen.strokeStyle = ink;
      sheet.trace(spots);
      pen.stroke();
      pen.restore();
    });

    spots.forEach(({ x, y }) => {
      pen.beginPath();
      pen.arc(x, y, 4, 0, TAU);
      pen.fillStyle = '#f59e0b';
      pen.fill();
      pen.strokeStyle = '#fff';
      pen.lineWidth = 1.2;
      pen.stroke();
    });
  }

  hit() {
    return -1;
  }
}

Mark.register('trend', Trend);
