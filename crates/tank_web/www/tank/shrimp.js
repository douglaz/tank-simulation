// Dwarf shrimp built from published proportions. Body along +x, rostrum tip to tail fan = 1 unit, feet at y = 0.
// Neocaridina davidi has outlines from photographs of adult females and males. Every Caridina starts from the
// outline of C. logemanni (Klotz & von Rintelen 2014) and takes its own measures from `SPECIES`.
import * as THREE from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';
import { V3, TAU, clamp, mix, smooth, rng, aquatic } from './kit.js';
import { SPECIES, VARIETIES } from './species.js';
const { sin, cos, PI, abs, min, max, pow, sqrt, floor } = Math;

// Outline by distance from the rostrum tip: [d, back, belly, half width].
const SHAPES = {
  female: {
    rost: [0.105, 0.314, 0, 0.296],
    teeth: 15,
    orbit: 0.112,
    stalk: 0.116,
    car: [
      [0.112, 0.308, 0.246, 0.023],
      [0.128, 0.313, 0.222, 0.033],
      [0.16, 0.318, 0.196, 0.043],
      [0.21, 0.324, 0.166, 0.051],
      [0.27, 0.327, 0.148, 0.056],
      [0.32, 0.325, 0.143, 0.057],
      [0.352, 0.317, 0.15, 0.054],
    ],
    abd: [
      [0.338, 0.405, 0.306, 0.318, 0.05, 0.053, 0.16],
      [0.392, 0.48, 0.317, 0.329, 0.053, 0.054, 0.128],
      [0.47, 0.575, 0.328, 0.328, 0.053, 0.049, 0.138],
      [0.565, 0.652, 0.327, 0.316, 0.048, 0.042, 0.162],
      [0.642, 0.716, 0.315, 0.299, 0.041, 0.034, 0.194],
    ],
    six: [0.708, 0.835, 0.3, 0.272, 0.034, 0.022, 0.215, 0.226],
    tail: [0.828, 0.268, 0.238, 0.14],
  },
  male: {
    rost: [0.105, 0.312, 0, 0.3],
    teeth: 14,
    orbit: 0.112,
    stalk: 0.116,
    car: [
      [0.112, 0.307, 0.246, 0.022],
      [0.128, 0.311, 0.218, 0.03],
      [0.16, 0.315, 0.194, 0.038],
      [0.21, 0.319, 0.17, 0.044],
      [0.27, 0.321, 0.156, 0.048],
      [0.32, 0.32, 0.152, 0.049],
      [0.346, 0.315, 0.156, 0.047],
    ],
    abd: [
      [0.334, 0.4, 0.305, 0.314, 0.043, 0.045, 0.18],
      [0.39, 0.475, 0.313, 0.321, 0.045, 0.046, 0.166],
      [0.466, 0.568, 0.32, 0.317, 0.045, 0.041, 0.174],
      [0.56, 0.645, 0.316, 0.304, 0.04, 0.035, 0.192],
      [0.637, 0.708, 0.303, 0.288, 0.034, 0.029, 0.212],
    ],
    six: [0.7, 0.83, 0.288, 0.264, 0.027, 0.019, 0.218, 0.226],
    tail: [0.824, 0.261, 0.234, 0.142],
  },
  caridina: {
    rost: [0.088, 0.318],
    orbit: 0.098,
    car: [
      [0.098, 0.313, 0.236, 0.026],
      [0.115, 0.321, 0.202, 0.037],
      [0.15, 0.332, 0.172, 0.049],
      [0.2, 0.344, 0.142, 0.059],
      [0.26, 0.352, 0.124, 0.066],
      [0.31, 0.354, 0.118, 0.068],
      [0.348, 0.348, 0.126, 0.065],
    ],
    abd: [
      [0.334, 0.402, 0.334, 0.343, 0.06, 0.063, 0.142],
      [0.388, 0.48, 0.342, 0.347, 0.063, 0.063, 0.106],
      [0.47, 0.572, 0.346, 0.335, 0.062, 0.055, 0.122],
      [0.562, 0.65, 0.334, 0.314, 0.054, 0.046, 0.152],
      [0.64, 0.718, 0.313, 0.292, 0.045, 0.036, 0.186],
    ],
    six: [0.71, 0.838, 0.292, 0.262, 0.034, 0.022, 0.206, 0.216],
    tail: [0.83, 0.258, 0.228, 0.138],
  },
};
const FAN_END = 0.986; // where the outer blades of the tail end in these outlines
const CARAPACE = 0.25; // orbit to hind margin of the Caridina outline

// The outline of one species and sex. `body` in species.js explains the measures.
function outline(sp, kind) {
  const { body } = SPECIES[sp];
  if (!body) return { ...SHAPES[kind], tip: 0, extent: 1 };
  const base = SHAPES.caridina;
  const { hump = 0, rise = -0.15, dip = 0 } = body;
  const male = kind === 'male';
  const deep = (body.deep ?? 1) * (male ? 0.93 : 1);
  const plates = male ? deep * 0.86 : deep;
  const wide = (body.wide ?? 1) * (male ? 0.86 : 1);
  const arch = (d) => hump * Math.exp(-(((d - 0.52) / 0.13) ** 2));
  const [root, high] = base.rost;
  const tip = base.orbit - body.rostrum * CARAPACE;
  const length = root - tip;
  const [s0, , t0, t1, w0, w1, b0, b1] = base.six;
  const s1 = s0 + body.six * CARAPACE;
  const [, y0, y1, fan] = base.tail;
  return {
    ...body,
    even: true,
    orbit: base.orbit,
    stalk: body.stalk * CARAPACE,
    rost: [root, high, tip, high + rise * length],
    dip: dip * length,
    car: base.car.map(([d, back, belly, w]) => {
      const top = back + arch(d);
      return [d, top, top - (back - belly) * deep, w * wide];
    }),
    abd: base.abd.map(([d0, d1, a, b, wa, wb, belly]) => {
      const [front, rear] = [a + arch(d0), b + arch(d1)];
      const under = (front + rear) / 2 - ((a + b) / 2 - belly) * plates;
      return [d0, d1, front, rear, wa * wide, wb * wide, under];
    }),
    six: [s0, s1, t0 + arch(s0), t1, w0 * wide, w1 * wide, t0 + arch(s0) - (t0 - b0) * deep, t1 - (t1 - b1) * deep],
    tail: [s1 - 0.008, y0, y1, fan],
    tip,
    extent: (s1 - 0.004 + fan * 1.1 - tip) / FAN_END,
  };
}

// Skin map layout: body (dorsal to pleura) below V_BODY, then rows for organs, legs, feelers and antennal scales.
const V_BODY = 0.7,
  ROW = { organ: 0.73, leg: 0.8, feel: 0.875, scale: 0.955 };
// Walking legs and antennae use the left half of their row, claws and antennules the right half.
const HALF = [
  [0.004, 0.496],
  [0.504, 1],
];
const U = {
  car: [0.06, 0.36],
  seg: (i) => [0.36 + 0.08 * i, 0.44 + 0.08 * i],
  six: [0.76, 0.88],
  tail: [0.88, 1],
};

