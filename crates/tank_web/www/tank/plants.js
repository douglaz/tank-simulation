// Aquarium plants in their underwater form, with real leaf sizes, leaf arrangement and veins. 1 unit = 10 cm.
import * as THREE from 'three';
import { V3, TAU, clamp, mix, smooth, rng, noise, aquatic } from './kit.js';
import { Blades } from './blades.js';
import { MOSS_FRAG, Moss, flake, mossShapes, STRIP } from './moss.js';
import { Swap } from './swap.js';
const { sin, cos, PI, abs, min, max, pow, sqrt, exp, floor, ceil, round, hypot } = Math;

// Blade along +y, underside towards +z. uv.y runs 0..1 over the blade and is negative on the stalk.
function leaf({
  len,
  wid,
  stalk = 0,
  at = 0.4,
  blunt = 0.8,
  base = 0,
  arch = 0.5,
  fold = 0.25,
  wave = 0,
  waves = 5,
  seg = 8,
  across = 2,
  thick = 0.012,
}) {
  const p = [],
    uv = [],
    idx = [];
  let y = 0,
    z = 0;
  const half = (b) => {
    const l =
      b < at
        ? sin((PI / 2) * pow(b / at, 0.62))
        : pow(max(0, cos((PI / 2) * pow((b - at) / (1 - at), 1.25))), blunt);
    return max(b < at ? base * smooth(0, 0.03, b) : 0, l);
  };
  for (let i = 0; i <= seg; i++) {
    const t = i / seg,
      a = arch * t * t * 1.4;
    if (i) {
      y += (cos(a) * len) / seg;
      z += (sin(a) * len) / seg;
    }
    const b = (t - stalk) / (1 - stalk),
      w = b <= 0 ? thick * 0.5 : max(thick * 0.4, half(b) * wid * 0.5) * (i === seg ? 0.12 : 1);
    for (let j = 0; j <= across; j++) {
      const s = (j / across) * 2 - 1,
        r =
          b > 0
            ? wave *
              abs(s) *
              abs(s) *
              sin(b * waves * TAU + s * 1.4) *
              smooth(0, 0.15, b) *
              smooth(1, 0.85, b)
            : 0;
      p.push(s * w, y + abs(s) * w * fold * sin(a) - r * sin(a), z - abs(s) * w * fold * cos(a) + r * cos(a));
      uv.push(s * 0.5 + 0.5, b);
      if (i && j) {
        const c = i * (across + 1) + j;
        idx.push(c, c - 1, c - across - 2, c, c - across - 2, c - across - 1);
      }
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.Float32BufferAttribute(p, 3));
  g.setAttribute('uv', new THREE.Float32BufferAttribute(uv, 2));
  g.setIndex(idx);
  g.computeVertexNormals();
  return g;
}
// Leaf shapes at three levels of detail: close up, across the room, and for shadows and reflections.
export const leafShapes = () => ({
  rotala: [6, 3, 2].map((seg) =>
    leaf({ len: 0.2, wid: 0.048, at: 0.34, blunt: 1.0, arch: 0.55, fold: 0.3, seg }),
  ),
  ludwigia: [9, 5, 3].map((seg) =>
    leaf({ len: 0.33, wid: 0.135, stalk: 0.14, at: 0.46, blunt: 0.85, arch: 0.45, fold: 0.22, seg }),
  ),
  hygrophila: [10, 5, 3].map((seg) =>
    leaf({
      len: 0.42,
      wid: 0.105,
      stalk: 0.04,
      at: 0.42,
      blunt: 0.66,
      arch: 0.62,
      fold: 0.18,
      wave: 0.004,
      waves: 3,
      seg,
    }),
  ),
  crypt: [
    [40, 6],
    [18, 4],
    [8, 2],
  ].map(([seg, across]) =>
    leaf({
      len: 1,
      wid: 0.2,
      stalk: 0.38,
      at: 0.28,
      blunt: 1.0,
      base: 0.62,
      arch: 0.7,
      fold: 0.16,
      wave: 0.017,
      waves: 3.6,
      seg,
      across,
      thick: 0.022,
    }),
  ),
  tenellum: [
    [6, 2],
    [4, 1],
    [2, 1],
  ].map(([seg, across]) =>
    leaf({ len: 1, wid: 0.036, at: 0.5, blunt: 0.7, base: 0.5, arch: 0.85, fold: 0.25, seg, across }),
  ),
  ...mossShapes(),
  mulm: [1, 0, 0].map(flake),
  stalk: [6, 4, 3].map((sides) => new THREE.CylinderGeometry(1, 1, 1, sides, 1, true).translate(0, 0.5, 0)),
});
const COMMON =
  'float b = vUvL.y, x = abs(vUvL.x - .5) * 2.; bool under = gl_FrontFacing; vec3 L0 = outgoingLight; float aa = clamp(1.6 - fwidth(b) * 14., 0., 1.);';
const FRAG = {
  rotala: `${COMMON} outgoingLight = mix(L0, L0 * vec3(1.35, 1.2, 1.25), (1. - smoothstep(.0, .22, x)) * .8);
if (under) outgoingLight *= vec3(1.18, .82, .92);`,
  ludwigia: `${COMMON} float f = abs(fract(b * 7. - x * 1.5) - .5);
float vn = smoothstep(.40, .5, f) * (1. - smoothstep(.5, 1., x)) * aa; float l = dot(L0, vec3(.4, .5, .1));
if (under) outgoingLight = mix(L0, l * vec3(1.9, .42, .50), .85);
outgoingLight = mix(outgoingLight, outgoingLight * 1.35 + vec3(.012, .004, .002), max((1. - smoothstep(.0, .12, x)), vn * .45));`,
  hygrophila: `${COMMON} float f = abs(fract(b * 9. - x * 1.2) - .5);
float vn = smoothstep(.40, .5, f) * (1. - smoothstep(.4, 1., x)) * aa;
outgoingLight = mix(L0, L0 * 1.45 + vec3(.012, .016, .004), max((1. - smoothstep(.02, .13, x)), vn * .40));
if (under) outgoingLight = mix(outgoingLight, vec3(dot(L0, vec3(.33))) * vec3(.98, 1.12, .75), .35);`,
  // Side veins that start at the base and meet at the tip, a blistered blade and uneven dark cross-bars.
  crypt: `${COMMON}
if (b < 0.) outgoingLight = L0 * vec3(1.6, .72, .62); else { float v = (1. - smoothstep(.02, .10, x)) + ((1. - smoothstep(.0, .055, abs(x - .34))) + (1. - smoothstep(.0, .05, abs(x - .64))) * .8) * aa * .6;
float q = vUvL.x * 5. + vWp.x * 9., k = b * 26. + sin(q) * .9;
float bul = (.5 + .5 * sin(k * 1.9)) * (.5 + .5 * cos(x * 18.));
float bar = smoothstep(.15, .75, sin(k + sin(b * 9. + vWp.z * 7.) * 1.6) * .6 + .5 * sin(vUvL.x * 13. + b * 31.));
outgoingLight = L0 * mix(1.10, .56, bar * .75 * smoothstep(.08, .2, x)) * (1. + .22 * (bul - .4) * aa);
outgoingLight = mix(outgoingLight, L0 * vec3(1.5, 1.25, 1.1), clamp(v, 0., 1.) * .62);
if (under) outgoingLight = mix(outgoingLight, L0 * vec3(1.45, .85, .80), .6); }`,
  tenellum: `${COMMON} outgoingLight = L0 * (1. + .22 * (1. - smoothstep(.0, .35, x)));`,
  ...MOSS_FRAG,
  mulm: '',
  stalk: '',
};

// Each material has another one, `open`, that leaves the watched shrimp free.
export function plantMaterials(samples) {
  const make = (k, giveWay, own = {}) => {
    const look = { side: THREE.DoubleSide, alphaToCoverage: giveWay > 0 };
    const m = aquatic(
        // So many strips lie over each other that only a simple light keeps the frame short.
        own.early ? new THREE.MeshLambertMaterial(look) : new THREE.MeshStandardMaterial({ ...look, roughness: k === 'crypt' ? 0.36 : k in MOSS_FRAG ? 0.75 : 0.48, envMapIntensity: 0.35 }),
        {
          sway: true,
          trans: { crypt: 0.28, stalk: 0.15, ludwigia: 0.34, mulm: 0.1 }[k] ?? 0.42,
          vertPars: `varying vec2 vUvL; ${own.vary ?? ''}`,
          extraVert: `vUvL = uv; ${own.vert ?? ''}`,
          extraFrag: `{ ${own.frag ?? FRAG[k]} }`,
          giveWay,
        },
      ),
      f = m.onBeforeCompile;
    m.onBeforeCompile = (s) => {
      f(s);
      Object.assign(s.uniforms, own.uniforms);
      s.fragmentShader = s.fragmentShader.replace(
        'varying float vTip;',
        `varying float vTip; varying vec2 vUvL; ${own.vary ?? ''} ${own.pars ?? ''}`,
      ).replace('#include <map_fragment>', own.early ?? '#include <map_fragment>');
    };
    return m;
  };
  const out = {};
  // All moss shares one.
  for (const k in FRAG) out[k] = (k in MOSS_FRAG && out.under) || Object.assign(make(k, null), { open: make(k, samples) });
  out.strips = make('strips', samples, STRIP(samples));
  out.under.strips = out.strips;
  return out;
}

// Stem groups as composed for a 60 cm tank: centre, spread, stems, height as a share of the water column, species.
const GROUPS = [
  [-2.35, -0.95, 0.52, 0.32, 50, 0.92, 'rotala'],
  [-1.45, -1.12, 0.46, 0.24, 34, 0.76, 'rotala'],
  [2.42, -0.98, 0.44, 0.34, 17, 0.85, 'hygrophila'],
  [1.6, -1.12, 0.38, 0.22, 15, 0.6, 'ludwigia'],
  [-2.7, -0.2, 0.2, 0.3, 10, 0.52, 'ludwigia'],
  [2.74, -0.12, 0.18, 0.28, 15, 0.42, 'rotala'],
];
// A few stems between the rocks of a lake.
const LAKE_GROUPS = [
  [-0.2, -1, 0.3, 0.16, 26, 0.62, 'hygrophila'],
  [0.95, -1.05, 0.18, 0.12, 16, 0.42, 'rotala'],
  [-1.85, 0.12, 0.12, 0.1, 12, 0.3, 'rotala'],
];
// Cryptocoryne: place, leaf length, brown form. The first ones are drawn in the smallest tanks too.
const CRYPTS = [
  [-0.42, -0.62, 1.1, false],
  [1.05, -0.52, 1.05, true],
  [2.42, 0.42, 0.84, true],
  [0.38, -0.88, 1.2, false],
  [-2.42, 0.52, 0.78, true],
  [1.25, 0.18, 0.66, false],
  [0.7, -0.16, 0.7, true],
  [2.02, -0.55, 0.92, false],
  [-0.05, -1.14, 1.2, false],
];
const TUFTS = 900;

// Leaf gap along the stem, leaves at a joint, turn between joints, spread, stem radius and colour.
const STEMS = {
  rotala: { gap: 0.07, n: 3, turn: PI / 3, tilt: 1.25, r: 0.0085, stem: [0.34, 0.11, 0.1] },
  ludwigia: { gap: 0.165, n: 2, turn: PI / 2, tilt: 1.12, r: 0.0125, stem: [0.34, 0.075, 0.045] },
  hygrophila: { gap: 0.2, n: 2, turn: PI / 2, tilt: 1.02, r: 0.0125, stem: [0.17, 0.24, 0.06] },
};
// Leaf colour from the shaded base to the lit tip.
const LEAF = {
  rotala: (c, lit) =>
    c.setRGB(mix(0.06, 0.46, pow(lit, 1.7)), mix(0.165, 0.115, pow(lit, 1.5)), mix(0.022, 0.065, lit)),
  ludwigia: (c, lit) => c.setRGB(mix(0.085, 0.3, lit), mix(0.125, 0.075, lit), mix(0.022, 0.028, lit)),
  hygrophila: (c, lit) => c.setRGB(mix(0.06, 0.2, lit), mix(0.185, 0.36, lit), mix(0.016, 0.03, lit)),
};

const up = new V3(0, 1, 0);
const across = new V3(1, 0, 0);
const o = new THREE.Object3D();
const q = new THREE.Quaternion();
const turn = new THREE.Matrix4();
const c = new THREE.Color();
const yellow = new THREE.Color(0.36, 0.27, 0.06);
const brown = new THREE.Color(0.13, 0.085, 0.035);

// Turn a leaf's colour with the guild's health: green above 0.7, yellow below, brown when dying.
function ail(color, health, r) {
  const k = clamp((0.72 - health) * 1.9 + (r - 0.5) * 0.35 * (health < 0.76 ? 1 : 0));
  color.lerp(yellow, min(1, k * 1.25));
  if (k > 0.6) color.lerp(brown, min(1, (k - 0.6) * 2.4));
}

// How far a guild has grown from its share of the crowding biomass. Tanks start near 0.12 and a
// thriving one reaches about 0.25 in a year, which the composition treats as full.
const height = (share) => (1 - exp(-5 * share)) / 0.71;
const fullness = (share) => (1 - exp(-6 * share)) / 0.78;

// What falls into the lawn hangs in its blades this high.
const HOLD = 0.17;
const CHUNKS = 4;
// Crumbs and what lies under the moss are too low for a shadow.
const low = (kind) => kind === 'mulm' || kind === 'under';
const chunksOf = (kind) => (low(kind) ? 1 : CHUNKS);

// The leaves of one kind in one slice of the tank, while they are being placed.
class Leaves {
  constructor() {
    this.n = 0;
    this.room = 0;
    this.reserve(64);
  }
  reserve(room) {
    const grown = (old, size) => {
      const next = new Float32Array(room * size);
      if (old) next.set(old);
      return next;
    };
    this.matrix = grown(this.matrix, 16);
    this.color = grown(this.color, 3);
    this.root = grown(this.root, 4);
    this.room = room;
  }
  add(matrix, color, root) {
    if (this.n === this.room) this.reserve(this.room * 2);
    matrix.toArray(this.matrix, this.n * 16);
    color.toArray(this.color, this.n * 3);
    this.root.set(root, this.n * 4);
    this.n++;
  }
}

export class Planting {
  constructor({ box, fit, ground, rocky, seed, moss, few, group, shapes, materials, swaps }) {
    Object.assign(this, { box, fit, ground, group, shapes, materials, swaps });
    this.meshes = new Map();
    this.tips = [];
    this.blades = new Blades([], ground, shapes.crypt[0]);
    this.drawn = { stems: 0, crypts: 0, tufts: 0, fronds: 0, leaves: 0 };
    this.moss = new Moss({ box, fit, ground, seed, kind: moss, few });
    this.layOut(seed, rocky ? LAKE_GROUPS : GROUPS);
  }

  // Every plant that could ever stand here, in the order in which they appear.
  layOut(seed, groups) {
    const { box, fit, ground } = this;
    const area = (box.w * box.d) / 18;
    const r = rng(seed ^ 404);
    const wall = [box.w / 2 - 0.12, box.d / 2 - 0.1];
    this.stems = groups.map(([cx, cz, sx, sz, n, tall, species], g) => {
      const total = max(2, n * area);
      const list = [];
      for (let i = 0; i < total * 1.35; i++) {
        const a = r() * TAU;
        const k = sqrt(((i * 0.618) % 1) * 0.98 + r() * 0.02);
        const x = clamp(fit.x(cx + cos(a) * k * sx), -wall[0], wall[0]);
        const z = clamp(fit.z(cz + sin(a) * k * sz), -wall[1], wall[1] - 0.1);
        const reach = tall * (1.08 - 0.4 * k * k) * r.r(0.82, 1.08);
        const lean = [r.r(-0.1, 0.1) - 0.03 * Math.sign(fit.x(cx)), r.r(-0.02, 0.12)];
        const y = ground.soil(x, z);
        if (ground.onStone(x, z) || ground.solid(x, y + 0.1, z) < 0.02) continue;
        list.push({ x, y, z, reach, lean, seed: g * 1000 + i });
      }
      return { species, total, list };
    });
    const spots = CRYPTS.slice(0, clamp(ceil(9 * pow(area, 0.8)), 2, 9));
    this.crypts = spots.map(([x0, z0, size, isBrown], i) => {
      const [x, z] = [fit.x(x0), fit.z(z0)];
      return { x, y: ground.soil(x, z) - 0.02, z, size: min(size, fit.column * 0.75), isBrown, seed: i };
    });
    // Lawn of small tufts in front, linked by runners.
    this.tufts = [];
    let last = null;
    for (let i = 0; i < TUFTS * area * 1.25; i++) {
      const x = r.r(-wall[0], wall[0]);
      const z = r.r(-0.18, 0.47) * box.d;
      const [u, v] = [((x / box.w) * 6) / fit.flip, (z / box.d) * 3];
      const edge = 0.15 + 0.45 * sin(u * 1.1 + 0.6) - 0.25;
      if (v < edge || r() > 0.87 + 0.5 * noise(x * 1.3, z * 1.3, 8) || ground.onStone(x, z)) continue;
      const at = new V3(x, ground.soil(x, z) + 0.004, z);
      const size = min(r.r(0.19, 0.36) * mix(1.12, 0.8, smooth(0, 1.4, v)), fit.column * 0.6);
      this.tufts.push({ at, size, seed: i, runner: last && last.distanceTo(at) < 0.4 ? last : null });
      last = at;
    }
  }

  // Whether leaves stand between an animal at `p` and an eye `far` in front of it.
  hides(p, far) {
    const near = ({ x, y, z }, wide, tall) =>
      abs(x - p.x) < wide && z > p.z - 0.12 && z < p.z + 0.63 * far && y > p.y - tall;
    return (
      this.tufts.slice(0, this.drawn.tufts).some(({ at }) => near(at, 0.32, 0.35)) ||
      (this.drawn.crypts > 0 && this.crypts.some((plant) => near(plant, 0.5, 0.8 * plant.size))) ||
      (this.drawn.stems > 0 && p.z < -0.15 * this.box.d)
    );
  }

  // How far above the bed the low leaves around `p`, or the moss on a stone, hold something light.
  holds(p) {
    const near = ({ at }) => hypot(at.x - p.x, at.z - p.z) < 0.3;
    return max(this.tufts.slice(0, this.drawn.tufts).some(near) ? HOLD : 0, this.ground.onStone(p.x, p.z) ? this.moss.depth(p, up) / 2 : 0);
  }

  // Place every leaf for the given guilds, pausing often so that a caller can
  // spread the work over frames. The picture changes only once it is done.
  *grow({ stems, rosettes, moss }) {
    const leaves = new Map();
    const tips = [];
    const blades = [];
    const drawn = { stems: 0, crypts: 0, tufts: 0, fronds: 0, leaves: 0 };
    const put = (kind, root) => {
      o.updateMatrix();
      const chunk = clamp(floor((root[0] / this.box.w + 0.5) * chunksOf(kind)), 0, chunksOf(kind) - 1);
      const key = `${kind} ${chunk}`;
      if (!leaves.has(key)) leaves.set(key, new Leaves());
      leaves.get(key).add(o.matrix, c, root);
      drawn.leaves++;
    };
    if (stems) {
      for (const { species, total, list } of this.stems) {
        const count = total * fullness(stems.share);
        for (let i = 0; i < min(count, list.length); i++) {
          // New stems start as short cuttings.
          const age = smooth(-0.3, 5, count - i);
          const plant = list[i];
          const tallest = this.box.fill - plant.y - 0.1;
          const grown = min(plant.reach * this.fit.column * height(stems.share) * age, tallest);
          // While the guild lives, a cutting of it stands in each group.
          const h = i ? grown : max(grown, 0.16);
          if (h < 0.1) continue;
          drawn.stems++;
          this.stem(put, species, plant, h, stems.health, tips);
          if (i % 4 === 3) yield;
        }
        yield;
      }
    }
    if (rosettes) {
      const grown = fullness(rosettes.share);
      for (const plant of this.crypts) {
        this.crypt(put, plant, grown, rosettes.health, blades);
        drawn.crypts++;
        yield;
      }
      const count = (this.tufts.length / 1.25) * grown;
      for (let i = 0; i < min(count, this.tufts.length); i++) {
        const size = mix(0.45, 1, clamp((count - i) / 40)) * mix(0.6, 1.05, min(1, grown));
        this.tuft(put, this.tufts[i], size, rosettes.health);
        drawn.tufts++;
        if (i % 24 === 23) yield;
      }
    }
    const tuft = (kind, at, axes, size, colour, { luck, az }) => {
      o.position.copy(at);
      o.quaternion.setFromRotationMatrix(turn.makeBasis(...axes));
      o.scale.setScalar(size);
      c.setRGB(...colour);
      if (kind !== 'mulm') {
        ail(c, moss.health, luck);
        // Sick moss lets less light through.
        c.multiplyScalar(mix(0.5, 1, smooth(0.3, 0.7, moss.health)));
      }
      put(kind, [at.x, at.y - 0.12, at.z, az]);
    };
    const { fronds, cushion } = moss ? yield* this.moss.grow(moss.share, tuft) : { fronds: 0 };
    drawn.fronds = fronds;
    yield;
    this.show(leaves);
    this.moss.place(cushion);
    this.tips = tips;
    this.blades = new Blades(blades, this.ground, this.shapes.crypt[0]);
    this.drawn = drawn;
  }

  rod(put, a, b, radius, root) {
    o.position.copy(a);
    o.quaternion.setFromUnitVectors(up, b.clone().sub(a).normalize());
    o.scale.set(radius, a.distanceTo(b) * 1.02, radius);
    put('stalk', root);
  }

  // Joints keep their place as the stem grows, so only the tip moves.
  stem(put, species, { x, y, z, lean, seed }, h, health, tips) {
    const S = STEMS[species];
    const r = rng(seed * 7919 + 13);
    const ph = r() * TAU;
    const root = [x, y, z, ph * 0.2];
    const at = (e) => {
      const t = e / 2.2;
      return new V3(
        x + lean[0] * t * e + 0.03 * sin(t * 4 + ph),
        y + e,
        z + lean[1] * t * e + 0.03 * cos(t * 3.4 + ph),
      );
    };
    const parts = max(1, ceil(h / 0.42));
    for (let j = 0; j < parts; j++) {
      c.setRGB(...S.stem);
      ail(c, health, 0.5);
      const [a, b] = [(j * h) / parts, ((j + 1) * h) / parts];
      this.rod(put, at(a), at(b), S.r * mix(1.15, 0.8, a / 2.4), root);
    }
    const n = max(2, floor(h / S.gap));
    const whorl = species === 'rotala' && r() < 0.35 ? 2 : S.n;
    for (let j = 1; j <= n + 2; j++) {
      const over = max(0, j - n);
      const e = over ? h : j * S.gap;
      const t = e / h;
      const top = smooth(h - 0.42, h, e);
      const p = at(e);
      p.y += over * 0.012;
      const size = mix(mix(0.62, 1, smooth(0, 0.6, e)), 0.62, top) * (1 - over * 0.28);
      const lit = smooth(0.3, 1, t) * smooth(0.3, 1.4, h);
      for (let l = 0; l < whorl; l++) {
        const az = (l / whorl) * TAU + j * (whorl === 2 ? PI / 2 : S.turn) + ph + r.r(-0.12, 0.12);
        const tilt = mix(S.tilt, 0.42, top) - over * 0.13 + r.r(-0.13, 0.13);
        const bright = r.r(0.82, 1.14);
        const scale = size * r.r(0.88, 1.1);
        const luck = r();
        // A starved stem drops its lower leaves first.
        if (luck < (0.55 - health) * 1.6 * (1.3 - t)) continue;
        o.position.copy(p);
        o.quaternion.setFromAxisAngle(up, az).multiply(q.setFromAxisAngle(across, tilt));
        o.scale.setScalar(scale);
        LEAF[species](c, lit).multiplyScalar(bright);
        ail(c, health, mix(1, luck, t));
        put(species, root);
      }
    }
    if (r() < 0.6) tips.push(at(h));
  }

  crypt(put, { x, y, z, size, isBrown, seed }, grown, health, blades) {
    const r = rng(seed * 31 + 5);
    const n = round(mix(5, 18, min(1, grown)));
    const root = [x, y, z, 0];
    for (let i = 0; i < n; i++) {
      const k = i / 18;
      const az = i * 2.39996 + r.r(-0.2, 0.2);
      const tilt = mix(0.92, 0.06, pow(i / n, 0.8)) + r.r(-0.08, 0.08);
      const length = size * mix(0.9, 0.6, k) * mix(0.35, 1, min(1.15, grown)) * r.r(0.85, 1.1);
      const bright = r.r(0.78, 1.14);
      const width = r.r(0.95, 1.15);
      const luck = r();
      if (luck < (0.4 - health) * 1.5) continue;
      o.position.set(x + sin(az) * 0.025, y, z + cos(az) * 0.025);
      o.quaternion.setFromAxisAngle(up, az).multiply(q.setFromAxisAngle(across, tilt));
      o.scale.set(length * width, length, length);
      if (isBrown) c.setRGB(mix(0.15, 0.21, k), mix(0.082, 0.085, k), 0.03);
      else c.setRGB(mix(0.05, 0.085, k), mix(0.15, 0.195, k), 0.026);
      c.multiplyScalar(bright);
      ail(c, health, luck * mix(0.6, 1.2, 1 - k));
      put('crypt', root);
      // Shrimp stand on those that lean out from the middle.
      if (tilt > 0.3) blades.push({ key: seed * 32 + i, at: o.position.clone(), turn: o.quaternion.clone(), len: length, wide: 0.2 * length * width, root });
    }
  }

  tuft(put, { at, size, seed, runner }, scale, health) {
    const r = rng(seed * 17 + 3);
    const root = [at.x, at.y - 0.014, at.z, 0];
    for (let j = 0; j < 8; j++) {
      const az = j * 2.4 + r() * 1.2;
      const tilt = r.r(0.06, 0.62);
      const length = size * scale * r.r(0.7, 1.15);
      const bright = r.r(0.75, 1.2);
      o.position.set(...root);
      o.quaternion.setFromAxisAngle(up, az).multiply(q.setFromAxisAngle(across, tilt));
      o.scale.set(max(0.45, length * 1.6), length, length);
      c.setRGB(0.095, 0.215, 0.024).multiplyScalar(bright);
      ail(c, health, r());
      put('tenellum', root);
    }
    if (runner) {
      c.setRGB(0.2, 0.27, 0.09);
      this.rod(put, new V3(...root).add(new V3(0, 0.012, 0)), runner, 0.0045, root);
    }
  }

  show(leaves) {
    for (const [key, entry] of this.meshes) if (!leaves.has(key)) entry.mesh.visible = false;
    for (const [key, list] of leaves) {
      let entry = this.meshes.get(key);
      if (!entry || entry.room < list.n) {
        if (entry) this.drop(entry);
        entry = this.mesh(key, ceil(list.n * 1.35));
        this.meshes.set(key, entry);
      }
      const { mesh, root } = entry;
      mesh.visible = true;
      mesh.count = list.n;
      const fill = (attribute, from, size) => {
        attribute.array.set(from.subarray(0, list.n * size));
        attribute.clearUpdateRanges();
        attribute.addUpdateRange(0, list.n * size);
        attribute.needsUpdate = true;
      };
      fill(mesh.instanceMatrix, list.matrix, 16);
      fill(mesh.instanceColor, list.color, 3);
      fill(root, list.root, 4);
    }
  }

  mesh(key, room) {
    const [kind, chunk] = key.split(' ');
    const root = new THREE.InstancedBufferAttribute(new Float32Array(room * 4), 4);
    const instanced = (shape) => {
      const g = new THREE.BufferGeometry();
      g.setIndex(shape.index);
      for (const name of ['position', 'normal', 'uv']) g.setAttribute(name, shape.attributes[name]);
      g.setAttribute('aRoot', root);
      return g;
    };
    const levels = this.shapes[kind].map(instanced);
    const mesh = new THREE.InstancedMesh(levels[1], this.materials[kind], room);
    mesh.instanceColor = new THREE.InstancedBufferAttribute(new Float32Array(room * 3), 3);
    const { box } = this;
    const width = box.w / chunksOf(kind);
    const centre = new V3((+chunk + 0.5) * width - box.w / 2, box.fill / 2, 0);
    const lawn = kind === 'tenellum';
    if (lawn) centre.y = box.bed;
    const spread = lawn
      ? new V3(width / 2 + 0.3, 1.2, box.d / 2)
      : new V3(width / 2 + 0.6, box.h / 2, box.d / 2);
    mesh.boundingSphere = new THREE.Sphere(centre, spread.length());
    mesh.receiveShadow = true;
    mesh.castShadow = !low(kind);
    this.group.add(mesh);
    const swap = new Swap(
      mesh,
      levels,
      new THREE.Box3().setFromCenterAndSize(centre, spread.multiplyScalar(2)),
    );
    swap.fine = (this.shapes[kind].fine ?? []).map(instanced);
    this.swaps.add(swap);
    return { mesh, root, room, levels, swap };
  }

  drop({ mesh, levels, swap }) {
    this.swaps.delete(swap);
    this.group.remove(mesh);
    for (const g of [...levels, ...swap.fine]) g.dispose();
    mesh.dispose();
  }

  dispose() {
    for (const entry of this.meshes.values()) this.drop(entry);
    this.meshes.clear();
  }
}
