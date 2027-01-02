// The 3D tank: draws one scene from the simulation and lets the viewer look around. Units: 1 = 10 cm.
import * as THREE from 'three';
import { EffectComposer } from 'three/addons/postprocessing/EffectComposer.js';
import { RenderPass } from 'three/addons/postprocessing/RenderPass.js';
import { UnrealBloomPass } from 'three/addons/postprocessing/UnrealBloomPass.js';
import { ShaderPass } from 'three/addons/postprocessing/ShaderPass.js';
import { OutputPass } from 'three/addons/postprocessing/OutputPass.js';
import { V3, byLight, clamp, mix, shared, smooth, tankBox } from './kit.js';
import { Ground, SOLID } from './ground.js';
import { buildStones, buildWood, fitter, shapeStones } from './hardscape.js';
import { Herd } from './herd.js';
import { HALF_WIDTH, Panes, stroke } from './panes.js';
import { drawFronds } from './moss.js';
import { Planting, leafShapes, plantMaterials } from './plants.js';
import { Room } from './room.js';
import { Skins } from './shrimp.js';
import { SPECIES, mossOf } from './species.js';
import { buildSubstrate } from './substrate.js';
import { Swap } from './swap.js';
import { Water } from './water.js';
const { sin, cos, PI, abs, floor, min, max, exp, log, tan } = Math;

const QUALITY = {
  full: { shadow: 2048, mirror: 640, bloom: true, samples: 4, grains: 1, bubbles: 320, specks: 220 },
  // For software rendering: every part is drawn, but small.
  test: {
    shadow: 512,
    mirror: 0,
    bloom: false,
    samples: 0,
    grains: 0.15,
    bubbles: 60,
    specks: 40,
    low: true,
  },
};
// Resolution follows the measured speed between these, in device-independent pixels.
const LEAST_RATIO = 0.75;
const SLOW_MS = 32;
const FAST_MS = 18;
// Milliseconds a frame may spend on placing leaves.
const GROW_MS = 3;
const FIELD = 26;
// The film on the water, g/m², that looks two thirds of the way to a closed one. A choice.
const FULL_FILM = 0.3;
// How bright daylight is in the room, 0 to 1, by the hour of the day. Choices: the sun rises near 6 and sets near 18, and
// the room is at its brightest from 9 to 15.
const skyAt = (hour) => smooth(5, 9, 12 - abs(hour - 12));
// Daylight against the lamp, as it falls on what is in the water.
const SKY = 0.4;
// The whole tank from in front.
const FRONT = { yaw: 0, pitch: 0.05, pan: 0, rise: 0, zoom: 1 };
const UP = new V3(0, 1, 0);
// How far a close-up stands from a cherry shrimp.
const NEAR = 1.75;
// Seconds that a twig may stay in front before the view goes round it.
const TWIG_S = 0.4;
// Where it looks from: a little down, over the lawn or the bark in front. When something is in
// the way, higher, turned aside or, for one that hangs under a branch, from below.
const WAYS = [-0.2, 0.37, 0.65, 0.95]
  .flatMap((up) => [0, 0.4, -0.4, 0.8, -0.8].map((turn) => ({ up, turn })))
  .sort((a, b) => abs(a.up - 0.3) + abs(a.turn) - abs(b.up - 0.3) - abs(b.turn));

const srgb = (rgb) => new THREE.Color().setRGB(...rgb.map((x) => x / 255), THREE.SRGBColorSpace);

// What sets the shape of the world: another one is built when it changes.
const layoutOf = (scene, look, substrate) =>
  [scene.size_cm, scene.fill_cm, scene.substrate_cm, substrate, scene.layout_seed, scene.rocky, look.stone, mossOf(look.kind)].join();

export class TankView {
  static worlds = 0; // built so far, by any view

  // A view with the world of `scene` built, before the rest of the scene is known. It lets the page work between two
  // pieces. While there is `time` it also draws once, unseen and small, so that no shader is left for the first frame.
  static async ahead(canvas, options, scene, time) {
    const rest = () => new Promise((ready) => setTimeout(ready, 0));
    const view = new TankView(canvas, options);
    // The driver works on the shaders while the shapes are cut. Plants come with the scene, but theirs are known.
    const leaves = new THREE.Group();
    for (const [kind, material] of Object.entries(view.leafMaterials))
      for (const each of [material, material.open ?? material]) {
        const leaf = new THREE.InstancedMesh(view.shapes[kind][0], each, 1);
        leaf.instanceColor = new THREE.InstancedBufferAttribute(new Float32Array(3), 3);
        leaf.castShadow = leaf.receiveShadow = true;
        leaves.add(leaf);
      }
    view.scene.add(leaves);
    view.lay(scene);
    for (const _ of view.build()) {
      view.compile();
      await rest();
    }
    view.compile();
    const done = view.fence();
    while (time() && !(view.ready && done())) await rest();
    if (time()) {
      view.placeCamera();
      view.draw(true);
    }
    view.scene.remove(leaves);
    for (const leaf of leaves.children) leaf.dispose();
    [view.compiled, view.ticks] = [undefined, 0];
    return view;
  }