function grid(nu, nv, fn) {
  const p = new Float32Array((nu + 1) * (nv + 1) * 3),
    uv = new Float32Array((nu + 1) * (nv + 1) * 2),
    idx = [],
    o = [0, 0, 0, 0, 0];
  for (let i = 0; i <= nu; i++)
    for (let j = 0; j <= nv; j++) {
      const k = i * (nv + 1) + j;
      fn(i / nu, j / nv, o);
      p.set([o[0], o[1], o[2]], k * 3);
      uv.set([o[3], o[4]], k * 2);
      if (i < nu && j < nv) idx.push(k, k + nv + 1, k + 1, k + nv + 1, k + nv + 2, k + 1);
    }
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.BufferAttribute(p, 3));
  g.setAttribute('uv', new THREE.BufferAttribute(uv, 2));
  g.setIndex(idx);
  g.computeVertexNormals();
  return g;
}
const curveAt = (rows, x) => {
  let i = 0;
  while (i < rows.length - 2 && rows[i + 1][0] < x) i++;
  const a = rows[i],
    b = rows[i + 1],
    t = clamp((x - a[0]) / (b[0] - a[0])),
    m = (q) => {
      const p0 = rows[max(0, i - 1)][q],
        p1 = a[q],
        p2 = b[q],
        p3 = rows[min(rows.length - 1, i + 2)][q];
      return p1 + 0.5 * t * (p2 - p0 + t * (2 * p0 - 5 * p1 + 4 * p2 - p3 + t * (3 * (p1 - p2) + p3 - p0)));
    };
  return [m(1), m(2), m(3)];
};
// Cross-section of a shell plate: an arched back, then a flank that hangs down to a free edge.
const section = (q, top, bot, hw, tuck, o) => {
  const p = abs(q),
    s = q < 0 ? -1 : 1,
    R = (top - bot) * 0.44;
  if (p < 0.5) {
    const a = p * PI;
    o[1] = top - R * (1 - cos(a));
    o[2] = s * hw * sin(a);
  } else {
    const t = (p - 0.5) * 2;
    o[1] = mix(top - R, bot, t);
    o[2] = s * hw * (1 - tuck * t * t);
  }
  o[4] = p * V_BODY * 0.995;
};
// Where a point at height `y` lies on the skin map of a plate with a straight lower edge, so that
// lengthwise lines run on over the rounded corners.
const heightUv = (top, bot, y) => {
  const R = (top - bot) * 0.44,
    down = top - y;
  const p = down < R ? Math.acos(1 - down / R) / PI : 0.5 + (down - R) / (top - R - bot) / 2;
  return p * V_BODY * 0.995;
};

