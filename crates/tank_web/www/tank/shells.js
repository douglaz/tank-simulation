// The empty shells that shrimp leave: which ones lie there comes with the scene, where they lie and how a shrimp gets out
// of one is told here. docs/REALISM_M31.md names what each phase is taken from.
import * as THREE from 'three';
import { V3, clamp, mix, shared, smooth } from './kit.js';
import { GAP, stance, toward } from './moves.js';
import { shellMaterial, shrimpGeo } from './shrimp.js';
const { sin, cos, PI, abs, min, max } = Math;

const MOST = 24; // 12 in the scene and those that are on their way out
// How wide the split gapes once the shrimp is out, in radians.
const GAPE = 0.55;
// Seconds of the act: it stands and strains, the split opens and the front comes out, a flick, and it settles.
const [STRAIN, OPEN, FLICK, DOWN] = [5, 9, 9.18, 10.4];
// Most shrimp seen to shed in one night, and the seconds between two.
const ACTS = 3;
const PAUSE = [3, 7];
// Hours that a shrimp keeps still afterwards.
const STILL = 6;
// Share of the walks that lead to a shell that lies within so many body lengths.
const PICKS = 0.25;
const REACH = 4;
// Body lengths a second and in all that a strong flow pushes a shell, for each part of the flow above the usual.
const PUSH = 0.04;
const FAR = 2;

// Places looked at for a shell: first around its shrimp in the open, then hidden ones too, then anywhere.
const TRIES = 90;

const up = new V3(0, 1, 0);

export class Shells {
  constructor(herd) {
    this.herd = herd;
    this.material = shellMaterial();
    this.all = [];
    this.gone = [];
    // Those of the other tank of a comparison, or from before a siphon, which come back where they lay.
    this.away = [];
    this.current = 0;
    this.casts = {};
    for (const kind of ['female', 'male']) {
      const levels = [];
      const mesh = herd.mesh(levels, this.material, MOST);
      mesh.renderOrder = 3; // around the shrimp that is getting out of it
      const aShell = new THREE.InstancedBufferAttribute(new Float32Array(MOST * 3), 3);
      this.casts[kind] = { mesh, levels, aShell };
    }
  }

  // Colour sits partly in the shell of Neocaridina. Those of Caridina are all but clear.
  dress({ sp, skin }, same) {
    const tint = this.material.color.setRGB(0.8, 0.86, 0.84);
    if (sp === 'neo' && Array.isArray(skin.pig) && skin.pig.every(Number.isFinite)) tint.lerp(new THREE.Color(...skin.pig), 0.16);
    if (same) return;
    for (const [kind, cast] of Object.entries(this.casts)) {
      const simple = shrimpGeo(sp, kind, true, true);
      const { herd } = this;
      herd.reshape(cast.mesh, cast.levels, [herd.low ? simple : shrimpGeo(sp, kind, false, true), simple, simple], { aShell: cast.aShell });
    }
    this.clear();
  }

  clear() {
    for (const { by } of this.all) if (by) by.fresh = false;
    [this.all, this.gone, this.away, this.laid] = [[], [], [], false];
  }

  // Draw the shells of the scene. One that is new appears where a shrimp of its size stands. `still` puts it in place at
  // once, and one that lies there already as it is now; `landed` those too that a shrimp is getting out of. At a `speed`
  // above zero the first new ones are seen to be shed, but not those that lay there before anything was drawn. `hours`
  // is the tank's age: when it leaps nobody goes on with what they did. The first `laying` new ones are of females without
  // eggs, who are returned.
  sync(wanted, still, landed, speed, hours, laying = 0) {
    const passed = landed ? Infinity : speed ? 0 : max(0, hours - this.hours);
    if (passed) for (const s of this.herd.all) if (s.spent > 0) s.spent -= passed * 3600;
    [this.speed, this.hours] = [speed, hours];
    // Another tank has shells of the same nights.
    const name = (key, length) => `${key} ${length}`;
    const known = new Map([...this.away, ...this.gone, ...this.all].map((shell) => [name(shell.key, shell.share), shell]));
    const used = new Set();
    const act = speed > 0 && !still && this.laid;
    this.laid = true;
    let acts = 0;
    const laid = [];
    const before = this.all;
    this.all = wanted.map(({ key, stage, length, left }) => {
      const old = known.get(name(key, length));
      const lays = !old && stage === 'adult' && laid.length < laying;
      const shell = old ?? this.shed(key, stage, length, used, act, lays);
      if (lays && shell.by?.stage === 'female' && !shell.by.berried) laid.push(shell.by);
      known.delete(name(key, length));
      shell.left = left;
      if (old ? passed || (still && shell.t === Infinity) || !before.includes(old) : !act) this.finish(shell);
      else if (!old && shell.by && acts < ACTS && this.herd.moves.calmly(shell.by)) shell.t = -1 - acts++ * this.herd.r.r(...PAUSE);
      return shell;
    });
    // Whoever is still in one that others have taken the place of just walks on.
    for (const { by } of known.values()) if (by) this.free(by);
    const left = [...known.values()].filter((shell) => shell.spot);
    if (still) [this.gone, this.away] = [[], left.slice(-MOST)];
    else {
      this.gone = left.filter((shell) => !this.away.includes(shell));
      this.away = this.away.filter((shell) => left.includes(shell));
    }
    for (const shell of [...this.gone, ...this.away]) Object.assign(shell, { by: null, left: 0, t: Infinity });
    return laid;
  }

