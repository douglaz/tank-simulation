// The water itself: surface, light shafts, algae on the glass, and what moves in it:
// bubbles, drifting specks, food, and the filter's glass pipes.
import * as THREE from 'three';
import { Reflector } from 'three/addons/objects/Reflector.js';
import { PIPE } from './ground.js';
import { LIE } from './panes.js';
import { GROWTH, V3, TAU, aquatic, clamp, mix, rng, shared, tube } from './kit.js';
const { sin, cos, PI, max, min, pow, floor } = Math;

const RIPPLE = `uniform float uStir; vec2 rip(vec2 p, float t){ vec2 g = vec2(0.); float a = 1.;
  for (int i = 0; i < 5; i++){ float f = float(i); vec2 d = vec2(cos(f * 2.1 + .4), sin(f * 2.1 + .4));
    float k = 3.1 * pow(1.62, f); g += d * cos(dot(p, d) * k + t * (1.3 + f * .55)) * a; a *= .72; }
  return g * uStir; }`;
const NOISE = `float h(vec2 p){ return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453); }
  float grain(vec2 p){ vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
    return mix(mix(h(i), h(i + vec2(1, 0)), f.x), mix(h(i + vec2(0, 1)), h(i + 1.), f.x), f.y); }`;
// The film on the water, 0 to 1: patches that drift, and close as it thickens. It calms the ripples, dulls what the
// surface mirrors and has a faint sheen under a strong light.
const SKIN = `uniform float uSkin; ${NOISE}
  float skin(vec2 p){ if (uSkin <= 0.) return 0.;
    p += vec2(grain(p * .6 + uTime * .012), grain(p * .6 + 7. - uTime * .009)) * 1.3;
    float n = grain(p * .9) * .62 + grain(p * 2.6) * .26 + grain(p * 7.) * .12;
    return uSkin * smoothstep(0., 1., (n - .74 + .36 * uSkin) / .12); }
  vec3 sheen(vec2 p, float tilt){ return .5 + .5 * cos(6.283 * (vec3(0., .33, .67) + grain(p * 1.7) * 1.4 + tilt)); }`;
const WORLD = `varying vec3 w; varying vec2 v; void main(){ v = position.xy;
  w = (modelMatrix * vec4(position, 1.)).xyz; gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.); }`;

const PELLETS = 36;
const MEAL = 12;
// Seconds that a water change pours before it ebbs away. In real time its hours are too long to pour through.
const POUR_S = 30;

// Round sprites with a size and an opacity each.
class Specks {
  constructor(count, look, blending) {
    this.count = count;
    this.position = new THREE.BufferAttribute(new Float32Array(count * 3), 3);
    this.size = new THREE.BufferAttribute(new Float32Array(count * 2), 2);
    const g = new THREE.BufferGeometry();
    g.setAttribute('position', this.position);
    g.setAttribute('aS', this.size);
    this.material = new THREE.ShaderMaterial({
      transparent: true,
      depthWrite: false,
      blending,
      uniforms: { uLight: shared.uLight, uPx: { value: 1 } },
      vertexShader: `attribute vec2 aS; varying float vA; uniform float uPx; void main(){ vA = aS.y;
        vec4 q = modelViewMatrix * vec4(position, 1.); gl_Position = projectionMatrix * q;
        gl_PointSize = vA > 0. ? max(1.2, aS.x * uPx / -q.z) : 0.; }`,
      fragmentShader: `varying float vA; uniform float uLight; void main(){
        vec2 q = gl_PointCoord * 2. - 1.; float r = length(q); if (r > 1.) discard; ${look} }`,
    });
    this.points = new THREE.Points(g, this.material);
    this.points.frustumCulled = false;
    this.points.renderOrder = 10;
  }
  set(i, x, y, z, size, alpha) {
    this.position.setXYZ(i, x, y, z);
    this.size.setXY(i, size, alpha);
  }
  flush() {
    this.position.needsUpdate = this.size.needsUpdate = true;
  }
}

