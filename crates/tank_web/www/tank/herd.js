// Living and dead shrimp: who is drawn, and where each one stands. How they move is in moves.js.
import * as THREE from 'three';
import { V3, TAU, clamp, mix, rng } from './kit.js';
import { GLASS, STONE, WOOD } from './ground.js';
import { GAP, Moves, stance } from './moves.js';
import { Pasture } from './pasture.js';
import { clutchGeo, eggMaterial, shrimpGeo, shrimpMaterial } from './shrimp.js';
import { Shells } from './shells.js';
import { SPECIES, VARIETIES } from './species.js';
import { Swap } from './swap.js';
const { sin, cos, abs, min, max, hypot, ceil } = Math;

const BASE_SAMPLE = 60;
const MAX_SAMPLE = 110; // Matches MAX_DRAWN_SHRIMP in scene.rs.
// One spare place per ten residents for purchases that are still swimming in.
const spares = (drawn) => ceil(max(BASE_SAMPLE, drawn) / 10);
const MOST = 2 * MAX_SAMPLE + 6 + spares(MAX_SAMPLE); // Residents, fading departures, bodies and newcomers.
// How young each stage looks. All have a share of the length of a grown one, by the body of their brood. The young are
// measured by a male, and females grow on from there.
const STAGES = {
  female: { young: 0 },
  male: { young: 0 },
  subAdult: { young: 0.35 },
  juvenile: { young: 0.85 },
};
const withinReach = (at, point, reachSq, from) => {
  const gapSq = at.distanceToSquared(point);
  return gapSq < reachSq && (!from || !(Math.sqrt(gapSq) > at.distanceTo(from) - 1e-6));
};
const nearest = (lengths, share) => lengths.reduce((best, l, i) => (abs(l - share) < abs(lengths[best] - share) ? i : best), 0);
// What a shrimp is on one side of a comparison, and may not be on the other.
const OWN = ['stage', 'young', 'share', 'berried', 'ripe'];
const UNSEEN = [0.6557, 0.918]; // a dead one that nobody saw alive, as shares of a grown female
// Growth that is no reason to draw another animal: who is this much longer than its brood stays as it is.
const SAME = 1.05;
// Bought shrimp are full-grown, and those that just matured three quarters as long. Lean days take little off.
const FULL = 0.95;
// Body lengths of the grown, 1 = 10 cm.
const sizes = (sp, sex) => SPECIES[sp][sex].map((cm) => cm / 10);
// Length of a grown female against that of a cherry shrimp.
const statureOf = (sp) => {
  const [grown, cherry] = [sp, 'neo'].map((sp) => sizes(sp, 'female'));
  return (grown[0] + grown[1]) / (cherry[0] + cherry[1]);
};

const up = new V3(0, 1, 0);
const heading = (a) => new V3(cos(a), 0, sin(a));

