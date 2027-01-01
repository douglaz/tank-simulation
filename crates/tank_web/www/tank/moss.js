// Moss on stones and wood: Java moss, and Christmas moss with the shrimp of soft water. 1 unit = 10 cm.
// docs/SPECIES.md names the sources of the sizes.
import * as THREE from 'three';
import { V3, TAU, clamp, mix, rng, smooth } from './kit.js';
const { sin, cos, PI, abs, min, max, pow, sqrt, floor, round } = Math;

// A frond: its length, how far it bends down, and its side shoots as place along it, side, angle, length and how far out
// of its plane. Its leaves: length, breadth, angle to the shoot and the gap between two pairs.
const loose = rng(7);
const FORMS = {
  java: {
    len: 0.19,
    bow: 0.35,
    leaf: [0.017, 0.0054, 0.6, 0.0062],
    twigs: [0.1, 0.2, 0.28, 0.42, 0.5, 0.63, 0.78].map((at, i) => [
      at, i % 2 ? 1 : -1, loose.r(0.45, 1.2), loose.r(0.03, 0.1) * (1.15 - at * 0.6), loose.r(-0.7, 0.7),
    ]),
  },
  christmas: {
    len: 0.165,
    bow: 1,
    leaf: [0.0135, 0.0076, 0.85, 0.0062],
    twigs: Array.from({ length: 22 }, (_, i) => {
      const at = 0.1 + 0.84 * (floor(i / 2) / 11) + 0.012 * (i % 2);
      return [at, i % 2 ? 1 : -1, 1.2, 0.062 * pow(1 - at, 0.8), 0];
    }),
  },
};

// The frond lies along +y with its upper side towards -z. uv.y is 0 in its old part and 1 at each tip. Far off one leaf
// stands for `merge` of them, and where that is 0 for the whole shoot.
function frond({ len, bow, leaf: [long, wide, lean, gap], twigs }, merge, fine) {
  const [p, uv, idx] = [[], [], []];
  const leaf = (at, dir, face, l, w, t) => {
    const side = new V3().crossVectors(dir, face).multiplyScalar(w / 2);
    const first = p.length / 3;
    const put = (along, aside, lift, s) => {
      p.push(...at.clone().addScaledVector(dir, along * l).addScaledVector(side, aside).addScaledVector(face, lift * w).toArray());
      uv.push(s, t);
    };
    put(0, 0, 0, 0.5);
    if (fine) for (const [along, aside] of [[0.2, 0.85], [0.58, 0.9]]) for (const s of [-1, 1]) put(along, s * aside, 0.22, 0.5 + s / 2);
    else for (const s of [-1, 1]) put(0.4, s, 0.22, 0.5 + s / 2);
    put(1, 0, 0.1, 0.5);
    idx.push(...(fine ? [0, 2, 4, 0, 4, 5, 0, 5, 3, 0, 3, 1] : [0, 2, 3, 0, 3, 1]).map((i) => first + i));
  };
  const face = new V3(0, 0, -1);
  const shoot = (from, dir, up, length, bend, t0, t1) => {
    const axis = new V3().crossVectors(dir, up).normalize();
    const n = max(2, round(length / (gap * max(1, merge))));
    const at = from.clone();
    const places = [];
    for (let i = 0; i <= n; i++) {
      const [d, f] = [dir, up].map((v) => v.clone().applyAxisAngle(axis, (-bend * i) / n));
      const t = i / n;
      places.push([at.clone(), d, f]);
      const size = mix(1, 0.6, t ** 3) * (merge > 1 ? 1.1 : 1);
      if (merge && i < n)
        for (const s of [-1, 1]) {
          // Their edges turn up a little, so that the two rows catch the light apart.
          const out = d.clone().applyAxisAngle(f, s * lean).addScaledVector(f, 0.18).normalize();
          leaf(at, out, f, long * size, wide * size * (merge > 1 ? merge * 0.55 : 1), mix(t0, t1, t));
        }
      else if (merge) leaf(at, d, f, long * 0.6, wide, t1);
      at.addScaledVector(d, length / n);
    }
    if (!merge) leaf(from, places[n >> 1][1], up, length + long * 0.4, 1.5 * long * sin(lean), (t0 + t1) / 2);
    return places;
  };
  const stem = shoot(new V3(), new V3(0, 1, 0), face, len, bow, 0, 1);
  for (const [at, s, angle, length, out] of twigs) {
    const [from, d, f] = stem[round(at * (stem.length - 1))];
    const dir = d.clone().applyAxisAngle(f, s * angle).addScaledVector(f, out).normalize();
    const up = f.clone().addScaledVector(dir, -f.dot(dir)).normalize();
    shoot(from, dir, up, length, bow * 0.3, at * 0.7, mix(at, 1, 0.75));
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.Float32BufferAttribute(p, 3));
  g.setAttribute('uv', new THREE.Float32BufferAttribute(uv, 2));
  g.setIndex(idx);
  g.computeVertexNormals();
  return g;
}

