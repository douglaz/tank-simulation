// Shared helpers: noise, underwater shading, textures and shape builders. Units: 1 = 10 cm.
import * as THREE from 'three';

export const V3 = THREE.Vector3;
const { sin, cos, PI, abs, min, max, pow, cbrt, floor } = Math;
export const TAU = PI * 2;
export const clamp = (x, a = 0, b = 1) => min(b, max(a, x));
export const mix = (a, b, t) => a + (b - a) * t;
export const smooth = (a, b, x) => {
  const t = clamp((x - a) / (b - a));
  return t * t * (3 - 2 * t);
};

export function rng(seed) {
  let s = seed >>> 0;
  const f = () => {
    s = (s + 0x6d2b79f5) | 0;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  f.r = (a, b) => a + (b - a) * f();
  return f;
}

// --- noise -------------------------------------------------------------
// Most of the time before the first picture goes into these, so they are written out in plain numbers.
const [HASH_X, HASH_Y, HASH_Z] = [374761393, 668265263, 2147483647 ^ 0x5bd1e995];
const scatter = (h) => {
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
export const hash3 = (x, y, z) => scatter(Math.imul(x, HASH_X) ^ Math.imul(y, HASH_Y) ^ Math.imul(z, HASH_Z));
export function noise(x, y, z = 0) {
  const X = floor(x);
  const Y = floor(y);
  const Z = floor(z);
  let u = x - X;
  let v = y - Y;
  let w = z - Z;
  u = u * u * (3 - 2 * u);
  v = v * v * (3 - 2 * v);
  w = w * w * (3 - 2 * w);
  const x0 = Math.imul(X, HASH_X);
  const x1 = (x0 + HASH_X) | 0;
  const y0 = Math.imul(Y, HASH_Y);
  const y1 = (y0 + HASH_Y) | 0;
  const z0 = Math.imul(Z, HASH_Z);
  const z1 = (z0 + HASH_Z) | 0;
  const a = mix(scatter(x0 ^ y0 ^ z0), scatter(x1 ^ y0 ^ z0), u);
  const b = mix(scatter(x0 ^ y1 ^ z0), scatter(x1 ^ y1 ^ z0), u);
  const c = mix(scatter(x0 ^ y0 ^ z1), scatter(x1 ^ y0 ^ z1), u);
  const d = mix(scatter(x0 ^ y1 ^ z1), scatter(x1 ^ y1 ^ z1), u);
  return mix(mix(a, b, v), mix(c, d, v), w) * 2 - 1;
}
export const fbm = (x, y, z, o = 4) => {
  let a = 0.5,
    s = 0;
  for (let i = 0; i < o; i++) {
    s += a * noise(x, y, z);
    x = x * 2.03 + 7.1;
    y = y * 2.03 + 3.7;
    z = z * 2.03 + 1.3;
    a *= 0.5;
  }
  return s;
};
export const ridge = (x, y, z, o = 4) => {
  let a = 0.5,
    s = 0;
  for (let i = 0; i < o; i++) {
    s += a * (1 - abs(noise(x, y, z)));
    x = x * 2.1 + 5.2;
    y = y * 2.1 + 1.3;
    z = z * 2.1 + 8.8;
    a *= 0.5;
  }
  return s;
};

// A tank in drawing units: length, height, width, water level and mean bed depth.
// `k` compares it with the 60 cm tank that the layouts were composed in.
export function tankBox(sizeCm, fillCm, bedCm) {
  // A save can hold any size. Beyond these the drawing would have nothing to show.
  const [w, d, h] = sizeCm.map((cm) => clamp(cm / 10, 0.8, 30));
  const fill = clamp(fillCm / 10, h * 0.1, h * 0.985);
  const bed = clamp(bedCm / 10, 0, fill * 0.8);
  return { w, h, d, fill, bed, k: clamp(cbrt((w / 6) * (d / 3) * (h / 3.6)), 0.2, 3) };
}

// Substrate height: a bank that rises to the back and to both sides, with `box.bed` as its mean.
export function bedOf(box) {
  const relief = min(1, box.bed / 0.5);
  return (x, z) => {
    const u = (x / box.w) * 6;
    const back = smooth(0.5, -0.5, z / box.d);
    const bank = 0.45 + 1.17 * pow(back, 1.35) + 0.28 * back * smooth(0.4, 3, x < 0 ? -u : u * 0.8);
    return min(box.fill * 0.92, box.bed * bank * 0.96 + relief * 0.035 * fbm(x * 1.4, z * 1.4, 3));
  };
}

// --- algae ----------------------------------------------------------------
// How thick algae grow at a point, about 1 on average over the panes: in patches, and more in the light near the top and
// on upper sides. `growth` and GROWTH are the same.
export const growth = ({ x, y, z }, n, { fill }) => {
  const patch = 0.5 + 0.5 * sin(x * 5 + 1.6 * sin(z * 3.7 + y * 1.8)) * sin(y * 4.3 + 1.4 * sin(x * 3 - z * 2.7) + 0.9);
  const light = mix(0.4, 1, clamp(y / fill)) * mix(0.25, 1, smooth(-0.6, 0.6, n.y));
  return 4.5 * patch * light;
};
export const GROWTH = `float growth(vec3 p, vec3 n) {
  float patch_ = .5 + .5 * sin(p.x * 5. + 1.6 * sin(p.z * 3.7 + p.y * 1.8)) * sin(p.y * 4.3 + 1.4 * sin(p.x * 3. - p.z * 2.7) + .9);
  float light = mix(.4, 1., clamp(p.y / uBox.y, 0., 1.)) * mix(.25, 1., smoothstep(-.6, .6, n.y));
  return 4.5 * patch_ * light; }`;

// --- shared underwater shading -------------------------------------------
export const shared = {
  uTime: { value: 0 },
  uCaustic: { value: null },
  uDay: { value: 1 }, // the lamp, 0 to 1
  uSky: { value: 1 }, // daylight in the room, 0 to 1
  uLight: { value: 1 }, // what falls on things in the water from both, 0 to 1
  uMurk: { value: 0.1 },
  uFog: { value: 0.02 }, // extinction per unit of water looked through
  uWater: { value: new THREE.Color(0.3, 0.56, 0.56) },
  uCausticOn: { value: 1 },
  uFlow: { value: 1 },
  uAlg: { value: 0 }, // on stones and wood
  uPanes: { value: new THREE.Vector4() }, // on the front, back, left and right pane
  uCells: { value: null }, // how they lie there: see panes.js
  uUneven: { value: false },
  uBox: { value: new V3(3, 3.24, 1.5) }, // half length, water level, half width
  uWatch: { value: new THREE.Vector4() }, // the shrimp in the close-up, and how far leaves give way to it
  uAlong: { value: new V3() }, // from its middle to its head
};

// A value for the light of now, from those at night, by daylight alone and under the lamp.
export const byLight = (night, sky, lamp) => mix(mix(night, sky, shared.uSky.value), lamp, shared.uDay.value);

// Leaves and twigs between the lens and the watched shrimp are left out, softly towards the edge, as if the lens had
// been pushed in past them. Those behind it, beside it and at its feet stay. Without samples to share a pixel
// between a leaf and what is behind it, a pattern of whole pixels does it. The gap ends `reach` half lengths beside it.
const GIVE_WAY = (samples, reach) => `if (uWatch.w > 0.) {
  vec3 to = uWatch.xyz - cameraPosition, at = vWp - cameraPosition; float far = length(to); to /= far;
  float z = dot(at, to), s = length(uAlong);
  // Where the line of sight through this point passes the shrimp, measured from its body.
  vec3 p = (at / max(z, .001) - to) * far, a = uAlong - to * dot(uAlong, to);
  p -= a * clamp(dot(p, a) / max(dot(a, a), 1e-6), -1., 1.);
  float gap = uWatch.w * (1. - smoothstep(.4, 1., length(p) / (s * ${reach.toFixed(2)}))) * smoothstep(.15, .5, (far - z) / s);
  float grid = fract(52.9829 * fract(dot(gl_FragCoord.xy, vec2(.06711, .00584))));
  ${samples ? 'diffuseColor.a *= clamp(1. - gap + (grid - .5) * .25 * step(.001, gap), 0., 1.); if (diffuseColor.a < .1) discard;' : 'if (gap > grid) discard;'} }`;

// Most that the water moves a point of a plant along x and z, as shares of its height above the root.
export const SWINGS = [0.053, 0.022];
// Where the water has moved point `p` of a plant rooted at `root`, as the shader below does it.
export function sway(p, [x, y, z, w]) {
  const [t, flow] = [shared.uTime.value, shared.uFlow.value];
  const h = max(0, p.y - y);
  const ph = x * 1.7 + z * 2.3 + w;
  p.x += flow * h * (0.035 * sin(t * 0.9 + ph + h * 1.1) + 0.018 * sin(t * 2.1 + ph * 1.7 + h * 2));
  p.z += flow * h * 0.022 * sin(t * 1.1 + ph * 1.3 + h);
  return p;
}

// Water tint, caustics and leaf translucency on any standard material. With `giveWay`, the samples of a pixel,
// it leaves the watched shrimp free. On what `grows`, algae do.
export function aquatic(
  mat,
  { sway = false, trans = 0, extraVert = '', extraFrag = '', vertPars = '', caustic = 1, giveWay = null, reach = 1, grows = false } = {},
) {
  mat.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, shared);
    s.vertexShader = s.vertexShader
      .replace(
        '#include <common>',
        `#include <common>
      uniform float uTime, uFlow; varying vec3 vWp; varying float vTip;
      ${sway ? 'attribute vec4 aRoot;' : ''} ${vertPars}`,
      )
      .replace(
        '#include <begin_vertex>',
        `#include <begin_vertex>
      ${extraVert}`,
      )
      .replace(
        '#include <project_vertex>',
        `
      vec4 mvPosition = vec4(transformed, 1.0);
      #ifdef USE_INSTANCING
        mvPosition = instanceMatrix * mvPosition;
      #endif
      vec4 wp_ = modelMatrix * mvPosition; vTip = 0.;
      ${
        sway
          ? `float hh = max(0., wp_.y - aRoot.y); vTip = hh;
        float ph = aRoot.x * 1.7 + aRoot.z * 2.3 + aRoot.w;
        wp_.x += uFlow * hh * (.035 * sin(uTime * .9 + ph + hh * 1.1) + .018 * sin(uTime * 2.1 + ph * 1.7 + hh * 2.));
        wp_.z += uFlow * hh * .022 * sin(uTime * 1.1 + ph * 1.3 + hh);`
          : ''
      }
      vWp = wp_.xyz;
      mvPosition = viewMatrix * wp_;
      gl_Position = projectionMatrix * mvPosition;`,
      );
    s.fragmentShader = s.fragmentShader
      .replace(
        '#include <common>',
        `#include <common>
      uniform float uTime, uLight, uMurk, uFog, uCausticOn; uniform vec3 uWater, uBox; uniform sampler2D uCaustic;
      varying vec3 vWp; varying float vTip; ${giveWay === null ? '' : 'uniform vec4 uWatch; uniform vec3 uAlong;'}
      ${grows ? `uniform float uAlg; ${GROWTH}` : ''}`,
      )
      .replace(
        '#include <lights_fragment_end>',
        `#include <lights_fragment_end>
      { float dep = max(0., uBox.y - vWp.y);
        vec2 cp = vWp.xz * .33 + vec2(vWp.y * .05, vWp.y * .03);
        float c1 = texture2D(uCaustic, cp).r, c2 = texture2D(uCaustic, cp * .73 + .37).r;
        float ca = (c1 * .65 + min(c1, c2) * 2.4) * 1.45 + .42;
        float on = step(vWp.y, uBox.y) * uCausticOn * ${caustic.toFixed(2)};
        // Clear water takes the red out of the light, murky water all but its own colour.
        vec3 own = uWater / max(max(uWater.r, uWater.g), max(uWater.b, 1e-4));
        vec3 att = exp(-dep * mix(vec3(.20, .055, .07), .10 + .42 * (1. - own), clamp(uMurk * 1.6, 0., 1.)));
        vec3 k = mix(vec3(1.), ca * att, on);
        reflectedLight.directDiffuse *= k; reflectedLight.directSpecular *= k * .55;
        ${trans ? `reflectedLight.directDiffuse += diffuseColor.rgb * ${trans.toFixed(2)} * uLight * k * (.45 + .55 * smoothstep(0., 1.6, vTip));` : ''}
      }`,
      )
      .replace(
        '#include <opaque_fragment>',
        `
      ${grows ? 'if (uAlg > .005) outgoingLight = mix(outgoingLight, outgoingLight * vec3(.46, .80, .33) + vec3(.004, .010, .001) * uLight, 1. - exp(-2.5 * uAlg * growth(vWp, inverseTransformDirection(normal, viewMatrix))));' : ''}
      ${extraFrag} ${giveWay === null ? '' : GIVE_WAY(giveWay, reach)}
      #include <opaque_fragment>
      if (vWp.y < uBox.y + .02) {
        vec3 rd = vWp - cameraPosition; float L = length(rd);
        float tz = (uBox.z - cameraPosition.z) / min(-1e-4, rd.z);
        float path = cameraPosition.z > uBox.z ? L * clamp(1. - tz, 0., 1.) : L;
        float f = 1. - exp(-path * uFog);
        gl_FragColor.rgb = mix(gl_FragColor.rgb, uWater, f);
      }`,
      );
  };
  mat.customProgramCacheKey = () => [sway, trans, extraVert, extraFrag, vertPars, caustic, giveWay, reach, grows].join('|');
  return mat;
}

