// Moss on stones and wood: Java moss, and Christmas moss with the shrimp of soft water. 1 unit = 10 cm.
// docs/SPECIES.md names the sources of the sizes.
import * as THREE from 'three';
import { V3, TAU, clamp, mix, rng, smooth } from './kit.js';
const { sin, cos, PI, abs, min, max, pow, sqrt, ceil, floor, round } = Math;

// The shoots of each moss: length, how far they bend down and wind about, and the side shoots as place, side, angle,
// length, how far out of the plane and how far they bend. Leaves: length, breadth, angle to the shoot and the gap between
// two pairs. Christmas moss branches at even steps in one plane, each side shoot apart from the next. Java moss branches
// here and there, and no two of its shoots are of one length.
const LEAVES = { java: [0.025, 0.0042, 0.36, 0.01], christmas: [0.012, 0.005, 0.42, 0.0056] };
const LOOSE = [[0.34, 4, 0.5], [0.2, 6, 0.9], [0.27, 3, 1.3]];
const EVEN = [[0.18, 15, 0.9], [0.165, 13, 1.15], [0.15, 14, 0.7]];
const FORMS = {};
LOOSE.forEach(([len, n, bow], i) => {
  const r = rng(70 + i);
  const twigs = Array.from({ length: n }, (_, k) => [(k + r.r(0.3, 1)) / (n + 1), r() < 0.5 ? -1 : 1, r.r(0.45, 1.35), len * r.r(0.12, 0.62) ** 1.3, r.r(-0.8, 0.8), r.r(-0.6, 1.2)]);
  FORMS[`java${i}`] = { len, bow, wind: 0.16, leaf: LEAVES.java, twigs };
});
EVEN.forEach(([len, n, bow], i) => {
  const r = rng(80 + i);
  const twigs = Array.from({ length: n }, (_, k) => {
    const at = 0.1 + (0.84 * (k + r.r(-0.22, 0.22))) / n;
    return [at, k % 2 ? 1 : -1, mix(1.35, 1, at) + r.r(-0.12, 0.12), 0.058 * pow(1 - at, 0.8) * r.r(0.72, 1.12), r.r(-0.12, 0.12), r.r(0.2, 0.9)];
  });
  FORMS[`christmas${i}`] = { len, bow, wind: 0.035, leaf: LEAVES.christmas, twigs };
});
const KINDS = Object.keys(FORMS);
// Old shoots that lie along the stone to all sides and fill a cushion from below.
const UNDER = { len: 0.13, bow: 0.5, wind: 0.2, leaf: LEAVES.java, twigs: [1.1, 2, 2.9, 4, 5.2].map((a) => [0, 1, a, 0.12 + 0.02 * sin(a * 5), 0.1, 0.6]) };

