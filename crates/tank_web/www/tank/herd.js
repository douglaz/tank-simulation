// Living and dead shrimp: who is drawn, where each one stands, and how it moves.
import * as THREE from 'three';
import { V3, TAU, clamp, mix, smooth, rng } from './kit.js';
import { clutchGeo, eggMaterial, shrimpGeo, shrimpMaterial } from './shrimp.js';
import { SPECIES, VARIETIES } from './species.js';
import { Swap } from './swap.js';
const { sin, cos, PI, abs, min, max, hypot, floor } = Math;

const MOST = 72; // 60 living, 6 dead and a few on their way out
// Closest that two animals stand, as a share of their lengths together.
const GAP = 0.5;
// How young each stage looks. Adults are as long as their species says; the young, as a share of a grown female.
const STAGES = {
  female: { young: 0 },
  male: { young: 0 },
  subAdult: { share: [0.4918, 0.6557], young: 0.35 },
  juvenile: { share: [0.2295, 0.4262], young: 0.85 },
  unseen: { share: [0.6557, 0.918] }, // a dead one that nobody saw alive
};
// Body lengths of a stage, 1 = 10 cm.
const sizes = (sp, stage) => {
  const { female, [stage]: adult } = SPECIES[sp];
  const grown = (female[0] + female[1]) / 20;
  return adult ? adult.map((cm) => cm / 10) : STAGES[stage].share.map((share) => share * grown);
};
// Length of a grown female against that of a cherry shrimp.
const statureOf = (sp) => {
  const [grown, cherry] = [sp, 'neo'].map((sp) => sizes(sp, 'female'));
  return (grown[0] + grown[1]) / (cherry[0] + cherry[1]);
};

const up = new V3(0, 1, 0);
const heading = (a) => new V3(cos(a), 0, sin(a));

export class Herd {
  constructor(skins, low) {
    this.r = rng(77);
    this.group = new THREE.Group();
    this.all = [];
    this.dead = [];
    this.graves = [];
    this.skins = skins;
    this.low = low;
    this.material = shrimpMaterial(skins);
    this.eggs = eggMaterial();
    this.swaps = [];
    this.casts = {};
    for (const kind of ['female', 'male']) {
      const attribute = (size) => new THREE.InstancedBufferAttribute(new Float32Array(MOST * size), size);
      const shared = { aAnim: attribute(4), aLook: attribute(4), aFade: attribute(2) };
      const levels = [];
      const mesh = this.mesh(levels, this.material);
      mesh.renderOrder = 2;
      const cast = { mesh, levels, shared, ...shared };
      if (kind === 'female') {
        cast.eggAnim = attribute(4);
        cast.clutch = [];
        cast.eggs = this.mesh(cast.clutch, this.eggs);
      }
      this.casts[kind] = cast;
    }
    this.dress(VARIETIES[2]);
  }

  dress(variety) {
    const { sp } = variety;
    const same = sp === this.variety?.sp;
    this.variety = variety;
    this.layers = { female: this.skins.paint(variety, 'female'), male: this.skins.paint(variety, 'male') };
    this.eggs.color.set(variety.skin.eggs);
    if (!same) this.embody(sp);
  }

  // Another species: new shapes in the same instance buffers, and everyone at their new size and place.
  embody(sp) {
    for (const [kind, cast] of Object.entries(this.casts)) {
      const simple = shrimpGeo(sp, kind, true);
      this.reshape(cast.mesh, cast.levels, [this.low ? simple : shrimpGeo(sp, kind), simple, simple], cast.shared);
      if (cast.eggs) this.reshape(cast.eggs, cast.clutch, [clutchGeo(sp)], { aAnim: cast.eggAnim });
    }
    this.stature = statureOf(sp);
    for (const s of [...this.all, ...this.dead]) {
      this.grow(s);
      s.size = s.fullSize;
    }
    for (const s of this.all) {
      s.spot = this.findSpot(s);
      this.settle(s);
    }
  }

  reshape(mesh, levels, shapes, shared) {
    for (const g of new Set(levels)) {
      for (const name in shared) g.deleteAttribute(name);
      g.dispose();
    }
    levels.splice(0, levels.length, ...shapes);
    for (const g of levels) for (const name in shared) g.setAttribute(name, shared[name]);
    mesh.geometry = levels[0];
  }

