// Dwarf shrimp built from published proportions. Body along +x, rostrum tip to tail fan = 1 unit, feet at y = 0.
// Proportions: Caridina logemanni from Klotz & von Rintelen 2014 (carapace, sixth somite, telson and leg segment ratios);
// Neocaridina davidi outline from photographs of adult females and males.
import * as THREE from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';
import { V3, TAU, clamp, mix, smooth, rng, aquatic } from './kit.js';
const { sin, cos, PI, abs, min, max, pow, sqrt, floor } = Math;

export const VARIETIES = [
  { id: 'wild', sp: 'neo', name: 'Wild type', mark: 'Glassy brown with dark flecks' },
  { id: 'cherry', sp: 'neo', name: 'Cherry', mark: 'Red patches on a clear body' },
  { id: 'sakura', sp: 'neo', name: 'Sakura', mark: 'Red body, clear only at the lower edge' },
  { id: 'fire', sp: 'neo', name: 'Painted Fire Red', mark: 'Solid red, legs included' },
  { id: 'mary', sp: 'neo', name: 'Bloody Mary', mark: 'Deep wine red through the flesh' },
  { id: 'yellow', sp: 'neo', name: 'Yellow Goldenback', mark: 'Yellow with a bright stripe down the back' },
  { id: 'orange', sp: 'neo', name: 'Orange Sakura', mark: 'Even orange' },
  { id: 'dream', sp: 'neo', name: 'Blue Dream', mark: 'Dense dark blue' },
  { id: 'jelly', sp: 'neo', name: 'Blue Jelly', mark: 'Pale see-through blue' },
  { id: 'black', sp: 'neo', name: 'Black Rose', mark: 'Solid black to the legs' },
  { id: 'jade', sp: 'neo', name: 'Green Jade', mark: 'Leaf green' },
  { id: 'rili', sp: 'neo', name: 'Red Rili', mark: 'Red head and tail, clear middle' },
  { id: 'carbon', sp: 'neo', name: 'Blue Rili', mark: 'Blue head and tail, clear middle' },
  { id: 'crs', sp: 'bee', name: 'Crystal Red', mark: 'Red and white bands' },
  { id: 'cbs', sp: 'bee', name: 'Crystal Black', mark: 'Black and white bands' },
  { id: 'bee', sp: 'bee', name: 'Wild bee', mark: 'Dotted body, dark bands, white flecks' },
  { id: 'bolt', sp: 'bee', name: 'Blue Bolt', mark: 'Blue front fading to white' },
  { id: 'tiger', sp: 'tiger', name: 'Tiger', mark: 'Thin dark stripes on a clear body' },
  { id: 'oebt', sp: 'tiger', name: 'Orange Eye Blue Tiger', mark: 'Dark stripes on blue, orange eyes' },
];
export const LATIN = { neo: 'Neocaridina davidi', bee: 'Caridina logemanni', tiger: 'Caridina mariae' };