  // A new shell, of the living shrimp that fits it best: of a female with a saddle if she `lays`. Of none with eggs: where
  // only such are left, nobody was seen to shed it.
  shed(key, stage, length, used, act, lays) {
    const { herd } = this;
    const adult = (s) => s.stage === 'female' || s.stage === 'male';
    const fits = herd.all.filter((s) => (stage === 'adult' ? adult(s) : s.stage === stage) && !used.has(s) && !s.fresh && !s.berried);
    const waits = (s) => s.stage === 'female' && s.ripe;
    const unfit = (s) => (lays ? (s.stage !== 'female' ? 2 : waits(s) ? 0 : 1) : waits(s) ? 0.1 : 0);
    // Of those as long as each other, one that has room to be seen getting out.
    const off = (s) => abs(s.share - length) + (act && !herd.moves.calmly(s) ? 0.05 : 0) + unfit(s);
    const by = fits.reduce((best, s) => (!best || off(s) < off(best) ? s : best), null);
    used.add(by);
    if (by) by.fresh = true;
    const { r } = herd;
    const kind = by ? by.stage : stage === 'adult' && r() < 0.5 ? 'female' : 'male';
    const { fullSize: size } = by ?? herd.grow({ stage: kind, luck: r(), share: length });
    const shell = { key, by, kind: kind === 'female' ? 'female' : 'male', size, share: length, young: 0 };
    // Seconds of the act, how much of it is seen and shown, the split, the limbs, and how far it was pushed, lies and hangs.
    Object.assign(shell, { t: Infinity, seen: 0, shown: 1, gape: GAPE, limp: 1, pushed: 0, on: 1, high: 0, rock: 0 });
    return Object.assign(shell, { ph: r() * 50, roll: (r() < 0.5 ? -1 : 1) * r.r(1.05, 1.5), pos: new V3(), dir: new V3(1, 0, 0), n: up.clone() });
  }

  // The ground at a place, or the cushion of a tuft on it. The floor alone is as high as the highest stone close by,
  // and what is nearest may lie aside: go down until something is there.
  top(x, z) {
    const { ground, planting } = this.herd;
    const p = new V3(x, ground.floor(x, z), z);
    const cushion = planting.holds(p);
    for (let i = 0; i < 99; i++) p.y -= max(0, ground.near(x, p.y, z));
    p.y += cushion;
    return p;
  }

  // Where the shell of a shrimp comes to rest: on its side, on the leaf it stood on or on the bed below, clear of everyone.
  bed(shell, from) {
    const { herd } = this;
    const { r, ground, box } = herd;
    const { size } = shell;
    if (from?.leaf?.t > 0.5 && abs(from.leaf.roll) < 1) return { leaf: { ...from.leaf, to: null } };
    const others = [...this.all, ...this.gone, ...herd.dead, ...herd.all];
    const free = (p) => others.every((o) => o === shell || o.pos.distanceTo(p) > 0.4 * (o.size + size));
    let near = from?.pos;
    for (let i = 0; i < TRIES; i++) {
      near ??= herd.moves.spot(shell)?.foot;
      if (!near) continue;
      const out = min(2.2 * size, i * 0.03);
      const [x, z] = [near.x + r.r(-out, out), near.z + r.r(-out, out)].map((v, k) => {
        const most = (k ? box.d : box.w) / 2 - 0.5 * size;
        return clamp(v, -most, most);
      });
      const n = ground.hold(new V3(x, ground.floor(x, z), z), 0.2 * size) ?? up;
      const p = this.top(x, z);
      const dir = new V3(cos(shell.ph), 0, sin(shell.ph));
      dir.addScaledVector(n, -dir.dot(n)).normalize();
      const open = [-0.4, 0, 0.4].every((k) => ground.near(p.x + dir.x * k * size, p.y + 0.13 * size + dir.y * k * size, p.z + dir.z * k * size) > 0.02 * size);
      const seen = i > TRIES / 3 || herd.covered({ p, n, dir }, size) < 3;
      if ((n.y > 0.8 && open && seen && free(p)) || i === TRIES - 1) return { p, n, dir };
      if (i > 0.7 * TRIES) near = null;
    }
    return { p: this.top(0, 0), n: up.clone(), dir: new V3(1, 0, 0) };
  }