  mesh(levels, material) {
    const mesh = new THREE.InstancedMesh(undefined, material, MOST);
    mesh.boundingSphere = new THREE.Sphere(new V3(), 60);
    mesh.castShadow = material === this.material;
    mesh.count = 0;
    this.group.add(mesh);
    const swap = new Swap(mesh, levels, null);
    // Only a close-up is near enough to one animal for the full shape.
    swap.view = () => (mesh.geometry = levels[this.close ? 0 : min(1, levels.length - 1)]);
    this.swaps.push(swap);
    return mesh;
  }

  // Move into a new tank. Everyone is placed again on the next `sync`.
  enter(box, ground, perches) {
    Object.assign(this, { box, ground, perches });
    this.clear();
  }

  clear() {
    this.all = [];
    this.dead = [];
    this.graves = [];
  }

  get counts() {
    const of = (test) => this.all.filter(test).length;
    return {
      females: of((s) => s.stage === 'female'),
      males: of((s) => s.stage === 'male'),
      subAdults: of((s) => s.stage === 'subAdult'),
      juveniles: of((s) => s.stage === 'juvenile'),
      berried: of((s) => s.berried),
      dead: this.dead.length,
    };
  }

  // Draw the counts in `scene`. With `still`, everyone new is simply in place.
  sync(scene, still) {
    const { adults, females, sub_adults, juveniles, berried } = scene.shrimp;
    const wanted = { female: females, male: adults - females, subAdult: sub_adults, juvenile: juveniles };
    const kept = { female: [], male: [], subAdult: [], juvenile: [] };
    for (const s of this.all) kept[s.stage].push(s);
    // Young grow into the next stage before anyone leaves or arrives.
    for (const [from, to] of [
      ['subAdult', 'female'],
      ['subAdult', 'male'],
      ['juvenile', 'subAdult'],
      ['juvenile', 'female'],
      ['juvenile', 'male'],
      ['female', 'male'],
      ['male', 'female'],
    ])
      while (kept[from].length > wanted[from] && kept[to].length < wanted[to]) {
        const s = kept[from].shift();
        this.become(s, to);
        kept[to].push(s);
      }
    for (const stage in wanted) {
      for (const s of kept[stage].splice(wanted[stage])) this.graves.push(s);
      while (kept[stage].length < wanted[stage]) kept[stage].push(this.arrive(stage, still));
    }
    this.all = Object.values(kept).flat();
    this.graves = this.graves.slice(-6);
    kept.female.forEach((s, i) => (s.berried = i < berried));
    this.sluggish = scene.sluggish;

    // Bodies lie where an animal was last seen.
    while (this.dead.length > scene.dead.length) this.dead.shift();
    while (this.dead.length < scene.dead.length) this.dead.push(this.lay(this.graves.pop()));
    this.dead.forEach((s, i) => (s.opacity = scene.dead[i].opacity));
    this.graves = [];
    if (still) for (const s of this.all) this.settle(s);
  }

  become(s, stage) {
    s.stage = stage;
    s.berried = false; // `sync` gives the eggs to those who carry them now
    s.young = STAGES[stage].young;
    this.grow(s);
  }

  grow(s) {
    s.fullSize = mix(...sizes(this.variety.sp, s.stage), s.luck);
  }

  arrive(stage, still) {
    const { r } = this;
    const s = { luck: r(), seed: r(), ph: r() * 50, ripe: r() < 0.5, opacity: 1, pale: 0 };
    Object.assign(s, { walk: 0, swim: 0, u: 0, t: r.r(0, 9), mode: 'graze', pos: new V3(), berried: false });
    this.become(s, stage);
    s.size = s.fullSize;
    s.spot = this.findSpot(s);
    s.pos.copy(s.spot.p);
    s.dir = s.spot.dir.clone();
    s.n = s.spot.n.clone();
    this.all.push(s);
    if (still) return s;
    if (stage === 'juvenile') {
      s.size *= 0.3;
    } else {
      // Bought shrimp are released at the surface and swim down.
      const { w, d, fill } = this.box;
      s.pos.set(
        clamp(s.pos.x + r.r(-0.4, 0.4), 0.3 - w / 2, w / 2 - 0.3),
        fill - 0.12,
        clamp(s.pos.z, 0.3 - d / 2, d / 2 - 0.3),
      );
      this.swimTo(s, s.spot, r.r(2.2, 4));
    }
    return s;
  }