// --- generated textures ----------------------------------------------------
export function canvasTex(size, fn, { srgb = false, repeat = [1, 1] } = {}) {
  const d = new Uint8Array(size * size * 4);
  for (let y = 0; y < size; y++)
    for (let x = 0; x < size; x++) {
      const c = fn(x / size, y / size);
      const i = (y * size + x) * 4;
      d[i] = c[0];
      d[i + 1] = c[1];
      d[i + 2] = c[2];
      d[i + 3] = 255;
    }
  const t = new THREE.DataTexture(d, size, size);
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.repeat.set(...repeat);
  t.magFilter = THREE.LinearFilter;
  t.minFilter = THREE.LinearMipmapLinearFilter;
  t.generateMipmaps = true;
  t.anisotropy = 4;
  if (srgb) t.colorSpace = THREE.SRGBColorSpace;
  t.needsUpdate = true;
  return t;
}
export function normalTex(size, h, strength, repeat) {
  const g = new Float32Array(size * size);
  for (let y = 0; y < size; y++)
    for (let x = 0; x < size; x++) {
      // Blend across the seam so the texture tiles.
      const [u, v] = [x / size, y / size];
      const [s, t] = [smooth(0.8, 1, u), smooth(0.8, 1, v)];
      const across = (v) => (s ? mix(h(u, v), h(u - 1, v), s) : h(u, v));
      g[y * size + x] = t ? mix(across(v), across(v - 1), t) : across(v);
    }
  const at = (x, y) => g[((y + size) % size) * size + ((x + size) % size)];
  return canvasTex(
    size,
    (u, v) => {
      const x = Math.round(u * size),
        y = Math.round(v * size);
      const n = new V3(
        (at(x - 1, y) - at(x + 1, y)) * strength,
        (at(x, y - 1) - at(x, y + 1)) * strength,
        1,
      ).normalize();
      return [n.x * 127 + 128, n.y * 127 + 128, n.z * 127 + 128];
    },
    { repeat },
  );
}