export class Herd {
  constructor(skins, low, camera) {
    this.r = rng(77);
    this.group = new THREE.Group();
    this.all = [];
    this.arrivals = [];
    this.departures = [];
    this.dead = [];
    this.graves = [];
    this.clutches = 0;
    this.skins = skins;
    this.low = low;
    this.camera = camera;
    this.material = shrimpMaterial(skins);
    this.eggs = eggMaterial();
    this.swaps = [];
    this.moves = new Moves(this);
    this.shells = new Shells(this);
    this.casts = {};
    this.bought = this.long = 0;
    for (const kind of ['female', 'male']) {
      const attribute = (size) => new THREE.InstancedBufferAttribute(new Float32Array(MOST * size), size);
      const shared = { aAnim: attribute(4), aGait: attribute(4), aLook: attribute(4), aFade: attribute(3) };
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
    this.shells.dress(variety, same);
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
    for (const s of this.all) this.settle(s, this.findSpot(s));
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

  mesh(levels, material, most = MOST) {
    const mesh = new THREE.InstancedMesh(undefined, material, most);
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
  enter(box, ground, planting) {
    Object.assign(this, { box, ground, planting, pasture: new Pasture(box, planting.moss) });
    this.clear();
  }

  // The broad leaves as they are drawn now.
  get blades() {
    return this.planting.blades;
  }

  // Leaves have grown or gone while nobody moves: whoever stands on one stays with it, or finds another place.
  // Moss that has grown or gone lifts or lowers those in it, at once when all is `still`, also those still on their way.
  // Who swims to a place in it comes down as deep as it is then.
  regrown(still = true) {
    for (const s of this.all) {
      const { goal } = s;
      const there = goal && !goal.leaf && !s.afloat && this.moves.stand(goal.foot, goal.dir, s.size, true);
      if (there) {
        const up = there.soft - goal.soft;
        Object.assign(goal, { soft: there.soft, lift: goal.lift + up });
        goal.p.addScaledVector(goal.n, up);
      }
      if (s.leaf && still && !this.blades.cling(s)) this.settle(s, this.findSpot(s));
      const { over } = s;
      const on = over && !s.leaf && s.mode !== 'swim';
      // Where its body hardly fits nobody could come to stand now, but whoever does sinks too.
      const soft = on && (this.moves.stand(s.foot, s.dir, s.size, true)?.soft ?? min(over.soft, this.moves.cushion(s.foot, over.n, over.what)));
      const more = on ? soft - over.soft : 0;
      // A tenth of a millimetre is no change, and small ones add up until it is one.
      const moved = abs(more) > 0.001;
      if (moved) Object.assign(s, { shifted: true, over: { ...over, soft: over.soft + more, lift: over.lift + more } });
      if (moved && !still) s.loose = max(s.loose, 1);
      if (!still || !on || !s.shifted || s.mode === 'dart' || s.mode === 'molt') continue;
      // On its way the body is behind its `lift`, so it is set by its feet.
      s.shifted = false;
      s.lift = s.over.lift;
      s.pos.addScaledVector(s.n, s.lift - s.pos.clone().sub(s.foot).dot(s.n));
    }
  }

  clear() {
    this.all = [];
    this.arrivals = [];
    this.departures = [];
    this.dead = [];
    this.graves = [];
    this.unseen = null;
    this.shells.clear();
    this.pasture?.rest();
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
      shells: this.shells.all.length,
    };
  }

  // The other side of a comparison comes into sight. Who was drawn there before is back as it was, where it is now or where
  // it stood, and those of this side are kept as they are. Who is only of this side is to `spare` for those that are new on
  // the other. False when that side was not seen yet.
  turn() {
    const back = this.unseen;
    this.unseen = { bought: this.bought, long: this.long, all: this.all.map((s) => [s, OWN.map((key) => s[key])]) };
    if (!back) return false;
    const mine = back.all.map(([s]) => s);
    for (const [s, own] of back.all) this.grow(Object.assign(s, Object.fromEntries(OWN.map((key, i) => [key, own[i]]))));
    [this.bought, this.long] = [back.bought, back.long];
    for (const s of mine.filter((s) => !this.all.includes(s))) {
      if (!this.free(s.pos, s, GAP * 0.9)) this.settle(s, this.findSpot(s));
      this.all.push(s);
    }
    this.spare = this.all.filter((s) => !mine.includes(s));
    this.all = this.all.filter((s) => mine.includes(s));
    return true;
  }

  // Draw the counts in `scene`. With `still`, everyone new is simply in place; with `landed`, swimmers too. The shrimp of
  // `another` tank that was not drawn yet take the places of these, at their own lengths.
  // `speed` is how fast time runs where shrimp are seen to shed their shells, and `hours` the age of the tank.
  sync(scene, still, landed = still, another = false, speed = 0, hours = 0, grown = landed || another) {
    const { adults, females, sub_adults, juveniles, berried } = scene.shrimp;
    const drawn = adults + sub_adults + juveniles;
    const crowd = scene.shrimp.hidden || max(this.all.length, drawn) > BASE_SAMPLE;
    const previous = !another && crowd && this.all.length ? new Set(this.all) : null;
    if (another) this.departures = [];
    this.spare = [];
    if (another || (still && landed)) this.arrivals = [];
    const first = another && !this.turn();
    this.pasture.sow(scene.food, this.blades.area > 0 || this.planting.moss.edge > 0, scene.patches);
    const rooms = [{ female: females, male: adults - females }, { subAdult: sub_adults }, { juvenile: juveniles }];
    const wanted = Object.assign({}, ...rooms);
    const kept = { female: [], male: [], subAdult: [], juvenile: [] };
    for (const s of this.all) kept[s.stage].push(s);
    // The longest grow up first.
    for (const stage in kept) kept[stage].sort((a, b) => b.share - a.share);
    // The oldest eggs hatch first, and the next ones ripen then.
    const carry = kept.female.filter((s) => s.berried).sort((a, b) => a.berried - b.berried);
    for (const s of carry.slice(0, max(0, carry.length - berried))) Object.assign(s, { berried: 0, ripe: true });
    // Of the grown that are new only so many were bought. The others matured, and the young behind them took their place.
    // Of a crowd only some are drawn, and the full-grown among those that are new tell how many of the bought.
    const long = scene.lengths[0].filter((share) => share > FULL).length;
    const bought = first ? 0 : max(0, scene.bought - this.bought);
    // Whoever was given back before the hour passed fades.
    const back = this.bought - scene.bought;
    if (back > 0) for (const s of this.arrivals.filter((s) => !s.gone).slice(-back)) s.gone = true;
    const roomsForAdults = max(0, adults - kept.female.length - kept.male.length);
    const more = min(bought, scene.shrimp.hidden ? min(roomsForAdults, max(0, long - this.long)) : adults);
    Object.assign(this, { bought: scene.bought, long, pour: more });
    const promote = (from, to) => {
      const [s] = kept[from].splice(0, 1);
      this.become(s, to);
      kept[to].push(s);
    };
    // Places among the grown that are for those who grew up here.
    const left = () => adults - kept.female.length - kept.male.length - more;
    while (!first && left() > 0 && kept.subAdult.length) {
      promote('subAdult', kept.female.length < females ? 'female' : 'male');
      if (kept.subAdult.length < sub_adults && kept.juvenile.length) promote('juvenile', 'subAdult');
    }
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
      while (kept[from].length > wanted[from] && kept[to].length < wanted[to] && !(more && left() <= 0 && STAGES[from].young && !STAGES[to].young)) {
        const [s] = kept[from].splice(max(0, kept[from].findIndex((s) => !s.berried)), 1);
        this.become(s, to);
        kept[to].push(s);
      }
    this.all = rooms.flatMap((room, i) =>
      this.raise(Object.keys(room).flatMap((stage) => kept[stage]), scene.lengths[i], room, still, first, previous),
    );
    if (previous) {
      for (const s of this.all) if (!previous.delete(s)) s.opacity = 0;
      this.departures = [...previous, ...this.departures].filter((s) => s.opacity > 0).slice(0, MAX_SAMPLE);
    }
    if (!still && bought > 0 && more === 0 && scene.shrimp.hidden && this.arrivals.length < spares(drawn)) {
      // Full sample: use a spare drawing place for the swim instead of removing a resident on screen.
      this.pour = 1;
      this.arrivals.push(this.arrive(females ? 'female' : 'male', false));
      this.all.pop();
    }
    this.graves = this.graves.slice(-6);
    this.sluggish = scene.sluggish;

    // Bodies lie where an animal was last seen.
    while (this.dead.length > scene.dead.length) this.dead.shift();
    while (this.dead.length < scene.dead.length) this.dead.push(this.lay(this.graves.pop()));
    this.dead.forEach((s, i) => (s.opacity = scene.dead[i].opacity));
    this.graves = [];
    // Nobody is left where the days have taken the food.
    const lost = (s) =>
      s.mode === 'dart' || (s.mode === 'swim' ? this.moves.jilted(s) : s.mode !== 'molt' && !s.found !== !this.moves.appeal(s, s));
    if (still) for (const s of this.all) this.settle(s, !landed || s.afloat ? null : lost(s) ? this.findSpot(s) : s.goal, grown);
    if (still) this.regrown();
    // Whoever sheds lays. Where no shell tells who did, one with a saddle does.
    const free = this.all.filter((s) => s.stage === 'female' && !s.berried).sort((a, b) => b.ripe - a.ripe);
    const laying = max(0, berried - females + free.length);
    const shed = this.shells.sync(scene.shells, still, landed || another, speed, hours, laying);
    for (const s of [...new Set([...shed, ...free])].slice(0, laying)) Object.assign(s, { berried: ++this.clutches, ripe: false });
  }

  // Give each length to an animal. `wanted` says how many of each stage there are to be.
  //
  // The young grow with their broods, so the longest that has not outgrown a length gets it. Adults that lay in lean days
  // weigh less than before and stay as long as they were. So they are paired in order of length, and of those that one too
  // many leaves or joins, the one that fits least does. Of a crowd the one being watched always stays, at the length
  // nearest to its own.
  raise(animals, lengths, wanted, still, first, previous) {
    const [room, missing] = [{ ...wanted }, { ...wanted }];
    for (const s of animals) missing[s.stage]--;
    animals.sort((a, b) => b.share - a.share);
    // The bought are full-grown, so the longest lengths are theirs.
    const bought = 'female' in wanted ? this.pour : 0;
    const { star } = this;
    const stays = previous && animals.includes(star) && room[star.stage] > 0 && lengths.length > bought;
    const own = stays ? bought + nearest(lengths.slice(bought), star.share) : -1;
    if (stays) {
      animals.splice(animals.indexOf(star), 1);
      room[star.stage]--;
    }
    const raised = lengths.map((share, i) => {
      if (i === own) {
        star.share = max(star.share, share);
        return this.grow(star);
      }
      let s = animals.find((s) => first || s.share <= share * SAME);
      if (i < bought) s = null;
      else if ('female' in wanted) {
        const able = animals.filter((s) => room[s.stage]);
        const spare = able.length - (lengths.length - i - (own > i));
        // Of two that are nearly as long, one with eggs stays.
        const off = (s, length = share) => abs(length - s.share) - (s.berried ? 0.1 : 0);
        s = able.slice(1, 1 + max(spare, 0)).reduce((best, s) => (off(s) < off(best) ? s : best), able[0]);
        // Bought shrimp are longer than many that live here.
        if (s && lengths.filter((_, j) => j > i && j !== own).slice(0, max(-spare, 0)).some((next) => off(s, next) < off(s))) s = null;
      }
      if (s) {
        animals.splice(animals.indexOf(s), 1);
        s.share = first ? share : max(s.share, share);
        this.grow(s);
      } else {
        // Both sexes get the same mix of lengths.
        const [stage] = Object.keys(wanted).sort((a, b) => missing[b] / wanted[b] - missing[a] / wanted[a]);
        missing[stage]--;
        [s] = this.spare.splice(max(0, this.spare.findIndex((s) => s.stage === stage)), 1);
        if (s) {
          this.become(Object.assign(s, { share }), stage);
          this.all.push(s);
        } else s = this.arrive(stage, still, share);
      }
      room[s.stage]--;
      return s;
    });
    this.graves.push(...animals);
    return raised;
  }

  become(s, stage) {
    s.stage = stage;
    s.berried = 0; // or the number of her clutch
    s.young = STAGES[stage].young;
    this.grow(s);
  }

  grow(s) {
    const sex = s.stage === 'female' ? 'female' : 'male';
    s.fullSize = mix(...sizes(this.variety.sp, sex), s.luck) * s.share;
    return s;
  }

  arrive(stage, still, share = 1) {
    const { r } = this;
    const s = { share, luck: r(), seed: r(), ph: r() * 50, ripe: r() < 0.5, opacity: 1, pale: 0, pos: new V3() };
    this.become(s, stage);
    s.size = s.fullSize;
    const spot = this.findSpot(s);
    this.settle(s, spot);
    this.all.push(s);
    // Only grown ones are bought. Any other that is drawn in another's stead was there all along.
    if (still) return s;
    if (STAGES[stage].young || this.pour-- <= 0) return Object.assign(s, { opacity: 0 });
    // Bought shrimp are released at the surface and swim down.
    const { w, d, fill } = this.box;
    s.dir.copy(heading(r() * TAU));
    s.n.copy(up);
    Object.assign(s, { mode: 'swim', swim: 1, flex: 0, poured: true });
    let path = null;
    for (let i = 0; i < (spot.afloat ? 1 : 8) && !path; i++) {
      s.pos.set(spot.p.x + r.r(-0.4, 0.4), fill - 0.5 * s.size, spot.p.z + r.r(-0.3, 0.3));
      s.pos.x = clamp(s.pos.x, 0.3 - w / 2, w / 2 - 0.3);
      s.pos.z = clamp(s.pos.z, 0.3 - d / 2, d / 2 - 0.3);
      if (!spot.afloat) path = this.moves.route(s, spot);
    }
    // Something is in the way: it treads water and looks for another place.
    if (path) this.moves.launch(s, { ...spot, path });
    else this.moves.hover(s, { p: s.pos.clone(), n: up.clone(), dir: s.dir.clone(), curl: 0 });
    s.cruise = r.r(0.8, 1.4);
    return s;
  }

  lay(from) {
    if (this.departures.includes(from)) this.departures.splice(this.departures.indexOf(from), 1);
    const { r } = this;
    const luck = from?.luck ?? r();
    const [least, most] = sizes(this.variety.sp, 'female');
    const size = from?.size ?? (mix(...UNSEEN, luck) * (least + most)) / 2;
    const s = { size, luck, pos: new V3(), pale: 1, ph: r() * 50, seed: r(), young: from?.young ?? 0, share: from?.share ?? 1 };
    s.stage = from?.stage ?? 'male';
    const dir = heading(r() * TAU);
    const near = from && from.pos.y < this.ground.floor(from.pos.x, from.pos.z) + size ? from.pos : null;
    const spot = this.tryGround(s, near, GAP) ?? this.tryGround(s, null, 0);
    s.pos.copy(spot?.p ?? near ?? new V3());
    // On its side: the back points along the bed.
    s.n = new V3(-dir.z, 0, dir.x);
    s.dir = dir;
    s.lies = true;
    return s;
  }

  // Whether nobody else stands, or is about to stand, within reach of `p`. Who comes `from` nearer to them may pass.
  free(p, me, gap, from = null) {
    return !this.inWay(p, me, gap, from);
  }

  inWay(p, me, gap, from) {
    for (const list of [this.all, this.dead, this.arrivals, this.departures])
      for (const s of list) {
        if (s === me) continue;
        const reach = gap * (s.size + me.size);
        const reachSq = reach * reach;
        if (withinReach(s.pos, p, reachSq, from) || (s.goal && withinReach(s.goal.p, p, reachSq, from))) return s;
      }
    return null;
  }

  tryGround(me, near, gap) {
    for (let i = 0; i < 26; i++) {
      const spot = this.moves.spot(me, { near, gap, on: 'floor' });
      if (spot) return spot;
    }
    return null;
  }

  // A place for a newcomer, drawn as those are that a swim leads to. The one being watched insists on an open one.
  findSpot(me) {
    const { r, moves } = this;
    const watched = me === this.star;
    let spot;
    for (let i = 0; i < (watched ? 60 : 24); i++) {
      const next = moves.spot(me);
      if (!next) continue;
      spot = next;
      const open = moves.open(me, next);
      if (watched ? open === 1 : r() < open) return next;
    }
    if (spot) return spot;
    // Closer together before anyone leaves the floor.
    for (const gap of [GAP, 0.36, 0.24]) if ((spot = this.tryGround(me, null, gap))) return spot;
    // No room at all: tread water until a place is free.
    const { w, d, bed, fill } = this.box;
    let p;
    for (let i = 0; i < 20; i++) {
      p = new V3(r.r(-0.42, 0.42) * w, mix(bed, fill, r.r(0.45, 0.9)), r.r(-0.3, 0.4) * d);
      if (this.free(p, me, GAP) && this.ground.near(p.x, p.y, p.z) > 0.3 * me.size) break;
    }
    return { p, foot: p.clone(), n: up.clone(), dir: heading(r() * TAU), curl: 0, lift: 0, what: 0, afloat: true };
  }

  // In place at once, at `spot` or where it stands; one that is not `grown` goes on growing later.
  settle(s, spot = null, grown = true) {
    if (grown && s.size !== s.fullSize) {
      s.size = s.fullSize;
      if (!spot && !s.leaf && s.mode === 'graze') {
        const at = this.moves.stand(s.foot, s.dir, s.size, true);
        if (at && this.free(at.p, s, GAP)) {
          s.pos.copy(at.p);
          s.foot.copy(at.foot);
          s.dir.copy(at.dir);
          s.n.copy(at.n);
          Object.assign(s, { over: at, lift: at.lift, flex: at.curl });
        } else s.loose = max(s.loose, 0.2);
      }
    }
    if (spot) this.moves.place(s, spot);
    s.pale = this.sluggish ? 1 : 0;
  }

  move(dt, food, pour = null) {
    const ease = (rate) => min(1, dt * rate);
    for (const s of this.all) {
      const grow = 0.025 * max(0.05, s.size) * dt;
      s.size += clamp((s.fullSize - s.size) * ease(0.7), -grow, grow);
      if (abs(s.fullSize - s.size) < 1e-4) s.size = s.fullSize;
      s.pale += ((this.sluggish ? 1 : 0) - s.pale) * ease(0.8);
    }
    // A slow picture takes several steps a frame, or nobody could stop or turn in time.
    const steps = Math.ceil(dt / 0.05);
    for (let i = 0; i < steps; i++) this.moves.step(dt / steps, food, pour);
    if (this.arrivals.length) this.finishArrivals(dt);
    this.shells.move(dt);
  }

  fade(dt) {
    const change = 2 * dt;
    let moving = this.departures.length > 0;
    this.departures = this.departures.filter((s) => (s.opacity -= change) > 0);
    for (const s of this.all) if (s.opacity < 1) {
      s.opacity = min(1, s.opacity + change);
      moving = true;
    }
    return moving;
  }

  finishArrivals(dt) {
    if (!this.arrivals.length) return;
    const { projectionMatrix, matrixWorldInverse } = this.camera;
    const sight = new THREE.Frustum().setFromProjectionMatrix(projectionMatrix.clone().multiply(matrixWorldInverse));
    this.arrivals = this.arrivals.filter((s) => {
      if (!s.gone && s.poured && s.wet < 20) return true;
      // A settled newcomer can take the place of an adult of the same sex outside the picture.
      const room = this.all.findIndex((old) => old !== this.star && !old.berried && !old.poured
        && old.stage === s.stage && old.share > FULL
        && !sight.intersectsSphere(new THREE.Sphere(old.pos, old.size * 1.5)));
      if (!s.gone && !s.poured && s.opacity === 1 && room >= 0) {
        this.all[room] = s;
        return false;
      }
      // With everyone in sight the newcomer blends back into the undrawn part of the colony.
      s.opacity -= dt * 0.6;
      return s.opacity > 0;
    });
  }

  // Write everyone into the instance buffers.
  pose() {
    const used = { female: 0, male: 0, eggs: 0 };
    const m = new THREE.Matrix4();
    const at = new V3();
    for (const s of [...this.all, ...this.dead, ...this.arrivals, ...this.departures]) {
      const kind = s.stage === 'female' ? 'female' : 'male';
      const cast = this.casts[kind];
      const i = used[kind]++;
      if (i >= MOST) continue;
      at.copy(s.pos);
      // A body on its side rests on its flank, not on its feet.
      if (s.lies) at.addScaledVector(s.n, -0.2 * s.size).add(new V3(0, 0.055 * s.size, 0));
      stance(m, s, at);
      const curl = s.lies ? 0.75 : 0.06 + 0.04 * sin(s.ph * 3) + s.flex;
      cast.mesh.setMatrixAt(i, m);
      cast.aAnim.setXYZW(i, s.ph, s.walk ?? 0, s.swim ?? 0, curl);
      cast.aGait.setXYZW(i, s.step ?? 0, ...(s.stride ?? [0, 0, 0]));
      // Until she is out of her shell she has laid nothing.
      const eggs = s.berried && !s.fresh;
      const saddle = s.stage === 'female' && !s.lies && !eggs && (s.ripe || s.berried);
      cast.aLook.setXYZW(i, this.layers[kind], saddle ? 1 : 0, s.young, s.seed);
      cast.aFade.setXYZ(i, s.pale * (s.lies ? 1 : 0.62), s.opacity, s.eats ?? 0);
      if (eggs && s.opacity > 0.5) {
        const j = used.eggs++;
        cast.eggs.setMatrixAt(j, m);
        cast.eggAnim.setXYZW(j, s.ph, s.walk, s.swim, curl);
      }
    }
    for (const kind of ['female', 'male']) {
      const cast = this.casts[kind];
      cast.mesh.count = min(MOST, used[kind]);
      cast.mesh.instanceMatrix.needsUpdate = true;
      for (const name of ['aAnim', 'aGait', 'aLook', 'aFade']) cast[name].needsUpdate = true;
    }
    const { eggs, eggAnim } = this.casts.female;
    eggs.count = used.eggs;
    eggs.instanceMatrix.needsUpdate = eggAnim.needsUpdate = true;
    this.shells.pose();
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
      (s.what === WOOD || s.what === STONE ? 3 : s.what === GLASS ? -1 : 0) +
      (s.stage === 'female' ? 1 : 0) +
      (s.mode === 'graze' ? 1 : 0) -
      3 * this.covered({ ...s, p: s.pos }, s.size) -
      3 * this.moves.hidden(s, s) +
      (s.pos.z / this.box.d) * 2.4 -
      abs(s.pos.x / this.box.w) +
      this.r() * 0.8;
    const scored = this.all.map((s) => [score(s), s]).sort((a, b) => b[0] - a[0]);
    return scored[0]?.[1] ?? null;
  }
}
