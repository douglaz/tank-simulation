// Stones and driftwood, composed in a 60 × 30 × 36 cm tank and fitted to any other.
import * as THREE from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';
import { V3, clamp, mix, smooth, rng, fbm, ridge, aquatic, normalTex, tube, tint } from './kit.js';
import { paintStone, stoneGeo, stoneMaterial } from './stones.js';
const { sin, cos, abs, min, max, pow } = Math;

// Bed height and water level of the tank the layouts were drawn in.
const BED = 0.56;
const FILL = 3.24;

// Turns the composed layout into this tank: `flip` mirrors it left to right.
export function fitter(box, flip) {
  const column = (box.fill - box.bed) / (FILL - BED);
  return {
    x: (x) => (flip * x * box.w) / 6,
    y: (y) => box.bed + (y - BED) * column,
    z: (z) => (z * box.d) / 3,
    // Stones and trunks keep their shape, so they follow the tightest side.
    size: clamp(min(box.w / 6, box.d / 3, mix(column, 1, 0.3)), 0.12, 2.2),
    column: box.fill - box.bed,
    flip,
  };
}

// x, z, half sizes, shape, turn.
const STONES = [
  [-1.28, -0.02, 0.72, 0.66, 0.52, 21, 0.3],
  [-0.52, 0.28, 0.4, 0.33, 0.34, 5, 1.1],
  [-1.98, 0.34, 0.36, 0.3, 0.32, 8, 2.2],
  [-0.02, -0.12, 0.27, 0.24, 0.24, 13, 0.4],
  [1.62, -0.12, 0.4, 0.37, 0.33, 34, 1.9],
  [2.08, 0.2, 0.22, 0.18, 0.2, 55, 0.7],
  [-1.42, 0.62, 0.17, 0.12, 0.15, 77, 0.2],
  [0.42, 0.42, 0.13, 0.09, 0.12, 90, 2],
];

// The floor of a rocky lake: heaps at both sides, boulders between and open gravel in front.
// The last number lifts a stone onto those before it.
const LAKE = [
  [-2.15, -0.6, 0.95, 0.72, 0.68, 21, 0.3, 0],
  [-1.15, -0.8, 0.72, 0.5, 0.52, 34, 1.4, 0],
  [-2.45, 0.2, 0.56, 0.3, 0.42, 8, 2.2, 0],
  [-1.75, -0.7, 0.62, 0.34, 0.46, 5, 0.9, 1],
  [-1.3, 0.05, 0.46, 0.26, 0.36, 13, 0.4, 0],
  [-2.45, -0.45, 0.4, 0.22, 0.3, 55, 1.2, 1],
  [-0.7, -0.4, 0.34, 0.2, 0.28, 77, 1.7, 0],
  [2.3, -0.65, 0.74, 0.54, 0.6, 13, 1.9, 0],
  [1.5, -0.9, 0.6, 0.36, 0.44, 21, 2.6, 0],
  [2.55, 0.12, 0.46, 0.26, 0.38, 5, 0.6, 0],
  [2.15, -0.75, 0.5, 0.26, 0.4, 8, 2.9, 1],
  [1.55, -0.15, 0.4, 0.22, 0.3, 34, 0.7, 0],
  [0.55, -0.7, 0.36, 0.2, 0.28, 55, 0.2, 0],
  [-0.75, 0.45, 0.2, 0.14, 0.18, 77, 0.2, 0],
  [0.35, 0.35, 0.15, 0.1, 0.14, 90, 2, 0],
  [1.05, 0.55, 0.22, 0.15, 0.2, 13, 1.1, 0],
  [2.1, 0.7, 0.17, 0.12, 0.15, 5, 2.3, 0],
  [-1.95, 0.8, 0.19, 0.13, 0.17, 8, 0.5, 0],
];

const shapes = new Map();
function shape(type, seed, low) {
  const key = `${type} ${seed} ${low}`;
  if (!shapes.has(key)) shapes.set(key, stoneGeo(type, seed, low));
  return shapes.get(key);
}

const stoneMaterials = {};

export function buildStones(type, ground, fit, seed, low, rocky) {
  const group = new THREE.Group();
  const material = (stoneMaterials[type] ??= stoneMaterial(type));
  const turn = rng(seed ^ 0x51);
  for (const [x0, z0, sx, sy, sz, form, rot, onto] of rocky ? LAKE : STONES) {
    const x = fit.x(x0 + turn.r(-0.06, 0.06));
    const z = fit.z(z0 + turn.r(-0.05, 0.05));
    const { g, shade } = shape(type, form, low || sx < 0.3);
    const stone = g.clone();
    // Tumbled, so that the few shapes do not repeat.
    if (rocky) stone.rotateX(form * 1.7).rotateZ(rot * 2.3);
    stone.rotateY(rot + turn.r(-0.5, 0.5));
    const k = fit.size;
    stone.scale(sx * k, sy * k * (type === 'ryuoh' ? 1.12 : 1), sz * k);
    const foot = onto ? ground.floor(x, z) - sy * k * 0.3 : ground.soil(x, z);
    stone.translate(x, foot + sy * k * 0.42, z);
    stone.computeVertexNormals();
    paintStone(type, stone, shade, form, ground.soil);
    ground.addStone(stone);
    const mesh = new THREE.Mesh(stone, material);
    mesh.castShadow = mesh.receiveShadow = true;
    group.add(mesh);
  }
  return group;
}

