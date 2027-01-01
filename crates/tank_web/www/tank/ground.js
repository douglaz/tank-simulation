// What is solid in the tank and where things can stand: the bed, stones and wood as one field of distances, with
// the panes and the water's surface around it.
import { V3, bedOf, clamp } from './kit.js';
const { abs, min, max, floor, ceil, round, sqrt, cbrt } = Math;

const CELL = 0.04;
// What stone or a thick branch counts against single twigs.
export const SOLID = 100;
// What a shrimp can meet. It keeps its feet off pipes.
export const [BED, STONE, WOOD, PIPE, GLASS, FILM, LEAF] = [0, 1, 2, 3, 4, 5, 6];
// Most nodes of the field, and how many nodes from a surface it is exact.
const NODES = 1.2e6;
const BAND = 4;
const BARK = 0.004;

export class Ground {
  constructor(box) {
    this.box = box;
    this.soil = bedOf(box);
    this.nx = ceil(box.w / CELL);
    this.nz = ceil(box.d / CELL);
    this.tops = new Float32Array(this.nx * this.nz).fill(-1);
    this.bark = [];
    this.hard = []; // the shapes of stones and wood
    this.barkArea = 0;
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
        const bed = at(0, 0);
        for (let j = 0; j < Y; j++) this.away[i + X * (j + Y * k)] = (j * h - bed) * steep;
      }
  }

  // Add a closed shape to the field. Every node near it learns its nearest point, and whether it is inside.
  // This runs before the first picture, so it goes through plain numbers without making any objects.
  addSolid(geometry, what) {
    const { h, away, nodesX: X, nodesY: Y, nodesZ: Z } = this;
    const [left, back] = [-this.box.w / 2, -this.box.d / 2];
    const P = geometry.attributes.position.array;
    const I = geometry.index.array;
    geometry.computeBoundingBox();
    const { min: low, max: high } = geometry.boundingBox;
    const span = (from, to, most) => [clamp(floor(from / h) - BAND, 0, most), clamp(ceil(to / h) + BAND, -1, most - 1)];
    const [x0, x1] = span(low.x - left, high.x - left, X);
    const [y0, y1] = span(low.y, high.y, Y);
    const [z0, z1] = span(low.z - back, high.z - back, Z);
    const [nx, ny, nz] = [x1 - x0 + 1, y1 - y0 + 1, z1 - z0 + 1];
    if (min(nx, ny, nz) < 1) return;
    // For each node within the band the square of its distance to the nearest point, and that point.
    const deep = BAND * h;
    const far = new Float64Array(nx * ny * nz).fill(Infinity); // rounded, news would go round for ever
    const near = new Float32Array(far.length * 3);
    const [ox, oy, oz] = [left + x0 * h, y0 * h, back + z0 * h];
    const [down, behind] = [nx, nx * ny];
    // Nodes that learned of a nearer point and have not told their neighbours yet.
    let news = [];
    const tell = (a, b, c, x, y, z) => {
      if (a < 0 || b < 0 || c < 0 || a >= nx || b >= ny || c >= nz) return;
      const q = (ox + a * h - x) ** 2 + (oy + b * h - y) ** 2 + (oz + c * h - z) ** 2;
      const node = a + down * b + behind * c;
      if (!(q < far[node] && q < deep * deep)) return;
      far[node] = q;
      near[node * 3] = x;
      near[node * 3 + 1] = y;
      near[node * 3 + 2] = z;
      news.push(node);
    };
    const offer = (x, y, z) => tell(round((x - ox) / h), round((y - oy) / h), round((z - oz) / h), x, y, z);
    for (let i = 0; i < P.length; i += 3) offer(P[i], P[i + 1], P[i + 2]);
    // A line along each row of nodes goes in and out of the shape: `turns` is how often it went in at a node.
    const turns = new Int8Array(far.length);
    const nudge = 1e-3 * h;
    const [ny0, nz0] = [oy + nudge, oz + nudge];
    for (let t = 0; t < I.length; t += 3) {
      const a = I[t] * 3;
      const b = I[t + 1] * 3;
      const c = I[t + 2] * 3;
      const ax = P[a], ay = P[a + 1], az = P[a + 2];
      const bx = P[b], by = P[b + 1], bz = P[b + 2];
      const cx = P[c], cy = P[c + 1], cz = P[c + 2];
      if (max(abs(ax - cx), abs(ay - cy), abs(az - cz), abs(bx - cx), abs(by - cy), abs(bz - cz)) > 0.6 * h)
        offer((ax + bx + cx) / 3, (ay + by + cy) / 3, (az + bz + cz) / 3);
      const top = min(floor((max(ay, by, cy) - ny0) / h), ny - 1);
      const first = max(ceil((min(ay, by, cy) - ny0) / h), 0);
      if (first > top) continue;
      const last = min(floor((max(az, bz, cz) - nz0) / h), nz - 1);
      const area = (by - ay) * (cz - az) - (bz - az) * (cy - ay);
      const start = max(ceil((min(az, bz, cz) - nz0) / h), 0);
      if (start > last) continue;
      for (let k = start; k <= last; k++)
        for (let j = first; j <= top; j++) {
          const y = ny0 + j * h;
          const z = nz0 + k * h;
          const u = ((by - y) * (cz - z) - (bz - z) * (cy - y)) / area;
          const v = ((cy - y) * (az - z) - (cz - z) * (ay - y)) / area;
          if (!(min(u, v, 1 - u - v) >= 0)) continue;
          const i = max(0, ceil((u * ax + v * bx + (1 - u - v) * cx - ox) / h));
          if (i < nx) turns[i + down * j + behind * k] -= area > 0 ? 1 : -1;
        }
    }
    while (news.length) {
      const last = news;
      news = [];
      for (const node of last) {
        const i = node % nx;
        const j = floor(node / down) % ny;
        const k = floor(node / behind);
        const x = near[node * 3];
        const y = near[node * 3 + 1];
        const z = near[node * 3 + 2];
        tell(i - 1, j, k, x, y, z);
        tell(i + 1, j, k, x, y, z);
        tell(i, j - 1, k, x, y, z);
        tell(i, j + 1, k, x, y, z);
        tell(i, j, k - 1, x, y, z);
        tell(i, j, k + 1, x, y, z);
      }
    }
    let inside = 0;
    for (let c = 0; c < far.length; c++) {
      const i = c % nx;
      inside = (i ? inside : 0) + turns[c];
      const node = i + x0 + X * ((floor(c / down) % ny) + y0 + Y * (floor(c / behind) + z0));
      // Beyond the band all that counts is on which side it is.
      const value = inside > 0 ? -min(sqrt(far[c]), deep) : sqrt(far[c]);
      if (value < away[node]) [away[node], this.what[node]] = [value, what];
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
    for (let i = 0; i < 8; i++) {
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
      if (abs(off) < 0.05 * e) return n;
    }
    return null; // too far from anything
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
    this.hard.push(geometry);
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
    this.hard.push(geometry);
    const P = geometry.attributes.position;
    const { array: I } = geometry.index;
    const [a, b, c] = [new V3(), new V3(), new V3()];
    // Places to look for a hold, one for each patch of bark of the same size.
    for (let t = 0; t < I.length; t += 3) {
      [a, b, c].forEach((v, k) => v.fromBufferAttribute(P, I[t + k]));
      const before = floor(this.barkArea / BARK);
      this.barkArea += b.sub(a).cross(c.sub(a)).length() / 2;
      if (floor(this.barkArea / BARK) > before) this.bark.push(a.clone());
    }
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