  constructor(canvas, { quality = 'full' } = {}) {
    this.q = QUALITY[quality] ?? QUALITY.full;
    const renderer = new THREE.WebGLRenderer({
      canvas,
      antialias: false,
      powerPreference: 'high-performance',
    });
    this.renderer = renderer;
    renderer.shadowMap.enabled = true;
    renderer.shadowMap.type = this.q.low ? THREE.PCFShadowMap : THREE.PCFSoftShadowMap;
    renderer.shadowMap.autoUpdate = false;
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.12;
    this.scene = new THREE.Scene();
    this.scene.background = new THREE.Color(0x0b0c0c);
    this.camera = new THREE.PerspectiveCamera(FIELD, 1, 0.2, 60);
    // Looks at nothing, so that a render with it only refreshes the shadows.
    this.blind = new THREE.PerspectiveCamera(1, 1, 0.01, 0.02);
    this.blind.position.y = 500;
    this.blind.lookAt(0, 1000, 0);
    this.scrap = new THREE.WebGLRenderTarget(1, 1);

    this.addLights();
    this.addCaustics();
    this.room = new Room();
    this.water = new Water(this.q);
    this.panes = new Panes();
    this.herd = new Herd(new Skins(renderer), !!this.q.low, this.camera);
    this.herdSwaps = this.herd.swaps;
    this.shapes = leafShapes();
    this.fronds = drawFronds(renderer, this.shapes.strips.pictures);
    this.leafMaterials = plantMaterials(this.q.samples);
    this.addPasses();

    this.look = { line: this.herd.variety, stone: 'ryuoh' };
    this.state = null;
    this.key = '';
    this.hour = 12; // of the day, on the clock of the tank
    this.now = { day: 1, sky: 1, murk: 0, flow: 0, air: 0, grow: 0 };
    this.view = { ...FRONT, near: 0 };
    // Size of a pixel at the front pane, once the camera is placed.
    this.perPixel = 0;
    this.aim = { ...FRONT };
    this.eye = { on: null, p: new V3(), side: new V3(0, 0.3, 1), way: null, crossed: 0, gap: new V3() };
    this.insets = { top: 0, bottom: 0, right: 0 };
    [this.width, this.height, this.ratio, this.mostRatio] = [1, 1, 1, 1];
    [this.ticks, this.slow, this.pace] = [0, 0, 0];
  }

  addLights() {
    const sun = new THREE.DirectionalLight(0xfff4e4, 4.6);
    sun.castShadow = true;
    sun.shadow.mapSize.setScalar(this.q.shadow);
    sun.shadow.bias = -0.0012;
    sun.shadow.normalBias = 0.018;
    sun.shadow.radius = 3;
    const hemi = new THREE.HemisphereLight(0xcfe8ea, 0x3a2c1c, 0.75);
    const front = new THREE.DirectionalLight(0xdfeeff, 0.35);
    front.position.set(2, 2.5, 8);
    this.scene.add(sun, sun.target, hemi, front);
    Object.assign(this, { sun, hemi, front });
    // Soft studio boxes, only seen in reflections.
    const env = new THREE.Scene();
    env.background = new THREE.Color(0.05, 0.055, 0.06);
    const box = (x, y, z, w, h, color, strength) => {
      const material = new THREE.MeshBasicMaterial({ side: THREE.DoubleSide });
      material.color.set(color).multiplyScalar(strength);
      const mesh = new THREE.Mesh(new THREE.PlaneGeometry(w, h), material);
      mesh.position.set(x, y, z);
      mesh.lookAt(0, 0, 0);
      env.add(mesh);
    };
    box(0, 8, 0, 9, 4, 0xfff6ea, 7);
    box(-9, 3, 5, 3, 7, 0xcfe4ff, 1.4);
    box(9, 2, 4, 2, 6, 0xffe2c0, 1.1);
    box(0, 1, 10, 14, 2, 0x8fa4a8, 0.35);
    const filter = new THREE.PMREMGenerator(this.renderer);
    this.scene.environment = filter.fromScene(env, 0.03).texture;
    filter.dispose();
  }

  // Tileable caustics, drawn once per frame into a small texture.
  addCaustics() {
    this.causticTarget = new THREE.WebGLRenderTarget(256, 256, {
      wrapS: THREE.RepeatWrapping,
      wrapT: THREE.RepeatWrapping,
      generateMipmaps: true,
      minFilter: THREE.LinearMipmapLinearFilter,
      depthBuffer: false,
    });
    shared.uCaustic.value = this.causticTarget.texture;
    const material = new THREE.ShaderMaterial({
      uniforms: { uTime: shared.uTime },
      depthTest: false,
      vertexShader: 'varying vec2 v; void main(){ v = uv; gl_Position = vec4(position.xy, 0., 1.); }',
      fragmentShader: `varying vec2 v; uniform float uTime;
        void main(){ float t = uTime * .32 + 23.; vec2 p = mod(v * 6.28318, 6.28318) - 250.; vec2 i = p; float c = 1.;
          for (int n = 0; n < 5; n++){ float q = t * (1. - 3.5 / float(n + 1));
            i = p + vec2(cos(q - i.x) + sin(q + i.y), sin(q - i.y) + cos(q + i.x));
            c += 1. / length(vec2(p.x / (sin(i.x + q) / .005), p.y / (cos(i.y + q) / .005))); }
          c /= 5.; c = 1.17 - pow(c, 1.4); c = pow(abs(c), 7.); gl_FragColor = vec4(vec3(clamp(c, 0., 1.)), 1.); }`,
    });
    this.causticScene = new THREE.Scene();
    this.causticScene.add(new THREE.Mesh(new THREE.PlaneGeometry(2, 2), material));
    this.flat = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
  }