const TRUNKS = [
  // points, radius at both ends, shape, twigs
  [
    [
      [-1.75, 0.72, -0.35],
      [-1.15, 1.18, -0.2],
      [-0.45, 1.52, -0.08],
      [0.35, 1.98, -0.02],
      [1.05, 2.18, 0.12],
      [1.75, 2.62, 0.16],
    ],
    0.2,
    0.045,
    3,
    5,
  ],
  [
    [
      [-1.35, 0.95, -0.25],
      [-1.42, 1.6, -0.42],
      [-1.05, 2.25, -0.5],
      [-0.95, 2.85, -0.3],
      [-0.55, 3.42, -0.22],
    ],
    0.15,
    0.04,
    9,
    3,
  ],
  [
    [
      [-1.35, 0.95, -0.2],
      [-0.75, 1.28, 0],
      [-0.15, 1.26, 0.3],
      [0.5, 1.02, 0.5],
      [1.05, 0.74, 0.55],
      [1.5, 0.5, 0.62],
    ],
    0.11,
    0.035,
    14,
    3,
  ],
  [
    [
      [-1.5, 1.0, -0.1],
      [-2.0, 1.32, 0.12],
      [-2.4, 1.72, 0.22],
      [-2.62, 2.15, 0.1],
    ],
    0.095,
    0.025,
    19,
    2,
  ],
];

let woodMaterial;

// Returns the driftwood and the places on top of it where a shrimp can stand.
export function buildWood(ground, fit, low, samples) {
  const { box } = ground;
  const geometries = [];
  const perches = [];
  const roof = box.fill - 0.12;
  const wall = box.d / 2 - 0.15;
  const ray = new THREE.Raycaster();

  function branch(points, r0, r1, seed, twigs, depth) {
    const r = rng(seed);
    const butt = seed === 3 ? 1 : 0.3;
    const radius = (t) =>
      mix(r0, r1, pow(t, 0.8)) * (1 + 0.13 * sin(t * 9 + seed)) * mix(butt, 1, smooth(0, 0.16, t));
    const bark = (l, a, q) =>
      0.22 * (ridge(cos(a) * 1.4 + seed, l * 0.9, sin(a) * 1.4, 3) - 0.55) +
      0.1 * sin(a * 3 + l * 2.2 + seed) +
      (q > 0.09 ? 0.16 * pow(clamp(cos(a * 2 + l * 1.3)), 3) : 0);
    const g = tube(points, radius, r0 > 0.09 ? (low ? 14 : 22) : 9, bark);
    tint(g, (c, x, y, z) => {
      const k = clamp(0.5 + fbm(x * 5, y * 5, z * 5 + seed, 4) * 1.2);
      c.setRGB(mix(0.06, 0.24, k), mix(0.024, 0.105, k), mix(0.008, 0.036, k));
    });
    geometries.push(g);
    ground.addWood(g);
    const curve = new THREE.CatmullRomCurve3(points, false, 'centripetal');
    const probe = new THREE.Mesh(g);
    for (let i = 2; i <= 30; i++) {
      const t = i / 31;
      const p = curve.getPointAt(t);
      const along = curve.getTangentAt(t);
      if (p.y > box.fill - 0.25 || abs(along.y) > 0.8 || radius(t) < 0.03) continue;
      // The bark is uneven, so look for its surface from just above.
      const n = new V3(0, 1, 0).addScaledVector(along, -along.y).normalize();
      ray.set(p.addScaledVector(n, radius(t) * 3), n.clone().negate());
      const [hit] = ray.intersectObject(probe);
      if (hit) perches.push({ p: hit.point, along, n });
    }
    for (let i = 0; i < twigs; i++) {
      const t = r.r(0.3, 0.92);
      const from = curve.getPointAt(t);
      const d = curve
        .getTangentAt(t)
        .multiplyScalar(r.r(0.5, 0.9))
        .add(new V3(fit.flip * r.r(-0.7, 0.7), r.r(-0.05, 0.95), r.r(-0.55, 0.75)))
        .normalize();
      const length = r.r(0.45, 1.0) * (depth ? 0.55 : 1) * fit.size;
      const twig = [from];
      let c = from;
      for (let j = 1; j <= 4; j++) {
        d.add(new V3(fit.flip * r.r(-0.35, 0.35), r.r(-0.22, 0.3), r.r(-0.3, 0.3))).normalize();
        c = c.clone().addScaledVector(d, length / 4);
        c.y = min(c.y, max(from.y, roof));
        c.z = clamp(c.z, -wall, wall);
        c.x = clamp(c.x, 0.15 - box.w / 2, box.w / 2 - 0.15);
        twig.push(c);
      }
      const thick = radius(t) * r.r(0.38, 0.6);
      branch(twig, thick, thick * 0.22, seed * 7 + i, depth ? 0 : 2, depth + 1);
    }
  }
  for (const [points, r0, r1, seed, twigs] of TRUNKS) {
    const fitted = points.map(([x, y, z]) => new V3(fit.x(x), fit.y(y), fit.z(z)));
    branch(fitted, r0 * fit.size, r1 * fit.size, seed, low ? min(twigs, 2) : twigs, 0);
  }

  if (!woodMaterial) {
    const normalMap = normalTex(
      256,
      (u, v) =>
        ridge(u * 9 + fbm(v * 3, u * 2, 1) * 1.2, v * 1.6, 4, 4) * 1.1 + fbm(u * 22, v * 6, 2, 2) * 0.3,
      6,
      [1, 1.1],
    );
    const make = (giveWay) =>
      aquatic(
        new THREE.MeshStandardMaterial({
          vertexColors: true,
          roughness: 0.82,
          normalMap,
          normalScale: new THREE.Vector2(1.1, 1.1),
          envMapIntensity: 0.35,
          alphaToCoverage: giveWay > 0,
        }),
        { giveWay },
      );
    woodMaterial = Object.assign(make(null), { open: make(samples) });
  }
  const mesh = new THREE.Mesh(mergeGeometries(geometries), woodMaterial);
  mesh.castShadow = mesh.receiveShadow = true;
  return { mesh, perches };
}
