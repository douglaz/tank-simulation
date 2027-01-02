// Aquarium stones a keeper can tell apart: Ryuoh (sold as Seiryu), Ohko (dragon stone) and lava rock.
import * as THREE from 'three';
import { V3, clamp, mix, smooth, rng, hash3, noise, fbm, ridge, aquatic, shared, tint } from './kit.js';
const { sin, cos, abs, min, max, pow, sqrt, floor } = Math;

const worley = (x, y, z) => {
  const X = floor(x),
    Y = floor(y),
    Z = floor(z);
  let a = 9;
  for (let i = -1; i < 2; i++)
    for (let j = -1; j < 2; j++)
      for (let k = -1; k < 2; k++) {
        const p = X + i,
          q = Y + j,
          r = Z + k,
          dx = p + hash3(p, q, r) - x,
          dy = q + hash3(p + 57, q, r) - y,
          dz = r + hash3(p, q + 91, r) - z,
          d = dx * dx + dy * dy + dz * dz;
        if (d < a) a = d;
      }
  return sqrt(a);
};

// A crease rounded to a width the mesh can carry: sharper ones turn into saw teeth along the outline.
const crease = (n, soft) => 1 + soft - sqrt(n * n + soft * soft);

// A ball whose triangles share their corners. Its corners lie further apart than 1e-4.
const balls = new Map();
function ball(detail) {
  if (!balls.has(detail)) {
    const { array: P } = new THREE.IcosahedronGeometry(1, detail).attributes.position;
    const [seen, corners] = [new Map(), []];
    const index = Array.from({ length: P.length / 3 }, (_, i) => {
      const [x, y, z] = [P[i * 3], P[i * 3 + 1], P[i * 3 + 2]];
      const key = (floor(x * 1e4 + 0.5) * 32768 + floor(y * 1e4 + 0.5)) * 32768 + floor(z * 1e4 + 0.5);
      if (!seen.has(key)) seen.set(key, corners.push(x, y, z) / 3 - 1);
      return seen.get(key);
    });
    const g = new THREE.BufferGeometry().setAttribute('position', new THREE.Float32BufferAttribute(corners, 3));
    balls.set(detail, g.setIndex(index));
  }
  return balls.get(detail).clone();
}