  addPasses() {
    // Packed colour: half the memory traffic of half floats, which matters with four samples a pixel.
    const target = new THREE.WebGLRenderTarget(4, 4, {
      type: THREE.UnsignedInt101111Type,
      format: THREE.RGBFormat,
      samples: this.q.samples,
    });
    this.composer = new EffectComposer(this.renderer, target);
    this.composer.addPass(new RenderPass(this.scene, this.camera));
    if (this.q.bloom) {
      this.bloom = new UnrealBloomPass(new THREE.Vector2(256, 256), 0.32, 0.7, 0.92);
      this.composer.addPass(this.bloom);
    }
    const grade = {
      uniforms: { tDiffuse: { value: null }, uColour: { value: 1 } },
      vertexShader: 'varying vec2 v; void main(){ v = uv; gl_Position = vec4(position.xy, 0., 1.); }',
      fragmentShader: `uniform sampler2D tDiffuse; uniform float uColour; varying vec2 v; void main(){ vec3 c = texture2D(tDiffuse, v).rgb;
        vec2 q = v - .5; c *= 1. - .34 * smoothstep(.18, .75, dot(q, q) * 1.9);
        c = mix(vec3(dot(c, vec3(.2126, .7152, .0722))), c, uColour); gl_FragColor = vec4(max(c, 0.), 1.); }`,
    };
    this.grade = new ShaderPass(grade);
    this.composer.addPass(this.grade);
    this.composer.addPass(new OutputPass());
  }

  // --- what to draw ---------------------------------------------------------

  // The tank that is drawn goes on under another `key`, alone or beside a new other side.
  rename(key) {
    this.key = key;
    this.herd.unseen = null;
  }

  // Show `scene` from the simulation. `key` names the tank it belongs to: another
  // tank appears at once instead of growing out of this one. `alive` lets things
  // move; `steady` holds daylight while hours pass too fast to follow; `sinking`
  // lets food fall instead of landing at once; `reduced` moves the view without gliding.
  // `look` is the colour line and the stone, kept when it is left out. With `dawn` the
  // lamp of a tank that just started comes on. `speed` is how fast time runs where shrimp are seen to shed their shells,
  // and `hours` the age of the tank.
  show(scene, { key, alive, steady, sinking = false, reduced = false, look = this.look, dawn = false, speed = 0, hours = 0 }) {
    // The engine's gravel has no colour. Clear shrimp show on black gravel, and dark lines on pale.
    const dark = scene.rocky && scene.substrate === 'InertGravel' && !SPECIES[look.line.sp].pale;
    this.substrate = dark ? 'DarkGravel' : scene.substrate;
    const size = layoutOf(scene, look, this.substrate);
    const other = key !== this.key;
    if (other) this.unlit = true;
    // The other side of a comparison: its shrimp start where these are, and move to where their food is.
    const aside = other && size === this.size && key.split(':')[0] === this.key.split(':')[0];
    if (other && !aside) this.herd.clear();
    if (look.line !== this.look.line) this.herd.dress(look.line);
    this.look = look;
    const before = this.state;
    const skipped = !alive && hours > this.hours;
    this.hours = hours;
    this.state = scene;
    this.alive = alive;
    this.key = key;
    this.steady = steady;
    this.reduced = reduced;
    if (size !== this.size || !before) {
      if (size !== this.size) {
        this.lay(scene);
        for (const _ of this.build());
      }
      this.settle();
    } else if (other) {
      if (!aside) this.herd.clear();
      this.water.reset();
      this.follow(false);
    }
    this.panes.aim(scene);
    this.plant(other);
    const still = !alive || other;
    // A pause holds swimmers where they are.
    const landed = reduced || (other && !aside);
    this.herd.sync(scene, still, landed, other, speed, hours, skipped || landed || other);
    // What was drawn before is no other side of this tank.
    if (other && !aside) this.herd.unseen = null;
    if (this.eye.on && !this.herd.all.includes(this.eye.on)) this.follow(false);
    if (!other && before) {
      // How many are new since the last picture, or below zero how many were taken back.
      const [fed, changed, wiped] = scene.given.map(([at, n], i) => {
        const [last, had] = before.given[i];
        return at > last ? n : at === last ? n - had : -had;
      });
      const [at, left] = scene.given[0];
      this.water.feed(fed, still || !sinking, at === before.given[0][0] ? left : 0);
      if (changed > 0) this.water.poured = 0;
      // Algae come and go slowly, but a wipe takes them at once, also while they still come in.
      ['front', 'back', 'left', 'right'].forEach((pane, i) => {
        if (!(wiped > 0 || this.rubbed) || scene.algae[i] >= before.algae[i]) return;
        this.now[pane] = this.targets()[pane];
        this.panes.step(1, i);
      });
    }
    this.rubbed = false;
    if (still) this.rest();
    if (dawn && alive && !reduced) [this.now.day, this.dawn] = [0, true];
    this.changed = true;
  }

  // Put everything where it would come to rest.
  rest() {
    this.water.still({
      ...this.targets(), fed: this.state.fed, portions: this.state.given[0][1], waterChanged: this.state.water_changed,
    });
    this.herd.pose();
  }

