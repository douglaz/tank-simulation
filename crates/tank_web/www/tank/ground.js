// What is solid in the tank and where things can stand: the bed, stones and wood as one field of distances, with
// the panes and the water's surface around it.
import { V3, bedOf, clamp } from './kit.js';
const { abs, min, max, floor, ceil, round, sqrt, cbrt } = Math;

const CELL = 0.04;
// What stone or a thick branch counts against single twigs.
export const SOLID = 100;
// What a shrimp can meet. It keeps its feet off pipes.
export const [BED, STONE, WOOD, PIPE, GLASS, FILM] = [0, 1, 2, 3, 4, 5];
// Most nodes of the field, and how many nodes from a surface it is exact.
const NODES = 1.2e6;
const BAND = 4;

export class Ground {
  constructor(box) {
    this.box = box;
    this.soil = bedOf(box);
    this.nx = ceil(box.w / CELL);
    this.nz = ceil(box.d / CELL);
    this.tops = new Float32Array(this.nx * this.nz).fill(-1);
    this.bark = [];
    this.fill();
  }

  // The field above the bed alone: how far each node is from it, below zero inside.
  fill() {
    const { w, d, fill } = this.box;
    const h = (this.h = max(0.04, cbrt((w * fill * d) / NODES)));
    [this.nodesX, this.nodesY, this.nodesZ] = [w, fill, d].map((x) => ceil(x / h) + 1);
    const { nodesX: X, nodesY: Y, nodesZ: Z } = this;
    this.away = new Float32Array(X * Y * Z);
    this.what = new Uint8Array(X * Y * Z).fill(BED);
    const soil = Float32Array.from({ length: X * Z }, (_, c) => this.soil((c % X) * h - w / 2, floor(c / X) * h - d / 2));
    for (let k = 0; k < Z; k++)
      for (let i = 0; i < X; i++) {
        const at = (a, b) => soil[clamp(i + a, 0, X - 1) + X * clamp(k + b, 0, Z - 1)];
        const steep = 1 / sqrt(1 + ((at(1, 0) - at(-1, 0)) / (2 * h)) ** 2 + ((at(0, 1) - at(0, -1)) / (2 * h)) ** 2);
        for (let j = 0; j < Y; j++) this.away[i + X * (j + Y * k)] = (j * h - at(0, 0)) * steep;
      }
  }