const BUBBLE = `float rim = smoothstep(.55, .95, r) * (1. - smoothstep(.95, 1., r));
  float hi = (1. - smoothstep(.0, .34, length(q - vec2(-.3, -.38))));
  float lo = (1. - smoothstep(.1, .45, length(q - vec2(.25, .4)))) * .3;
  gl_FragColor = vec4(mix(vec3(.25, .32, .4), vec3(.9, 1., .98), uLight) * (rim * .75 + hi * 1.5 + lo + .10),
    vA * (rim * .8 + hi + lo + .10));`;
const SPECK = 'gl_FragColor = vec4(mix(vec3(.12, .2, .3), vec3(.85, 1., .92), uLight), vA * (1. - r) * .55);';

export class Water {
  constructor({ bubbles, specks, mirror }) {
    this.r = rng(303);
    this.stir = { value: 1 };
    this.skin = { value: 0 };
    const uniforms = { ...shared, uStir: this.stir, uSkin: this.skin };
    this.mirrorSize = mirror;
    this.surfaceMaterial = new THREE.ShaderMaterial({
      transparent: true,
      depthWrite: false,
      uniforms,
      vertexShader: WORLD,
      fragmentShader: `uniform float uTime, uDay, uSky, uLight; varying vec3 w; ${RIPPLE} ${SKIN}
        void main(){ float k = skin(w.xz); vec2 g = rip(w.xz, uTime) * (1. - .7 * k); vec3 n = normalize(vec3(g.x * .05, 1., g.y * .05));
          vec3 v = normalize(cameraPosition - w); float f = .03 + .97 * pow(1. - max(0., dot(n, v)), 5.);
          vec3 r = reflect(-v, n);
          float l = (1. - smoothstep(.0, .25, abs(r.z / max(.05, r.y) * 1.1 + w.z))) * (1. - smoothstep(2., 3., abs(w.x + r.x)));
          vec3 c = mix(mix(vec3(.02, .03, .05), vec3(.16, .18, .18), uSky), vec3(.55, .62, .6), uDay) + l * uDay * mix(5., 1.6, k);
          c = mix(c, sheen(w.xz, f) * (.45 + l) * uLight, .45 * k);
          gl_FragColor = vec4(c, clamp(f * 1.1 + l * .3 + k * .2, 0., .9)); }`,
    });
    // Without a mirror the surface from below is a plain silver sheet.
    this.sheetMaterial = new THREE.ShaderMaterial({
      uniforms,
      side: THREE.BackSide,
      vertexShader: WORLD,
      fragmentShader: `uniform float uTime, uDay; uniform vec3 uWater; varying vec3 w; ${RIPPLE} ${SKIN}
        void main(){ float k = skin(w.xz); vec2 g = rip(w.xz, uTime); float s = pow(clamp(.5 + .22 * g.x + .2 * g.y, 0., 1.), 5.);
          gl_FragColor = vec4(uWater * 1.3 + (vec3(.9, 1., .96) * s * (1. - .8 * k) + sheen(w.xz, 0.) * k * .06) * uDay, 1.); }`,
    });
    this.lineMaterial = new THREE.MeshBasicMaterial({ transparent: true });
    this.shaftMaterial = new THREE.ShaderMaterial({
      transparent: true,
      depthWrite: false,
      depthTest: false,
      blending: THREE.AdditiveBlending,
      uniforms,
      vertexShader: WORLD,
      fragmentShader: `uniform sampler2D uCaustic; uniform float uDay, uMurk; uniform vec3 uBox; varying vec3 w;
        float h(vec2 q){ return fract(sin(dot(q, vec2(12.9898, 78.233))) * 43758.5453); }
        void main(){ vec3 d = normalize(w - cameraPosition); float s = 0.; float j = h(gl_FragCoord.xy);
          for (int i = 0; i < 6; i++){ vec3 p = w + d * (float(i) + j) * uBox.z * .33; float dep = uBox.y - p.y;
            vec2 q = vec2(p.x + dep * .14, p.z * .35 - dep * .1) * .21;
            s += textureLod(uCaustic, q, 3.4).r * exp(-dep * .62); }
          s = pow(s / 6. * 2.1, 1.7);
          gl_FragColor = vec4(vec3(.60, 1., .88) * s * uDay * (.055 + uMurk * .28), 1.); }`,
    });
    // Algae on the panes, where `growth` puts them; from the back and the sides seen through the water.
    this.filmMaterial = new THREE.ShaderMaterial({
      transparent: true,
      depthWrite: false,
      side: THREE.DoubleSide,
      uniforms,
      vertexShader: `varying vec3 w, n; void main(){ n = normal; w = (modelMatrix * vec4(position, 1.)).xyz;
        gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.); }`,
      fragmentShader: `varying vec3 w, n; uniform float uLight, uFog; uniform vec4 uPanes; uniform vec3 uBox, uWater; ${GROWTH} ${LIE} ${NOISE}
        void main(){ vec2 p = vec2(w.x + w.z, w.y) + 40.; float k = grain(p * 9.) * .6 + grain(p * 31.) * .4;
          vec2 at = vec2((abs(n.z) > .5 ? w.x / uBox.x : w.z / uBox.z) * .5 + .5, 1. - w.y / uBox.y);
          float grown = dot(uPanes * lie(at), step(.5, vec4(-n.z, n.z, n.x, -n.x)));
          float a = 1. - exp(-1.6 * grown * growth(w, n) * mix(.5, 1.5, k));
          vec3 rd = w - cameraPosition; float far = length(rd) * clamp(1. - (uBox.z - cameraPosition.z) / min(-1e-4, rd.z), 0., 1.);
          vec3 c = mix(vec3(.070, .125, .022) * mix(.12, 1., uLight), uWater, 1. - exp(-far * uFog));
          gl_FragColor = vec4(c, a * .85); }`,
    });
    // The far side and then the near one. For a see-through material of two sides three does the same,
    // but works its program out anew for each side in every picture.
    const glass = { color: 0xb9d6cf, roughness: 0.03, transparent: true, opacity: 0.085, envMapIntensity: 3 };
    this.glassMaterials = [THREE.BackSide, THREE.FrontSide].map(
      (side) => new THREE.MeshStandardMaterial({ ...glass, side, depthWrite: false }),
    );
    this.stoneMaterial = aquatic(new THREE.MeshStandardMaterial({ color: 0x8b9490, roughness: 1 }));

    this.bubbles = new Specks(bubbles, BUBBLE, THREE.NormalBlending);
    this.specks = new Specks(specks, SPECK, THREE.AdditiveBlending);
    this.jet = new Specks(48, SPECK, THREE.AdditiveBlending);
    const { r } = this;
    this.rising = Array.from({ length: bubbles }, () => ({ on: false, p: new V3() }));
    this.drifting = Array.from({ length: specks }, () => [r(), r(), r(), r() * 20, r.r(0.008, 0.02)]);
    this.streaks = Array.from({ length: 48 }, () => [r(), r() * TAU, r()]);
    const pellet = new THREE.CylinderGeometry(0.021, 0.021, 0.032, 8);
    const food = aquatic(new THREE.MeshStandardMaterial({ color: 0x9a5a22, roughness: 0.8 }));
    this.food = new THREE.InstancedMesh(pellet, food, PELLETS);
    this.food.castShadow = true;
    this.food.frustumCulled = false;
    this.food.count = 0;
  }