// With `empty` it is the shell that the shrimp leaves behind: no organs and no flesh, and `aFront` is 1 on the part before the
// split, the carapace with all that hangs from it.
export function shrimpGeo(sp, kind, low = false, empty = false) {
  const S = outline(sp, kind),
    { eye: eyeR = 0.0185, limb: stout = 1 } = S,
    parts = [],
    X = (d) => 0.5 - d,
    nv = low ? 12 : 20;
  let front = 1;
  // `aThin` is 0 for solid parts, the radius for an eye, and 1 + the share of the tail curl for flat parts.
  const add = (g, part, thin = 0) => {
    const P = g.attributes.position,
      n = P.count,
      a = new Float32Array(n * 4),
      t = new Float32Array(n);
    for (let i = 0; i < n; i++) {
      a.set(typeof part === 'function' ? part(P.getX(i), P.getY(i), P.getZ(i), i) : part, i * 4);
      t[i] = thin === 1 ? 1 + bend(P.getX(i)) : thin;
    }
    g.setAttribute('aPart', new THREE.BufferAttribute(a, 4));
    g.setAttribute('aThin', new THREE.BufferAttribute(t, 1));
    if (empty) g.setAttribute('aFront', new THREE.BufferAttribute(new Float32Array(n).fill(front), 1));
    parts.push(g);
  };
  const bend = (x) => clamp((X(0.42) - x) / 0.5, 0, 1.2);
  const blob = (d, y, rx, ry, rz, u, part, tilt = 0) => {
    const g = new THREE.SphereGeometry(1, 12, 8);
    g.scale(rx, ry, rz);
    g.rotateZ(tilt);
    g.translate(X(d), y, 0);
    const uv = g.attributes.uv;
    for (let i = 0; i < uv.count; i++) uv.setXY(i, u, ROW.organ);
    add(g, part);
  };

  // Inside: stomach, digestive gland, ovary ("saddle"), gut, then the pale muscle around them.
  const top = (d) => curveAt(S.car, d)[0];
  blob(0.165, top(0.165) - 0.045, 0.03, 0.024, 0.022, 0.5, [0, 0, 0, 0]);
  blob(0.235, top(0.235) - 0.085, 0.052, 0.048, 0.036, 0.5, [0, 0, 0, 0], -0.25);
  blob(0.3, top(0.29) - 0.034, 0.05, 0.022, 0.04, 0.3, [7, 0, 0, 0], -0.03);
  blob(0.268, top(0.27) - 0.046, 0.036, 0.024, 0.036, 0.3, [7, 0, 0, 0], -0.5);
  blob(0.345, top(0.33) - 0.03, 0.034, 0.014, 0.03, 0.3, [7, 0, 0, 0], 0.1);
  const backLine = [
    ...S.car.map((r) => [r[0], r[1]]),
    ...S.abd.map((r) => [(r[0] + r[1]) / 2 + 0.01, (r[2] + r[3]) / 2]),
    [S.six[0] + 0.06, (S.six[2] + S.six[3]) / 2],
    [S.six[1], S.six[3]],
  ];
  const line = (d) => {
    let i = 0;
    while (i < backLine.length - 2 && backLine[i + 1][0] < d) i++;
    const a = backLine[i],
      b = backLine[i + 1];
    return mix(a[1], b[1], clamp((d - a[0]) / (b[0] - a[0])));
  };
  add(
    grid(18, 5, (t, v, o) => {
      const d = mix(0.27, S.six[1] - 0.015, t),
        a = v * TAU,
        r = 0.0062;
      o[0] = X(d);
      o[1] = line(d) - 0.022 + cos(a) * r;
      o[2] = sin(a) * r;
      o[3] = 0.7;
      o[4] = ROW.organ;
    }),
    (x) => [0, 0, bend(x), 0],
  );
  const wide = (d) => {
    if (d < 0.345) {
      const c = curveAt(S.car, max(d, S.car[0][0]));
      return [c[2], c[1]];
    }
    for (const a of S.abd)
      if (d <= a[1]) return [mix(a[4], a[5], clamp((d - a[0]) / (a[1] - a[0]))), mix(line(d), a[6], 0.66)];
    const s = S.six,
      t = clamp((d - s[0]) / (s[1] - s[0]));
    return [mix(s[4], s[5], t), mix(s[6], s[7], t)];
  };
  add(
    grid(low ? 18 : 30, 12, (t, v, o) => {
      const d = mix(S.orbit - 0.012, S.six[1] - 0.005, t),
        a = v * TAU,
        [hw, b] = wide(d),
        T = line(d),
        k = smooth(0, 0.08, t) * 0.8 + 0.02,
        m = (T + b) / 2 - 0.003,
        h = (T - b) / 2;
      o[0] = X(d);
      o[1] = m + cos(a) * h * k;
      o[2] = sin(a) * hw * k * (cos(a) < 0 ? 0.86 : 1);
      o[3] = 0.9;
      o[4] = ROW.organ;
    }),
    (x) => [0, 0, bend(x), 0],
  );

  if (empty) for (const g of parts.splice(0)) g.dispose();

  // Carapace, with a free lower edge and a slanted hind margin.
  const C0 = S.car[0][0],
    C1 = S.car[S.car.length - 1][0];
  add(
    grid(low ? 12 : 20, nv, (t, v, o) => {
      const q = v * 2 - 1,
        d = mix(C0, C1, pow(t, 1.15)),
        [T, B, w] = curveAt(S.car, d),
        lip = 1 + 0.035 * smooth(0.9, 1, t);
      section(q, T, B, w * lip, 0.42, o);
      o[0] = X(d) + abs(q) ** 3 * 0.028 * t - 0.012 * (1 - t) * smooth(0.2, 0.7, abs(q));
      o[3] = mix(U.car[0], U.car[1], t);
    }),
    [0, 0, 0, 0],
  );
  // Rostrum: a thin toothed blade running from the carapace crest. `bare` is the unarmed share before the tip.
  {
    const [d0, y0, d1, y1] = S.rost,
      { teeth, under = 0, bare = 0, dip = 0, blade: tall = 1 } = S,
      r0 = d0 + 0.07,
      n = low ? 24 : max(60, Math.ceil((teeth + under) * 3.4)),
      free = (r0 - d0) / (r0 - d1),
      armed = 1 - bare,
      yb = top(r0),
      saw = (x) => 0.0058 * (1 - (x - floor(x)));
    for (const side of [1, -1])
      add(
        grid(n, 2, (t, v, o) => {
          const s = (t - free) / (1 - free),
            y = s < 0 ? mix(yb, y0 + 0.002, t / free) : mix(y0 + 0.002, y1, pow(s, 1.1)) - dip * sin(PI * s),
            h = 0.021 * tall * smooth(0, free, t) * pow(1 - t, 0.55),
            tooth = t > 0.06 && t < 0.93 * armed ? saw((t / armed) * teeth) * smooth(0, 0.15, t) : 0,
            below = under && s > 0.12 && s < 0.9 ? saw(s * under) * 0.8 : 0;
          o[0] = X(mix(r0, d1, t));
          o[1] = y + (v < 0.25 ? tooth : v < 0.75 ? -h * 0.45 : -h * (s < 0 ? 0.4 : 1) - below);
          o[2] = v > 0.25 && v < 0.75 ? side * 0.0035 * (1 - t) : 0;
          o[3] = 0.06 * (1 - t);
          o[4] = 0.06 + v * 0.1;
        }),
        [0, 0, 0, 0],
        1,
      );
  }

  front = 0;
  // Five overlapping plates; the second one is the widest and overlaps both neighbours.
  const plate = (i) => {
    const [d0, d1, t0, t1, w0, w1, bot] = S.abd[i],
      [u0, u1] = U.seg(i);
    add(
      grid(low ? 6 : 10, nv, (t, v, o) => {
        const q = v * 2 - 1,
          p = abs(q),
          T = mix(t0, t1, t) + 0.0045 * sin(PI * t) - 0.004 * (1 - t),
          w = mix(w0, w1, t) * (0.955 + 0.055 * smooth(0, 0.8, t)) * (1 - 0.05 * smooth(0.92, 1, t)),
          e = 2 * t - 1,
          round = 1 - sqrt(max(0, 1 - pow(abs(e), 2.6))),
          B = mix(bot, mix(T, bot, 0.55), round * 0.72);
        section(q, T, B, w, 0.2, o);
        if (S.even) o[4] = heightUv(T, bot, o[1]);
        const flare = i === 1 ? 0.022 : 0.006;
        o[0] = X(mix(d0, d1, t)) + smooth(0.45, 1, p) * (e < 0 ? flare * -e : -0.012 * e - 0.01);
        o[2] *= 1 + (i === 1 ? 0.035 : 0) * smooth(0.4, 0.8, p);
        o[3] = mix(u0 + 0.001, u1 - 0.001, t);
      }),
      (x) => [0, 0, bend(x), 0],
    );
  };
  for (const i of [0, 2, 3, 4, 1]) plate(i);
  {
    const [d0, d1, t0, t1, w0, w1, b0, b1] = S.six;
    add(
      grid(low ? 6 : 9, nv, (t, v, o) => {
        const q = v * 2 - 1,
          d = mix(d0, d1, t);
        section(
          q,
          mix(t0, t1, t) + 0.003 * sin(PI * t),
          mix(b0, b1, t),
          mix(w0, w1, t) * (1 + 0.05 * smooth(0.85, 1, t)),
          0.85,
          o,
        );
        o[0] = X(d) - abs(q) ** 4 * 0.01 * t;
        o[3] = mix(U.six[0], U.six[1], t);
      }),
      (x) => [0, 0, bend(x), 0],
    );
  }

  // The underside, for whoever looks at it through the glass: breast plates between the legs, then a belly in rings.
  const under = (from, to, at, u, part) =>
    add(
      grid(low ? 4 : 8, 6, (t, v, o) => {
        const d = mix(from, to, t),
          q = v * 2 - 1,
          [y, w] = at(d, t);
        o[0] = X(d);
        o[1] = y + 0.01 * q * q;
        o[2] = q * w;
        o[3] = mix(u[0] + 0.002, u[1] - 0.002, t);
        o[4] = V_BODY * (0.9 - 0.2 * (1 - abs(q)));
      }),
      part,
      1,
    );
  const breast = (d, t) => {
    const [, bot, w] = curveAt(S.car, d);
    return [bot + 0.004 + 0.004 * sin(t * 5 * TAU), w * 0.6];
  };
  front = 1;
  under(C0 + 0.03, C1 + 0.02, breast, U.car, [0, 0, 0, 0]);
  front = 0;
  S.abd.forEach(([d0, d1, , , w0, w1, bot], i) =>
    under(d0, d1 + 0.004, (d, t) => [mix(line(d), bot, 0.7) - 0.006 * sin(PI * t), mix(w0, w1, t) * 0.86], U.seg(i), (x) => [0, 0, bend(x), 0]),
  );
  const [t0, t1, , , w0, w1, b0, b1] = S.six;
  under(t0, t1, (d, t) => [mix(b0, b1, t), mix(w0, w1, t) * 0.4], U.six, (x) => [0, 0, bend(x), 0]);

  // Flat parts: telson, uropods, antennal scales, swimmerets.
  const blade = (base, dir, side, len, wid, prof, part, uvf, ribs = 0.25, n = 7) => {
    const D = new V3(...dir).normalize(),
      Z = new V3(...side),
      N = new V3().crossVectors(D, Z).normalize();
    Z.crossVectors(N, D).normalize();
    add(
      grid(n, 4, (t, v, o) => {
        const s = v * 2 - 1,
          w = wid * 0.5 * prof(t),
          c = -abs(s) * w * ribs;
        for (let a = 0; a < 3; a++)
          o[a] = base[a] + D.getComponent(a) * t * len + Z.getComponent(a) * s * w + N.getComponent(a) * c;
        [o[3], o[4]] = uvf(t, s);
      }),
      part,
      1,
    );
  };
  const oval = (t) => pow(max(0.0, sin(PI * pow(clamp(t * 0.985 + 0.03), 0.82))), 0.62),
    tailUv = (z) => (t, s) => [mix(0.885, 0.998, t), V_BODY * (z + 0.12 * s)];
  {
    const [d, y0, y1, L] = S.tail,
      dy = (y1 - y0) / L;
    blade(
      [X(d), y0, 0],
      [-1, dy, 0],
      [0, 0, 1],
      L,
      0.042,
      (t) => mix(1, 0.42, pow(t, 1.2)) * (t > 0.93 ? 0.75 : 1),
      [5, 0, 1, 0],
      tailUv(0.15),
      0.5,
    );
    for (const s of [-1, 1]) {
      blade(
        [X(d + 0.004), y0 - 0.01, s * 0.01],
        [-1, dy - 0.02, s * 0.16],
        [0, 0.12 * s, 1],
        L * 1.1,
        0.046,
        oval,
        (x) => [5, 0.5, clamp((X(d) - x) / L), s],
        tailUv(0.45),
        0.3,
      );
      blade(
        [X(d + 0.002), y0 - 0.014, s * 0.016],
        [-1, dy - 0.05, s * 0.34],
        [0, 0.2 * s, 1],
        L * 1.14,
        0.054,
        oval,
        (x) => [5, 1, clamp((X(d) - x) / L), s],
        tailUv(0.8),
        0.3,
      );
    }
  }

  // Jointed limbs as a polyline with a radius at each point.
  const limb = (pts, rad, sides, part, row, u0 = 0, u1 = 1) => {
    const P = pts.map((p) => new V3(...p)),
      len = [0];
    for (let i = 1; i < P.length; i++) len.push(len[i - 1] + P[i].distanceTo(P[i - 1]));
    const L = len[len.length - 1],
      F = P.map((p, i) => {
        const t = P[min(i + 1, P.length - 1)]
            .clone()
            .sub(P[max(i - 1, 0)])
            .normalize(),
          a = new V3().crossVectors(t, abs(t.z) > 0.8 ? new V3(0, 1, 0) : new V3(0, 0, 1)).normalize();
        return [a, new V3().crossVectors(t, a)];
      });
    add(
      grid(P.length - 1, sides, (t, v, o) => {
        const i = Math.round(t * (P.length - 1)),
          a = -v * TAU,
          r = rad[i];
        o[0] = P[i].x + (F[i][0].x * cos(a) + F[i][1].x * sin(a)) * r;
        o[1] = P[i].y + (F[i][0].y * cos(a) + F[i][1].y * sin(a)) * r;
        o[2] = P[i].z + (F[i][0].z * cos(a) + F[i][1].z * sin(a)) * r;
        o[3] = mix(u0, u1, len[i] / L);
        o[4] = row;
      }),
      part,
    );
  };
  // Joints: insert a slight swelling where two segments meet.
  const jointed = (J, w) => {
    const pts = [],
      rad = [];
    J.forEach((p, i) => {
      if (!i) {
        pts.push(p);
        rad.push(w[0]);
        return;
      }
      const q = J[i - 1],
        m = (t) => p.map((c, a) => mix(q[a], c, t));
      pts.push(m(0.12), m(0.5), m(0.9));
      rad.push(w[i - 1] * 0.85, w[i - 1] * 1.05, w[i - 1] * 0.82);
      pts.push(p);
      rad.push((w[i - 1] + (w[i] ?? w[i - 1])) * (i === J.length - 1 ? 0.12 : 0.56));
    });
    return [pts, rad];
  };
  const y = curveAt(S.car, 0.27)[1] + 0.018,
    zc = curveAt(S.car, 0.27)[2] * 0.55,
    leg = (d, J, w, ph, k, s, half = 0) => {
      const [p, r] = jointed(
        [[X(d), y, s * zc], ...J.map(([dx, yy, zz]) => [X(d) + dx, yy, s * zz])],
        w.map((x) => x * stout),
      );
      limb(p, r, 6, (px, py) => [k, ph, clamp((y - py) / y), s], ROW.leg, ...HALF[half]);
    };
  for (const s of [-1, 1]) {
    front = 1;
    // Eyes on short stalks beside the rostrum.
    const ez = S.car[0][3] + 0.012,
      ed = S.orbit - 0.004,
      ey = S.car[0][1] - 0.022,
      eye = new THREE.SphereGeometry(eyeR, 16, 12);
    eye.rotateX((s * PI) / 2);
    eye.translate(X(ed), ey, s * ez);
    {
      const uv = eye.attributes.uv;
      for (let i = 0; i < uv.count; i++) uv.setXY(i, 0.1, ROW.organ);
    }
    add(eye, [6, X(ed), ey, s * (ez + 0.018)], eyeR);
    limb(
      [
        [X(ed + 0.02), ey - 0.004, s * ez * 0.4],
        [X(ed + 0.006), ey - 0.002, s * ez * 0.85],
      ],
      [0.012, 0.015],
      6,
      [0, 0, 0, 0],
      ROW.scale,
      0.1,
      0.2,
    );
    // Antennules: three-segment stalk and two whips. Antennae: scale plus one long whip.
    const ay = ey - 0.014,
      tipX = X(S.orbit) + S.stalk;
    {
      const J = jointed(
        [
          [X(S.orbit + 0.02), ay, s * 0.013],
          [mix(X(S.orbit), tipX, 0.52), ay - 0.002, s * 0.014],
          [mix(X(S.orbit), tipX, 0.82), ay - 0.003, s * 0.014],
          [tipX, ay - 0.003, s * 0.014],
        ],
        [0.0095, 0.0075, 0.0062],
      );
      J[1][J[1].length - 1] = 0.005;
      limb(J[0], J[1], 6, [0, 0, 0, 0], ROW.scale, 0.3, 0.7);
    }
    blade(
      [X(S.orbit + 0.012), ay - 0.016, s * 0.02],
      [1, 0.0, s * 0.1],
      [0, 0.9, s * 0.55],
      S.stalk * 0.985,
      0.04,
      oval,
      [0, 0, 0, s],
      (t, q) => [mix(0.0, 1, t), ROW.scale + q * 0.03],
      0.35,
    );
    const whip = (p, r, ph, half, n = low ? 8 : 14) => {
      const c = new THREE.CatmullRomCurve3(p.map((q) => new V3(...q))),
        P = c.getPoints(n),
        L = c.getLength();
      let k = 0;
      const at = P.map((q, i) => {
        if (i) k += q.distanceTo(P[i - 1]);
        return k / L;
      });
      limb(
        P.map((q) => q.toArray()),
        at.map((t) => r * mix(1, 0.3, t)),
        4,
        (x, yy, z) => {
          let b = 0,
            bd = 9;
          P.forEach((q, i) => {
            const e = (q.x - x) ** 2 + (q.y - yy) ** 2 + (q.z - z) ** 2;
            if (e < bd) {
              bd = e;
              b = at[i];
            }
          });
          return [2, ph, b, s];
        },
        ROW.feel,
        ...HALF[half],
      );
    };
    const tx = tipX,
      ty = ay - 0.003;
    whip(
      [
        [tx, ty, s * 0.014],
        [tx + 0.05, ty + 0.04, s * 0.022],
        [tx + 0.1, ty + 0.11, s * 0.045],
        [tx + 0.115, ty + 0.2, s * 0.075],
      ],
      0.0029,
      1.4,
      1,
    );
    whip(
      [
        [tx, ty - 0.002, s * 0.016],
        [tx + 0.07, ty + 0.008, s * 0.035],
        [tx + 0.15, ty + 0.01, s * 0.075],
        [tx + 0.22, ty - 0.02, s * 0.12],
      ],
      0.0029,
      2.3,
      1,
    );
    whip(
      [
        [X(S.orbit - 0.02), ay - 0.024, s * 0.026],
        [X(-0.01), ay - 0.03, s * 0.05],
        [X(-0.13), ay - 0.005, s * 0.13],
        [X(-0.22), ay + 0.05, s * 0.25],
        [X(-0.2), ay + 0.12, s * 0.4],
        [X(-0.07), ay + 0.16, s * 0.53],
      ],
      0.0033,
      0,
      0,
      low ? 10 : 26,
    );
    // Mouthparts, two small brush-tipped claws, three walking legs (segment lengths 1 : .56 : .77 : .2).
    leg(
      0.175,
      [
        [0.035, y - 0.012, 0.024],
        [0.075, y + 0.01, 0.024],
        [0.105, y + 0.002, 0.02],
      ],
      [0.0072, 0.006, 0.0045],
      0.3,
      3,
      s,
    );
    for (let i = 0; i < 2; i++) {
      const d = 0.205 + i * 0.024,
        cx = i ? 0.092 : 0.07,
        cy = i ? 0.045 : 0.062,
        zz = i ? 0.058 : 0.046;
      leg(
        d,
        [
          [0.022, y - 0.034, zz],
          [i ? 0.062 : 0.046, y - 0.04, zz + 0.004],
          [cx, cy + 0.012, zz - 0.006],
        ],
        [0.0085, 0.0075, 0.0088],
        i * 1.9 + (s > 0 ? 0 : 2.4),
        3,
        s,
        1,
      );
      // Open claw with a fan of bristles.
      for (const f of [-1, 1]) {
        const b = [X(d) + cx - 0.004, cy + 0.014, s * (zz - 0.006)],
          r = (t) => pow(sin(PI * clamp(t * 0.8 + 0.2)), 0.7);
        blade(
          b,
          [0.55 + f * 0.18, -1 + f * 0.2, 0],
          [0, 0, 1],
          0.03,
          0.013,
          r,
          [3, i * 1.9 + (s > 0 ? 0 : 2.4), 1, s],
          (t) => [mix(HALF[1][0], 1, mix(0.8, 1, t)), ROW.leg],
          0.9,
          4,
        );
      }
    }
    leg(
      0.262,
      [
        [0.058, y - 0.02, 0.072],
        [0.09, y - (0.064 * y) / 0.14, 0.086],
        [0.112, 0.016, 0.088],
        [0.12, 0, 0.087],
      ],
      [0.0086, 0.007, 0.0058, 0.0042],
      0 + (s > 0 ? 0 : PI),
      1,
      s,
    );
    leg(
      0.292,
      [
        [0.012, y - 0.012, 0.088],
        [0.026, y - (0.058 * y) / 0.14, 0.112],
        [0.034, 0.016, 0.12],
        [0.04, 0, 0.121],
      ],
      [0.0086, 0.007, 0.0058, 0.0042],
      2.1 + (s > 0 ? 0 : PI),
      1,
      s,
    );
    leg(
      0.318,
      [
        [-0.048, y - 0.01, 0.078],
        [-0.082, y - (0.046 * y) / 0.14, 0.102],
        [-0.142, 0.018, 0.116],
        [-0.158, 0, 0.119],
      ],
      [0.0086, 0.007, 0.0058, 0.0042],
      4.2 + (s > 0 ? 0 : PI),
      1,
      s,
    );
    front = 0;
    for (let i = 0; i < 5; i++) {
      const a = S.abd[i],
        d = mix(a[0], a[1], 0.5) + 0.004,
        yy = mix(line(d), a[6], 0.62),
        L = yy - a[6] + 0.022 - i * 0.002;
      for (const f of [0, 1])
        blade(
          [X(d), yy, s * (0.016 + f * 0.008)],
          [-0.3 - f * 0.3, -1, s * 0.12],
          [1, -0.35, s * 0.35],
          L,
          0.034 - i * 0.003,
          (t) => pow(sin(PI * clamp(t * 0.8 + 0.1)), 0.6),
          (x, py) => [4, i * 0.8, clamp((yy - py) / L), s],
          (t) => [mix(0.35, 0.6, t), ROW.scale],
          0.3,
          6,
        );
    }
  }
  const g = whole(parts, S);
  g.computeBoundingSphere();
  return g;
}