  // The way it lies there, as far as it has sunk on to its side.
  lie(shell, on = 1) {
    const { spot, size } = shell;
    if (spot.leaf) {
      const { blades } = this.herd;
      const blade = blades.get(spot.leaf.key, size);
      // Its leaf is gone: it lies on the bed below.
      if (!blade) return this.lie(Object.assign(shell, { spot: this.bed(shell, { pos: shell.pos }) }), on);
      Object.assign(spot, blades.pose(blade, spot.leaf, size));
    }
    const roll = shell.roll * (spot.leaf ? 0.6 : 1) * on + 0.05 * shell.rock;
    shell.dir.copy(spot.dir);
    shell.n.copy(spot.n).applyAxisAngle(spot.dir, roll);
    // It rests on its flank, not on its feet.
    const flat = abs(sin(roll));
    shell.pos.copy(spot.p).addScaledVector(shell.n, -0.2 * size * flat).addScaledVector(spot.n, 0.06 * size * flat);
  }

  // In place at once.
  finish(shell) {
    if (shell.by) this.free(shell.by);
    // Whoever left it days ago has walked on.
    shell.spot ??= this.bed(shell, shell.left > 0.95 ? shell.by : null);
    Object.assign(shell, { by: null, t: Infinity, seen: 1, gape: GAPE, limp: 1, on: 1, high: 0, rock: 0, shown: shell.left ** 0.6 });
    this.lie(shell);
  }

  free(s) {
    s.fresh = false;
    if (s.mode === 'molt') this.herd.moves.place(s, s.over ?? this.herd.findSpot(s));
  }

  // A shell close by that a shrimp on the bed may walk to, or null.
  near(s) {
    if (s.leaf || this.herd.r() > PICKS) return null;
    const close = this.all.filter((o) => o.t === Infinity && !o.spot?.leaf && o.left > 0.2 && o.pos.distanceTo(s.foot) < REACH * s.size);
    return close[0]?.pos ?? null;
  }

  // One frame of a shrimp that sheds, or that keeps still after it.
  rest(s, dt) {
    for (const [name, rate] of [['walk', 4], ['eats', 3], ['swim', 3]]) s[name] = toward(s[name], 0, dt * rate);
    if (s.mode === 'graze') s.spent -= dt * this.speed;
  }

  move(dt) {
    for (const shell of this.all) {
      if (shell.t < 0) {
        shell.t = min(0, shell.t + dt);
        // It may have set out meanwhile.
        if (shell.t === 0) this.begin(shell);
      } else if (shell.t < Infinity) this.act(shell, (shell.t += dt));
      else this.settle(shell, dt);
    }
    for (const shell of this.gone) this.settle(shell, dt);
    this.gone = this.gone.filter((shell) => shell.shown > 0.01);
  }

  begin(shell) {
    const { by: s } = shell;
    const { moves, r } = this.herd;
    const back = moves.calmly(s) && [PI, 2.6, -2.6, 2, -2, 1.3, -1.3].map((turn) => {
      const way = s.dir.clone().applyAxisAngle(s.n, turn).multiplyScalar(r.r(1, 1.3) * s.size);
      const to = moves.stand(s.foot.clone().add(way), s.dir, s.size);
      return to && to.n.dot(s.n) > 0.8 && to.p.distanceTo(s.pos) < 1.6 * s.size && this.herd.free(to.p, s, GAP * 0.8) ? to : null;
    }).find(Boolean);
    if (!back) return (shell.t = Infinity);
    Object.assign(s, { mode: 'molt', act: null, vf: 0, vs: 0, spin: 0 });
    shell.t = 1e-6;
    shell.from = { pos: s.pos.clone(), dir: s.dir.clone(), n: s.n.clone(), flex: s.flex };
    shell.to = back;
    Object.assign(shell, { gape: 0, limp: 0, seen: 0, rock: 0, shown: 1 });
    for (const key of ['pos', 'dir', 'n']) shell[key].copy(shell.from[key]);
  }