  build(box, fit, ground) {
    Object.assign(this, { box, ground });
    this.reset();
    const { w, d, fill } = box;
    const group = new THREE.Group();
    const add = (geometry, material, order) => {
      const mesh = new THREE.Mesh(geometry, material);
      mesh.renderOrder = order;
      group.add(mesh);
      return mesh;
    };
    const lid = () => new THREE.PlaneGeometry(w, d);
    this.mirror = null;
    if (this.mirrorSize) {
      this.mirror = new Reflector(lid(), {
        textureWidth: this.mirrorSize,
        textureHeight: floor((this.mirrorSize * 9) / 16),
        multisample: 0,
        clipBias: 0.002,
        shader: {
          name: 'under',
          uniforms: { color: { value: null }, tDiffuse: { value: null }, textureMatrix: { value: null } },
          vertexShader: `uniform mat4 textureMatrix; varying vec4 vP; varying vec3 w; void main(){
            vP = textureMatrix * vec4(position, 1.); w = (modelMatrix * vec4(position, 1.)).xyz;
            gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }`,
          fragmentShader: `uniform sampler2D tDiffuse; uniform float uTime, uDay; uniform vec3 uWater;
            varying vec4 vP; varying vec3 w; ${RIPPLE} ${SKIN}
            void main(){ float k = skin(w.xz); vec2 g = rip(w.xz, uTime) * (1. - .7 * k); vec2 uv = vP.xy / vP.w + g * vec2(.006, .013);
              vec3 c = texture2D(tDiffuse, uv).rgb;
              if (k > 0.) c = mix(c, (texture2D(tDiffuse, uv + vec2(.011, .004)).rgb + texture2D(tDiffuse, uv - vec2(.009, .007)).rgb) * .41, k);
              float s = pow(clamp(.5 + .22 * g.x + .2 * g.y, 0., 1.), 5.);
              c = c * .86 + vec3(.9, 1., .96) * s * .95 * (1. - .8 * k) * uDay + uWater * .08
                + mix(vec3(.5, .55, .48), sheen(w.xz, vP.x / vP.w), .35) * k * .13 * uDay; gl_FragColor = vec4(c, 1.); }`,
        },
      });
      const { uniforms } = this.mirror.material;
      Object.assign(uniforms, {
        uTime: shared.uTime,
        uDay: shared.uDay,
        uWater: shared.uWater,
        uStir: this.stir,
        uSkin: this.skin,
      });
      // The tank refreshes it on its own schedule, not once per picture.
      this.refresh = this.mirror.onBeforeRender;
      this.mirror.onBeforeRender = () => {};
      this.mirror.rotation.x = PI / 2;
      this.mirror.position.y = fill;
      group.add(this.mirror);
    } else {
      const sheet = add(lid(), this.sheetMaterial, 0);
      sheet.rotation.x = -PI / 2;
      sheet.position.y = fill;
    }
    const surface = add(lid(), this.surfaceMaterial, 12);
    surface.rotation.x = -PI / 2;
    surface.position.y = fill + 0.004;
    add(new THREE.BoxGeometry(w, 0.022, 0.012), this.lineMaterial, 13).position.set(0, fill, d / 2 - 0.005);
    this.shafts = add(new THREE.PlaneGeometry(w, fill), this.shaftMaterial, 11);
    this.shafts.position.set(0, fill / 2, d / 2 - 0.02);
    // Each pane faces the water.
    const pane = (wide, turn, x, z) => new THREE.PlaneGeometry(wide, fill).rotateY(turn).translate(x, fill / 2, z);
    this.film = new THREE.Group();
    this.film.add(
      add(pane(w, 0, 0, 0.003 - d / 2), this.filmMaterial, 1),
      add(pane(d, PI / 2, 0.006 - w / 2, 0), this.filmMaterial, 1),
      add(pane(d, -PI / 2, w / 2 - 0.006, 0), this.filmMaterial, 1),
      add(pane(w, PI, 0, d / 2 + 0.002), this.filmMaterial, 14),
    );
    group.add(this.film);

    this.pipes = this.buildPipes(fit, group);
    // An air stone in the far corner from the filter, with its line up the glass.
    const x = fit.flip * (w / 2 - 0.42);
    const z = (0.55 * d) / 3;
    const y = ground.floor(x, z);
    this.air = new THREE.Group();
    const stone = new THREE.Mesh(new THREE.CylinderGeometry(0.09, 0.1, 0.12, 18), this.stoneMaterial);
    stone.position.set(x, y + 0.05, z);
    const wall = fit.flip * (w / 2 - 0.05);
    const line = [
      [x, y + 0.06, z],
      [mix(x, wall, 0.6), y + 0.05, z - 0.06],
      [wall, y + 0.3, z - 0.1],
      [wall, box.h - 0.05, z - 0.1],
    ];
    const hose = tube(
      line.map((p) => new V3(...p)),
      () => 0.018,
      8,
      null,
      true,
    );
    ground.addSolid(hose, PIPE);
    this.air.add(stone, this.glassy(hose));
    this.source = new V3(x, y + 0.12, z);
    group.add(this.air, this.bubbles.points, this.specks.points, this.jet.points, this.food);
    return group;
  }