// The frond lies along +y with its upper side towards -z. uv.y is 0 in its old part and 1 at each tip, and uv.x is 2 on
// bare stems. One leaf stands for `merge` of them, and where that is 0 for the whole shoot.
function frond({ len, bow, wind, leaf: [long, wide, lean, gap], twigs }, merge, fine) {
  const [p, uv, idx] = [[], [], []];
  const r = rng(9);
  const leaf = (at, dir, face, l, w, t) => {
    const side = new V3().crossVectors(dir, face).multiplyScalar(w / 2);
    const first = p.length / 3;
    const put = (along, aside, lift, s) => {
      p.push(...at.clone().addScaledVector(dir, along * l).addScaledVector(side, aside).addScaledVector(face, lift * w).toArray());
      uv.push(s, t);
    };
    put(0, 0, 0, 0.5);
    if (fine) for (const [along, aside] of [[0.2, 0.85], [0.58, 0.9]]) for (const s of [-1, 1]) put(along, s * aside, 0.12, 0.5 + s / 2);
    else for (const s of [-1, 1]) put(0.4, s, 0.12, 0.5 + s / 2);
    put(1, 0, -0.15, 0.5);
    idx.push(...(fine ? [0, 2, 4, 0, 4, 5, 0, 5, 3, 0, 3, 1] : [0, 2, 3, 0, 3, 1]).map((i) => first + i));
  };
  // The bare stem between the leaves, three-sided.
  const stem = (places, thick, t0, t1) => {
    const first = p.length / 3;
    places.forEach(([at, d, f], i) => {
      const side = new V3().crossVectors(d, f);
      for (let k = 0; k < 3; k++) {
        p.push(...at.clone().addScaledVector(side, thick * cos((k * TAU) / 3)).addScaledVector(f, thick * sin((k * TAU) / 3)).toArray());
        uv.push(2, mix(t0, t1, i / (places.length - 1)));
        const [a, b] = [first + i * 3 + k, first + i * 3 + ((k + 1) % 3)];
        if (i) idx.push(a - 3, b - 3, a, b - 3, b, a);
      }
    });
  };
  const face = new V3(0, 0, -1);
  const shoot = (from, dir, up, length, bend, t0, t1) => {
    const n = max(2, round(length / (gap * max(1, merge))));
    const at = from.clone();
    const places = [];
    const [d, f] = [dir.clone(), up.clone()];
    // Limp shoots wind about, the longer the more.
    const [pace, ph] = [r.r(14, 26), r() * TAU];
    for (let i = 0; i <= n; i++) {
      const t = i / n;
      places.push([at.clone(), d.clone(), f.clone()]);
      const size = mix(1, 0.6, t ** 3) * (merge > 1 ? 1.1 : 1);
      if (merge && i < n)
        for (const s of [-1, 1]) {
          const out = d.clone().applyAxisAngle(f, s * lean * r.r(0.85, 1.2)).addScaledVector(f, r.r(-0.05, 0.22)).normalize();
          leaf(at, out, f, long * size, wide * size * merge, mix(t0, t1, t));
        }
      else if (merge) leaf(at, d, f, long * 0.6, wide * merge, t1);
      at.addScaledVector(d, length / n);
      const side = new V3().crossVectors(d, f).normalize();
      const turn = (wind * length) / n / 0.01;
      const [a, b] = [-bend / n + turn * 0.7 * sin(ph + pace * t * length * 4), turn * cos(ph * 2 + pace * t * length * 3)];
      for (const v of [d, f]) v.applyAxisAngle(side, a);
      d.applyAxisAngle(f, b);
    }
    if (merge) stem(places.filter((_, i) => fine || i % 3 === 0 || i === n), 0.0011, t0, t1);
    if (!merge) leaf(from, places[n >> 1][1], up, length + long * 0.4, 1.5 * long * sin(lean), (t0 + t1) / 2);
    return places;
  };
  const main = shoot(new V3(), new V3(0, 1, 0), face, len, bow, 0, 1);
  for (const [at, s, angle, length, out, bend] of twigs) {
    const [from, d, f] = main[round(at * (main.length - 1))];
    const dir = d.clone().applyAxisAngle(f, s * angle).addScaledVector(f, out).normalize();
    const up = f.clone().addScaledVector(dir, -f.dot(dir)).normalize();
    shoot(from, dir, up, length, bend, at * 0.6, mix(at, 1, 0.75));
  }
  return geometry(p, uv, idx);
}

function geometry(p, uv, idx) {
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.Float32BufferAttribute(p, 3));
  g.setAttribute('uv', new THREE.Float32BufferAttribute(uv, 2));
  g.setIndex(idx);
  g.computeVertexNormals();
  return g;
}

// Across the room a leaf is smaller than a pixel. There a frond is a picture of its own leaves from above and one from the
// side, on two strips that cross along its stem and bend as it does.
const STRIPS = 4;
function strips(form, sides, pictures) {
  const shape = frond({ ...form, bow: 0 }, 1);
  const { array } = shape.attributes.position;
  const bend = form.bow / form.len;
  const [p, uv, idx] = [[], [], []];
  shape.computeBoundingBox();
  const [low, high] = [shape.boundingBox.min.y, shape.boundingBox.max.y];
  for (let side = 0; side < sides; side++) {
    // No wider at any place than its leaves reach.
    const rows = Array.from({ length: STRIPS + 1 }, () => [Infinity, -Infinity]);
    for (let i = 0; i < array.length; i += 3) {
      const at = ((array[i + 1] - low) / (high - low)) * STRIPS;
      const out = side ? -array[i + 2] : array[i];
      for (const row of [rows[floor(at)], rows[ceil(at)]]) [row[0], row[1]] = [min(row[0], out), max(row[1], out)];
    }
    const [left, right] = [min(...rows.map((row) => row[0])), max(...rows.map((row) => row[1]))];
    for (const [i, row] of rows.entries()) {
      const along = mix(low, high, i / STRIPS);
      const [s, c] = [sin(bend * along), cos(bend * along)];
      for (const out of row) {
        const off = side ? out : 0;
        p.push(out - off, s / bend + off * s, (1 - c) / bend - off * c);
        uv.push(2 * pictures.length + (out - left) / (right - left), i / STRIPS);
      }
      const n = 2 * (side * (STRIPS + 1) + i);
      if (i) idx.push(n + 1, n, n - 2, n + 1, n - 2, n - 1);
    }
    pictures.push({ shape, side, span: [left, low, right - left, high - low] });
  }
  return geometry(p, uv, idx);
}