// Join the parts, and make the length from rostrum tip to tail fan one unit.
function whole(parts, { tip, extent }) {
  const g = mergeGeometries(parts);
  for (const p of parts) p.dispose();
  if (extent === 1) return g;
  const { position: p, aPart: part, aThin: thin } = g.attributes;
  const along = (x) => 0.5 - (0.5 - x - tip) / extent;
  for (let i = 0; i < p.count; i++) {
    p.setXYZ(i, along(p.getX(i)), p.getY(i) / extent, p.getZ(i) / extent);
    if (part?.getX(i) !== 6) continue;
    part.setXYZW(i, 6, along(part.getY(i)), part.getZ(i) / extent, part.getW(i) / extent);
    thin.setX(i, thin.getX(i) / extent);
  }
  return g;
}

// A clutch carried under the first four plates: as many and as large as `eggs` of the species says.
export function clutchGeo(sp = 'neo') {
  const S = outline(sp, 'female'),
    { eggs, female } = SPECIES[sp],
    [count, long, thick] = eggs.map((x, i) => (i ? x / 5 / (female[0] + female[1]) : x)),
    r = rng(5),
    parts = [];
  for (let i = 0; i < count; i++) {
    const g = new THREE.IcosahedronGeometry(1, count > 60 ? 0 : 1),
      t = r(),
      d = mix(0.385, 0.6, t),
      a = S.abd[min(3, floor(t * 4))],
      s = r() < 0.5 ? -1 : 1,
      size = S.extent / 2,
      low = S.even ? a[6] - 0.016 : a[6] + 0.01; // deep plates would hide the eggs
    g.scale(long * size, thick * size, thick * size);
    g.rotateZ(r() * 3);
    g.translate(0.5 - d, mix(low, low + 0.036, pow(r(), 1.3)) + 0.008 * t, s * r.r(0.006, 0.036));
    g.deleteAttribute('uv');
    const bend = new Float32Array(g.attributes.position.count).map((_, j) =>
      clamp((0.08 - g.attributes.position.getX(j)) / 0.5),
    );
    g.setAttribute('aBend', new THREE.BufferAttribute(bend, 1));
    parts.push(g);
  }
  return whole(parts, S);
}