// --- geometry helpers ------------------------------------------------------
// A tube along points with a radius function; keeps a stable frame. Its ends are open unless `closed`.
export function tube(pts, radius, radial = 8, bump = null, closed = false) {
  const curve = new THREE.CatmullRomCurve3(pts, false, 'centripetal'),
    n = max(3, Math.round((curve.getLength() * 26) / max(0.4, radius(0) * 7))) | 0;
  const p = [],
    uv = [],
    idx = [],
    fr = curve.computeFrenetFrames(n, false),
    q = new V3(),
    L = curve.getLength();
  for (let i = 0; i <= n; i++) {
    const t = i / n;
    curve.getPointAt(t, q);
    const r = radius(t);
    for (let j = 0; j <= radial; j++) {
      const a = (j / radial) * TAU,
        d = new V3().addScaledVector(fr.normals[i], cos(a)).addScaledVector(fr.binormals[i], sin(a));
      const rr = r * (bump ? 1 + bump(t * L, a, r) : 1);
      p.push(q.x + d.x * rr, q.y + d.y * rr, q.z + d.z * rr);
      uv.push(j / radial, t * L);
      if (i && j) {
        const c = i * (radial + 1) + j;
        idx.push(c, c - 1, c - radial - 2, c, c - radial - 2, c - radial - 1);
      }
    }
  }
  const end = n * (radial + 1);
  for (let j = 2; closed && j < radial; j++) idx.push(0, j, j - 1, end, end + j - 1, end + j);
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.Float32BufferAttribute(p, 3));
  g.setAttribute('uv', new THREE.Float32BufferAttribute(uv, 2));
  g.setIndex(idx);
  g.computeVertexNormals();
  // Close the shading seam.
  const N = g.attributes.normal;
  for (let i = 0; i <= n; i++) {
    const a = i * (radial + 1),
      b = a + radial;
    const m = new V3(N.getX(a) + N.getX(b), N.getY(a) + N.getY(b), N.getZ(a) + N.getZ(b)).normalize();
    N.setXYZ(a, m.x, m.y, m.z);
    N.setXYZ(b, m.x, m.y, m.z);
  }
  return g;
}
export const tint = (g, fn) => {
  const P = g.attributes.position,
    c = new Float32Array(P.count * 3),
    col = new THREE.Color();
  for (let i = 0; i < P.count; i++) {
    fn(col, P.getX(i), P.getY(i), P.getZ(i), i);
    c.set([col.r, col.g, col.b], i * 3);
  }
  g.setAttribute('color', new THREE.BufferAttribute(c, 3));
  return g;
};