// Each moss up close, across the room, and for shadows and reflections; `fine` when a shrimp fills the picture.
export const mossShapes = () => {
  const pictures = [];
  const levels = (form, sides, ...fine) => {
    const far = strips(form, sides, pictures);
    return Object.assign([far, far, frond(form, 0)], { fine: fine.map((by) => frond(form, ...by)) });
  };
  const out = { under: levels(UNDER, 1, [2]) };
  for (const kind of KINDS) out[kind] = levels(FORMS[kind], 2, [1, true], [1]);
  return Object.assign(out, { strips: Object.assign([out.under[0]], { pictures }) });
};

// The pictures, drawn once into the layers of `uFronds`. They hold how young and bright the leaves are, how bare and how
// far turned away, and where there is one. Their smaller copies so keep what share of a place a frond hides.
const uFronds = { value: null };
export function drawFronds(renderer, pictures) {
  const target = new THREE.WebGLArrayRenderTarget(256, 512, pictures.length, { minFilter: THREE.LinearMipmapLinearFilter, magFilter: THREE.LinearFilter, anisotropy: 4 });
  const material = new THREE.ShaderMaterial({
    side: THREE.DoubleSide,
    uniforms: { side: { value: 0 }, span: { value: null } },
    vertexShader: `uniform float side; uniform vec4 span; varying vec2 v; varying float vAway;
      vec3 seen(vec3 p) { return side > .5 ? vec3(-p.z, p.y, p.x) : vec3(p.xy, -p.z); }
      void main() { vec3 p = seen(position); v = uv; vAway = seen(normal).z; gl_Position = vec4((p.xy - span.xy) / span.zw * 2. - 1., -p.z, 1.); }`,
    fragmentShader: `varying vec2 v; varying float vAway;
      void main() { float tip = smoothstep(.25, 1., v.y), away = 1. - abs(vAway); gl_FragColor = vec4(tip, step(1.5, v.x) * (1. - .6 * tip), away * away, 1.); }`,
  });
  const mesh = new THREE.Mesh(undefined, material);
  mesh.frustumCulled = false;
  renderer.setClearAlpha(0);
  for (const [i, { shape, side, span }] of pictures.entries()) {
    mesh.geometry = shape;
    [material.uniforms.side.value, material.uniforms.span.value] = [side, span];
    target.texture.generateMipmaps = i === pictures.length - 1;
    renderer.setRenderTarget(target, i);
    renderer.render(mesh, new THREE.Camera());
  }
  for (const { shape } of pictures) shape.dispose();
  renderer.setClearAlpha(1);
  renderer.setRenderTarget(null);
  material.dispose();
  uFronds.value = target.texture;
  return target;
}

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

// A leaf is one cell thick: light goes through it, most at the young tips, and its edges shine. Old parts and bare stems
// are brown and dull.
const LEAF = `float tip = smoothstep(.25, 1., vUvL.y), bare = step(1.5, vUvL.x) * (1. - .6 * tip), edge = .84 + .3 * smoothstep(.1, .5, abs(vUvL.x - .5));
float away = 1. - abs(dot(normal, normalize(vViewPosition))); away *= away;`;
const GLOW = `vec3 glass = diffuseColor.rgb * uLight * mix(.7, 2.3, tip) * (.75 + .9 * away);
outgoingLight = mix(outgoingLight, glass, .6) * mix(vec3(.8, .68, .5), vec3(1.7, 1.6, 1.35), tip) * edge;
outgoingLight = mix(outgoingLight, outgoingLight.g * vec3(.95, .7, .3), bare);`;
export const MOSS_FRAG = Object.fromEntries(['under', ...KINDS].map((kind) => [kind, LEAF + GLOW]));
// The smaller a frond in the picture, the more it hides, for the leaves before and behind it that are not drawn, and the
// darker is its inside against its tips. Each has a density of its own. A strip seen along its edge is left out. Without
// `samples` to share a pixel between a frond and what is behind it, a pattern of whole pixels does it.
export const STRIP = (samples) => ({
  uniforms: { uFronds },
  vary: 'varying vec2 vFrond;',
  vert: 'vFrond = vec2(floor(uv.x * .5 + .01), 0.); vFrond.y = fract(aRoot.w * 7.3 + vFrond.x * .37);',
  pars: 'uniform highp sampler2DArray uFronds;',
  // Before the light is worked out: most of a strip is empty.
  early: `vec2 spot = vec2(vUvL.x - 2. * vFrond.x, vUvL.y), dx = dFdx(spot) * vec2(256., 512.), dy = dFdy(spot) * vec2(256., 512.);
vec4 own = texture(uFronds, vec3(spot, vFrond.x), -1.);
float small = clamp(.5 * log2(max(dot(dx, dx), dot(dy, dy))) - 2., 0., 4.);
diffuseColor.a = (1. - pow(1. - min(own.a, .999), (1. + .5 * small) * mix(.7, 1.3, vFrond.y))) * smoothstep(.02, .16, abs(dot(normalize(vNormal), normalize(vViewPosition))));
if (diffuseColor.a < ${samples ? '.1' : 'fract(52.9829 * fract(dot(gl_FragCoord.xy, vec2(.06711, .00584))) + vFrond.y)'}) discard;
own.rgb /= max(own.a, .004);`,
  frag: `float tip = own.r, bare = own.g, away = own.b, edge = 1.1 + small * mix(-.16, .09, tip); ${GLOW}`,
});

