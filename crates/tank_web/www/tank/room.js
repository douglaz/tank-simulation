// Everything around the water: wall, table, glass, the lit panel behind it and the light bar.
import * as THREE from 'three';
import { TAU, byLight, clamp, fbm, mix, shared, canvasTex } from './kit.js';
const { sin, PI } = Math;

const HASH = 'float h(vec2 q){ return fract(sin(dot(q, vec2(12.9898, 78.233))) * 43758.5453); }';
const WORLD = `varying vec3 p; varying vec2 v; void main(){ v = uv; p = (modelMatrix * vec4(position, 1.)).xyz;
  gl_Position = projectionMatrix * viewMatrix * vec4(p, 1.); }`;
const WALL = 0.07;

export class Room {
  constructor() {
    this.uniforms = {
      uDay: shared.uDay,
      uSky: shared.uSky,
      uWater: shared.uWater,
      uFog: shared.uFog,
      uTime: shared.uTime,
      uBox: shared.uBox,
      uRoom: { value: 1 },
      uGrow: { value: 0 },
    };
    const shader = (fragmentShader) =>
      new THREE.ShaderMaterial({ uniforms: this.uniforms, vertexShader: WORLD, fragmentShader });
    this.wall = shader(`varying vec3 p; uniform float uDay, uSky, uRoom; ${HASH}
      void main(){ vec2 a = p.xy / uRoom;
        vec2 q = (a - vec2(0., 3.3)) / vec2(7.2, 4.6); float g = exp(-dot(q, q));
        vec2 l = (a - vec2(0., 5.1)) / vec2(4.4, 1.5); float up = exp(-dot(l, l));
        vec3 day = vec3(.012, .015, .015) + vec3(.070, .078, .072) * g + vec3(.17, .152, .12) * up;
        vec3 night = vec3(.006, .008, .012) + vec3(.012, .019, .034) * g;
        // By daylight the eye is set for the room; beside the lamp the same wall looks nearly as dark as without it.
        vec3 sky = vec3(.225, .212, .188) * mix(.62, 1.14, smoothstep(-9., 9., a.x)) * mix(.8, 1.05, smoothstep(-2., 8., a.y));
        vec3 c = mix(mix(night, sky, uSky), day + sky * .12 * uSky, uDay) + (h(gl_FragCoord.xy) - .5) * .004;
        gl_FragColor = vec4(c, 1.); }`);
    // Bright where the eye rests, deep at the edges.
    this.back =
      shader(`varying vec3 p; varying vec2 v; uniform float uDay, uSky, uFog; uniform vec3 uWater, uBox; ${HASH}
      void main(){ vec2 q = (v - vec2(.60, .50)) / vec2(.44, .56); float g = exp(-dot(q, q) * 1.25);
        vec3 deep = vec3(.004, .042, .058), mid = vec3(.018, .185, .215), hi = vec3(.42, .80, .74);
        vec3 c = mix(deep, mid, smoothstep(0., .55, g)); c = mix(c, hi, smoothstep(.34, 1.1, g));
        c *= mix(.62, 1.1, v.y);
        vec3 night = mix(vec3(.004, .013, .030), vec3(.022, .062, .118), g), sky = mix(vec3(.064, .084, .076), vec3(.100, .125, .110), g);
        c = mix(mix(night, sky, uSky), c, uDay);
        if (p.y < uBox.y) c = mix(c, uWater, 1. - exp(-2. * uBox.z * uFog)); else c *= .82;
        c += (h(gl_FragCoord.xy) - .5) * .006; gl_FragColor = vec4(c, 1.); }`);
    // From the front the side panes act as mirrors: deep water with a blurred echo of the planting.
    this.side =
      shader(`varying vec3 p; uniform float uDay, uSky, uFog, uGrow, uTime; uniform vec3 uWater, uBox; ${HASH}
      float n(vec2 q){ vec2 i = floor(q), f = fract(q); f = f * f * (3. - 2. * f);
        return mix(mix(h(i), h(i + vec2(1, 0)), f.x), mix(h(i + vec2(0, 1)), h(i + 1.), f.x), f.y); }
      void main(){ float k = p.z / uBox.z * .5 + .5;
        vec3 c = mix(vec3(.030, .135, .150), vec3(.012, .060, .070), k) * mix(.6, 1.15, p.y / uBox.y);
        float top = uBox.y * (.3 + .5 * n(vec2(p.z * 2.3, 1.)) * (1. - k * .6)) * uGrow;
        float leaf = (1. - smoothstep(top - .5, top + .35, p.y)) * min(1., uGrow * 2.)
          * (.55 + .45 * n(vec2(p.z * 16. + sin(p.y * 3. + uTime * .5) * .15, p.y * 9.)));
        c = mix(c, vec3(.050, .115, .026) * mix(.5, 1.5, p.y / 2.6), leaf * .85);
        c = mix(mix(vec3(.004, .010, .018), mix(c, c.ggg, .45) * .5 + .022, uSky), c, uDay);
        if (p.y < uBox.y) c = mix(c, uWater, 1. - exp(-2. * uBox.z * uFog)); else c *= .5;
        gl_FragColor = vec4(c, 1.); }`);
    const grain = canvasTex(
      256,
      (u, v) => {
        const lines = sin((v * 9 + fbm(u * 1.5, v * 3, 5) * 1.6) * TAU) * 0.13;
        const k = clamp(0.5 + fbm(u * 2 + 3, v * 26, 1, 4) * 0.6 + lines);
        return [mix(38, 74, k), mix(27, 51, k), mix(20, 36, k)];
      },
      { srgb: true },
    );
    const standard = (o) => new THREE.MeshStandardMaterial(o);
    this.table = standard({ map: grain, roughness: 0.42, envMapIntensity: 0.8 });
    this.shade = standard({ color: 0x141413, roughness: 0.8 });
    this.pad = standard({ color: 0x0c0c0c, roughness: 0.9 });
    this.base = standard({ color: 0x12211e, roughness: 0.15 });
    this.metal = standard({ color: 0x1b1c1c, metalness: 0.85, roughness: 0.34 });
    this.pane = standard({
      color: 0x000000,
      roughness: 0.02,
      transparent: true,
      opacity: 0.05,
      envMapIntensity: 0.9,
      depthWrite: false,
    });
    this.edge = standard({
      color: 0x7fa79b,
      emissive: 0x2f7566,
      roughness: 0.15,
      transparent: true,
      opacity: 0.55,
    });
    this.glow = new THREE.MeshBasicMaterial();
  }