  targets() {
    const s = this.state;
    const lit = this.steady ? s.has_day : s.lights_on;
    const [front, back, left, right, rock] = s.algae;
    return {
      day: lit ? min(1, 0.6 + 0.57 * s.light) : 0,
      sky: this.steady ? 1 : skyAt(this.reduced ? floor(this.hour) : this.hour),
      murk: s.murk,
      ...{ front, back, left, right, rock },
      flow: s.filter ?? 0,
      air: s.aeration ?? 0,
      film: 1 - exp(-s.food.film / FULL_FILM),
      grow: max(0, ...s.plants.map((p) => (p.guild === 'Moss' ? 0 : p.size))),
    };
  }

  // Take the measures of the world that `build` makes.
  lay(scene) {
    this.substrate ??= scene.substrate;
    this.size = layoutOf(scene, this.look, this.substrate);
    TankView.worlds++;
    this.layoutSeed = scene.layout_seed;
    this.rocky = scene.rocky;
    this.box = tankBox(scene.size_cm, scene.fill_cm, scene.substrate_cm);
  }

  // Build the world piece by piece. Everything that lives in it comes with `settle`.
  *build() {
    const { box, scene, rocky } = this;
    if (this.world) {
      this.planting.dispose();
      this.world.remove(this.herd.group);
      scene.remove(this.world);
      this.world.traverse((o) => {
        if (o.isInstancedMesh && o !== this.water.food) o.dispose();
        if (o.geometry && o !== this.water.food && !o.isPoints) o.geometry.dispose();
        if (o.isReflector) o.dispose();
      });
    }
    const seed = this.layoutSeed;
    const k = max(box.w / 6, box.h / 3.6, (box.d / 3) * 0.8);
    this.reach = k;
    shared.uBox.value.set(box.w / 2, box.fill, box.d / 2);
    this.swaps = new Set();
    const fit = fitter(box, seed & 1 ? -1 : 1);
    const ground = new Ground(box);
    this.ground = ground;
    const world = new THREE.Group();
    this.world = world;
    scene.add(world);
    world.add(this.room.build(box, k));
    yield;
    const wood = rocky ? null : buildWood(ground, fit, !!this.q.low, this.q.samples);
    yield;
    yield* shapeStones(this.look.stone, !!this.q.low, rocky);
    world.add(buildStones(this.look.stone, ground, fit, seed, !!this.q.low, rocky));
    yield;
    if (wood) {
      world.add(wood);
      this.swaps.add(new Swap(wood, [wood.geometry, wood.geometry], new THREE.Box3().setFromObject(wood)));
    }
    world.add(buildSubstrate(this.substrate, box, ground.soil, seed, this.q.grains, this.swaps));
    yield;
    world.add(this.water.build(box, fit, ground));
    yield;
    const leaves = new THREE.Group();
    world.add(leaves, this.herd.group);
    this.planting = new Planting({
      box,
      fit,
      ground,
      rocky,
      seed,
      moss: mossOf(this.look.kind),
      few: !!this.q.low,
      group: leaves,
      shapes: this.shapes,
      materials: this.leafMaterials,
      swaps: this.swaps,
    });
    this.grown = null;
    this.growing = null;
    this.herd.enter(box, ground, this.planting);
    // How badly an animal in a place is hidden from the front: by leaves, or worse by something solid.
    this.herd.covered = ({ p, n, dir }, size) => {
      const front = new V3(0, 0.4, 1).multiplyScalar(this.near).add(p);
      const part = (x) => p.clone().addScaledVector(dir, x * size).addScaledVector(n, 0.2 * size);
      return [-0.4, 0, 0.4].every((x) => ground.sees(part(x), front))
        ? Number(this.planting.hides(p, this.near))
        : 3;
    };
    this.follow(false);

    const { sun } = this;
    sun.position.set(-0.9, 9, 2.4).multiplyScalar(max(1, k));
    const far = sun.position.length();
    const [x, y] = [box.w / 2 + 0.5, box.d / 2 + 1.1];
    Object.assign(sun.shadow.camera, {
      left: -x,
      right: x,
      top: y,
      bottom: -y,
      near: far - box.h - 1.5,
      far: far + 1,
    });
    sun.shadow.camera.updateProjectionMatrix();
    this.camera.far = 60 * max(1, k);
    if (this.canvasSize) this.resize(...this.canvasSize);
    this.fresh = true;
  }

  settle() {
    this.plant(true);
    this.herd.sync(this.state, true);
    this.rest();
  }

  // Grow or shrink the plants towards the scene, a few leaves per frame.
  plant(atOnce) {
    const of = (guild) => {
      const p = this.state.plants.find((p) => p.guild === guild);
      return p ? { share: p.size, health: p.health } : null;
    };
    const next = { stems: of('FastStem'), rosettes: of('RootFeedingRosette'), moss: of('Moss') };
    const moved = (a, b) =>
      !a !== !b || (a && (abs(a.share - b.share) > 0.006 || abs(a.health - b.health) > 0.02));
    const last = this.grown;
    if (!atOnce && last && !Object.keys(next).some((guild) => moved(last[guild], next[guild]))) return;
    if (!atOnce && this.growing) return;
    this.grown = next;
    this.growing = this.planting.grow(next);
    if (atOnce || !last) {
      while (!this.growing.next().done);
      this.growing = null;
    }
  }