  lay(from) {
    const { r } = this;
    const luck = from?.luck ?? r();
    const size = from?.size ?? mix(...sizes(this.variety.sp, 'unseen'), luck);
    const s = { size, luck, pos: new V3(), pale: 1, ph: r() * 50, seed: r(), young: from?.young ?? 0 };
    s.stage = from?.stage ?? 'male';
    const dir = heading(r() * TAU);
    const near = from && !from.spot.perch ? from.pos : null;
    const spot = this.tryGround(s, near, 0.5) ?? this.tryGround(s, null, 0) ?? { p: near ?? new V3(), n: up };
    s.pos.copy(spot.p);
    // On its side: the back points along the bed.
    s.n = new V3(-dir.z, 0, dir.x);
    s.dir = dir;
    s.lies = true;
    return s;
  }

  // Whether nobody else stands, or is about to stand, within reach of `p`.
  free(p, me, gap) {
    for (const list of [this.all, this.dead])
      for (const s of list) {
        if (s === me) continue;
        const reach = gap * (s.size + me.size);
        if (s.pos.distanceTo(p) < reach || (s.spot && s.spot.p.distanceTo(p) < reach)) return false;
      }
    return true;
  }

  tryGround(me, near, gap) {
    const { r, box } = this;
    for (let i = 0; i < 26; i++) {
      const spread = 0.24 + i * 0.012;
      const x = near ? near.x + r.r(-spread, spread) : r.r(-0.48, 0.48) * box.w;
      const z = near ? near.z + r.r(-spread, spread) : mix(-0.2, 0.48, Math.pow(r(), 0.7)) * box.d;
      const dir = heading(r() * TAU);
      const spot = this.ground.footing(x, z, dir, me.size);
      if (spot && this.free(spot.p, me, gap)) return { ...spot, dir };
    }
    return null;
  }

  // Grown shrimp look for a place in the open, and the one being watched insists on it.
  findSpot(me, near = null) {
    const watched = me === this.star;
    if (!watched && (near || me.young)) return this.anySpot(me, near);
    let spot;
    for (let i = 0; i < (watched ? 30 : 6); i++) {
      spot = this.anySpot(me, null);
      if (!spot.afloat && !this.covered(spot.p)) break;
    }
    return spot;
  }

  anySpot(me, near) {
    const { r } = this;
    if (!near && this.perches.length && r() < 0.36)
      for (let i = 0; i < 12; i++) {
        const { p, along, n } = this.perches[floor(r() * this.perches.length)];
        if (!this.free(p, me, GAP)) continue;
        const dir = along.clone().multiplyScalar(r() < 0.5 ? 1 : -1);
        return { p: p.clone(), n: n.clone(), dir, perch: true };
      }
    // Closer together before anyone leaves the floor.
    for (const gap of [GAP, GAP, 0.36, 0.24]) {
      const spot = this.tryGround(me, near, gap);
      if (spot) return spot;
      near = null;
    }
    // No room at all: tread water until a place is free.
    const { w, d, bed, fill } = this.box;
    let p;
    for (let i = 0; i < 20; i++) {
      p = new V3(r.r(-0.42, 0.42) * w, mix(bed, fill, r.r(0.45, 0.9)), r.r(-0.3, 0.4) * d);
      if (this.free(p, me, GAP) && !this.ground.inWood(p.x, p.y, p.z)) break;
    }
    return { p, n: up.clone(), dir: heading(r() * TAU), afloat: true };
  }

  settle(s) {
    s.size = s.fullSize;
    s.pos.copy(s.spot.p);
    s.dir.copy(s.spot.dir);
    s.n.copy(s.spot.n);
    s.mode = 'graze';
    s.walk = 0;
    s.swim = s.spot.afloat ? 1 : 0;
    s.pale = this.sluggish ? 1 : 0;
  }