  build({ w, h, d, fill }, k) {
    const group = new THREE.Group();
    this.uniforms.uRoom.value = k;
    const add = (geometry, material, x, y, z, order = 0) => {
      const mesh = new THREE.Mesh(geometry, material);
      mesh.position.set(x, y, z);
      mesh.renderOrder = order;
      group.add(mesh);
      return mesh;
    };
    const box = (a, b, c, ...rest) => add(new THREE.BoxGeometry(a, b, c), ...rest);
    const plane = (a, b, ...rest) => add(new THREE.PlaneGeometry(a, b), ...rest);

    plane(60 * k, 30 * k, this.wall, 0, 4 * k, -5.5 * k);
    box(16 * k, 0.42, 5.2 * k, this.table, 0, -0.34, 0.35 * k).receiveShadow = true;
    box(15.4 * k, 6 * k, 4.8 * k, this.shade, 0, -0.55 - 3 * k, 0.3 * k);
    box(w + 0.1, 0.05, d + 0.1, this.pad, 0, -0.105, 0);
    box(w + 2 * WALL, WALL, d + 2 * WALL, this.base, 0, -WALL / 2, 0);

    const T = WALL;
    box(w + 2 * T, h, T, this.pane, 0, h / 2, d / 2 + T / 2, 20);
    for (const x of [-1, 1]) box(T, h, d, this.pane, x * (w / 2 + T / 2), h / 2, 0, 20);
    const e = 0.014;
    for (const z of [1, -1]) box(w + 2 * T, e, T, this.edge, 0, h, z * (d / 2 + T / 2), 21);
    for (const x of [-1, 1]) {
      box(T, e, d, this.edge, x * (w / 2 + T / 2), h, 0, 21);
      for (const z of [d / 2 + T, d / 2]) box(e, h, e, this.edge, x * (w / 2 + T), h / 2, z, 21);
      box(e * 0.8, h, e * 0.8, this.edge, (x * w) / 2, h / 2, d / 2, 21);
      const side = plane(d, fill, this.side, x * (w / 2 - 0.004), fill / 2, 0);
      side.rotation.y = (-x * PI) / 2;
    }
    plane(w, h, this.back, 0, h / 2, -d / 2 - 0.01);

    const length = w * 0.85;
    const deep = Math.min(0.85, d * 0.4);
    const y = h + 0.74 * k;
    box(length, 0.085, deep, this.metal, 0, y, 0);
    box(length - 0.2, 0.012, deep * 0.73, this.glow, 0, y - 0.048, 0);
    for (const x of [-1, 1])
      add(new THREE.CylinderGeometry(0.008, 0.008, 5 * k, 6), this.metal, (x * length) / 3, y + 2.5 * k, 0);
    return group;
  }

  light() {
    this.glow.color.setRGB(byLight(0.02, 0.07, 7), byLight(0.024, 0.072, 6.8), byLight(0.03, 0.07, 6.2));
    this.edge.emissiveIntensity = byLight(0.03, 0.1, 0.3);
    this.table.color.setScalar(byLight(1, 2.2, 1));
  }
}