  // --- the viewer -----------------------------------------------------------

  // `insets` are the edges that the page covers, and whether the view may roam over the whole front pane.
  // `ratio` is the most device pixels to draw per CSS pixel.
  resize(width, height, insets, ratio) {
    this.canvasSize = [width, height, insets, ratio];
    Object.assign(this, { width, height, insets });
    this.mostRatio = this.q.low ? min(ratio, 0.5) : ratio;
    this.setRatio(clamp(this.ratio, LEAST_RATIO, this.mostRatio));
  }

  setRatio(ratio) {
    const { width, height, camera } = this;
    this.ratio = min(ratio, this.mostRatio);
    this.renderer.setPixelRatio(this.ratio);
    this.renderer.setSize(width, height, false);
    this.composer.setPixelRatio(this.ratio);
    this.composer.setSize(width, height);
    this.bloom?.setSize((width * this.ratio) / 2, (height * this.ratio) / 2);
    camera.aspect = width / height;
    camera.updateProjectionMatrix();
    this.water.setPixels((height * this.ratio) / (2 * tan((FIELD * PI) / 360)));
    this.wide = width / height > 0.68;
    this.changed = true;
  }

  turn(dx, dy) {
    const { aim, view } = this;
    aim.yaw = clamp(aim.yaw + dx, -0.62, 0.62);
    aim.pitch = clamp(aim.pitch + dy, view.near > 0.5 ? -0.2 : -0.03, 0.42);
  }

  slide(dx) {
    this.aim.pan += dx * this.box.w;
  }

  // Move the picture with the fingers, by pixels.
  move(dx, dy) {
    this.aim.pan -= dx * this.perPixel;
    this.aim.rise += dy * this.perPixel;
  }

  zoom(factor) {
    this.aim.zoom = clamp(this.aim.zoom * factor, 0.8, 2.6);
  }

  home() {
    this.aim = { ...FRONT };
  }

  get panRoom() {
    return this.panLimit > 0.01;
  }

  // How far a close-up stands from this species, so that each fills the picture alike.
  get near() {
    return NEAR * this.herd.stature;
  }

  // Follow a shrimp from its side: the one given, or with `true` one in the open.
  follow(who) {
    const target = who === true ? this.herd.showpiece() : who || null;
    // From one shrimp to the next, the gap in the leaves glides along.
    if (target) this.eye.gap.copy(shared.uWatch.value).sub(this.middle(target)).multiplyScalar(Number(this.view.near > 0.05));
    this.eye.on = target;
    this.eye.way = null;
    this.herd.star = target;
    if (target && this.view.near < 0.05) this.eye.p.copy(this.middle(target));
    if (target) this.aim.pitch = 0.05;
    this.changed = true;
    return target;
  }

  // The middle of a shrimp's body.
  middle(s) {
    return s.pos.clone().addScaledVector(s.n, 0.18 * s.size);
  }

  get followed() {
    const s = this.eye.on;
    return s && { stage: s.stage, berried: s.berried, variety: this.herd.variety };
  }

  shrimpAt(x, y) {
    const point = (p) => {
      const q = p.clone().project(this.camera);
      const at = { x: (q.x * 0.5 + 0.5) * this.width, y: (0.5 - q.y * 0.5) * this.height };
      at.away = (o) => Math.hypot(at.x - o.x, at.y - o.y);
      return at;
    };
    return this.herd.pick(x, y, point);
  }

  // Where a point of the screen meets the plane of the front pane.
  onFront({ x, y }) {
    const { camera, box, width, height } = this;
    const way = new V3((x / width) * 2 - 1, 1 - (y / height) * 2, 0.5).unproject(camera).sub(camera.position);
    const far = (box.d / 2 - camera.position.z) / way.z;
    return far > 0 ? way.multiplyScalar(far).add(camera.position) : null;
  }

  // Whether a point of the screen lies clear of the front pane.
  beside(point) {
    const { w, fill } = this.box;
    const at = this.onFront(point);
    return !at || abs(at.x) > w / 2 + HALF_WIDTH || abs(at.y - fill / 2) > fill / 2 + HALF_WIDTH;
  }

  // Wipe the front pane between two points of the screen, at once in the picture. Returns the cells for the engine, or
  // null when the stroke met none. Those that look clean count too: biofilm may be left there, and another wipe that
  // cleaned them may be taken back.
  rub(from, to) {
    const [a, b] = [this.onFront(from), this.onFront(to)];
    this.changed = true;
    const cells = a && b ? stroke(a, b, this.box) : [];
    if (!cells.some(Boolean)) return null;
    this.panes.wipe(cells);
    // One rubbing is one wipe for the engine, however many strokes it takes.
    this.rubbed = true;
    return cells;
  }