// Fronds on each square unit of ground that faces the lamp, and where the young cushions are tied on at least so far apart.
const DENSITY = 650;
const APART = 0.75;
// Moss spreads before it thickens. Choices of the drawing: cover of the ground by the share of a full mass, and the
// height of a cushion by how far it has spread, no higher than keepers let it grow.
const cover = (share) => pow(clamp(share), 0.75);
const TALL = 0.26;
// So many fronds of full size before a place, in a column so wide, hide from the front what is there.
const [VEIL, COLUMN] = [20, 0.12];
const columnOf = ({ x, y }) => `${round(x / COLUMN)} ${round(y / COLUMN)}`;

const [x, y, z, tangent] = [new V3(), new V3(), new V3(), new V3()];

export class Moss {
  constructor({ box, fit, ground, seed, kind, few }) {
    Object.assign(this, { box, ground, kind, few });
    this.size = clamp(fit.size * 1.2, 0.45, 1);
    this.r = rng(seed ^ 0x3055);
    this.spots = null;
    this.area = 0; // of the ground under the fronds
    this.each = (this.size ** 2 / DENSITY) * (few ? 4 : 1); // of it for a frond
    this.columns = new Map();
    this.edge = 0;
  }

  // How well moss holds and is lit at a place: on upper sides, clear of the bed, under water.
  suits(p, n) {
    return smooth(-0.3, 0.55, n.y) * smooth(0.05, 0.2, p.y - this.ground.soil(p.x, p.z)) * smooth(0.12, 0.3, this.box.fill - p.y);
  }

  // Every place where a frond could ever stand, from the middle of the cushions outwards.
  *layOut() {
    const { ground, box, r, each } = this;
    const spots = [];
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
      if (this.tufts.length < most && this.tufts.every((t) => t.p.distanceTo(p) > APART * this.size)) {
        this.tufts.push({ p, bySq: r.r(0.7, 1.3) ** 2 });
      }
    for (const s of spots) s.far = this.far(s.p) * (1 + 0.25 * (s.luck - 0.5));
    this.spots = spots.sort((a, b) => a.far - b.far);
  }

  far(p) {
    let least = Infinity;
    for (const t of this.tufts) least = min(least, t.p.distanceToSquared(p) / t.bySq);
    return sqrt(least);
  }

  // How high the cushion stands over a place, or one that reaches to another `edge`.
  depth(p, n, edge = this.edge) {
    if (!edge) return 0;
    const inner = 1 - this.far(p) / edge;
    return inner > 0 ? min(TALL * this.size, 0.35 * edge) * sqrt(inner) * this.suits(p, n) : 0;
  }

  // The same as a share of the highest that there is.
  thick(p, n) {
    return this.depth(p, n) / (TALL * this.size);
  }

  // How well the fronds before a place hide it from the front, 0 to 1.
  veil(p) {
    const before = this.columns.get(columnOf(p))?.filter((z) => z > p.z).length ?? 0;
    return min(1, (before * this.each * DENSITY) / VEIL) ** 2;
  }

  // A place somewhere under the fronds, drawn by how high they stand over it and how many stand before it, or null.
  any(r) {
    const s = this.edge && this.spots[floor((r() * this.area) / this.each)];
    return s && r() < this.thick(s.p, s.n) * this.veil(s.p) ? s : null;
  }

