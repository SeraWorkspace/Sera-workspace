const FIELD = Math.tan(0.4);

const STEEPEST = 1.47;

class Camera {
  constructor(yaw, pitch) {
    this.home = { yaw, pitch, zoom: 1 };

    this.reset();
  }

  reset() {
    Object.assign(this, this.home, { panX: 0, panY: 0 });
  }

  turn(yaw, pitch) {
    this.yaw += yaw;
    this.pitch = clamp(this.pitch + pitch, -STEEPEST, STEEPEST);
  }

  scaled(factor) {
    this.zoom = clamp(this.zoom * factor, 0.3, 5);
  }

  aim(width, height) {
    const { yaw, pitch, zoom } = this;
    const level = Math.cos(pitch);
    const eye = [Math.cos(yaw) * level, Math.sin(yaw) * level, Math.sin(pitch)].map(
      part => zoom * part
    );
    const [fx, fy, fz] = eye.map(part => -part / Math.hypot(...eye));
    const side = Math.hypot(fx, fy) || 1e-6;
    const [rx, ry] = [-fy / side, fx / side];

    this.width = width;
    this.height = height;
    this.scale = Math.min(width, height) * 0.34;
    this.eye = eye;
    this.forward = [fx, fy, fz];
    this.right = [rx, ry, 0];
    this.up = [-fz * ry, fz * rx, fx * ry - fy * rx];
    this.spanX = this.scale * height / (FIELD * width);
    this.spanY = this.scale / FIELD;
    this.midX = width / 2 + this.panX;
    this.midY = height / 2 + this.panY;
  }

  project(x, y, z) {
    const { eye, forward, right, up } = this;
    const dx = x - eye[0];
    const dy = y - eye[1];
    const dz = z - eye[2];
    const depth = dx * forward[0] + dy * forward[1] + dz * forward[2];

    if (depth < 0.001) return null;

    return {
      x: this.midX + (dx * right[0] + dy * right[1]) * this.spanX / depth,
      y: this.midY - (dx * up[0] + dy * up[1] + dz * up[2]) * this.spanY / depth,
      depth
    };
  }

  ray(x, y) {
    const across = (x - this.midX) / this.spanX;
    const above = (this.midY - y) / this.spanY;
    const heading = axis => this.forward[axis] + this.right[axis] * across + this.up[axis] * above;

    return { from: this.eye, to: [heading(0), heading(1), heading(2)] };
  }

  frame(corners, width, height) {
    const [reachX, reachY] = [width * 0.44, height * 0.41];
    const { zoom, panX, panY } = this;
    let [low, high] = [0.4, 24];

    Object.assign(this, { panX: 0, panY: 0 });

    for (let step = 0; step < 30; step++) {
      this.zoom = (low + high) / 2;
      this.aim(width, height);

      const inside = corners.every(corner => {
        const spot = this.project(...corner);

        return spot
          && Math.abs(spot.x - width / 2) <= reachX
          && Math.abs(spot.y - height / 2) <= reachY;
      });

      if (inside) high = this.zoom;
      else low = this.zoom;
    }

    Object.assign(this, { zoom, panX, panY });

    return high;
  }
}