// Outline by distance from the rostrum tip: [d, back, belly, half width].
const SHAPES = {
  female: {
    rost: [0.105, 0.314, 0, 0.296],
    teeth: 15,
    orbit: 0.112,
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
  bee: {
    rost: [0.088, 0.318, 0.012, 0.286],
    teeth: 11,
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
SHAPES.tiger = SHAPES.bee;

// Skin map layout: body (dorsal to pleura) below V_BODY, then rows for organs, legs, feelers and antennal scales.
const V_BODY = 0.7,
  ROW = { organ: 0.73, leg: 0.8, feel: 0.875, scale: 0.955 };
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

export function shrimpGeo(kind, low = false) {
  const S = SHAPES[kind],
    parts = [],
    X = (d) => 0.5 - d,
    nv = low ? 12 : 20;
  const add = (g, part, thin = 0) => {
    const P = g.attributes.position,
      n = P.count,
      a = new Float32Array(n * 4),
      t = new Float32Array(n).fill(thin);
    for (let i = 0; i < n; i++)
      a.set(typeof part === 'function' ? part(P.getX(i), P.getY(i), P.getZ(i), i) : part, i * 4);
    g.setAttribute('aPart', new THREE.BufferAttribute(a, 4));
    g.setAttribute('aThin', new THREE.BufferAttribute(t, 1));
    parts.push(g);
  };
  const bend = (x) => clamp((X(0.42) - x) / 0.5);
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
      const d = mix(0.27, 0.82, t),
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
      const d = mix(S.orbit - 0.012, 0.83, t),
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
  // Rostrum: a thin toothed blade running from the carapace crest.
  {
    const [d0, y0, d1, y1] = S.rost,
      n = low ? 24 : 60,
      r0 = d0 + 0.07,
      yb = top(r0);
    add(
      grid(n, 2, (t, v, o) => {
        const d = mix(r0, d1, t),
          y = t < 0.4 ? mix(yb, y0 + 0.002, t / 0.4) : mix(y0 + 0.002, y1, pow((t - 0.4) / 0.6, 1.1)),
          h = 0.021 * smooth(0, 0.4, t) * pow(1 - t, 0.55),
          T = t * S.teeth,
          tooth = t > 0.06 && t < 0.93 ? 0.0058 * (1 - (T - floor(T))) * smooth(0, 0.15, t) : 0;
        o[0] = X(d);
        o[1] = y + (v < 0.25 ? tooth : v < 0.75 ? -h * 0.45 : -h * (t < 0.4 ? 0.4 : 1));
        o[2] = v > 0.25 && v < 0.75 ? 0.0035 * (1 - t) : 0;
        o[3] = 0.06 * (1 - t);
        o[4] = 0.06 + v * 0.1;
      }),
      [0, 0, 0, 0],
      1,
    );
    add(
      grid(n, 2, (t, v, o) => {
        const d = mix(r0, d1, t),
          y = t < 0.4 ? mix(yb, y0 + 0.002, t / 0.4) : mix(y0 + 0.002, y1, pow((t - 0.4) / 0.6, 1.1)),
          h = 0.021 * smooth(0, 0.4, t) * pow(1 - t, 0.55),
          T = t * S.teeth,
          tooth = t > 0.06 && t < 0.93 ? 0.0058 * (1 - (T - floor(T))) * smooth(0, 0.15, t) : 0;
        o[0] = X(d);
        o[1] = y + (v < 0.25 ? tooth : v < 0.75 ? -h * 0.45 : -h * (t < 0.4 ? 0.4 : 1));
        o[2] = v > 0.25 && v < 0.75 ? -0.0035 * (1 - t) : 0;
        o[3] = 0.06 * (1 - t);
        o[4] = 0.06 + v * 0.1;
      }),
      [0, 0, 0, 0],
      1,
    );
  }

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
    leg = (d, J, w, ph, k, s, row = ROW.leg) => {
      const [p, r] = jointed([[X(d), y, s * zc], ...J.map(([dx, yy, zz]) => [X(d) + dx, yy, s * zz])], w);
      limb(p, r, 6, (px, py) => [k, ph, clamp((y - py) / y), s], row);
    };
  for (const s of [-1, 1]) {
    // Eyes on short stalks beside the rostrum.
    const ez = S.car[0][3] + 0.012,
      ed = S.orbit - 0.004,
      ey = S.car[0][1] - 0.022,
      eye = new THREE.SphereGeometry(0.0185, 16, 12);
    eye.rotateX((s * PI) / 2);
    eye.translate(X(ed), ey, s * ez);
    {
      const uv = eye.attributes.uv;
      for (let i = 0; i < uv.count; i++) uv.setXY(i, 0.1, ROW.organ);
    }
    add(eye, [6, X(ed), ey, s * (ez + 0.018)]);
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
      tipX = X(S.rost[2]) + (kind === 'bee' || kind === 'tiger' ? 0.022 : 0.004);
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
      S.orbit * 1.02,
      0.04,
      oval,
      [0, 0, 0, s],
      (t, q) => [mix(0.0, 1, t), ROW.scale + q * 0.03],
      0.35,
    );
    const whip = (p, r, ph, n = low ? 8 : 14) => {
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
          (t) => [mix(0.8, 1, t), ROW.leg],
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
          () => [0.9, ROW.organ],
          0.3,
          6,
        );
    }
  }
  const g = mergeGeometries(parts);
  g.computeBoundingSphere();
  return g;
}

// A clutch carried under the first four plates.
export function clutchGeo(kind = 'female') {
  const S = SHAPES[kind],
    r = rng(5),
    parts = [];
  for (let i = 0; i < 34; i++) {
    const g = new THREE.IcosahedronGeometry(0.0125, 1),
      t = r(),
      d = mix(0.385, 0.6, t),
      a = S.abd[min(3, floor(t * 4))],
      s = r() < 0.5 ? -1 : 1;
    g.scale(1.25, 0.92, 0.92);
    g.rotateZ(r() * 3);
    g.translate(0.5 - d, mix(a[6] + 0.01, a[6] + 0.046, pow(r(), 1.3)) + 0.008 * t, s * r.r(0.006, 0.036));
    g.deleteAttribute('uv');
    parts.push(g);
  }
  return mergeGeometries(parts);
}

// Paints colour varieties on the graphics chip into one layered texture, each when it is first shown.
// A shader for one variety at a time compiles in a fraction of the time that one for all of them takes.
export class Skins {
  constructor(renderer) {
    this.renderer = renderer;
    this.painted = new Set();
    this.target = new THREE.WebGLArrayRenderTarget(1024, 256, VARIETIES.length, {
      depthBuffer: false,
      generateMipmaps: true,
      minFilter: THREE.LinearMipmapLinearFilter,
      magFilter: THREE.LinearFilter,
      anisotropy: 4,
    });
  }

  paint(variety) {
    const layer = VARIETIES.indexOf(variety);
    if (this.painted.has(layer)) return;
    this.painted.add(layer);
    const material = new THREE.ShaderMaterial({
      depthTest: false,
      vertexShader: 'varying vec2 v; void main(){ v = uv; gl_Position = vec4(position.xy, 0., 1.); }',
      fragmentShader: `varying vec2 v; const int K = ${layer};\n${SKIN}`,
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
  }
}

const SKIN = `    float h1(vec2 p){ p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
    float ns(vec2 p){ vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
    return mix(mix(h1(i), h1(i + vec2(1, 0)), f.x), mix(h1(i + vec2(0, 1)), h1(i + 1.), f.x), f.y); }
    float fb(vec2 p){ float a = .5, s = 0.; for (int i = 0; i < 5; i++){ s += a * ns(p); p = p * 2.03 + 7.7;
    a *= .5; } return s; }
    vec2 cell(vec2 p){ vec2 i = floor(p), f = fract(p); float d = 9., id = 0.;
    for (int x = -1; x <= 1; x++) for (int y = -1; y <= 1; y++){ vec2 g = vec2(x, y), o = vec2(h1(i + g), h1(i + g + 31.7));
    float q = length(g + o - f); if (q < d){ d = q; id = h1(i + g + 5.3); } } return vec2(d, id); }
    float dots(vec2 q, float scale, float r, float keep){ vec2 c = cell(q * scale);
    return smoothstep(r, r * .55, c.x) * step(1. - keep, c.y); }
    const vec4 CLEAR = vec4(.60, .64, .56, .17);
    int seg; float lt; // 0 carapace, 1-5 plates, 6 sixth, 7 fan
    void where(float u){ if (u < .36){ seg = 0; lt = clamp((u - .06) / .30, 0., 1.);
    } else if (u < .76){ float s = (u - .36) / .08; seg = int(s) + 1; lt = fract(s);
    } else if (u < .88){ seg = 6; lt = (u - .76) / .12; } else { seg = 7; lt = (u - .88) / .12; } }
    // Dense pigment: cell texture, freckles, gold specks along the back, thinner towards the free edges.
    vec4 solid(vec3 c, vec3 dark, float cover, float gold, vec2 q, float w){ float m = fb(q * 26.), f = fb(q * 90. + 3.);
    vec2 ce = cell(q * 150.); vec3 k = mix(dark, c, smoothstep(.2, .62, m * .6 + f * .4));
    k *= .90 + .22 * smoothstep(.6, .1, ce.x);
      k = mix(k, dark * .6, dots(q + 4., 85., .16, .16) * .55);
      k = mix(k, min(vec3(1.), c * 1.5 + vec3(.22, .13, .05)), dots(q + 1.7, 120., .22, .55 * smoothstep(.62, .05, w)) * gold);
      k = mix(k, vec3(.9, .82, .7), dots(q + 8., 46., .10, .22 * smoothstep(.55, .95, w)) * gold);
      float gap = smoothstep(cover - .10, cover + .10, fb(q * 15. + 9.) * .75 + fb(q * 60.) * .25 + .12 * smoothstep(.6, 1., w));
      vec4 o = mix(vec4(k, .96), vec4(mix(CLEAR.rgb, c, .35), .30), gap); return o; }
    // White cells of bee shrimp: bright islands with thin tan seams.
    vec4 white(vec2 q){ vec2 c = cell(q * 120.); float s = smoothstep(.42, .66, c.x + .12 * fb(q * 200.));
    return vec4(mix(vec3(.70, .69, .65), vec3(.40, .29, .20), s * .70), .985); }
    vec4 body(float u, float w){ where(u); vec2 q = vec2(u, w * .24);
    float e = (fb(q * 34.) - .5), e2 = (fb(q * 9. + 2.) - .5); vec4 c;
      float back = exp(-pow(w / .085, 2.));
      if (K == 0){ // wild: glassy, brown-green stipple, dark flecks at the plate edges
        float d = fb(q * 20.);
        c = mix(vec4(.42, .36, .20, .42), vec4(.24, .16, .06, .80), smoothstep(.34, .66, d));
        c = mix(c, vec4(.10, .06, .03, .9), max(dots(q, 70., .26, .5), dots(q + 3., 120., .24, .5)) * .85);
        if (seg > 0 && seg < 7) c = mix(c, vec4(.09, .055, .035, .8), smoothstep(.80, .97, lt + e * .35) * smoothstep(.98, .6, w) * .7);
        c = mix(c, vec4(.62, .50, .28, .75), back * .55); }
      else if (K == 1){ c = solid(vec3(.70, .055, .028), vec3(.42, .012, .012), .53 - .10 * smoothstep(.3, .9, w), .5, q, w);
      }
      else if (K == 2){ c = solid(vec3(.62, .034, .024), vec3(.40, .012, .011), .74 - .10 * smoothstep(.6, 1., w), 1., q, w);
      }
      else if (K == 3){ c = solid(vec3(.66, .014, .012), vec3(.42, .004, .006), 2., .35, q, w); c.a = .99; }
      else if (K == 4){ c = solid(vec3(.40, .008, .014), vec3(.17, .002, .006), 2., .06, q, w); c.a = .90; }
      else if (K == 5){ c = solid(vec3(.90, .56, .012), vec3(.70, .36, .006), .76 - .24 * smoothstep(.6, 1., w), .5, q, w);
      c = mix(c, vec4(1., .82, .16, 1.), smoothstep(.13, .07, w + e * .05) * smoothstep(.10, .2, u) * smoothstep(.93, .8, u));
      }
      else if (K == 6){ c = solid(vec3(.92, .27, .012), vec3(.72, .13, .006), .76 - .12 * smoothstep(.6, 1., w), .7, q, w);
      }
      else if (K == 7){ c = solid(vec3(.010, .052, .235), vec3(.003, .014, .075), .80, .25, q, w);
      c.rgb = mix(c.rgb, vec3(.004, .010, .040), smoothstep(.52, .70, fb(q * 13. + 5.)) * .7); }
      else if (K == 8){ c = solid(vec3(.17, .42, .66), vec3(.07, .24, .46), .56, .2, q, w);
      c = mix(vec4(.20, .46, .68, .40), c, .55); c.a *= .85; }
      else if (K == 9){ c = solid(vec3(.030, .024, .026), vec3(.008, .007, .009), .78, .22, q, w); }
      else if (K == 10){ c = solid(vec3(.050, .17, .030), vec3(.018, .075, .016), .72, .5, q, w); }
      else if (K == 11 || K == 12){ // rili: coloured head and tail, glassy middle
        vec3 a = K == 11 ? vec3(.74, .036, .022) : vec3(.014, .060, .26), b = K == 11 ? vec3(.46, .010, .010) : vec3(.004, .014, .07);
        vec4 s = solid(a, b, .80, .6, q, w);
        vec4 g = K == 11 ? vec4(.66, .60, .55, .16) : vec4(.30, .52, .70, .26);
        g = mix(g, vec4(a, .9), dots(q, 60., .22, .14));
        float mid = smoothstep(.335, .365, u + e * .08) * smoothstep(.665, .62, u + e2 * .16 + e * .05);
        c = mix(s, g, mid); }
      else if (K <= 15){ // bee: colour on the hind carapace and plates 3, 4 and 6; white between
        vec3 a = K == 13 ? vec3(.60, .010, .010) : vec3(.014, .010, .010), b = K == 13 ? vec3(.36, .004, .006) : vec3(.004, .003, .004);
        vec4 s = solid(a, b, K == 15 ? .52 : 2., .25, q, w);
        if (K == 15) s = mix(vec4(.40, .30, .20, .55), vec4(b, .96), max(smoothstep(.35, .15, w), max(dots(q, 62., .40, .95), smoothstep(.40, .52, u))));
        float x = u + e * .035 + e2 * .03, W = 0.;
        W = max(W, smoothstep(.085, .10, x) * smoothstep(.185, .165, x + .05 * w));
        W = max(W, smoothstep(.350, .360, x) * smoothstep(.522, .508, x));
        W = max(W, smoothstep(.592, .606, x + .02 * w) * smoothstep(.745, .728, x) * (K == 15 ? smoothstep(.62, .70, x) : 1.));
        W = max(W, smoothstep(.832, .846, x));
        W *= 1. - smoothstep(.55, .75, fb(q * 40. + 4.)) * .35;
        if (K == 15) W *= smoothstep(.62, .40, fb(q * 24.) + .12 * w); c = mix(s, white(q), W);
        if (seg == 7) c = mix(vec4(K == 13 ? vec3(.40, .02, .02) : vec3(.20, .10, .06), .85), white(q), smoothstep(.55, .62, lt + e * .1) * smoothstep(.93, .88, lt));
        if (seg == 0 && lt > .42 && lt < .47 && abs(w - .16) < .03) c = white(q);
        if (w > .60 && K != 15 && seg == 0) c = mix(c, vec4(.62, .16, .04, .95) * (K == 13 ? vec4(1.) : vec4(.4, .5, .6, 1.)), dots(q, 95., .30, .55) * .6);
        }
      else if (K == 16){ vec4 bl = solid(vec3(.10, .34, .66), vec3(.05, .20, .48), 2., .1, q, w), wt = vec4(.56, .68, .78, .97);
      c = mix(bl, wt, clamp(smoothstep(.34, .60, u + e * .10) * .92 + smoothstep(.5, .75, fb(q * 60.)) * .25, 0., 1.));
      }
      else { // tiger: glassy with one thin dark stripe near the hind edge of each plate
        bool blue = K == 18; vec4 g = blue ? vec4(.030, .085, .24, .88) : vec4(.56, .53, .38, .34);
        g = mix(g, blue ? vec4(.05, .14, .36, .92) : vec4(.62, .50, .22, .45), smoothstep(.35, .7, fb(q * 18.)));
        float s = 0.; float lean = (w - .4) * .55;
        if (seg >= 1 && seg <= 5){ float m = lt - .66 + lean + e * .35;
        s = smoothstep(.125, .075, abs(m)) * smoothstep(.0, .05, w) * smoothstep(.97, .90, w);
        s *= 1. - smoothstep(.62, .68, fb(q * 22. + 1.)) * .8;
        } else if (seg == 6){ s = smoothstep(.10, .06, abs(lt - .82 + e * .2)) + smoothstep(.08, .05, abs(lt - .30 + lean)) * smoothstep(.75, .5, w);
        }
        else if (seg == 0){ float m = abs(lt - .90 + (w - .5) * .30 + e * .16);
        s = smoothstep(.040, .024, m) * smoothstep(.10, .16, w) * smoothstep(.95, .85, w);
        m = abs(lt - .66 + (w - .62) * .7 + e * .2);
        s = max(s, smoothstep(.034, .020, m) * smoothstep(.40, .46, w) * smoothstep(.82, .74, w));
        m = abs(lt - .42 - (w - .4) * .5 + e * .2);
        s = max(s, smoothstep(.030, .018, m) * smoothstep(.22, .28, w) * smoothstep(.55, .48, w)); }
        c = mix(g, vec4(blue ? vec3(.004, .006, .020) : vec3(.030, .014, .010), .97), clamp(s, 0., 1.));
        if (seg == 7) c = mix(c, blue ? vec4(.10, .10, .22, .8) : vec4(.62, .26, .03, .72), smoothstep(0., .3, lt));
        }
      if (K <= 12 && seg == 7) c.a *= mix(1., .72, smoothstep(.2, .7, lt));
      if (seg == 7) c = mix(c, vec4(.7, .75, .7, .22), smoothstep(.93, .97, lt));
      if (u < .06) c.a = max(c.a, .55) * .92; return c; }
    vec3 pig(){ return K == 0 ? vec3(.30, .20, .10) : K == 1 ? vec3(.62, .07, .04) : K == 2 ? vec3(.66, .045, .03) : K == 3 ? vec3(.62, .014, .012) : K == 4 ? vec3(.34, .008, .012) : K == 5 ? vec3(.86, .52, .02) : K == 6 ? vec3(.86, .26, .02) : K == 7 ? vec3(.010, .05, .20) : K == 8 ? vec3(.20, .44, .64) : K == 9 ? vec3(.03, .025, .03) : K == 10 ? vec3(.06, .16, .03) : K == 11 ? vec3(.68, .04, .025) : K == 12 ? vec3(.02, .07, .26) : K == 13 ? vec3(.50, .02, .015) : K == 14 ? vec3(.10, .05, .035) : K == 15 ? vec3(.42, .18, .06) : K == 16 ? vec3(.12, .34, .62) : K == 17 ? vec3(.62, .28, .05) : vec3(.05, .09, .24);
    }
    // How much of the limbs is painted: grades differ mostly here.
    float limbCover(){ return K == 3 ? 1. : K == 4 ? .95 : K == 2 ? .72 : K == 7 || K == 9 ? .8 : K == 10 || K == 6 ? .6 : K == 11 || K == 12 ? .45 : K == 13 || K == 14 ? .6 : K == 16 ? .8 : K == 5 ? .22 : K == 8 ? .3 : K == 1 ? .28 : .35;
    }
    void main(){ vec4 c; vec3 P = pig(); float u = v.x;
      if (v.y < .70) c = body(u, v.y / .70);
      else if (v.y < .765){ if (u < .2) c = K == 18 ? vec4(.95, .30, .01, 1.) : K >= 13 ? vec4(.16, .075, .03, 1.) : vec4(.030, .020, .018, 1.); else if (u < .4) c = K == 7 || K == 8 || K == 12 || K == 9 || K == 10 ? vec4(.10, .13, .02, .9) : K >= 13 ? vec4(.12, .055, .02, 1.) : vec4(.42, .26, .02, .9); else if (u < .6) c = vec4(.085, .034, .012, 1.); else if (u < .8) c = vec4(.055, .034, .014, 1.); else c = vec4(mix(vec3(.52, .52, .42), P, .25), .32);
      }
      else if (v.y < .84){ float b = smoothstep(.42, .60, fb(vec2(u * 26., 3.7 + float(K))) + (limbCover() - .5) * .9);
      c = mix(vec4(.62, .66, .62, .42), vec4(P, .95), b);
      if (K == 13 || K == 14 || K == 15) c = mix(c, vec4(.9, .88, .82, .95), smoothstep(.62, .70, fb(vec2(u * 18., 9.))));
      c = mix(c, vec4(.75, .78, .74, .6), smoothstep(.90, .97, u)); }
      else if (v.y < .915){ float ring = .5 + .5 * sin(u * 420.);
      c = vec4(mix(P, vec3(.55, .58, .52), K >= 13 && K != 18 ? .15 : .45) * mix(.8, 1.15, ring), mix(.92, .5, u));
      }
      else { float b = smoothstep(.35, .65, fb(vec2(u * 14., v.y * 30. + float(K))) + (limbCover() - .45));
      c = mix(vec4(.62, .66, .60, .42), vec4(P, .88), b);
      if (K == 13 || K == 14 || K == 15) c = mix(c, vec4(.92, .9, .85, .97), smoothstep(.60, .66, ns(vec2(u * 9., 2.))));
      }
      gl_FragColor = vec4(sqrt(clamp(c.rgb, 0., 1.)), c.a); }`;

// aAnim: phase, walking, swimming, tail curl. aLook: variety, ripe ovary, youth (0 adult, 1 newborn), seed.
// aFade: how pale, 0 to 1, and opacity.
const MOVE = `{ float k = aPart.x, t = uTime, w = aAnim.y, sw = aAnim.z, ph = aAnim.x;
  if (k > .5 && k < 1.5) { float a = t * 7.5 + aPart.y + ph;
  transformed.x += aPart.z * (w * .045 * sin(a)) - sw * aPart.z * .06;
  transformed.y += aPart.z * (w * .03 * max(0., cos(a)) + sw * .055); }
  else if (k > 1.5 && k < 2.5) { float r2 = aPart.z * aPart.z;
  transformed.y += r2 * .08 * sin(t * 1.6 + aPart.y + ph + aPart.w);
  transformed.z += r2 * .10 * sin(t * 1.1 + aPart.y * 2. + ph * 1.3); transformed.x -= sw * aPart.z * .14; }
  else if (k > 2.5 && k < 3.5) { float a = t * 6.5 + aPart.y + ph;
  transformed.x += aPart.z * .022 * sin(a) * (1. - sw);
  transformed.y += aPart.z * (.024 * max(0., sin(a * 1.13)) + sw * .05); }
  else if (k > 3.5 && k < 4.5) { transformed.x += aPart.z * (.007 + sw * .03) * sin(t * (4. + sw * 10.) - aPart.y * 1.3 + ph);
  }
  else if (k > 4.5 && k < 5.5) { transformed.z += aPart.w * aPart.y * aPart.z * sw * .035; }
  else if (k > 6.5 && aLook.y < .5) transformed = vec3(.2, .27, 0.);
  float c = k < .5 ? aPart.z : (k > 3.5 && k < 4.5) ? clamp((.08 - transformed.x) / .5, 0., 1.) : (k > 4.5 && k < 5.5) ? clamp((.08 - transformed.x) / .5, 0., 1.2) : 0.;
  transformed.y -= aAnim.w * .20 * c * c; transformed.x += aAnim.w * .06 * c * c; }`;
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
        'attribute vec4 aPart, aAnim, aLook; attribute vec2 aFade; attribute float aThin; varying vec2 vSkin, vFade; varying vec4 vLook; varying float vThin, vEye; varying vec3 vObj;',
      extraVert: `vSkin = uv; vLook = aLook; vFade = aFade; vThin = aThin; vEye = aPart.x > 5.5 && aPart.x < 6.5 ? 1. : 0.;
vObj = position - aPart.yzw * vEye; ${MOVE}`,
    },
  );
  const f = m.onBeforeCompile;
  m.onBeforeCompile = (s) => {
    f(s);
    s.uniforms.uSkin = { value: skins.target.texture };
    s.fragmentShader = s.fragmentShader
      .replace(
        'varying float vTip;',
        'varying float vTip; varying vec2 vSkin, vFade; varying vec4 vLook; varying float vThin, vEye; varying vec3 vObj; uniform sampler2DArray uSkin;',
      )
      .replace(
        '#include <clipping_planes_fragment>',
        '#include <clipping_planes_fragment>\n if (!gl_FrontFacing && vThin < .5) discard;',
      )
      .replace(
        '#include <color_fragment>',
        `vec2 su = vSkin; if (su.y < .69 && su.x > .1 && su.x < .86) su.x += (vLook.w - .5) * .012;
vec4 sk = texture(uSkin, vec3(su, vLook.x)); sk.rgb *= sk.rgb; sk.rgb *= .88 + .24 * fract(vLook.w * 7.3);
        if (vEye > .5) { float r = length(vObj.xy) / .0185; vec3 iris = sk.rgb;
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
        'float rim_ = pow(1. - abs(dot(normalize(vViewPosition), normal)), 3.); diffuseColor.a = max(diffuseColor.a, rim_ * .55) * vFade.y;\n#include <opaque_fragment>',
      );
  };
  m.customProgramCacheKey = () => 'shrimp';
  return m;
}
export function eggMaterial() {
  const m = aquatic(
    new THREE.MeshPhysicalMaterial({ roughness: 0.3, clearcoat: 0.6, clearcoatRoughness: 0.2 }),
    {
      trans: 0.25,
      caustic: 0.7,
      vertPars: 'attribute vec4 aAnim; varying vec3 vE;',
      extraVert:
        'vE = position; float c_ = clamp((.08 - transformed.x) / .5, 0., 1.); transformed.y -= aAnim.w * .20 * c_ * c_; transformed.x += .003 * sin(uTime * 4. + position.x * 40. + aAnim.x);',
    },
  );
  m.customProgramCacheKey = () => 'eggs';
  return m;
}
// Eggs are yellow, or greenish in blue, black and green lines.
export const eggColor = ({ id, sp }) =>
  sp !== 'neo' ? 0x6b3a16 : /jelly|dream|carbon|black|jade/.test(id) ? 0xa8a52a : 0xd9a01c;