  // Add a closed shape to the field. Every node near it learns its nearest point, and whether it is inside.
  addSolid(geometry, what) {
    const { h, away, nodesX: X, nodesY: Y, nodesZ: Z } = this;
    const [left, back] = [-this.box.w / 2, -this.box.d / 2];
    const points = surfacePoints(geometry, h * 0.7);
    const span = (o, origin, most) => {
      let [low, high] = [Infinity, -Infinity];
      for (let i = o; i < points.length; i += 3) [low, high] = [min(low, points[i]), max(high, points[i])];
      return [clamp(floor((low - origin) / h) - BAND, 0, most), clamp(ceil((high - origin) / h) + BAND, -1, most - 1)];
    };
    const [[x0, x1], [y0, y1], [z0, z1]] = [span(0, left, X), span(1, 0, Y), span(2, back, Z)];
    const [nx, ny, nz] = [x1 - x0 + 1, y1 - y0 + 1, z1 - z0 + 1];
    if (min(nx, ny, nz) < 1) return;
    const nearest = new Int32Array(nx * ny * nz).fill(-1);
    const far = new Float32Array(nx * ny * nz).fill(Infinity);
    // Offer the node at (i, j, k) the point `o`.
    const offer = (i, j, k, o) => {
      const dx = left + (i + x0) * h - points[o];
      const dy = (j + y0) * h - points[o + 1];
      const dz = back + (k + z0) * h - points[o + 2];
      const q = dx * dx + dy * dy + dz * dz;
      const c = i + nx * (j + ny * k);
      if (q >= far[c]) return;
      far[c] = q;
      nearest[c] = o;
    };
    for (let o = 0; o < points.length; o += 3) {
      const a = round((points[o] - left) / h) - x0;
      const b = round(points[o + 1] / h) - y0;
      const c = round((points[o + 2] - back) / h) - z0;
      for (let k = max(0, c - 1); k <= min(nz - 1, c + 1); k++)
        for (let j = max(0, b - 1); j <= min(ny - 1, b + 1); j++)
          for (let i = max(0, a - 1); i <= min(nx - 1, a + 1); i++) offer(i, j, k, o);
    }
    // Once forwards and once back, each node asks its neighbours.
    const [down, behind] = [nx, nx * ny];
    for (const way of [1, -1])
      for (let q = 0; q < far.length; q++) {
        const c = way > 0 ? q : far.length - 1 - q;
        const i = c % nx;
        const j = floor(c / down) % ny;
        const k = floor(c / behind);
        if (way > 0 ? i > 0 : i < nx - 1) if (nearest[c - way] >= 0) offer(i, j, k, nearest[c - way]);
        if (way > 0 ? j > 0 : j < ny - 1) if (nearest[c - way * down] >= 0) offer(i, j, k, nearest[c - way * down]);
        if (way > 0 ? k > 0 : k < nz - 1) if (nearest[c - way * behind] >= 0) offer(i, j, k, nearest[c - way * behind]);
      }
    // A line along each row of nodes goes in and out of the shape: `turns` is how often it went in at a node.
    const turns = new Int8Array(nx * ny * nz);
    const nudge = 1e-3 * h;
    eachTriangle(geometry, (P, a, b, c) => {
      const [ay, by, cy] = [P[a + 1], P[b + 1], P[c + 1]];
      const [az, bz, cz] = [P[a + 2], P[b + 2], P[c + 2]];
      const area = (by - ay) * (cz - az) - (bz - az) * (cy - ay);
      const last = floor((max(az, bz, cz) - back - nudge) / h) - z0;
      const top = floor((max(ay, by, cy) - nudge) / h) - y0;
      for (let k = ceil((min(az, bz, cz) - back - nudge) / h) - z0; k <= last; k++)
        for (let j = ceil((min(ay, by, cy) - nudge) / h) - y0; j <= top; j++) {
          if (min(j, k) < 0 || j >= ny || k >= nz) continue;
          const [y, z] = [(j + y0) * h + nudge, back + (k + z0) * h + nudge];
          const u = ((by - y) * (cz - z) - (bz - z) * (cy - y)) / area;
          const v = ((cy - y) * (az - z) - (cz - z) * (ay - y)) / area;
          if (!(min(u, v, 1 - u - v) >= 0)) continue;
          const i = max(0, ceil((u * P[a] + v * P[b] + (1 - u - v) * P[c] - left) / h) - x0);
          if (i < nx) turns[i + nx * (j + ny * k)] -= area > 0 ? 1 : -1;
        }
    });
    let inside = 0;
    for (let c = 0; c < far.length; c++) {
      inside = (c % nx ? inside : 0) + turns[c];
      const node = (c % nx) + x0 + X * ((floor(c / down) % ny) + y0 + Y * (floor(c / behind) + z0));
      const value = (inside > 0 ? -1 : 1) * sqrt(far[c]);
      if (nearest[c] >= 0 && value < away[node]) [away[node], this.what[node]] = [value, what];
    }
  }

  // How far a point is from the bed, stone, wood or a pipe. Below zero inside.
  solid(x, y, z) {
    const { h, away, nodesX: X, nodesY: Y, nodesZ: Z } = this;
    const a = clamp((x + this.box.w / 2) / h, 0, X - 1.001);
    const b = clamp(y / h, 0, Y - 1.001);
    const c = clamp((z + this.box.d / 2) / h, 0, Z - 1.001);
    const [i, j, k] = [a | 0, b | 0, c | 0];
    const [u, v, t] = [a - i, b - j, c - k];
    const o = i + X * (j + Y * k);
    const line = (q) => away[q] + (away[q + 1] - away[q]) * u;
    const [p, r] = [line(o), line(o + X)];
    const [s, m] = [line(o + X * Y), line(o + X * Y + X)];
    const front = p + (r - p) * v;
    return front + (s + (m - s) * v - front) * t;
  }

  // The same, with the panes and the water's surface.
  near(x, y, z) {
    const { w, d, fill } = this.box;
    return min(this.solid(x, y, z), w / 2 - abs(x), d / 2 - abs(z), fill - y);
  }

  // What is nearest to a point.
  kind({ x, y, z }) {
    const { w, d, fill } = this.box;
    const solid = this.solid(x, y, z);
    const pane = min(w / 2 - abs(x), d / 2 - abs(z));
    if (min(pane, fill - y) < solid) return pane < fill - y ? GLASS : FILM;
    const { h, nodesX: X, nodesY: Y, nodesZ: Z } = this;
    const at = (q, most) => clamp(round(q / h), 0, most - 1);
    return this.what[at(x + w / 2, X) + X * (at(y, Y) + Y * at(z + d / 2, Z))];
  }

