// The bed: a smooth body with loose grains on top and against the front glass.
import * as THREE from 'three';
import { mergeVertices } from 'three/addons/utils/BufferGeometryUtils.js';
import { aquatic, canvasTex, clamp, fbm, mix, rng } from './kit.js';
import { Swap } from './swap.js';
const { PI, floor, min, pow } = Math;

// Grain radius, two ends of the colour range, grains per 18 square units, roundness, and how much light
// is left between the grains.
const KINDS = {
  ActivePlanted: { r: [0.017, 0.034], from: [0.03, 0.018, 0.011], to: [0.125, 0.073, 0.044], n: 15000 },
  CoarsePorous: { r: [0.036, 0.064], from: [0.05, 0.026, 0.02], to: [0.2, 0.105, 0.075], n: 6500 },
  InertGravel: { r: [0.024, 0.046], from: [0.1, 0.085, 0.07], to: [0.46, 0.41, 0.34], n: 10000, round: true },
  // The same inert gravel in black basalt, sold for shrimp in finer grains.
  DarkGravel: {
    r: [0.012, 0.022],
    from: [0.012, 0.012, 0.013],
    to: [0.075, 0.072, 0.07],
    n: 18000,
    round: true,
    gap: 0.12,
  },
  InertSand: { r: [0.004, 0.009], from: [0.3, 0.235, 0.155], to: [0.52, 0.43, 0.31], n: 15000, round: true },
};
const CHUNKS = 3;
// The bed is drawn in cells, along and across, so that a close-up draws only those in sight.
const CELLS = [9, 4];

const materials = {};
function materialsFor(kind) {
  return (materials[kind] ??= (() => {
    const { from, to, round, gap = 1 } = KINDS[kind];
    const srgb = (x) => 255 * pow(x, 1 / 2.2);
    const speckle = canvasTex(
      128,
      (u, v) => {
        const k = clamp(0.35 + fbm(u * 40, v * 40, 2, 2) * 1.1);
        return from.map((low, i) => srgb(gap * mix(low, to[i], k * 0.8)));
      },
      { srgb: true, repeat: [1.7, 1.7] },
    );
    return {
      body: aquatic(
        new THREE.MeshStandardMaterial({
          map: speckle,
          roughness: 1,
          envMapIntensity: 0.15,
          side: THREE.DoubleSide,
        }),
      ),
      grain: aquatic(
        new THREE.MeshStandardMaterial({ roughness: round ? 0.7 : 0.92, envMapIntensity: 0.25 }),
      ),
    };
  })());
}

const pebble = (detail) => {
  const g = new THREE.IcosahedronGeometry(1, detail).deleteAttribute('uv').deleteAttribute('normal');
  const merged = mergeVertices(g);
  merged.computeVertexNormals();
  return merged;
};
const flake = mergeVertices(
  new THREE.OctahedronGeometry(1.1).deleteAttribute('uv').deleteAttribute('normal'),
);
flake.computeVertexNormals();
const FINE = [pebble(3), pebble(2)];
const SHAPES = { round: [pebble(1), pebble(0), flake], rough: [pebble(0), flake, flake] };

export function buildSubstrate(kind, box, soil, seed, density, swaps) {
  const group = new THREE.Group();
  if (!kind || box.bed < 0.02) return group;
  const { w, d } = box;
  const look = KINDS[kind];
  const { body, grain } = materialsFor(kind);
  const under = -look.r[1] * 0.9;

  const top = new THREE.PlaneGeometry(w, d - 0.06, 90, 45).rotateX(-PI / 2);
  const P = top.attributes.position;
  const uv = top.attributes.uv;
  for (let i = 0; i < P.count; i++) {
    P.setY(i, soil(P.getX(i), P.getZ(i)) + under);
    uv.setXY(i, P.getX(i), P.getZ(i));
  }
  top.computeVertexNormals();
  const add = (geometry) => {
    const mesh = new THREE.Mesh(geometry, body);
    mesh.receiveShadow = true;
    group.add(mesh);
    return mesh;
  };
  add(top);
  // The cut faces behind the front and side glass.
  const cut = (length, height) => {
    const s = new THREE.Shape().moveTo(-length / 2, 0);
    for (let i = 0; i <= 60; i++) {
      const a = length * (i / 60 - 0.5);
      s.lineTo(a, Math.max(0, height(a) + under));
    }
    return add(new THREE.ShapeGeometry(s.lineTo(length / 2, 0)));
  };
  cut(w, (x) => soil(x, d / 2)).position.z = d / 2 - 0.03;
  for (const x of [-1, 1]) {
    const face = cut(d, (z) => soil((x * w) / 2, -z));
    face.rotation.y = PI / 2;
    face.position.x = x * (w / 2 - 0.01);
  }

  const r = rng(seed ^ 0x9e1);
  const n = min(18000, floor((look.n * density * (w * d)) / 18));
  const shapes = SHAPES[look.round ? 'round' : 'rough'];
  const o = new THREE.Object3D();
  const c = new THREE.Color();
  const cells = Array.from({ length: CELLS[0] * CELLS[1] }, () => []);
  const cellOf = (at, size, count) => clamp(floor((at / size + 0.5) * count), 0, count - 1);
  for (let chunk = 0; chunk < CHUNKS; chunk++) {
    const each = floor(n / CHUNKS);
    const left = (chunk / CHUNKS - 0.5) * w;
    for (let i = 0; i < each; i++) {
      const s = r.r(...look.r);
      const x = clamp(left + (r() * w) / CHUNKS, 0.02 - w / 2, w / 2 - 0.02);
      let y;
      let z;
      if (i < each * 0.24) {
        z = d / 2 - 0.025 - r() * 0.02;
        y = r.r(0.01, Math.max(0.02, soil(x, d / 2)));
      } else {
        z = d / 2 - 0.02 - pow(r(), 1.35) * (d - 0.04);
        y = soil(x, z) - 0.012 + r() * s * 0.5;
      }
      o.position.set(x, y, z);
      o.scale.set(s * r.r(0.85, 1.2), s * r.r(0.75, 1), s * r.r(0.85, 1.2));
      o.rotation.set(r() * 6, r() * 6, r() * 6);
      o.updateMatrix();
      const k = pow(r(), 1.6);
      const colour = c.setRGB(...look.from.map((low, j) => mix(low, look.to[j], k))).clone();
      cells[cellOf(x, w, CELLS[0]) * CELLS[1] + cellOf(z, d, CELLS[1])].push([o.matrix.clone(), colour]);
    }
  }
  for (const grains of cells.filter((cell) => cell.length)) {
    const mesh = new THREE.InstancedMesh(shapes[0], grain, grains.length);
    const reach = new THREE.Box3();
    grains.forEach(([matrix, colour], i) => {
      mesh.setMatrixAt(i, matrix);
      mesh.setColorAt(i, colour);
      reach.expandByPoint(o.position.setFromMatrixPosition(matrix));
    });
    reach.expandByScalar(look.r[1] * 1.3);
    mesh.boundingSphere = reach.getBoundingSphere(new THREE.Sphere());
    mesh.receiveShadow = true;
    group.add(mesh);
    const swap = new Swap(mesh, shapes, reach);
    // Sand is too small to show its edges.
    if (look.round && kind !== 'InertSand') swap.fine = FINE;
    // Grains are too small to matter in reflections, and cast no shadows.
    swap.hide = true;
    swaps.add(swap);
  }
  return group;
}