  swimTo(s, spot, seconds) {
    const distance = spot.p.distanceTo(s.pos);
    s.from = s.pos.clone();
    s.spot = spot;
    s.u = 0;
    s.mode = 'swim';
    s.lift = 0.25 + distance * this.r.r(0.1, 0.24);
    s.seconds = seconds ?? distance / this.r.r(0.75, 1.1) + 0.2;
    // Rise further where wood is in the way.
    for (let i = 0; i < 4 && this.hits(s); i++) s.lift += 0.35;
  }

  hits(s) {
    for (let k = 0.1; k < 0.95; k += 0.05) {
      const p = this.onArc(s, k);
      if (this.ground.inWood(p.x, p.y + s.size * 0.15, p.z)) return true;
    }
    return false;
  }

  onArc(s, k) {
    const p = new V3().lerpVectors(s.from, s.spot.p, k);
    const clear = this.ground.floor(p.x, p.z) + 0.02 * sin(PI * k);
    p.y = min(max(p.y + s.lift * sin(PI * k), clear), max(this.box.fill - 0.16, s.spot.p.y));
    return p;
  }

  // A short walk over even ground with nobody on the way.
  strollFrom(s) {
    const { r } = this;
    for (let i = 0; i < 6; i++) {
      const dir = i < 3 ? heading(Math.atan2(s.dir.z, s.dir.x) + r.r(-0.9, 0.9)) : heading(r() * TAU);
      const length = r.r(0.15, 0.7);
      const steps = max(2, floor(length / 0.07));
      let spot = null;
      for (let j = 1; j <= steps; j++) {
        const along = (length * j) / steps;
        spot = this.ground.footing(s.pos.x + dir.x * along, s.pos.z + dir.z * along, dir, s.size);
        if (!spot || !this.free(spot.p, s, GAP)) {
          spot = null;
          break;
        }
      }
      if (spot && !(s === this.star && this.covered(spot.p))) return { ...spot, dir };
    }
    return null;
  }

  move(dt, food) {
    const { r, ground } = this;
    const pace = this.sluggish ? 0.35 : 1;
    const ease = (rate) => min(1, dt * rate);
    for (const s of this.all) {
      s.size += (s.fullSize - s.size) * ease(0.7);
      s.pale += ((this.sluggish ? 1 : 0) - s.pale) * ease(0.8);
      s.t -= dt * pace;
      if (s.mode === 'graze') {
        s.walk -= s.walk * ease(5);
        s.swim += ((s.spot.afloat ? 1 : 0) - s.swim) * ease(4);
        s.dir.lerp(s.spot.dir, ease(3)).normalize();
        s.n.lerp(s.spot.n, ease(6)).normalize();
        if (s.spot.afloat) s.pos.y = s.spot.p.y + 0.05 * sin(s.t * 1.7);
        const pellet = food.length && !s.fed && r() < dt * 0.9 ? food[floor(r() * food.length)] : null;
        if (s.t > 0 && !pellet) continue;
        s.fed = !!pellet;
        const stroll = !pellet && !s.spot.perch && !s.spot.afloat && r() < 0.6 ? this.strollFrom(s) : null;
        if (stroll) {
          s.from = s.pos.clone();
          s.spot = stroll;
          s.u = 0;
          s.mode = 'walk';
          s.seconds = stroll.p.distanceTo(s.pos) / (r.r(0.16, 0.28) * Math.sqrt(this.stature));
        } else {
          this.swimTo(s, this.findSpot(s, pellet));
        }
        continue;
      }
      s.u = min(1, s.u + (dt * pace) / s.seconds);
      const before = s.pos.clone();
      if (s.mode === 'swim') {
        s.pos.copy(this.onArc(s, smooth(0, 1, s.u)));
        s.swim += (1 - s.swim) * ease(5);
        s.walk = 0;
        s.n.lerp(up, ease(6)).normalize();
      } else {
        s.pos.lerpVectors(s.from, s.spot.p, s.u);
        const step = ground.footing(s.pos.x, s.pos.z, s.spot.dir, s.size);
        s.pos.y = step ? step.p.y : ground.floor(s.pos.x, s.pos.z);
        if (step) s.n.lerp(step.n, ease(8)).normalize();
        s.walk += (1 - s.walk) * ease(6);
        // Someone landed on the way: hop off instead of walking through them.
        if (!this.free(s.pos, s, GAP * 0.8)) {
          this.swimTo(s, this.findSpot(s));
          continue;
        }
      }
      const v = s.pos.clone().sub(before);
      v.y *= s.mode === 'swim' ? 0.6 : 1;
      if (v.lengthSq() > 1e-9) s.dir.lerp(v.normalize(), ease(5)).normalize();
      if (s.u >= 1) {
        s.mode = 'graze';
        s.t = s.fed ? r.r(6, 14) : r.r(4, 18);
      }
    }
  }