  // The act at `t` seconds. The old shell stands where the shrimp stood until it is out.
  act(shell, t) {
    const { by: s, from, to } = shell;
    const { size } = s;
    const strain = smooth(0.4, 2, t) * (1 - smooth(FLICK, DOWN, t));
    const open = smooth(STRAIN - 1, OPEN, t);
    const away = smooth(OPEN, DOWN, t) ** 0.6;
    shell.seen = smooth(STRAIN - 2.5, STRAIN + 1, t);
    shell.gape = 1.15 * GAPE * open;
    // Slow pumps bend the tail, faster towards the end.
    const pump = sin(t * mix(2, 3.4, t / OPEN)) ** 2;
    const flick = smooth(OPEN - 0.05, FLICK, t) * (1 - smooth(FLICK, FLICK + 0.35, t));
    s.flex = mix(from.flex, to.curl, away) + strain * (0.1 + 0.16 * pump) * (1 - away) + 1.5 * flick;
    // The front comes up out of the split first, then the flick frees the tail.
    const lift = 0.13 * open * (1 - away) + 0.34 * sin(PI * away);
    s.pos.lerpVectors(from.pos, to.p, away).addScaledVector(from.n, lift * size).addScaledVector(from.dir, -0.06 * open * (1 - away) * size);
    const pitch = 0.42 * open * (1 - smooth(0.2, 1, away));
    const aside = new V3().crossVectors(from.dir, from.n);
    s.dir.lerpVectors(from.dir, to.dir, away).normalize().applyAxisAngle(aside, pitch);
    s.n.lerpVectors(from.n, to.n, away).normalize().applyAxisAngle(aside, pitch);
    s.swim = away * (1 - smooth(0.7, 1, away));
    if (t < DOWN) return;
    this.herd.moves.place(s, to);
    Object.assign(s, { spent: STILL * 3600, fresh: false, rest: 9, bare: true });
    Object.assign(shell, { by: null, t: Infinity, on: 0, spot: { p: from.pos, dir: from.dir, n: from.n } });
  }

  // It sinks and tips on to its side, rocks a little in the flow, and fades as less of it is left.
  settle(shell, dt) {
    const { herd } = this;
    const { size } = shell;
    if (!shell.spot) {
      // Nobody was watched getting out of it: it comes down from where its shrimp is.
      const from = shell.by;
      shell.spot = this.bed(shell, from);
      shell.on = shell.spot.leaf ? 1 : 0;
      shell.high = from && !shell.spot.leaf ? max(0, from.pos.y - shell.spot.p.y) : 0;
      if (from) Object.assign(from, { spent: STILL * 3600, fresh: false });
      Object.assign(shell, { by: null, shown: 0 });
    }
    shell.seen = toward(shell.seen, 1, dt);
    shell.shown += (shell.left ** 0.6 - shell.shown) * min(1, dt * 1.5);
    shell.gape += (GAPE - shell.gape) * min(1, dt);
    shell.high = max(0, shell.high - dt * mix(0.35, 0.8, sin(shell.ph + shell.high * 3) ** 2) * size);
    if (!shell.high) shell.on = toward(shell.on, 1, dt * 0.6);
    shell.limp = shell.on;
    const strong = abs(this.current);
    shell.rock = min(1.5, strong) * sin(shared.uTime.value * 1.3 + shell.ph);
    // A strong flow pushes it along the bed.
    if (strong > 1 && !shell.spot.leaf && shell.pushed < FAR) {
      const step = PUSH * (strong - 1) * dt;
      const { p } = shell.spot;
      const to = this.top(p.x + Math.sign(this.current) * step * size, p.z);
      if (abs(to.y - p.y) < 0.05 * size && herd.ground.near(to.x + Math.sign(this.current) * 0.5 * size, to.y + 0.15 * size, to.z) > 0.03) p.copy(to);
      shell.pushed += step;
    }
    this.lie(shell, smooth(0, 1, shell.on));
    shell.pos.addScaledVector(up, shell.high);
  }

  pose() {
    const used = { female: 0, male: 0 };
    const m = new THREE.Matrix4();
    for (const shell of [...this.all, ...this.gone]) {
      const cast = this.casts[shell.kind];
      if (!shell.seen || used[shell.kind] >= MOST) continue;
      const i = used[shell.kind]++;
      stance(m, shell, shell.pos);
      cast.mesh.setMatrixAt(i, m);
      cast.aShell.setXYZ(i, shell.gape, shell.seen * shell.shown, shell.limp);
    }
    for (const [kind, { mesh, aShell }] of Object.entries(this.casts)) {
      mesh.count = used[kind];
      mesh.instanceMatrix.needsUpdate = aShell.needsUpdate = true;
    }
  }
}