// Each moss up close, across the room, and for shadows and reflections; `fine` when a shrimp fills the picture.
export const mossShapes = () => {
  const out = {};
  for (const kind in FORMS) {
    const [fine, near, room, far, simple] = [[1, true], [1], [3], [5], [0]].map((by) => frond(FORMS[kind], ...by));
    out[kind] = Object.assign([room, far, simple], { fine: [fine, near] });
  }
  return out;
};

// A flat uneven flake of mulm.
export const flake = (detail) => {
  const g = new THREE.OctahedronGeometry(1, detail);
  const p = g.attributes.position;
  for (let i = 0; i < p.count; i++) {
    const [a, b, c] = [p.getX(i), p.getY(i), p.getZ(i)];
    const by = 1 + 0.45 * sin(a * 7 + b * 11 + c * 5);
    p.setXYZ(i, a * by, b * by * 0.8, c * by * 0.35);
  }
  g.computeVertexNormals();
  return g;
};

// Old and new parts of a shoot.
export const MOSS_FRAG = `float tip = smoothstep(.35, 1., vUvL.y); outgoingLight = mix(outgoingLight * .72, outgoingLight * vec3(1.75, 1.6, 1.5), tip) * (.82 + .18 * smoothstep(0., .2, abs(vUvL.x - .5)));`;

// Fronds on each square unit of ground that faces the lamp, and where the young cushions are tied on at least so far apart.
const DENSITY = 500;
const APART = 0.75;
// Moss spreads before it thickens. Choices of the drawing: cover of the ground by the share of a full mass, and the
// height of a cushion by how far it has spread, no higher than keepers let it grow.
const cover = (share) => pow(clamp(share), 0.75);
const TALL = 0.26;

const [x, y, z, tangent] = [new V3(), new V3(), new V3(), new V3()];

export class Moss {
  constructor({ box, fit, ground, seed, kind, few }) {
    Object.assign(this, { box, ground, kind, few });
    this.size = clamp(fit.size * 1.2, 0.45, 1);
    this.r = rng(seed ^ 0x3055);
    this.spots = null;
    this.edge = 0;
  }

  // How well moss holds and is lit at a place: on upper sides, clear of the bed, under water.
  suits(p, n) {
    return smooth(-0.3, 0.55, n.y) * smooth(0.05, 0.2, p.y - this.ground.soil(p.x, p.z)) * smooth(0.12, 0.3, this.box.fill - p.y);
  }

  // Every place where a frond could ever stand, from the middle of the cushions outwards.
  *layOut() {
    const { ground, box, r } = this;
    const spots = [];
    const each = (this.size ** 2 / DENSITY) * (this.few ? 4 : 1);
    const [a, b, c, n, p] = Array.from({ length: 5 }, () => new V3());
    let due = r() * each;
    for (const geometry of ground.hard) {
      const P = geometry.attributes.position;
      const I = geometry.index.array;
      for (let t = 0; t < I.length; t += 3) {
        [a, b, c].forEach((v, k) => v.fromBufferAttribute(P, I[t + k]));
        b.sub(a);
        c.sub(a);
        const area = n.crossVectors(b, c).length() / 2;
        n.normalize();
        if (n.y < -0.3) continue;
        for (due -= area * this.suits(a, n); due < 0; due += each) {
          const [u, v] = [r(), r()];
          const k = u + v > 1 ? -1 : 1;
          p.copy(a).addScaledVector(b, k < 0 ? 1 - u : u).addScaledVector(c, k < 0 ? 1 - v : v);
          const [near, out] = [0.05, 0.06].map((by) => by * this.size);
          if (abs(p.x) > box.w / 2 - near || abs(p.z) > box.d / 2 - near) continue;
          // Where two stones meet, or one stands in the bed, there is no room.
          if (ground.solid(p.x + n.x * out, p.y + n.y * out, p.z + n.z * out) < 0.3 * out) continue;
          spots.push({ p: p.clone(), n: n.clone(), luck: r(), high: r(), az: r() * TAU });
        }
      }
      yield;
    }
    // Tufts are tied to the tops of branches and the shoulders of stones.
    const thick = ({ p, n }) => ground.solid(p.x - n.x * 0.05, p.y - n.y * 0.05, p.z - n.z * 0.05) < -0.02;
    const tops = spots.filter((s) => thick(s)).filter(({ p, n }) => n.y > 0.5 && p.y - ground.soil(p.x, p.z) > 0.3 * this.size).sort((a, b) => a.luck - b.luck);
    const most = clamp(round(spots.length * each * 1.5), 3, 60);
    this.tufts = [];
    for (const { p } of tops.length ? tops : spots)
      if (this.tufts.length < most && this.tufts.every((t) => t.p.distanceTo(p) > APART * this.size)) this.tufts.push({ p, by: r.r(0.7, 1.3) });
    for (const s of spots) s.far = this.far(s.p) * (1 + 0.25 * (s.luck - 0.5));
    this.spots = spots.sort((a, b) => a.far - b.far);
  }