  glassy(geometry) {
    this.glassMaterials.forEach((_, i) => geometry.addGroup(0, Infinity, i));
    return new THREE.Mesh(geometry, this.glassMaterials);
  }

  // Lily pipe outlet and intake, hung over the left or right rim.
  buildPipes(fit, group) {
    const { ground } = this;
    const { w, d, h, fill } = this.box;
    const pipes = new THREE.Group();
    const k = clamp(fit.size, 0.45, 1.3);
    // Distances from the rim, scaled with the glassware.
    const at = ([out, y, z]) => new V3(-fit.flip * (w / 2 + out * k), y, (z * d) / 3);
    const add = (geometry) => {
      const mesh = this.glassy(geometry);
      mesh.renderOrder = 6;
      pipes.add(mesh);
    };
    // Shrimp keep off them.
    const solid = (path, radius) => {
      ground.addSolid(tube(path, () => radius, 9, null, true), PIPE);
      add(tube(path, () => radius, 18));
    };
    const over = (z, down) => [
      [0.28, h - 0.9 * k, z],
      [0.28, h - 0.1 * k, z],
      [0.2, h + 0.26 * k, z],
      [-0.02, h + 0.32 * k, z],
      [-0.2, h + 0.15 * k, z],
      ...down,
    ];
    const mouth = fill - 0.24 * k;
    const outlet = over(-0.35, [
      [-0.22, mix(h, mouth, 0.6), -0.35],
      [-0.24, mouth + 0.12 * k, -0.35],
      [-0.4, mouth, -0.35],
    ]);
    solid(outlet.map(at), 0.062 * k);
    const lip = Array.from({ length: 14 }, (_, i) => {
      const t = i / 13;
      return new THREE.Vector2((0.06 + 0.19 * pow(t, 2.2)) * k, t * 0.42 * k);
    });
    const bell = new THREE.LatheGeometry(lip, 30).rotateZ(-fit.flip * 1.32);
    this.outlet = at([-0.36, mouth + 0.01, -0.35]);
    add(bell.translate(...this.outlet));
    this.away = fit.flip;
    const foot = max(this.box.bed + 0.35 * k, fill * 0.46);
    const intake = over(-0.95, [
      [-0.17, h - 0.6 * k, -0.95],
      [-0.17, foot, -0.95],
    ]);
    solid(intake.map(at), 0.055 * k);
    group.add(pipes);
    return pipes;
  }