  // Bring `p` on to the nearest surface, as felt by feet that reach `e` around it, and return the way out of it.
  // Corners and edges come out rounded, so that whoever walks over them turns bit by bit.
  hold(p, e) {
    const n = new V3();
    for (let i = 0; i < 3; i++) {
      const { x, y, z } = p;
      const [a, b] = [this.near(x + e, y, z), this.near(x - e, y, z)];
      const [c, d] = [this.near(x, y + e, z), this.near(x, y - e, z)];
      const [f, g] = [this.near(x, y, z + e), this.near(x, y, z - e)];
      n.set(a - b, c - d, f - g).divideScalar(2 * e);
      const slope = n.length();
      if (slope < 0.25) return null;
      n.divideScalar(slope);
      const off = (a + b + c + d + f + g) / 6 / slope;
      p.addScaledVector(n, -clamp(off, -2 * e, 2 * e));
      if (abs(off) < 0.02 * e) break;
    }
    return n;
  }

  // Whether a body `wide` across gets from `a` to `b` through open water.
  clear(a, b, wide) {
    const steps = ceil(a.distanceTo(b) / max(0.03, wide * 0.8)) + 1;
    for (let i = 0; i <= steps; i++) {
      const t = i / steps;
      if (this.near(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t, a.z + (b.z - a.z) * t) < wide) return false;
    }
    return true;
  }

  cell(x, z) {
    const i = clamp(floor((x + this.box.w / 2) / CELL), 0, this.nx - 1);
    return i + this.nx * clamp(floor((z + this.box.d / 2) / CELL), 0, this.nz - 1);
  }

  addStone(geometry) {
    const P = geometry.attributes.position;
    const N = geometry.attributes.normal;
    for (let i = 0; i < P.count; i++) {
      if (N.getY(i) <= 0.1) continue;
      for (let a = -1; a <= 1; a++)
        for (let b = -1; b <= 1; b++) {
          const c = this.cell(P.getX(i) + a * CELL, P.getZ(i) + b * CELL);
          this.tops[c] = max(this.tops[c], P.getY(i));
        }
    }
    this.addSolid(geometry, STONE);
  }

  addWood(geometry) {
    const P = geometry.attributes.position;
    // Places to look for a hold.
    for (let i = 0; i < P.count; i += 5) this.bark.push(new V3().fromBufferAttribute(P, i));
    this.addSolid(geometry, WOOD);
  }

  floor(x, z) {
    return max(this.soil(x, z), this.tops[this.cell(x, z)]);
  }

  // Whether nothing solid stands between an animal at `p` and an eye at `eye`.
  // Single twigs do not count.
  sees(p, eye) {
    return this.crossed(p, eye) < SOLID;
  }

  // What crosses that view: 1 or 2 for a twig, `SOLID` for stone or a thick branch.
  crossed(p, eye) {
    const { w, d } = this.box;
    const way = eye.clone().sub(p);
    const length = way.length();
    let twigs = 0;
    for (let at = 0.05; at < length; at += 0.04) {
      const share = at / length;
      const [x, y, z] = [p.x + way.x * share, p.y + way.y * share, p.z + way.z * share];
      if (abs(x) > w / 2 || abs(z) > d / 2) break;
      if (this.solid(x, y, z) < 0 && ++twigs > 2) return SOLID;
    }
    return twigs;
  }

  onStone(x, z) {
    return this.tops[this.cell(x, z)] > this.soil(x, z) + 0.02;
  }
}

// Call `visit` with the positions of a shape and where in them the corners of each triangle start.
function eachTriangle({ index, attributes: { position } }, visit) {
  const count = index ? index.count : position.count;
  const corner = (i) => (index ? index.getX(i) : i) * 3;
  for (let i = 0; i < count; i += 3) visit(position.array, corner(i), corner(i + 1), corner(i + 2));
}

// Points of a shape, three numbers a point, no further than about `gap` apart.
function surfacePoints(geometry, gap) {
  const out = Array.from(geometry.attributes.position.array);
  eachTriangle(geometry, (P, a, b, c) => {
    const long = max(...[a, b].map((q) => (P[q] - P[c]) ** 2 + (P[q + 1] - P[c + 1]) ** 2 + (P[q + 2] - P[c + 2]) ** 2));
    if (long > gap * gap) for (const o of [0, 1, 2]) out.push((P[a + o] + P[b + o] + P[c + o]) / 3);
  });
  return out;
}