  placeCamera() {
    const { camera, view, aim, box, insets, width, height, eye } = this;
    // No clamp brings back what is not a number.
    for (const at of [aim, view]) for (const name in FRONT) if (!Number.isFinite(at[name])) at[name] = FRONT[name];
    const k = this.reach;
    const t = tan((FIELD * PI) / 360);
    const top = box.h + 0.95 * k;
    const bottom = -0.45 * k;
    const free = max(120, height - insets.top - insets.bottom);
    const needH = (top - bottom) * (this.wide ? 1 : 0.95);
    // On narrow screens rubbing starts close enough to work on a patch of the glass.
    const rubbing = !this.wide && insets.roam;
    const needW = rubbing ? max(box.w * 0.62, 0.9 * k) : box.w + (this.wide ? 0.9 : 0.12) * k;
    const tall = (needH / (2 * t)) * (height / free) * (rubbing ? 0.55 : 1);
    const broad = (needW / (2 * t) / camera.aspect) * (width / (width - insets.right));
    const distance = max(tall, broad) / view.zoom + box.d / 2;
    const half = (distance - box.d / 2) * t * camera.aspect;
    this.panLimit = max(0, box.w / 2 + 0.35 * k - half);
    this.perPixel = (2 * t * (distance - box.d / 2)) / height;
    const along = insets.roam ? max(this.panLimit, box.w / 2) : this.panLimit;
    aim.pan = clamp(aim.pan, -along, along);
    const middle = (top + bottom) / 2;
    const level = view.zoom > 1.05 ? mix(middle, box.h * 0.42, clamp((view.zoom - 1) * 1.2)) : middle;
    aim.rise = insets.roam ? clamp(aim.rise, -level, box.h - level) : 0;
    // With reduced motion the view is at its goal already, and no other frame follows.
    if (this.reduced) [view.pan, view.rise] = [aim.pan, aim.rise];
    const y = level + view.rise;
    const flat = distance * cos(view.pitch);
    const at = new V3(view.pan + sin(view.yaw) * flat, y + sin(view.pitch) * distance, cos(view.yaw) * flat);
    const target = new V3(view.pan, y, 0);
    if (view.near > 0.001) {
      const near = smooth(0, 1, view.near);
      const far = (this.near * (width < 700 && this.wide === false ? 1.5 : 1)) / clamp(view.zoom, 0.8, 2);
      const beside = eye.p
        .clone()
        .addScaledVector(eye.side, far)
        .add(new V3(0, view.pitch, 0));
      beside.x = clamp(beside.x, 0.2 - box.w / 2, box.w / 2 - 0.2);
      at.lerp(beside, near);
      at.y = min(at.y, mix(at.y, box.fill - 0.08, near));
      target.lerp(eye.p, near);
    }
    camera.position.copy(at);
    camera.lookAt(target);
    camera.setViewOffset(width, height, insets.right / 2, (insets.bottom - insets.top) / 2, width, height);
    camera.updateMatrixWorld();
  }

  // From where to look at a shrimp: from its side unless something hides it.
  wayTo(s, at, dt) {
    const { eye, view, ground } = this;
    const side = new V3().crossVectors(s.dir, s.n);
    if (side.z < 0) side.negate();
    // On a wall or the side of a branch, from where its back is, but never from behind the tank.
    const lean = 1.3 * (1 - abs(s.n.y));
    side.set(side.x + lean * s.n.x, 0, max(side.z + lean * max(s.n.z, 0), 0.75));
    side.x += sin(view.yaw) * 1.4;
    side.normalize();
    const from = ({ up, turn }) => side.clone().applyAxisAngle(UP, turn).setY(up);
    // From its head to its tail.
    const parts = [0.45, 0.22, 0, -0.22, -0.45].map((along) => at.clone().addScaledVector(s.dir, along * s.size));
    const crossed = (way) => {
      const stand = at.clone().addScaledVector(from(way), this.near);
      // Neither with the lens against a trunk, nor through the bark or stone under its feet.
      const close = ground.solid(stand.x, stand.y, stand.z) < 0.25 * this.near ? 3 : 0;
      const below = s.swim < 0.5 && ground.solid(s.foot.x, s.foot.y, s.foot.z) < 0.05 && from(way).dot(s.n) < 0.1 ? 3 : 0;
      return parts.reduce((sum, part) => sum + ground.crossed(part, stand), close + below);
    };
    // Keep a way that still works, so that the view does not jump about: go round a twig only
    // when it stays in front, and to where fewer cross.
    const now = eye.way ? crossed(eye.way) : Infinity;
    eye.crossed = now ? eye.crossed + dt : 0;
    if (!eye.way || eye.crossed > (now < SOLID ? TWIG_S : TWIG_S / 4)) {
      eye.crossed = 0;
      const [best, twigs] = WAYS.map((way) => [way, crossed(way)]).reduce((a, b) => (b[1] < a[1] ? b : a));
      // With no way free, from above.
      if (twigs < now) eye.way = twigs < SOLID * parts.length ? best : WAYS.at(-1);
    }
    return from(eye.way);
  }

  // Start every shader at once, so that the driver compiles them side by side. One by
  // one, as a first frame would, takes seconds with an empty shader cache.
  compile() {
    const { renderer } = this;
    this.compiled = false;
    renderer.setRenderTarget(this.composer.readBuffer);
    // What gives way in the close-up too, and moss across the room.
    const swaps = [...this.swaps].filter(({ plain }) => plain.open);
    for (const other of ['open', 'strips']) {
      for (const { mesh, plain } of swaps) mesh.material = plain[other] ?? plain;
      renderer.compile(this.scene, this.camera);
    }
    for (const { mesh, plain } of swaps) mesh.material = plain;
    renderer.compile(this.scene, this.camera);
    renderer.setRenderTarget(null);
  }