  setPixels(px) {
    for (const s of [this.bubbles, this.specks, this.jet]) s.material.uniforms.uPx.value = px;
  }

  // Food reaches the bed in about two seconds, well before it is eaten at 1 hour/s, or
  // `atOnce` when hours pass too fast to watch it sink. `portions` of one hour come down side by side.
  // Below zero the last ones are taken out again, as far as fewer are drawn of the `left` ones of that hour.
  feed(portions, atOnce = false, left = 0) {
    const drawn = (n) => min(max(n, 0), PELLETS / MEAL);
    const gone = portions < 0 ? drawn(left - portions) - drawn(left) : 0;
    this.pellets.splice(max(0, this.pellets.length - gone * MEAL));
    const { r } = this;
    const { w, d, fill } = this.box;
    const places = drawn(portions);
    // The oldest food makes room.
    this.pellets.splice(0, this.pellets.length + places * MEAL - PELLETS);
    for (let i = 0, x; i < places * MEAL; i++) {
      if (i % MEAL === 0) x = mix(-0.18, 0.3, (i / MEAL + r()) / places) * w;
      const p = new V3(x + r.r(-0.09, 0.09) * w, fill - r() * 0.35, r.r(0.12, 0.4) * d);
      p.x = clamp(p.x, 0.2 - w / 2, w / 2 - 0.2);
      if (atOnce) p.y = this.ground.floor(p.x, p.z) + 0.018;
      this.pellets.push({ p, speed: fill * r.r(0.45, 0.65), life: 0, turn: r() * 6, rest: atOnce });
    }
  }