  // How much of the ground at a place is hidden under moss, 0 to 1.
  cover(p, n) {
    return min(1, this.depth(p, n) / 0.05);
  }

  // The fronds for a `share` of a full mass, and the crumbs between them, each given to `put` with its colour for a health.
  // Returns how many there are and the cushion that they make, which the shrimp stand in once `place` has it.
  *grow(share, put) {
    if (!this.spots) yield* this.layOut();
    const { spots, ground, box } = this;
    const count = min(spots.length, cover(share) * spots.length);
    const edge = count ? spots[min(spots.length - 1, floor(count))].far : 0;
    const christmas = this.kind === 'christmas';
    const size = mix(0.6, 1, this.size);
    // Those in front first: what they hide is not painted.
    const drawn = spots.slice(0, count).sort((a, b) => b.p.z - a.p.z);
    const columns = new Map();
    for (const [i, s] of drawn.entries()) {
      const column = columnOf(s.p);
      if (!columns.has(column)) columns.set(column, []);
      columns.get(column).push(s.p.z);
      const { p, n, luck, high } = s;
      // New ones at the edge start small.
      const age = smooth(-0.1, 0.22, 1 - s.far / (edge || 1));
      const tall = this.depth(p, n, edge);
      const at = p.clone().addScaledVector(n, tall * high * 0.75 - 0.012);
      // No frond through a pane, out of the water or into the bed.
      const [wide, deep] = [box.w / 2 - 0.07, box.d / 2 - 0.07];
      at.set(clamp(at.x, -wide, wide), min(at.y, box.fill - 0.05), clamp(at.z, -deep, deep));
      tangent.set(cos(s.az), 0.2, sin(s.az)).addScaledVector(n, -(n.x * cos(s.az) + 0.2 * n.y + n.z * sin(s.az))).normalize();
      if (christmas) y.copy(tangent).multiplyScalar(0.8).addScaledVector(n, 0.25 + 0.45 * high).add(x.set(0, -1.1 * (1 - n.y), 0));
      else y.copy(tangent).addScaledVector(n, 0.15 + 1.1 * high * luck).add(x.set(0, 0.35 * high, 0));
      y.normalize();
      const kind = `${this.kind}${floor(s.az * 99) % 3}`;
      const long = size * mix(0.4, 1, age) * (christmas ? mix(0.75, 1.15, luck) : mix(0.5, 1.3, luck));
      const length = FORMS[kind].len * long;
      if (abs(at.x + y.x * length) > wide) y.x *= -1;
      if (abs(at.z + y.z * length) > deep) y.z *= -1;
      if (at.y + y.y * length > box.fill - 0.05) y.y = -abs(y.y);
      if (at.y + y.y * length < ground.soil(at.x, at.z) + 0.02) y.y = abs(y.y);
      z.copy(n).add(x.set(0, 0.4, 0)).addScaledVector(y, -z.dot(y)).negate().normalize();
      x.crossVectors(y, z).normalize();
      z.crossVectors(x, y);
      // Deep in the cushion little light is left.
      const lit = mix(0.38, 1.1, high) * mix(0.85, 1.15, s.az / TAU);
      put(kind, at, [x, y, z], long, christmas ? [0.05 * lit, 0.13 * lit, 0.024 * lit] : [0.07 * lit, 0.128 * lit, 0.018 * lit], s);
      if (luck < 0.3 && tall > 0.03) put('mulm', at.addScaledVector(n, -0.2 * tall * high), [x, y, z], mix(0.002, 0.006, s.az / TAU), [0.075, 0.052, 0.028], s);
      if (high < 0.45 && tall > 0.03) {
        y.copy(tangent).addScaledVector(n, 0.15).normalize();
        x.crossVectors(y, n).normalize();
        put('under', at.copy(p).addScaledVector(n, 0.3 * tall * luck), [x, y, z.crossVectors(x, y)], size * mix(0.7, 1.1, luck), christmas ? [0.018, 0.042, 0.009] : [0.026, 0.044, 0.009], s);
      }
      if (i % 24 === 23) yield;
    }
    return { fronds: drawn.length, cushion: { edge, area: floor(count) * this.each, columns } };
  }

  // Put a cushion in place, in the frame that shows its fronds. Without one there is no moss.
  place(cushion = { edge: 0, area: 0, columns: new Map() }) {
    Object.assign(this, cushion);
  }
}