  // Tells when the driver has done all that it was asked up to now.
  fence() {
    const gl = this.renderer.getContext();
    const sync = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
    gl.flush();
    return () => gl.getSyncParameter(sync, gl.SYNC_STATUS) !== gl.UNSIGNALED;
  }

  get ready() {
    return this.renderer.info.programs.every((program) => program.isReady());
  }

  // --- each frame -----------------------------------------------------------

  // Draw one frame. Returns false when nothing is left to change, so that a
  // paused page can stop drawing until the next `show`. `hour` is the hour of the day.
  frame(dt, hour = this.hour) {
    if (!this.state) return false;
    this.hour = hour;
    if (this.compiled === undefined) {
      this.compile();
      return true;
    }
    // Poll only while drawing. Losing the context or hiding the tab stops the poll.
    if (!this.compiled) {
      this.compiled = this.ready;
      if (!this.compiled) return true;
    }
    const work = performance.now();
    // Bubbles need short steps; the animals and the view keep up with a slow renderer.
    const glide = dt;
    dt = min(dt, 0.05);
    const { now, view, aim, eye } = this;
    if (this.growing) {
      // A slow renderer gives a tenth of its frame, so that growth ends in as little time.
      const most = max(GROW_MS, glide * 100);
      while (performance.now() - work < most)
        if (this.growing.next().done) {
          this.growing = null;
          // The scene may have moved on meanwhile.
          this.plant();
          this.herd.regrown(!this.alive);
          this.changed = true;
          break;
        }
    }
    let moving = this.herd.fade(this.reduced ? 1 : glide) || !!this.growing || this.changed;
    this.changed = false;
    const toward = (from, to, name, rate, close) => {
      const gap = to[name] - from[name];
      if (this.reduced || abs(gap) < close) from[name] = to[name];
      else {
        from[name] += gap * min(1, glide * rate);
        moving = true;
      }
    };
    const goal = this.targets();
    if (this.fresh || !this.alive) Object.assign(now, goal);
    // Another tank is in its own light at once.
    else if (this.unlit) [now.day, now.sky] = [this.dawn ? now.day : goal.day, goal.sky];
    this.unlit = false;
    if (this.panes.step(this.fresh || !this.alive || this.reduced ? 1 : min(1, glide * 2.2))) moving = true;
    if (now.day >= goal.day) this.dawn = false;
    for (const name in goal) toward(now, goal, name, name === 'sky' ? 4 : name !== 'day' ? 2.2 : this.dawn ? 1.3 : 4, 0.002);
    for (const name in aim) toward(view, aim, name, 7, 0.0005);
    toward(view, { near: eye.on ? 1 : 0 }, 'near', 2.6, 0.002);
    if (this.alive) shared.uTime.value += dt;
    this.light();
    if (this.alive) {
      this.herd.shells.current = (this.state.filter ?? 0) * this.water.away;
      this.herd.move(glide, this.water.resting, this.water.pouring);
      this.water.move(dt, {
        ...now,
        flow: this.state.filter ?? 0,
        fed: this.state.fed,
        waterChanged: this.state.water_changed,
        pearls: now.day * clamp(now.grow * 4) * (this.steady ? 0 : 1),
        tips: this.planting.tips,
      });
      moving = true;
    }
    if (eye.on) {
      const s = eye.on;
      const at = this.middle(s);
      const quick = this.alive ? min(1, glide * 3) : 1;
      const way = this.wayTo(s, at, this.alive ? glide : Infinity);
      if (view.near < 0.05) eye.side.copy(way);
      const round = way.distanceTo(eye.side);
      if (at.distanceTo(eye.p) + round > 0.004) moving = true;
      eye.side.lerp(way, this.reduced ? 1 : min(quick * 0.5, this.alive ? glide / max(round, 0.01) : 1));
      // To the other side it swings round the shrimp, not through it.
      if (eye.side.length() < 0.8) eye.side.setLength(0.8);
      eye.p.lerp(at, quick);
      eye.gap.multiplyScalar(this.reduced ? 0 : 1 - min(1, glide * 4));
      if (eye.gap.length() > 0.004) moving = true;
      shared.uWatch.value.copy(this.middle(s).add(eye.gap));
      shared.uAlong.value.copy(s.dir).multiplyScalar(s.size / 2);
    }
    shared.uWatch.value.w = view.near;
    // Before drawing: a new size clears the canvas.
    this.adapt(dt * 1000);
    this.herd.close = view.near > 0.3;
    this.herd.pose();
    this.placeCamera();
    this.draw(moving);
    this.fresh = false;
    return moving;
  }