  // Food on the bottom that a shrimp can walk to.
  get resting() {
    return this.pellets.filter((q) => q.rest && q.life > 2).map((q) => q.p);
  }

  // Where fresh water comes in, while it does.
  get pouring() {
    return this.pour > 0 ? { x: this.away * this.box.w * 0.3, z: 0.1 * this.box.d } : null;
  }

  reset() {
    this.pellets = [];
    this.pour = this.poured = this.drift = this.jetTime = 0;
    this.jetLast = undefined;
    for (const b of this.rising) b.on = false;
  }

  move(dt, { air, flow, pearls, tips, murk, fed, waterChanged }) {
    const { r, box } = this;
    const { w, d, fill } = box;
    const t = shared.uTime.value;
    this.poured += dt;
    this.pour = waterChanged * this.ebb;
    if (fed <= 0) this.pellets = [];
    for (const f of this.pellets) {
      f.life += dt;
      if (f.rest) continue;
      f.p.y -= f.speed * dt;
      f.p.x += sin(f.life * 3 + f.turn) * dt * 0.05;
      const y = this.ground.floor(f.p.x, f.p.z) + 0.018;
      if (f.p.y <= y) [f.p.y, f.rest] = [y, true];
    }
    this.poseFood();

    // Fresh water pours in opposite the outlet, dragging air down with it.
    const rates = [air * 95, tips.length ? pearls * 5.5 : 0, 150 * this.pour];
    // What is left of a bubble waits for the next frame, so that numbers do not depend on the frame rate.
    const due = (this.due = rates.map((n, i) => (n > 0 ? min((this.due?.[i] ?? 0) + n * dt, 12) : 0)));
    this.rising.forEach((b, i) => {
      if (!b.on) {
        const kind = due.findIndex((n) => n >= 1);
        if (kind < 0) return this.bubbles.set(i, 0, 0, 0, 0, 0);
        due[kind]--;
        b.on = true;
        b.turn = r() * 9;
        b.down = 0;
        b.pour = kind === 2;
        if (kind === 0) {
          b.p.copy(this.source).add(new V3(r.r(-0.06, 0.06), 0, r.r(-0.06, 0.06)));
          [b.size, b.speed] = [r.r(0.028, 0.062), r.r(0.95, 1.35)];
        } else if (kind === 1) {
          b.p.copy(tips[floor(r() * tips.length)]);
          [b.size, b.speed] = [r.r(0.013, 0.024), r.r(0.45, 0.7)];
        } else {
          b.p.set(this.away * w * 0.3 + r.r(-0.1, 0.1), fill - 0.05, 0.1 * d + r.r(-0.1, 0.1));
          [b.size, b.speed, b.down] = [r.r(0.012, 0.04), r.r(0.5, 0.9), r.r(1.6, 3)];
        }
      }
      if (b.pour && !this.pour) {
        b.on = false;
        return this.bubbles.set(i, 0, 0, 0, 0, 0);
      }
      b.p.y += (b.speed - b.down) * dt;
      b.down *= pow(0.25, dt);
      const wobble = b.size * 6 * (1 + b.down);
      b.p.x += sin(t * 7 + b.turn) * wobble * dt - this.away * b.down * 0.25 * dt;
      b.p.z += cos(t * 6 + b.turn) * wobble * dt * 0.8;
      if (b.p.y > fill - 0.02 && b.speed > b.down) b.on = false;
      this.bubbles.set(i, b.p.x, b.p.y, b.p.z, b.size, b.on ? 0.95 : 0);
    });
    this.bubbles.flush();
    this.drift += dt * (0.02 + 0.22 * flow + 0.5 * this.pour) * this.away;
    this.poseSpecks(t, murk);
    this.poseJet(t, flow);
  }