// Paints colour varieties on the graphics chip into a few layers of one texture, each when it is shown.
// A shader for one variety at a time compiles in a fraction of the time that one for all of them takes.
export class Skins {
  constructor(renderer, layers = 4) {
    this.renderer = renderer;
    this.held = Array(layers).fill(null);
    this.next = 0;
    this.target = new THREE.WebGLArrayRenderTarget(1024, 256, layers, {
      depthBuffer: false,
      generateMipmaps: true,
      minFilter: THREE.LinearMipmapLinearFilter,
      magFilter: THREE.LinearFilter,
      anisotropy: 4,
    });
  }

  // The layer that holds the skin of `variety`. The one painted longest ago makes room.
  paint(variety, kind = 'female') {
    const male = kind === 'male' ? variety.skin.male : null;
    const key = male ? `${variety.id} male` : variety.id;
    if (this.held.includes(key)) return this.held.indexOf(key);
    const layer = this.next;
    this.next = (layer + 1) % this.held.length;
    this.held[layer] = key;
    const material = new THREE.ShaderMaterial({
      depthTest: false,
      vertexShader: 'varying vec2 v; void main(){ v = uv; gl_Position = vec4(position.xy, 0., 1.); }',
      fragmentShader: TERMS + program({ ...variety.skin, ...male }, VARIETIES.indexOf(variety)),
    });
    const scene = new THREE.Scene();
    scene.add(new THREE.Mesh(new THREE.PlaneGeometry(2, 2), material));
    const { renderer } = this;
    const before = renderer.getRenderTarget();
    renderer.setRenderTarget(this.target, layer);
    renderer.render(scene, new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1));
    renderer.setRenderTarget(before);
    scene.children[0].geometry.dispose();
    material.dispose();
    return layer;
  }
}