  far(p) {
    return this.tufts.reduce((least, t) => min(least, t.p.distanceTo(p) / t.by), Infinity);
  }

  // How high the cushion stands over a place.
  depth(p, n) {
    if (!this.edge) return 0;
    const inner = 1 - this.far(p) / this.edge;
    return inner > 0 ? min(TALL * this.size, 0.35 * this.edge) * sqrt(inner) * this.suits(p, n) : 0;
  }

  // How much of the ground at a place is hidden under moss, 0 to 1.
  cover(p, n) {
    return min(1, this.depth(p, n) / 0.05);
  }

  // The fronds for a `share` of a full mass, and the crumbs between them, each given to `put` with its colour for a health.
  *grow(share, put) {
    if (!this.spots) yield* this.layOut();
    const { spots, ground, box } = this;
    const count = min(spots.length, cover(share) * spots.length);
    this.edge = count ? spots[min(spots.length - 1, floor(count))].far : 0;
    const christmas = this.kind === 'christmas';
    const size = mix(0.6, 1, this.size);
    for (let i = 0; i < count; i++) {
      const s = spots[i];
      const { p, n, luck, high } = s;
      // New ones at the edge start small.
      const age = smooth(-0.1, 0.22, 1 - s.far / (this.edge || 1));
      const tall = this.depth(p, n);
      const at = p.clone().addScaledVector(n, tall * high * 0.75 - 0.012);
      // No frond through a pane, out of the water or into the bed.
      const [wide, deep] = [box.w / 2 - 0.06, box.d / 2 - 0.06];
      at.set(clamp(at.x, -wide, wide), min(at.y, box.fill - 0.05), clamp(at.z, -deep, deep));
      tangent.set(cos(s.az), 0.2, sin(s.az)).addScaledVector(n, -(n.x * cos(s.az) + 0.2 * n.y + n.z * sin(s.az))).normalize();
      if (christmas) y.copy(tangent).multiplyScalar(0.8).addScaledVector(n, 0.25 + 0.45 * high).add(x.set(0, -1.1 * (1 - n.y), 0));
      else y.copy(tangent).addScaledVector(n, 0.15 + 1.1 * high * luck).add(x.set(0, 0.35 * high, 0));
      y.normalize();
      const length = FORMS[this.kind].len * size * mix(0.4, 1, age) * mix(0.75, 1.2, luck);
      if (abs(at.x + y.x * length) > wide) y.x *= -1;
      if (abs(at.z + y.z * length) > deep) y.z *= -1;
      if (at.y + y.y * length > box.fill - 0.05) y.y = -abs(y.y);
      if (at.y + y.y * length < ground.soil(at.x, at.z) + 0.02) y.y = abs(y.y);
      z.copy(n).add(x.set(0, 0.4, 0)).addScaledVector(y, -z.dot(y)).negate().normalize();
      x.crossVectors(y, z).normalize();
      z.crossVectors(x, y);
      // Deep in the cushion little light is left.
      const lit = mix(0.38, 1.1, high) * mix(0.85, 1.15, s.az / TAU);
      put(this.kind, at, [x, y, z], length / FORMS[this.kind].len, christmas ? [0.05 * lit, 0.13 * lit, 0.024 * lit] : [0.07 * lit, 0.128 * lit, 0.018 * lit], s);
      if (luck < 0.3 && tall > 0.03) put('mulm', at.addScaledVector(n, -0.2 * tall * high), [x, y, z], mix(0.002, 0.006, s.az / TAU), [0.075, 0.052, 0.028], s);
      if (i % 24 === 23) yield;
    }
    return floor(count);
  }
}