  // Write everyone into the instance buffers.
  pose() {
    const used = { female: 0, male: 0, eggs: 0 };
    const m = new THREE.Matrix4();
    const [x, y, z, at] = [new V3(), new V3(), new V3(), new V3()];
    for (const s of [...this.all, ...this.dead]) {
      const kind = s.stage === 'female' ? 'female' : 'male';
      const cast = this.casts[kind];
      const i = used[kind]++;
      if (i >= MOST) continue;
      x.copy(s.dir).addScaledVector(s.n, -s.dir.dot(s.n)).normalize();
      z.crossVectors(x, s.n).normalize();
      y.crossVectors(z, x);
      m.makeBasis(x, y, z).scale(at.setScalar(s.size));
      at.copy(s.pos);
      // A body on its side rests on its flank, not on its feet.
      if (s.lies) at.addScaledVector(s.n, -0.2 * s.size).add(new V3(0, 0.055 * s.size, 0));
      m.setPosition(at);
      const curl = s.lies ? 0.75 : 0.1 + 0.06 * sin(s.ph * 3) + s.swim * 0.15;
      cast.mesh.setMatrixAt(i, m);
      cast.aAnim.setXYZW(i, s.ph, s.walk ?? 0, s.swim ?? 0, curl);
      const saddle = s.stage === 'female' && !s.lies && !s.berried && s.ripe;
      cast.aLook.setXYZW(i, this.layers[kind], saddle ? 1 : 0, s.young, s.seed);
      cast.aFade.setXY(i, s.pale * (s.lies ? 1 : 0.62), s.opacity);
      if (s.berried) {
        const j = used.eggs++;
        cast.eggs.setMatrixAt(j, m);
        cast.eggAnim.setXYZW(j, s.ph, s.walk, s.swim, curl);
      }
    }
    for (const kind of ['female', 'male']) {
      const cast = this.casts[kind];
      cast.mesh.count = min(MOST, used[kind]);
      cast.mesh.instanceMatrix.needsUpdate = true;
      for (const name of ['aAnim', 'aLook', 'aFade']) cast[name].needsUpdate = true;
    }
    const { eggs, eggAnim } = this.casts.female;
    eggs.count = used.eggs;
    eggs.instanceMatrix.needsUpdate = eggAnim.needsUpdate = true;
  }

  // The animal drawn nearest to a point on the screen, within its own size or a fingertip.
  pick(px, py, project) {
    let best = null;
    let nearest = Infinity;
    for (const s of this.all) {
      const at = project(s.pos);
      const reach = max(24, project(s.pos.clone().add(new V3(0, s.size, 0))).away(at) * 0.6);
      const distance = hypot(at.x - px, at.y - py);
      if (distance < reach && distance < nearest) [best, nearest] = [s, distance];
    }
    return best;
  }

  // A grown one standing in the open, near the front if possible.
  showpiece() {
    const score = (s) =>
      (s.young ? -7 : 0) +
      (s.spot.perch || this.ground.onStone(s.pos.x, s.pos.z) ? 3 : 0) +
      (s.stage === 'female' ? 1 : 0) +
      (s.mode === 'graze' ? 1 : 0) -
      3 * this.covered(s.pos) +
      (s.pos.z / this.box.d) * 2.4 -
      abs(s.pos.x / this.box.w) +
      this.r() * 0.8;
    const scored = this.all.map((s) => [score(s), s]).sort((a, b) => b[0] - a[0]);
    return scored[0]?.[1] ?? null;
  }
}