// The shared terms that every skin is made of. A body point has `u` from rostrum tip to tail, `w` from back to
// lower edge, its segment `seg` (0 carapace, 1-5 plates, 6 sixth, 7 fan) and its place `lt` along that segment.
// On limbs `x` runs from the body to the tip.
const TERMS = `varying vec2 v; float u, w, x, e, e2, lt; int seg; vec2 q; vec4 snow;
    float h1(vec2 p){ p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
    float ns(vec2 p){ vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
    return mix(mix(h1(i), h1(i + vec2(1, 0)), f.x), mix(h1(i + vec2(0, 1)), h1(i + 1.), f.x), f.y); }
    float fb(vec2 p){ float a = .5, s = 0.; for (int i = 0; i < 5; i++){ s += a * ns(p); p = p * 2.03 + 7.7;
    a *= .5; } return s; }
    vec2 cell(vec2 p){ vec2 i = floor(p), f = fract(p); float d = 9., id = 0.;
    for (int x = -1; x <= 1; x++) for (int y = -1; y <= 1; y++){ vec2 g = vec2(x, y), o = vec2(h1(i + g), h1(i + g + 31.7));
    float q = length(g + o - f); if (q < d){ d = q; id = h1(i + g + 5.3); } } return vec2(d, id); }
    float dots(vec2 q, float scale, float r, float keep){ vec2 c = cell(q * scale);
    return (1. - smoothstep(r * .55, r, c.x)) * step(1. - keep, c.y); }
    const vec4 CLEAR = vec4(.60, .64, .56, .17);
    void where(){ if (u < .36){ seg = 0; lt = clamp((u - .06) / .30, 0., 1.);
    } else if (u < .76){ float s = (u - .36) / .08; seg = int(s) + 1; lt = fract(s);
    } else if (u < .88){ seg = 6; lt = (u - .76) / .12; } else { seg = 7; lt = (u - .88) / .12; } }

    // Covers. Dense pigment: cell texture, freckles, gold specks along the back, thinner towards the free edges.
    vec4 solid(vec3 c, vec3 dark, float cover, float gold){ float m = fb(q * 26.), f = fb(q * 90. + 3.);
    vec2 ce = cell(q * 150.); vec3 k = mix(dark, c, smoothstep(.2, .62, m * .6 + f * .4));
    k *= .90 + .22 * (1. - smoothstep(.1, .6, ce.x));
      k = mix(k, dark * .6, dots(q + 4., 85., .16, .16) * .55);
      k = mix(k, min(vec3(1.), c * 1.5 + vec3(.22, .13, .05)), dots(q + 1.7, 120., .22, .55 * (1. - smoothstep(.05, .62, w))) * gold);
      k = mix(k, vec3(.9, .82, .7), dots(q + 8., 46., .10, .22 * smoothstep(.55, .95, w)) * gold);
      float gap = smoothstep(cover - .10, cover + .10, fb(q * 15. + 9.) * .75 + fb(q * 60.) * .25 + .12 * smoothstep(.6, 1., w));
      return mix(vec4(k, .96), vec4(mix(CLEAR.rgb, c, .35), .30), gap); }
    // The same, thinning out by \`thin\` between two heights.
    vec4 solid(vec3 c, vec3 dark, float cover, float thin, float from, float to, float gold){
      return solid(c, dark, cover - thin * smoothstep(from, to, w), gold); }
    vec4 ink(vec3 c, vec3 dark){ return solid(c, dark, 2., .25); }
    // White cells of bee shrimp: bright islands with thin tan seams.
    vec4 white(vec2 q){ vec2 c = cell(q * 120.); float s = smoothstep(.42, .66, c.x + .12 * fb(q * 200.));
    return vec4(mix(vec3(.70, .69, .65), vec3(.40, .29, .20), s * .70), .985); }
    // Smooth opaque colour of small marks, bands and belts.
    vec4 chalk(vec3 c){ return vec4(c * (.86 + .28 * fb(q * 70.)), .97); }
    vec4 mottle(vec4 a, vec4 b, float f, float lo, float hi){ return mix(a, b, smoothstep(lo, hi, fb(q * f))); }

    // Places, 0 to 1.
    float dots(float f, float r, float keep, float o){ return dots(q + o, f, r, keep); }
    float back(float h){ return exp(-pow(w / h, 2.)); }
    float spine(float h){ return 1. - smoothstep(h * .7, h * 1.3, w + e * .05); }
    float flank(float a, float b){ return smoothstep(a - .03, a + .03, w + e * .06) * (1. - smoothstep(b - .03, b + .03, w + e * .06)); }
    float along(float a, float b, float k, float k2){ return smoothstep(a, b, u + e * k + e2 * k2); }
    float on(float a, float b){ return step(a - .5, float(seg)) * step(float(seg), b + .5); }
    float band(float a, float b, float soft, float wave){ float x = u + (e * .035 + e2 * .03) * wave;
      return smoothstep(a - soft, a + soft, x) * (1. - smoothstep(b - soft, b + soft, x)); }
    float band(float a, float b){ return band(a, b, .007, 1.); }
    // A band that leans: its lower part lies further back.
    float slant(float a, float b, float lean){ float x = u + (w - .4) * lean + e * .03 + e2 * .02;
      return smoothstep(a - .006, a + .006, x) * (1. - smoothstep(b - .006, b + .006, x)); }
    // One stripe on each segment from \`a\` to \`b\`.
    float bars(float a, float b, float at, float thick, float lean, float wave){
      return on(a, b) * (1. - smoothstep(thick * .75, thick * 1.25, abs(lt - at + (w - .4) * lean + e * wave))); }
    float until(float a, float b, float k, float k2){ return 1. - along(a, b, k, k2); }
    float fall(float a, float b, float x){ return 1. - smoothstep(a, b, x); }
    float hem(float a, float b, float wave){ return on(1., 6.) * smoothstep(a, b, lt + e * wave); }
    float worn(float f, float o, float a, float b, float k){ return 1. - smoothstep(a, b, fb(q * f + o)) * k; }
    float cloud(float f, float o, float a, float b){ return smoothstep(a, b, fb(q * f + o)); }
    float net(float f, float o, float h){ return 1. - smoothstep(h * .5, h * 1.4, abs(fb(q * f + o) - .5)); }
    float spot(float a, float b, float ra, float rb){ return 1. - smoothstep(.85, 1.15, length(vec2((u - a) / ra, (w - b) / rb)) + e * .6); }
    // Lengthwise lines, \`n\` from back to lower edge.
    float lines(float n, float h, float wave){ return 1. - smoothstep(h * .65, h * 1.35, abs(fract(w * n + e2 * wave) - .5)); }
    // Rows of dashes, or of dots when \`len\` is 0: \`n\` rows, \`f\` marks along the body, sizes in body lengths.
    float rows(float n, float f, float len, float r){ float i = floor(w * n), a = u * f + h1(vec2(i, 3.7)), k = floor(a), j = h1(vec2(k, i + 9.));
      vec2 p = vec2((fract(a) - .5 + (j - .5) * .3) / f, (fract(w * n) - .5 + (h1(vec2(i, k)) - .5) * .35) / n * .24);
      return (1. - smoothstep(r * .7, r * 1.3, length(vec2(max(0., abs(p.x) - len * (.5 + j)), p.y)))) * step(.1, j); }
    // Tail fan: blade 0 telson, 1 inner, 2 outer, below 0 all of them. Rostrum: from its root to its tip.
    float fan(float n, float a, float b){ float k = w < .3 ? 0. : w < .62 ? 1. : 2.;
      return float(seg == 7) * (n < 0. ? 1. : 1. - step(.5, abs(k - n))) * smoothstep(a - .04, a + .04, lt + e * .1) * (1. - smoothstep(b - .025, b + .025, lt)); }
    float nose(float a, float b){ float x = 1. - u / .06; return step(u, .06) * smoothstep(a - .04, a + .04, x) * (1. - smoothstep(b - .04, b + .04, x)); }
    // Limbs: patches, rings and a stretch.
    float fleck(float f, float o, float a, float b){ return smoothstep(a, b, fb(vec2(x * f, o))); }
    float rings(float n, float share, float o){ float p = abs(fract(x * n + o) - .5) * 2.; return 1. - smoothstep(share - .12, share + .12, p); }
    float reach(float a, float b){ return smoothstep(a - .03, a + .03, x) * (1. - smoothstep(b - .03, b + .03, x)); }

    vec4 lay(vec4 c, vec4 p, float m){ return mix(c, p, clamp(m, 0., 1.)); }
    vec4 lay(vec4 c, vec3 p, float m){ return vec4(mix(c.rgb, p, clamp(m, 0., 1.)), c.a); }
`;