export function stoneGeo(type, seed, low = false) {
  const r = rng(seed),
    g = ball(low ? 22 : type === 'lava' ? 30 : 42),
    P = g.attributes.position,
    v = new V3(),
    shade = new Float32Array(P.count);
  const cuts = Array.from({ length: type === 'ryuoh' ? 15 : 7 }, () => {
      const n = new V3(r() * 2 - 1, r() * 1.7 - 0.6, r() * 2 - 1).normalize();
      return [n, r.r(0.56, 0.92)];
    }),
    lean = r.r(0.5, 0.9) * (r() < 0.5 ? -1 : 1);
  for (let i = 0; i < P.count; i++) {
    v.fromBufferAttribute(P, i);
    const hard = type === 'ryuoh' ? 0.95 : type === 'ohko' ? 0.7 : 0.35;
    for (const [n, d] of cuts) {
      const k = v.dot(n) - d;
      if (k > 0) v.addScaledVector(n, -k * hard);
    }
    let k = 1,
      s = 1;
    if (type === 'ryuoh') {
      // folded, bedded limestone: knife ridges and gullies along one lean
      const a = v.y * 1.0 + v.x * lean,
        w = fbm(v.x * 1.6, v.y * 1.6, v.z * 1.6 + seed, 3) * 1.1,
        b = crease(noise(a * 3.4 + w * 2, v.z * 1.5 + seed, v.x * 0.9), 0.08),
        c = crease(noise(a * 8 + w * 4, v.z * 3.2, seed + v.x * 2.4), 0.16);
      k =
        1 +
        0.34 * (pow(b, 2.2) - 0.55) +
        0.13 * (pow(c, 2) - 0.5) +
        0.04 * noise(v.x * 9, v.y * 9, v.z * 9);
      s = clamp(0.25 + 0.55 * pow(b, 2) + 0.35 * pow(c, 2));
    } else if (type === 'ohko') {
      // weathered claystone: overlapping scoops with thin walls between them
      const wx = v.x + 0.25 * noise(v.x * 2, v.y * 2, seed),
        wy = v.y * 1.25 + 0.25 * noise(v.z * 2, v.x * 2, seed + 4),
        d = worley(wx * 2.3 + seed, wy * 2.3, v.z * 2.3),
        e = worley(wx * 5.2 + seed, wy * 5.2 + 3, v.z * 5.2),
        p1 = smooth(0.55, 0.12, d),
        p2 = smooth(0.5, 0.14, e);
      k = 1.05 + 0.16 * fbm(v.x * 1.7, v.y * 1.7, v.z * 1.7 + seed, 3) - 0.3 * p1 - 0.11 * p2;
      s = 1 - 0.72 * max(p1, p2 * 0.75);
    } else {
      const e = worley(v.x * 6 + seed, v.y * 6, v.z * 6),
        p = smooth(0.46, 0.16, e);
      k = 1 + 0.3 * fbm(v.x * 2, v.y * 2, v.z * 2 + seed, 4) - 0.075 * p;
      s = 1 - 0.7 * p;
    }
    v.multiplyScalar(k);
    shade[i] = s;
    P.setXYZ(i, v.x, v.y, v.z);
  }
  g.rotateZ(r.r(-0.25, 0.25));
  return { g, shade };
}
export function paintStone(type, g, shade, seed, ground) {
  const N = g.attributes.normal,
    C = new THREE.Color();
  return tint(g, (c, x, y, z, i) => {
    const s = shade[i],
      n = clamp(0.5 + fbm(x * 3, y * 5, z * 3 + seed, 4) * 1.1);
    if (type === 'ryuoh') {
      c.setRGB(mix(0.048, 0.175, n), mix(0.056, 0.19, n), mix(0.066, 0.2, n));
      c.multiplyScalar(mix(0.38, 1.15, s));
    } else if (type === 'ohko') {
      c.setRGB(mix(0.2, 0.4, n), mix(0.105, 0.225, n), mix(0.045, 0.105, n));
      c.lerp(C.setRGB(0.17, 0.17, 0.11), 0.5 * smooth(0.55, 0.8, 0.5 + fbm(x * 2 + 5, y * 2, z * 2, 3)));
      c.multiplyScalar(mix(0.3, 1.1, s));
    } else {
      c.setRGB(mix(0.045, 0.165, n), mix(0.022, 0.055, n), mix(0.018, 0.036, n));
      c.multiplyScalar(mix(0.3, 1.1, s));
    }
    if (ground) c.multiplyScalar(mix(0.5, 1, smooth(-0.08, 0.4, y - ground(x, z))));
    if (ground && N.getY(i) > 0.6) c.lerp(C.setRGB(0.09, 0.13, 0.045), 0.2 * clamp(n * 1.6 - 0.5));
  });
}
// Fine relief and mineral veins are worked out per pixel, so they stay sharp close up.
export function stoneMaterial(type) {
  const H = {
    ryuoh:
      'float a = p.y * 1.0 + p.x * .7; float w = n3(p * 3.) * 1.5; return .55 * (1. - abs(n3(vec3(a * 11. + w * 2., p.z * 6., p.x * 4.)) * 2. - 1.)) + .30 * fine(65., .5, 1. - abs(n3(vec3(a * 30. + w * 5., p.z * 13., p.x * 8.)) * 2. - 1.)) + .10 * fine(140., .5, 1. - abs(n3(vec3(a * 70. + w * 9., p.z * 34., p.x * 22.)) * 2. - 1.)) + .07 * fine(190., .5, n3(p * 190.));',
    ohko: 'float d = wl(p * 9.); return -.8 * (1. - smoothstep(.1, .5, d)) + .30 * n3(p * 14.) - .22 * fine(24., .25, (1. - smoothstep(.1, .45, wl(p * 24.)))) + .06 * fine(170., .5, n3(p * 170.));',
    lava: 'return -1.0 * (1. - smoothstep(.20, .46, wl(p * 16.))) - .7 * fine(41., .2, (1. - smoothstep(.2, .44, wl(p * 41.)))) + .3 * fine(70., .5, n3(p * 70.));',
  }[type];
  const col = {
    ryuoh:
      'diffuseColor.rgb *= mix(.45, 1.22, smoothstep(.35, .95, relief)) * mix(.82, 1.16, fine(150., .5, n3(vWp * 150.))); vec3 vq = vWp * 2.1 + vec3(n3(vWp * 5.), n3(vWp * 5. + 9.), 0.) * .9; float v1 = abs(n3(vq + 3.) - .5), v2 = abs(n3(vWp * 6.5 + vec3(n3(vWp * 11.)) * .8 + 17.) - .5); float vn = (1. - smoothstep(.004, .016, v1)) + (1. - smoothstep(.003, .012, v2)) * smoothstep(.45, .62, n3(vWp * 2.6 + 40.)) * .8; diffuseColor.rgb = mix(diffuseColor.rgb, vec3(.62, .62, .58), clamp(vn, 0., 1.) * .85);',
    ohko: 'diffuseColor.rgb *= mix(.42, 1.12, smoothstep(-.6, .45, relief)) * mix(.80, 1.12, fine(130., .5, n3(vWp * 130.)));',
    lava: 'diffuseColor.rgb *= mix(.22, 1.15, smoothstep(-1.1, .1, relief));',
  }[type];
  const m = aquatic(
    new THREE.MeshStandardMaterial({
      vertexColors: true,
      roughness: type === 'ryuoh' ? 0.72 : 0.95,
      envMapIntensity: type === 'ryuoh' ? 0.4 : 0.18,
    }),
    { grows: true },
  );
  const f = m.onBeforeCompile;
  m.onBeforeCompile = (s) => {
    f(s);
    s.fragmentShader = s.fragmentShader
      .replace(
        'uniform float uTime, uLight',
        `
    float h3(vec3 p){ p = fract(p * vec3(.1031, .1030, .0973)); p += dot(p, p.yxz + 33.33);
    return fract((p.x + p.y) * p.z); }
    float n3(vec3 p){ vec3 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
    return mix(mix(mix(h3(i), h3(i + vec3(1, 0, 0)), f.x), mix(h3(i + vec3(0, 1, 0)), h3(i + vec3(1, 1, 0)), f.x), f.y), mix(mix(h3(i + vec3(0, 0, 1)), h3(i + vec3(1, 0, 1)), f.x), mix(h3(i + vec3(0, 1, 1)), h3(i + 1.), f.x), f.y), f.z);
    }
    float wl(vec3 p){ vec3 i = floor(p), f = fract(p); float d = 9.;
    for (int x = -1; x < 2; x++) for (int y = -1; y < 2; y++) for (int z = -1; z < 2; z++){ vec3 g = vec3(x, y, z), o = g + vec3(h3(i + g), h3(i + g + 57.), h3(i + g + 113.)) - f;
    d = min(d, dot(o, o)); } return sqrt(d); }
    // Detail of f cells a unit gives way to its average before a cell is smaller than a few pixels.
    float px; float fine(float f, float mean, float v){ return mix(v, mean, smoothstep(.12, .38, f * px)); }
    float ht(vec3 p){ ${H} }
    uniform float uTime, uLight`,
      )
      .replace('#include <color_fragment>', `#include <color_fragment>\n px = max(length(dFdx(vWp)), length(dFdy(vWp))); float relief = ht(vWp); ${col}`)
      .replace(
        '#include <normal_fragment_maps>',
        // Close up the slope is measured exactly; far away the difference between pixels is enough.
        `{ vec3 sx = dFdx(-vViewPosition), sy = dFdy(-vViewPosition), gv;
          float dx = dFdx(relief), dy = dFdy(relief);
          if (length(sx) + length(sy) > .006) {
            vec3 r1 = cross(sy, normal), r2 = cross(normal, sx); float det = dot(sx, r1);
            gv = sign(det) * (dx * r1 + dy * r2) / max(abs(det), 1e-9);
          } else {
            float e = .0025;
            gv = vec3(ht(vWp + vec3(e, 0, 0)), ht(vWp + vec3(0, e, 0)), ht(vWp + vec3(0, 0, e))) - relief;
            gv = (viewMatrix * vec4(gv / e, 0.)).xyz; gv -= normal * dot(gv, normal);
          }
          normal = normalize(normal - gv * ${type === 'ryuoh' ? '.050' : type === 'ohko' ? '.052' : '.022'}); }`,
      );
  };
  m.customProgramCacheKey = () => 'stone-' + type;
  return m;
}