  light() {
    const { now, view } = this;
    const { day, sky, murk } = now;
    shared.uDay.value = day;
    shared.uSky.value = sky;
    shared.uLight.value = byLight(0, SKY, 1);
    shared.uMurk.value = murk;
    // The page's murk is the haze through the whole width; clear water still has a little.
    shared.uFog.value = (0.036 - log(1 - 0.82 * min(1, murk))) / this.box.d;
    shared.uAlg.value = now.rock;
    shared.uPanes.value.set(now.front, now.back, now.left, now.right);
    const swirl = this.water.pour;
    shared.uFlow.value = this.alive ? 0.45 + 0.8 * now.flow + 1.6 * swirl : shared.uFlow.value;
    this.water.stir.value = 0.45 + 0.8 * now.flow + 0.6 * now.air + swirl;
    this.water.skin.value = now.film;
    this.water.pipes.visible = this.state.filter !== null;
    this.water.air.visible = this.state.aeration !== null;
    this.water.film.visible = shared.uUneven.value || max(now.front, now.back, now.left, now.right) > 0.005;
    this.water.lineMaterial.opacity = byLight(0.12, 0.3, 0.6);
    this.room.uniforms.uGrow.value = clamp(now.grow * 3);
    this.room.light();
    const haze = srgb(this.state.murk_rgb).multiplyScalar(0.75);
    const water = shared.uWater.value
      .setRGB(0.075, 0.215, 0.225)
      .lerp(haze, clamp(murk * 1.3))
      .multiplyScalar(mix(1, 0.8, murk));
    water.lerp(new THREE.Color(0.008, 0.022, 0.045).lerp(water.clone().multiplyScalar(SKY), sky), 1 - day);
    // At night a dim lamp follows the close-up.
    const lamp = view.near * (1 - day) * (1 - sky);
    this.sun.intensity = byLight(0.85, 0.9, 5.2) + lamp * 0.8;
    this.sun.color.setHSL(byLight(0.6, 0.58, 0.1), byLight(0.6, 0.2, 0.55), byLight(0.7, 0.95, 0.93));
    // Daylight comes from the window in front and from all over the room, so it casts next to no shadows.
    this.sun.shadow.intensity = byLight(1, 0.4, 1);
    this.hemi.intensity = byLight(0.42, 1.4, 0.42) + lamp * 0.5;
    this.hemi.color.setHSL(0.55, byLight(0.45, 0.1, 0.45), byLight(0.6, 0.92, 0.85));
    this.front.intensity = byLight(0.16, 1.9, 0.5) + lamp * 0.5;
    this.scene.environmentIntensity = byLight(0.07, 0.25, 0.38);
    shared.uCausticOn.value = byLight(0.35, 0, 1);
    this.grade.uniforms.uColour.value = byLight(1.12, 0.88, 1.12);
  }

  draw(moving) {
    const { renderer, scene, water } = this;
    const levels = [...this.swaps, ...this.herdSwaps];
    // Shadows and the mirror take turns, each at half the frame rate.
    const all = this.fresh || !moving || !this.alive;
    const turn = this.ticks++ & 1;
    for (const swap of levels) swap.simple();
    if (all || turn) {
      renderer.shadowMap.needsUpdate = true;
      renderer.setRenderTarget(this.scrap);
      renderer.render(scene, this.blind);
    }
    // Nothing to mirror while the water's surface is out of the picture, as in most close-ups.
    const { projectionMatrix, matrixWorldInverse } = this.camera;
    const sight = new THREE.Frustum().setFromProjectionMatrix(projectionMatrix.clone().multiply(matrixWorldInverse));
    const mirrors = !!water.mirror && sight.intersectsBox(new THREE.Box3().setFromObject(water.mirror));
    if (mirrors && (all || !turn || !this.mirrors)) water.refresh.call(water.mirror, renderer, scene, this.camera);
    this.mirrors = mirrors;
    const { uWatch, uAlong } = shared;
    for (const swap of levels)
      swap.view(this.camera.position, uWatch.value.w > 0 && uWatch.value, uAlong.value.length() * 2);
    renderer.setRenderTarget(this.causticTarget);
    renderer.render(this.causticScene, this.flat);
    renderer.setRenderTarget(null);
    renderer.info.autoReset = false;
    renderer.info.reset();
    this.composer.render();
  }

  // Lower the resolution while frames come late, and raise it again when there is time to spare.
  adapt(ms) {
    if (this.q.low || !this.alive) return;
    this.pace = this.pace ? mix(this.pace, ms, 0.06) : ms;
    if (++this.slow < 45) return;
    const { ratio } = this;
    if (this.pace > SLOW_MS && ratio > LEAST_RATIO) this.setRatio(max(LEAST_RATIO, ratio * 0.88));
    else if (this.pace < FAST_MS && ratio < this.mostRatio && this.slow > 600)
      this.setRatio(min(this.mostRatio, ratio * 1.1));
    else return;
    this.slow = 0;
  }

  // What is on screen, for tests.
  get snapshot() {
    const { render } = this.renderer.info;
    return {
      size: [this.box.w, this.box.h, this.box.d].map((x) => +(x * 10).toFixed(1)),
      fill: +(this.box.fill * 10).toFixed(1),
      bed: +(this.box.bed * 10).toFixed(1),
      substrate: this.substrate,
      plants: { ...this.planting.drawn },
      shrimp: this.herd.counts,
      variety: this.herd.variety.id,
      stone: this.look.stone,
      food: this.water.pellets.length,
      ...this.now,
      near: this.view.near,
      ratio: +this.ratio.toFixed(2),
      pace: +this.pace.toFixed(1),
      calls: render.calls,
      triangles: render.triangles,
    };
  }

  dispose() {
    this.planting?.dispose();
    this.water.mirror?.dispose();
    this.causticTarget.dispose();
    this.fronds.dispose();
    this.scrap.dispose();
    for (const pass of this.composer.passes) pass.dispose();
    this.composer.dispose();
    shared.uCaustic.value = null;
    this.renderer.dispose();
  }
}