// Skin data to shader text: a number, a colour (`#rrggbb`, or an array of linear parts), a colour with its
// opacity (`['#rrggbb', 0.9]`), the name of a value above, or a call (`['band', 0.3, 0.4]`).
const channel = (hex, i) => pow(parseInt(hex.slice(i, i + 2), 16) / 255, 2.2).toFixed(4);
function text(x) {
  if (typeof x === 'number') return Number.isInteger(x) ? `${x}.` : String(x);
  if (typeof x === 'string') return x[0] === '#' ? `vec3(${[1, 3, 5].map((i) => channel(x, i))})` : x;
  const [head, ...rest] = x;
  if (typeof head === 'string' && head[0] !== '#') return `${head}(${rest.map(text)})`;
  return `vec${typeof head === 'string' ? 4 : x.length}(${x.map(text)})`;
}
// Each mark is a colour and the places it is limited to.
const lay = (marks = []) =>
  marks.map(([paint, ...places]) => `c = lay(c, ${text(paint)}, ${places.map(text).join(' * ')});`).join('\n');

// See `VARIETIES` for the fields of a skin.
function program(skin, seed) {
  const { base, marks, dense = 1, fan = 1, pig, cover, legs, scales = legs, whip = pig, ring = 0.15 } = skin;
  const { claw = pig, claws = legs, clawCover = cover, whips = whip, blade = pig, bladeCover = cover } = skin;
  const limb = (color, share, on) => `c = mix(vec4(.62, .66, .62, .42), vec4(${text(color)}, .95),
      smoothstep(.42, .60, fb(vec2(x * 26., 3.7 + ${text(seed)})) + (${text(share)} - .5) * .9));\n${lay(on)}`;
  return `
    void main(){ vec4 c; u = v.x; w = v.y / .70; x = u < .5 ? u * 2. : u * 2. - 1.;
      if (v.y < .70){ where(); q = vec2(u, w * .24); e = fb(q * 34.) - .5; e2 = fb(q * 9. + 2.) - .5; snow = white(q);
      c = ${text(base)};\n${lay(marks)}
      c.a *= ${text(dense)};
      if (seg == 7){ c.a *= mix(1., ${text(fan)}, smoothstep(.2, .7, lt)); c = mix(c, vec4(.7, .75, .7, .22), smoothstep(.93, .97, lt)); }
      if (u < .06) c.a = max(c.a, .55) * .92; }
      else if (v.y < .765) c = u < .2 ? vec4(${text(skin.eye)}, 1.) : u < .4 ? vec4(${text(skin.ovary)}, .95) :
      u < .6 ? vec4(.085, .034, .012, 1.) : u < .8 ? vec4(.055, .034, .014, 1.) : vec4(mix(vec3(.52, .52, .42), ${text(pig)}, .25), .32);
      else if (v.y < .84){ if (u < .5){ ${limb(pig, cover, legs)} } else { ${limb(claw, clawCover, claws)} }
      c = mix(c, vec4(.75, .78, .74, .6), smoothstep(.90, .97, x) * ${skin.claw ? 'step(u, .5)' : '1.'}); }
      else if (v.y < .915) c = vec4(mix(u < .5 ? ${text(whip)} : ${text(whips)}, vec3(.55, .58, .52), ${text(ring)})
      * mix(.8, 1.15, .5 + .5 * sin(x * 420.)), mix(.92, .5, x));
      else { x = u; c = mix(vec4(.62, .66, .60, .42), vec4(${text(blade)}, .88),
      smoothstep(.35, .65, fb(vec2(u * 14., v.y * 30. + ${text(seed)})) + (${text(bladeCover)} - .45)));\n${lay(scales)} }
      gl_FragColor = vec4(sqrt(clamp(c.rgb, 0., 1.)), c.a); }`;
}

// aAnim: phase, walking, swimming, tail curl. aGait: how far the cycle of the legs or the swimmerets is, 0 to 1, and the
// ground that passes under the legs in one cycle: ahead, aside and by turning. aLook: layer of the skin texture, ripe
// ovary, youth (0 adult, 1 newborn), seed. aFade: how pale, 0 to 1, opacity, and how busily the claws pick.
// The tail bends round from the fourth plate on: down for a curl above zero, up below it. `c` is the share of the way.
const BEND = `void bend(inout vec3 p, float c, float curl){ float s = .5 * c, k = 1.6 * curl, a = k * s, h = p.y - .25;
  bool flat_ = abs(a) < .01; float along = flat_ ? 1. : sin(a) / a, down = flat_ ? a * .5 : (1. - cos(a)) / a;
  p.x += s - s * along - h * sin(a); p.y += h * (cos(a) - 1.) - s * down; }`;
// A foot stands still on the ground for this share of a cycle, then swings ahead.
export const STANCE = 0.66;
const MOVE = `{ float k = aPart.x, t = uTime, w = aAnim.y, sw = aAnim.z, ph = aAnim.x, fold = smoothstep(.35, 1., sw);
  if (k > .5 && k < 1.5) { float a = fract(aGait.x + aPart.y / 6.28318), on = a / ${STANCE}, off = (a - ${STANCE}) / ${(1 - STANCE).toFixed(2)};
  float at = off < 0. ? .5 - on : smoothstep(0., 1., off) - .5;
  vec2 foot = vec2(position.x, position.z) - vec2(.2, 0.), go = aGait.yz + aGait.w * vec2(foot.y, -foot.x);
  transformed.xz += aPart.z * go * ${STANCE} * at * (1. - fold);
  transformed.y += aPart.z * (.05 * w * sin(3.14159 * clamp(off, 0., 1.)) + fold * .085);
  transformed.x -= fold * aPart.z * .07; transformed.z *= 1. - fold * aPart.z * .45; }
  else if (k > 1.5 && k < 2.5) { float r2 = aPart.z * aPart.z;
  transformed.y += r2 * .08 * sin(t * 1.6 + aPart.y + ph + aPart.w);
  transformed.z += r2 * .10 * sin(t * 1.1 + aPart.y * 2. + ph * 1.3); transformed.x -= sw * aPart.z * .14; }
  else if (k > 2.5 && k < 3.5) { float a = t * 6.5 + aPart.y + ph, busy = aFade.z * (.35 + .65 * smoothstep(-.5, .3, sin(t * .5 + ph * 2.)));
  transformed.x += aPart.z * .022 * busy * sin(a) * (1. - fold);
  transformed.y += aPart.z * (.024 * busy * max(0., sin(a * 1.13)) + fold * .05); }
  else if (k > 3.5 && k < 4.5) { float beat = sin(6.28318 * aGait.x + aPart.y * 1.3), rest = 1. - smoothstep(0., .3, sw);
  transformed.x += aPart.z * ((.012 + .034 * sw) * beat * (1. - rest) - .034 * rest + .003 * sin(t * 1.3 + aPart.y + ph));
  transformed.y += aPart.z * (.024 * rest + .012 * sw * max(0., beat)); }
  else if (k > 4.5 && k < 5.5) { transformed.z += aPart.w * aPart.y * aPart.z * sw * .035; }
  else if (k > 6.5 && aLook.y < .5) transformed = vec3(.2, .27, 0.);
  float c = k < .5 ? aPart.z : k > 3.5 && k < 5.5 ? aThin - 1. : 0.;
  if (c > 0.) bend(transformed, c, aAnim.w); }`;