  poseSpecks(t, murk) {
    const { w, d, fill, bed } = this.box;
    const visible = min(1, 0.22 + murk * 1.6);
    this.drifting.forEach(([a, b, c, ph, size], i) => {
      const x = (((((a + this.drift / w) % 1) + 1) % 1) - 0.5) * (w - 0.1);
      const y =
        mix(bed * 0.7, fill - 0.05, (b + 0.06 * sin(t * 0.07 + ph) + 1) % 1) + 0.05 * sin(t * 0.2 + ph);
      const z = (c - 0.5) * (d - 0.2) + 0.1 * cos(t * 0.13 + ph);
      this.specks.set(
        i,
        x + 0.06 * sin(t * 0.5 + ph * 2),
        y,
        z,
        size,
        visible * (0.5 + 0.5 * sin(t * 0.6 + ph * 3)),
      );
    });
    this.specks.flush();
  }

  // Specks carried out of the filter's mouth: faster, longer and brighter with more flow.
  poseJet(t, flow) {
    this.jetTime = (this.jetTime ?? 0) + (t - (this.jetLast ?? t)) * (0.12 + 0.55 * flow);
    this.jetLast = t;
    const length = 0.25 + 2.2 * flow * min(1, this.box.w / 6);
    this.streaks.forEach(([a, turn, wide], i) => {
      const age = (a + this.jetTime) % 1;
      const spread = 0.05 + 0.3 * age * wide;
      this.jet.set(
        i,
        this.outlet.x + this.away * age * length,
        this.outlet.y + cos(turn) * spread * 0.6 - 0.18 * age * age * length,
        this.outlet.z + sin(turn) * spread + age * 0.35,
        0.014 + 0.012 * wide,
        flow > 0 ? sin(PI * age) * (0.35 + 0.65 * flow) : 0,
      );
    });
    this.jet.flush();
  }

  get ebb() {
    return clamp((POUR_S - this.poured) / 4);
  }

  // A picture that does not move: food has landed and the air and water columns stand.
  still({ air, flow, murk, fed, portions, waterChanged }) {
    const { r } = this;
    this.pour = waterChanged * this.ebb;
    if (fed > 0 && !this.pellets.length) this.feed(portions);
    if (fed <= 0) this.pellets = [];
    for (const f of this.pellets) {
      f.p.y = this.ground.floor(f.p.x, f.p.z) + 0.018;
      Object.assign(f, { rest: true, life: max(f.life, 3) });
    }
    this.poseFood();
    const height = this.box.fill - this.source.y;
    const airCount = Math.ceil(air * 70);
    const waterCount = Math.ceil(this.pour * 24);
    this.rising.forEach((b, i) => {
      b.on = false;
      if (i >= airCount) {
        if (i >= airCount + waterCount) return this.bubbles.set(i, 0, 0, 0, 0, 0);
        const { w, d, fill } = this.box;
        const depth = r.r(0.02, Math.min(0.9, fill * 0.45));
        return this.bubbles.set(
          i, this.away * (w * 0.3 - depth * 0.16) + r.r(-0.09, 0.09),
          fill - depth, 0.1 * d + r.r(-0.1, 0.1), r.r(0.012, 0.04), 0.85,
        );
      }
      const k = i / (air * 70);
      const [x, z] = [r.r(-0.08, 0.08) * (1 + k), r.r(-0.08, 0.08) * (1 + k)];
      this.bubbles.set(
        i,
        this.source.x + x,
        this.source.y + k * height,
        this.source.z + z,
        r.r(0.028, 0.06),
        0.95,
      );
    });
    this.bubbles.flush();
    this.poseSpecks(0, murk);
    this.poseJet(this.jetLast ?? 0, flow);
  }

  poseFood() {
    const o = new THREE.Object3D();
    this.food.count = this.pellets.length;
    this.pellets.forEach((f, i) => {
      o.position.copy(f.p);
      o.rotation.set(f.turn + (f.rest ? 0 : f.life), 1, f.turn);
      o.scale.setScalar(1);
      o.updateMatrix();
      this.food.setMatrixAt(i, o.matrix);
    });
    this.food.instanceMatrix.needsUpdate = true;
  }
}
