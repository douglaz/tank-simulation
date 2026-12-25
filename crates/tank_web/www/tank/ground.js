// Where things can stand: the bed, the tops of stones, and the space that wood fills.
import { V3, bedOf, clamp } from './kit.js';
const { abs, max, floor, ceil } = Math;

const CELL = 0.04;
const VOXEL = 0.06;
// What stone or a thick branch counts against single twigs.
export const SOLID = 100;

export class Ground {
  constructor(box) {
    this.box = box;
    this.soil = bedOf(box);
    this.nx = ceil(box.w / CELL);
    this.nz = ceil(box.d / CELL);
    this.tops = new Float32Array(this.nx * this.nz).fill(-1);
    this.vx = ceil(box.w / VOXEL);
    this.vy = ceil(box.h / VOXEL);
    this.vz = ceil(box.d / VOXEL);
    this.wood = new Uint8Array(this.vx * this.vy * this.vz);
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
  }

  voxel(x, y, z) {
    const i = floor((x + this.box.w / 2) / VOXEL);
    const j = floor(y / VOXEL);
    const k = floor((z + this.box.d / 2) / VOXEL);
    const inside = i >= 0 && j >= 0 && k >= 0 && i < this.vx && j < this.vy && k < this.vz;
    return inside ? i + this.vx * (j + this.vy * k) : -1;
  }

  addWood(geometry) {
    const P = geometry.attributes.position;
    for (let i = 0; i < P.count; i++) {
      const v = this.voxel(P.getX(i), P.getY(i), P.getZ(i));
      if (v >= 0) this.wood[v] = 1;
    }
  }

  inWood(x, y, z) {
    const v = this.voxel(x, y, z);
    return v >= 0 && this.wood[v] === 1;
  }

  floor(x, z) {
    return max(this.soil(x, z), this.tops[this.cell(x, z)]);
  }

  // Whether nothing solid stands between an animal at `p` and an eye at `eye`.
  // The branch it stands on and single twigs do not count.
  sees(p, eye) {
    return this.crossed(p, eye) < 2;
  }

  // What crosses that view: 1 for a twig, `SOLID` for stone or a thick branch.
  crossed(p, eye) {
    const { w, d } = this.box;
    const way = eye.clone().sub(p);
    const length = way.length();
    let twigs = 0;
    for (let at = 0.15; at < length; at += 0.04) {
      const share = at / length;
      const [x, y, z] = [p.x + way.x * share, p.y + way.y * share, p.z + way.z * share];
      if (abs(x) > w / 2 || abs(z) > d / 2) break;
      if (this.floor(x, z) > y - 0.03) return SOLID;
      if (at > 0.3 && this.inWood(x, y, z) && ++twigs > 1) return SOLID;
    }
    return twigs;
  }

  onStone(x, z) {
    return this.tops[this.cell(x, z)] > this.soil(x, z) + 0.02;
  }

  // Whether an animal of length `size` heading along `dir` fits here: inside the
  // glass, on ground no steeper or rougher than its legs can take, clear of wood.
  // Returns its place and the direction of its back, or null.
  footing(x, z, dir, size) {
    const { w, d } = this.box;
    const half = size * 0.46;
    const wide = size * 0.13;
    const reach = [abs(dir.x) * half + abs(dir.z) * wide, abs(dir.z) * half + abs(dir.x) * wide];
    if (abs(x) + reach[0] > w / 2 - 0.02 || abs(z) + reach[1] > d / 2 - 0.02) return null;
    const at = (along, side) =>
      this.floor(x + dir.x * along - dir.z * side, z + dir.z * along + dir.x * side);
    const [front, mid, back] = [at(half, 0), at(0, 0), at(-half, 0)];
    const [left, right] = [at(0, wide), at(0, -wide)];
    const slope = (front - back) / (2 * half);
    const rough = size * 0.07 + 0.008;
    if (abs(slope) > 0.75 || abs(mid - (front + back) / 2) > rough) return null;
    if (abs(at(half / 2, 0) - (front * 3 + back) / 4) > rough) return null;
    if (abs(at(-half / 2, 0) - (front + back * 3) / 4) > rough) return null;
    if (abs(left - right) > 1.6 * wide || abs(mid - (left + right) / 2) > rough) return null;
    const y = max(mid, (front + back) / 2);
    if (y + size * 0.45 > this.box.fill) return null;
    for (const along of [-0.9, -0.45, 0, 0.45, 0.9])
      for (const up of [0.08, 0.2, 0.32])
        if (
          this.inWood(
            x + dir.x * along * half,
            y + slope * along * half + up * size,
            z + dir.z * along * half,
          )
        )
          return null;
    const forward = new V3(dir.x, slope, dir.z);
    const aside = new V3(-dir.z, (left - right) / (2 * wide), dir.x);
    return { p: new V3(x, y, z), n: aside.cross(forward).normalize() };
  }
}