// From 0 close up to 1 where the whole tank is in view: how many body lengths away it is.
const FAR = 'smoothstep(12., 30., distance(cameraPosition, instanceMatrix[3].xyz) / length(instanceMatrix[0].xyz))';
export function shrimpMaterial(skins) {
  const m = aquatic(
    new THREE.MeshPhysicalMaterial({
      transparent: true,
      depthWrite: true,
      side: THREE.DoubleSide,
      forceSinglePass: true,
      roughness: 0.36,
      envMapIntensity: 0.9,
      clearcoat: 0.55,
      clearcoatRoughness: 0.22,
    }),
    {
      trans: 0.05,
      caustic: 0.6,
      vertPars:
        `attribute vec4 aPart, aAnim, aGait, aLook; attribute vec3 aFade; attribute float aThin; varying vec2 vSkin, vFade; varying vec4 vLook; varying float vThin, vEye, vFar; varying vec3 vObj; ${BEND}`,
      extraVert: `vSkin = uv; vLook = aLook; vFade = aFade.xy; vThin = aThin; vEye = aPart.x > 5.5 && aPart.x < 6.5 ? 1. : 0.;
vObj = position - aPart.yzw * vEye;
vFar = ${FAR}; ${MOVE}`,
    },
  );
  const f = m.onBeforeCompile;
  m.onBeforeCompile = (s) => {
    f(s);
    s.uniforms.uSkin = { value: skins.target.texture };
    s.fragmentShader = s.fragmentShader
      .replace(
        'varying float vTip;',
        'varying float vTip; varying vec2 vSkin, vFade; varying vec4 vLook; varying float vThin, vEye, vFar; varying vec3 vObj; uniform sampler2DArray uSkin;',
      )
      .replace(
        '#include <clipping_planes_fragment>',
        '#include <clipping_planes_fragment>\n if (!gl_FrontFacing && vThin < .5) discard;',
      )
      .replace(
        '#include <color_fragment>',
        `vec2 su = vSkin; if (su.y < .69 && su.x > .1 && su.x < .86) su.x += (vLook.w - .5) * .012;
vec4 sk = texture(uSkin, vec3(su, vLook.x), -1.5 * vFar); sk.rgb *= sk.rgb; sk.rgb *= .88 + .24 * fract(vLook.w * 7.3);
        // Clear tissue lets most of the light through instead of scattering it back white.
        float dense = smoothstep(.35, .92, sk.a);
        // A dead body is no longer clear.
        float glassy = (1. - vEye) * (1. - dense) * step(vFade.x, .9) * step(vSkin.y, .77) * step(vSkin.x, .88 + step(.7, vSkin.y));
        vec3 tint = sk.rgb / max(max(sk.r, sk.g), max(sk.b, .05));
        sk.rgb *= mix(mix(.42, .65, glassy * vFar), 1., dense);
        if (vEye > .5) { float r = length(vObj.xy) / vThin; vec3 iris = sk.rgb;
        sk.rgb = mix(iris * .25, iris, smoothstep(.30, .42, r));
        sk.rgb = mix(sk.rgb, iris * 1.6 + .10, smoothstep(.66, .86, r) * .65); }
        else { sk.a *= mix(1., .55, vLook.z); sk.rgb = mix(sk.rgb, vec3(.55, .55, .48), vLook.z * .35); }
        float grey = dot(sk.rgb, vec3(.3, .6, .1));
        sk.rgb = mix(sk.rgb, mix(vec3(grey), vec3(.50, .43, .38), .7), vFade.x * (1. - vEye) * .85);
        sk.a = mix(sk.a, max(sk.a, .8), step(.9, vFade.x) * step(vEye, .5));
        diffuseColor = sk;`,
      )
      .replace(
        '#include <opaque_fragment>',
        `float rim_ = pow(max(0., 1. - abs(dot(normalize(vViewPosition), normal))), 3.);
        diffuseColor.a = max(diffuseColor.a, rim_ * .55) * vFade.y;
        // The lamp above lights a clear back from inside, in its own colour. The limit keeps the body see-through,
        // and falls with the light so that none shines at night.
        float back = max(0., dot(normal, normalize((viewMatrix * vec4(0., 1., 0., 0.)).xyz)));
        vec3 lamp = reflectedLight.directDiffuse / max(diffuseColor.rgb, vec3(.03)) * mix(.3, 2.5, vFar) * back;
        outgoingLight += glassy * tint * lamp / (1. + lamp / mix(.1, .6, uLight));
        #include <opaque_fragment>
        // Some drivers now and then hand a pixel of a moving leg no number at all, which the glow would spread over the
        // whole picture as a black flash.
        if (!(gl_FragColor.r + gl_FragColor.g + gl_FragColor.b < 1e6)) discard;`,
      );
  };
  m.customProgramCacheKey = () => 'shrimp';
  return m;
}

// The empty shell: clear, brightest along its edges and where the lamp glances off it. aShell: how far the split behind the
// carapace gapes, in radians, the opacity, and how far the limbs have fallen together, 0 to 1.
export function shellMaterial() {
  const m = aquatic(
    new THREE.MeshPhysicalMaterial({
      transparent: true,
      depthWrite: false,
      side: THREE.DoubleSide,
      forceSinglePass: true,
      roughness: 0.24,
      envMapIntensity: 1.3,
      clearcoat: 1,
      clearcoatRoughness: 0.12,
    }),
    {
      trans: 0.15,
      caustic: 0.6,
      vertPars: `attribute vec4 aPart; attribute vec3 aShell; attribute float aThin, aFront; varying float vShell, vFar; ${BEND}`,
      extraVert: `{ float k = aPart.x, limp = aShell.z * aPart.z; vShell = aShell.y; vFar = ${FAR};
  if (k > .5 && k < 1.5 || k > 2.5 && k < 3.5) { transformed.x -= .06 * limp; transformed.y += .05 * limp; transformed.z *= 1. - .55 * limp; }
  else if (k > 1.5 && k < 2.5) { transformed.y -= .10 * limp; transformed.z *= 1. - .8 * limp; }
  float c = k < .5 ? aPart.z : k > 3.5 && k < 5.5 ? aThin - 1. : 0.;
  if (c > 0.) bend(transformed, c, .1 + .3 * aShell.z);
  // The carapace hangs on by the breast, so the gap is widest along the back.
  vec2 q = transformed.xy - vec2(.17, .16); float a = aFront * aShell.x;
  transformed.xy += mat2(cos(a), -sin(a), sin(a), cos(a)) * q - q; }`,
    },
  );
  const f = m.onBeforeCompile;
  m.onBeforeCompile = (s) => {
    f(s);
    s.fragmentShader = s.fragmentShader
      .replace('varying float vTip;', 'varying float vTip, vShell, vFar;')
      .replace(
        '#include <opaque_fragment>',
        `float edge = pow(1. - abs(dot(normalize(vViewPosition), normal)), 2.);
        float shine = dot(reflectedLight.directSpecular + reflectedLight.indirectSpecular, vec3(.4));
        diffuseColor.a = clamp(mix(mix(.05, .12, vFar), mix(.5, .3, vFar), edge) + shine * mix(1., .45, vFar), 0., .8) * vShell;
        #include <opaque_fragment>`,
      );
  };
  m.customProgramCacheKey = () => 'shell';
  return m;
}
export function eggMaterial() {
  const m = aquatic(
    new THREE.MeshPhysicalMaterial({ roughness: 0.3, clearcoat: 0.6, clearcoatRoughness: 0.2 }),
    {
      trans: 0.25,
      caustic: 0.7,
      vertPars: `attribute vec4 aAnim; attribute float aBend; ${BEND}`,
      extraVert:
        'if (aBend > 0.) bend(transformed, aBend, aAnim.w); transformed.x += .003 * sin(uTime * 4. + position.x * 40. + aAnim.x);',
    },
  );
  m.customProgramCacheKey = () => 'eggs';
  return m;
}
