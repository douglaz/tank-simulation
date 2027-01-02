// How shrimp move. On their feet they follow whatever is solid, the glass included; in the water they swim against its
// drag. Speeds are in body lengths a second, and docs/WEB.md names what they are taken from.
import * as THREE from 'three';
import { V3, TAU, clamp, mix, smooth } from './kit.js';
import { BED, FILM, GLASS, LEAF, PIPE, STONE, WOOD } from './ground.js';
const { sin, cos, PI, abs, min, max, hypot, floor, ceil, atan2, exp } = Math;

// The walking legs stand this far ahead of the middle of the body.
export const LEGS = 0.2;
// Ground covered in one cycle of the legs.
export const STRIDE = 0.16;
// How far feet feel for the surface around them.
const FEEL = 0.2;
// Closest that two animals stand, as a share of their lengths together.
export const GAP = 0.54;
// Swimmers keep that much further from each other.
const PUSH = 1.35;
// Choices of the drawing, explained in docs/WEB.md. How much more a place twice as good draws, as a power.
const KEEN = 2;
// When filling a large sample at once, accept more of the places that have food.
// The same food, shelter and space checks apply to those places.
const OPENING_KEEN = 0.6;
// Seconds of a stay that pay for a swim, and what each body length of the way costs.
const STAY = 30;
const TOLL = 4;
// Who walks stops where it is at least this share as good as the best that it saw on the way.
const PICKY = 0.6;
// It turns round where the next step is worth less than this share of the last one, as at the edge of a wiped pane.
const CLIFF = 0.35;
// Share of the pauses that end in a swim where there is nothing to graze. It falls to the usual share at half of what the
// colony finds on average.
const HUNGRY = 0.2;
// Share of the pauses between walks that end in a swim. Males look for females; eggs weigh the berried down.
const SWIMS = { female: 0.06, berried: 0.025, male: 0.1, subAdult: 0.05, juvenile: 0.025 };
// Body lengths from its place within which a swimmer touches down. Held off for longer, it looks for another place.
const TOUCH = 0.25;
// The young swim no further than so many body lengths at a time, and rest for so many seconds on the way to given food.
const [REACH, REST] = [16, [3, 10]];
const small = (s) => s.young > 0.5;
// Room around the middle of a body, in lengths, that lets it pass, and that counts as open water.
const [BODY, OPEN] = [0.14, 0.6];
// What a swim keeps clear of on its way, in lengths, and the least: twigs are as thin for the young as for the rest.
const [WIDE, THIN] = [0.24, 0.03];
// Most that the back turns in a second on foot, in rad: off a leaf and over an edge the ground turns at once.
const TILT = 2.5;
// Who swims out of a nook goes for places so many body lengths from where it was. As it lands it may be one closer. One that
// has not got out after so many seconds takes hold where it can.
const [AWAY, CAUGHT] = [4, 20];
// Most body lengths that a leaf sways in one frame. One that is further off has jumped.
const SWAY = 0.3;
// How much of a thin cushion of moss lies under the feet, and the most that does in a thick one, 1 = 10 cm: the rest stands
// around the body and over it. Choices, like all that follows for the grown. The young sat on moss in 9 of 10 cases and in 6
// of 10 on other grounds, so for them it is 1.5 times as much.
const [SINK, MOST] = [0.6, 0.03];
const SHELTER = [1.25, 1.5];
// What ground under the thickest moss counts for among the places drawn, against as much of the best open ground, and how
// far moss turns a walk.
const [LURE, HOLD] = [100, 3].map((grown) => [grown, 1.5 * grown]);
// Share of the pauses in the open after which one looks for moss within so many body lengths, and how many places it tries.
const [HOME, NEARBY, TRIES] = [0.8, 7, 40];
// Food within so many body lengths draws shrimp on foot, by a way no longer than this. Going aside counts double.
const [CLOSE, HIKE] = [5, 12];
// Such a way goes from place to place by so many body lengths, each time in a few steps. It looks at most at so many
// places, and all shrimp together at no more than GLANCE in a sixtieth of a second, so that no frame waits for them. Who
// found none within PATIENCE seconds goes without.
const [STRETCH, STEPS, LOOKS, GLANCE, PATIENCE] = [0.4, 3, 400, 8, 1.8];
// Most that the shape of the ground may lift the body along it, in body lengths: a little room to spare for those that walk it.
const SPARE = 0.05;
// Seconds before a shrimp may be startled again, anywhere in the tank.
const CALM = [80, 200];

// Along the middle of the body from head to tail, seen from the middle of the feet.
const SPINE = [[0.46, 0.27], [0.3, 0.22], [0.15, 0.2], [0, 0.2], [-0.15, 0.2], [-0.3, 0.2], [-0.45, 0.2]];
const STILL = { vf: 0, vs: 0, spin: 0 };
const up = new V3(0, 1, 0);
const heading = (a) => new V3(cos(a), 0, sin(a));
const [m, q0, q1, side] = [new THREE.Matrix4(), new THREE.Quaternion(), new THREE.Quaternion(), new V3()];
export const attitude = (q, dir, n) => q.setFromRotationMatrix(m.makeBasis(dir, n, side.crossVectors(dir, n))).normalize();
const [x, y, z] = [new V3(), new V3(), new V3()];
// Where a body is drawn that heads along `dir`, with its back towards `n` and its middle over `at`.
export const stance = (m, { dir, n, size }, at) => {
  x.copy(dir).addScaledVector(n, -dir.dot(n)).normalize();
  z.crossVectors(x, n).normalize();
  y.crossVectors(z, x);
  m.makeBasis(x, y, z).scale(new V3(size, size, size)).setPosition(at);
};
// `dir` without its part along `n`, or null when nothing is left.
const along = (dir, n) => {
  const flat = dir.clone().addScaledVector(n, -dir.dot(n));
  return flat.length() < 0.05 ? null : flat.normalize();
};
// The turn from `a` to `b` about `n`.
const bend = (a, b, n) => atan2(side.crossVectors(a, b).dot(n), a.dot(b));
export const toward = (from, to, most) => from + clamp(to - from, -most, most);

export class Moves {
  constructor(herd) {
    this.herd = herd;
    this.calm = 30;
    this.due = 0;
    this.searches = [];
  }

  get r() {
    return this.herd.r;
  }

  // --- standing -------------------------------------------------------------

  // The body over feet at `foot`, heading along `dir`: its place, its back, and how the tail gives way to what is
  // behind it. Null where feet find no hold or the body does not fit. `bound` for food, the small also cross rough ground.
  stand(foot, dir, size, bound = false) {
    const { ground } = this.herd;
    const at = foot.clone();
    const n = ground.hold(at, FEEL * size);
    const ahead = n && along(dir, n);
    if (!ahead) return null;
    const what = ground.kind(at);
    if (what === PIPE) return null;
    // A twig thinner than a leg's reach holds nobody.
    if (what === WOOD && ground.solid(at.x - n.x * 0.05, at.y - n.y * 0.05, at.z - n.z * 0.05) > -0.015) return null;
    const middle = at.clone().addScaledVector(ahead, -LEGS * size);
    const free = (x, y) => {
      const [a, b] = [x * size, y * size];
      return (
        ground.near(
          middle.x + ahead.x * a + n.x * b,
          middle.y + ahead.y * a + n.y * b,
          middle.z + ahead.z * a + n.z * b,
        ) / size
      );
    };
    const curl = clamp((free(-0.45, 0.2) - 0.2) / 0.23, -1.5, 0.35);
    // The field is smoother than stone and bark, which matters most to the young.
    const rough = what === STONE || what === WOOD ? min(0.15, 0.014 / size) : 0;
    const room = (raised) => {
      let least = 1;
      for (const [x, y] of SPINE) {
        const c = max(0, (0.08 - x) / 0.5);
        least = min(least, free(x, y + raised - (0.2 * curl + 0.02) * c * c));
      }
      return least;
    };
    const need = max(0, 0.1 + rough - room(0));
    // Rough ground lifts the small even where it is level. Only what its shape adds to that takes their room.
    const tight = need - max(0, rough - 0.078);
    if ((bound ? tight : need) > 0.08 || (need && room(need) < 0.06)) return null;
    // Moss lifts it, a quarter of its length at a time, until something above is near.
    const high = this.cushion(at, n, what) / size;
    let up = 0;
    for (let now = high && room(need); up < high; ) {
      const step = min(0.25, high - up);
      const next = room(need + up + step);
      const shut = next < 0.1 && next < now;
      up += shut ? step * clamp((now - 0.1) / (now - next)) : step;
      if (shut) break;
      now = next;
    }
    const soft = up * size;
    const lift = need * size + soft;
    return { foot: at, dir: ahead, n, what, curl, tight, lift, soft, p: middle.addScaledVector(n, lift) };
  }

  // How high the moss on a stone or on wood carries those who stand in it.
  cushion(foot, n, what) {
    return what === STONE || what === WOOD ? MOST * (1 - exp((-SINK / MOST) * this.herd.planting.moss.depth(foot, n))) : 0;
  }

  // How well moss hides `me` at a place, 0 to 1. The one that is watched does not care for it.
  hidden(me, { foot, n, what }) {
    return me !== this.herd.star && (what === STONE || what === WOOD) ? this.herd.planting.moss.cover(foot, n) * mix(0.4, 1, this.herd.planting.moss.veil(foot)) : 0;
  }

  // Put `s` where `spot` says.
  place(s, spot) {
    for (const key of ['foot', 'dir', 'n']) (s[key] ??= new V3()).copy(spot[key]);
    s.pos.copy(spot.p);
    Object.assign(s, { what: spot.what, lift: spot.lift, flex: spot.curl, swim: spot.afloat ? 1 : 0, goal: null, act: null });
    Object.assign(s, { walk: 0, vf: 0, vs: 0, spin: 0, whirl: 0, nook: null, step: this.r(), stuck: 0, legs: 0, loose: 0, shifted: false, mode: 'graze' });
    Object.assign(s, { rest: s.ph % 4, afloat: false, poured: false, hope: 0, meal: false, way: null, fed: null, aim: null, given: false, search: null, balks: 0, wet: 0 });
    s.found = spot.afloat ? 0 : this.appeal(s, spot);
    s.eats = Number(s.found > 0);
    s.bare = !s.found;
    s.t = this.r.r(0, 30);
    s.over = spot.afloat ? null : spot;
    s.leaf = spot.leaf ?? null;
    s.vel = new V3();
    s.stride = [STRIDE, 0, 0];
    if (spot.afloat) this.hover(s, spot);
  }

  // A place drawn by what is worth grazing there, each patch of the surfaces within `me`'s means, or null when that one is
  // taken or holds nobody. `near` keeps it within `spread` of a point on the floor, and `on` to the floor; `reach` keeps
  // it as close to where `me` is. With `any` a bare place will do.
  spot(me, { near = null, spread = 0.5, gap = GAP, on = null, reach = Infinity, any = false, opening = false } = {}) {
    const { r, herd } = this;
    const { box, ground } = herd;
    const { w, d, fill, bed } = box;
    const { moss } = herd.planting;
    const pane = fill - bed;
    const areas = [0.68 * w * d, on ? 0 : ground.barkArea, on ? 0 : 2 * (w + d) * pane, on ? 0 : w * d, on ? 0 : herd.blades.area, on || me === herd.star ? 0 : LURE[Number(small(me))] * moss.area];
    const all = areas.reduce((a, b) => a + b);
    // The best that there is sets the scale, so that a poor tank takes no longer to search.
    const { best } = herd.pasture;
    const keen = opening ? OPENING_KEEN : KEEN;
    for (let i = reach < Infinity ? -240 : 0; i < 60; i++) {
      let k = r() * all;
      const kind = areas.findIndex((area) => (k -= area) < 0);
      if (kind === 4) {
        const spot = herd.blades.any(r, me.size);
        if (spot?.p.distanceTo(me.pos) > reach) continue;
        if (!spot || !best || r() > (this.appeal(me, spot) / best) ** keen) continue;
        return herd.free(spot.p, me, gap) ? spot : null;
      }
      let foot;
      let n = up;
      let dir = heading(r() * TAU);
      const tuft = kind === 5 && moss.any(r);
      if (kind === 5) {
        if (!tuft) continue;
        foot = tuft.p.clone();
        n = ground.hold(foot, FEEL * me.size);
        dir = new V3(r.r(-1, 1), r.r(-1, 1), r.r(-1, 1)).normalize();
        if (!n) continue;
      } else if (kind <= 0) {
        const off = near ? r.r(min(0.05, spread / 2), spread) : 0;
        const turn = r() * TAU;
        const x = near ? near.x + cos(turn) * off : r.r(-0.48, 0.48) * w;
        const z = near ? near.z + sin(turn) * off : mix(-0.2, 0.48, r() ** 0.7) * d;
        if (abs(x) > w / 2 - 0.02 || abs(z) > d / 2 - 0.02) continue;
        foot = new V3(x, ground.floor(x, z), z);
      } else {
        dir = new V3(r.r(-1, 1), r.r(-1, 1), r.r(-1, 1)).normalize();
        if (kind === 1) {
          foot = ground.bark[floor(r() * ground.bark.length)].clone();
          n = ground.hold(foot, FEEL * me.size);
          if (!n) continue;
        } else if (kind === 2) {
          const y = mix(bed, fill, r.r(0.03, 0.97));
          const at = r() * (w + d) * 2;
          const [x, z] = [r.r(-0.47, 0.47) * w, r.r(-0.47, 0.47) * d];
          const wall = at < 2 * w ? new V3(0, 0, at < w ? 1 : -1) : new V3(at < 2 * w + d ? 1 : -1, 0, 0);
          foot = new V3(wall.x ? (wall.x * w) / 2 : x, y, wall.z ? (wall.z * d) / 2 : z);
          n = wall.negate();
        } else {
          foot = new V3(r.r(-0.47, 0.47) * w, fill, r.r(-0.47, 0.47) * d);
          n = new V3(0, -1, 0);
        }
      }
      if (foot.distanceTo(me.pos) > reach) continue;
      // By given food, and where nothing grows at all, the floor is as good as any.
      const what = kind <= 0 ? (ground.onStone(foot.x, foot.z) ? STONE : BED) : tuft ? ground.kind(foot) : [WOOD, GLASS, FILM][kind - 1];
      const drawn = best ? (this.appeal(me, { foot, n, what }) / best) ** keen : Number(kind <= 0);
      if (!on && (!any || what === FILM) && r() > drawn) continue;
      const spot = this.stand(foot, dir, me.size);
      if (!spot || (kind > 0 && spot.what !== what)) return null;
      return herd.free(spot.p, me, gap) ? spot : null;
    }
    return null;
  }

  // What a place is worth to `me`: the food there, the shelter of moss, how easily one so long hangs, and for the young how low it is, for
  // few of them climb the glass.
  appeal(me, spot) {
    let worth = this.herd.pasture.worth(spot, me.share);
    if (spot.what === STONE || spot.what === WOOD)
      worth *= mix(1, SHELTER[Number(small(me))] ** (1 / KEEN), this.herd.planting.moss.cover(spot.foot, spot.n));
    if (!worth || !small(me)) return worth;
    return worth * mix(1, 0.2, clamp(spot.foot.y / this.herd.box.fill)) * (spot.what === GLASS ? 0.4 : 1);
  }

  // How much of the draw of a place is left for the grown, who keep to the open. The panes at the back and the sides
  // are for everyone, plants before them or not.
  open(me, spot) {
    if (me.young) return 1;
    const open = 1 / (1 + (spot.what === GLASS ? 0.5 : 1) * this.herd.covered(spot, me.size));
    return mix(open, 1, this.hidden(me, spot));
  }

  // Whether the food all but ends on the way from `at` to `next`.
  poorer(me, next, at) {
    return this.appeal(me, next) < CLIFF * this.appeal(me, at);
  }

  // Whether that way leads under the water's surface, where there is no film to hang there for.
  vain(me, next, at) {
    return next.what === FILM && at.what !== FILM && !this.appeal(me, next);
  }

  // Whether it grazes on level ground, where there is room to get out of a shell.
  calmly(s) {
    return s.mode === 'graze' && !s.leaf && s.n.y > 0.8 && s.size === s.fullSize && this.herd.all.includes(s);
  }

  // --- on their feet ----------------------------------------------------------

  // Where feet at `at` come to with the step `go`, while the body heads along `dir`. Null where they find no hold: they
  // would leap on to something else, or slide back.
  pace(at, go, dir, size, bound = false) {
    const next = this.stand(at.foot.clone().add(go), dir, size, bound);
    const gone = next && side.copy(next.foot).sub(at.foot);
    const leap = next && (gone.length() > 2 * go.length() + 0.004 * size || gone.dot(go) < 0.2 * go.lengthSq());
    return next && !leap && next.n.dot(at.n) > 0.1 ? next : null;
  }

  // Look for the way on foot from where `s` stands to `food`, one place at a time: along wood, down a stone or a pane,
  // over the bed. In the end it gives the steps to take, or null when there is no such way. It goes round the others that
  // are close by; those further on may have moved by then.
  *way(s, food) {
    const { size } = s;
    const seen = new Set();
    const cell = (p) => p.clone().divideScalar(0.7 * STRETCH * size).floor().toArray().join();
    const open = [];
    const add = (at, gone) => {
      const left = at.foot.distanceTo(food) / size;
      if (gone + left < HIKE) open.push({ at, gone, left, cost: gone + 4 * left });
    };
    const start = s.pos.clone();
    const fits = (at, gone) => at && at.tight < SPARE && (gone > 2 || this.herd.free(at.p, s, GAP, start));
    add({ foot: s.foot.clone(), dir: s.dir.clone(), n: s.n.clone() }, 0);
    while (open.length && seen.size < LOOKS) {
      const next = open.reduce((best, { cost }, i) => (cost < open[best].cost ? i : best), 0);
      const [{ at, gone, left }] = open.splice(next, 1);
      if (seen.has(cell(at.foot))) continue;
      seen.add(cell(at.foot));
      if (left < 0.5) {
        const steps = [];
        for (let on = at; on.from; on = on.from) steps.unshift(on);
        return steps;
      }
      // From `at` towards `turn` of its heading. Without a turn of the body it goes aside.
      const go = (turn, off) => {
        const parts = ceil(abs(turn) / 0.4);
        for (let i = 1; i <= parts; i++) if (!fits(this.stand(at.foot, at.dir.clone().applyAxisAngle(at.n, (i / parts) * turn), size, true), gone)) return null;
        let on = { ...at, dir: at.dir.clone().applyAxisAngle(at.n, turn) };
        for (let i = 0; i < STEPS; i++) {
          const step = on.dir.clone().applyAxisAngle(on.n, off).multiplyScalar((STRETCH / STEPS) * size);
          const to = this.pace(on, step, on.dir, size, true);
          if (!fits(to, gone)) return null;
          on = { ...to, from: i ? on : at };
        }
        return on;
      };
      const ahead = along(food.clone().sub(at.foot), at.n) ?? at.dir;
      for (const turn of [0, 0.7, -0.7, 1.5, -1.5, 2.3, -2.3, PI]) {
        const to = ahead.clone().applyAxisAngle(at.n, turn);
        if (seen.has(cell(at.foot.clone().addScaledVector(to, STRETCH * size)))) continue;
        const round = bend(at.dir, to, at.n);
        const first = go(round, 0);
        const on = first ?? (abs(round) < 2 ? go(0, round) : null);
        if (on) add(on, gone + STRETCH * (first ? 1 : 1 + abs(sin(round))));
      }
      yield;
    }
    return null;
  }

  // That way, or undefined while `s` is still looking for it.
  seek(s, food) {
    const last = s.search;
    if (last?.food !== food || last.from.distanceTo(s.foot) > 0.05 * s.size) {
      s.search = { s, food, from: s.foot.clone(), looks: this.way(s, food), since: last?.since ?? this.herd.pasture.time };
      this.searches.push(s.search);
    }
    const { found, since } = s.search;
    if (found === undefined && this.herd.pasture.time - since < PATIENCE) return;
    s.search = null;
    return found ?? null;
  }

  // All that look for a way take turns, so that one with a long search holds up nobody. Nor does one that was given up.
  glance(looks) {
    const { searches } = this;
    for (; looks > 0 && searches.length; looks--) {
      const search = searches.shift();
      const wanted = search.s.search === search && this.herd.all.includes(search.s);
      const { done, value } = wanted ? search.looks.next() : { done: true };
      if (done) search.found = value;
      else searches.push(search);
    }
  }

  // Walk ahead in thought from where `s` stands, until its body or the others leave no room.
  scout(s, dir, length) {
    let at = this.stand(s.foot, dir, s.size);
    const step = 0.24 * s.size;
    let far = 0;
    while (at && far < length) {
      const next = this.stand(at.foot.clone().addScaledVector(at.dir, step), at.dir, s.size);
      if (!next || next.n.dot(at.n) < 0.2) break;
      if (this.vain(s, next, at) || (!s.fed && this.poorer(s, next, at))) break;
      if (!this.herd.free(next.p, s, GAP * 1.04, at.p)) break;
      at = next;
      far += step;
    }
    return at && { ...at, far };
  }

  // Choose the next stretch: mostly onwards, to where there is more to graze, to given food or to cover.
  leg(s, food) {
    const { r, herd } = this;
    const go = (to, face) => (s.act = { to, face, pace: r.r(0.16, 0.5) * (r() < 0.12 ? 1.6 : 1), t: 14 });
    if (s.way) return !!s.way.length && !!go(s.way[0].foot, s.way[0].dir);
    const length = r.r(0.7, 2.6) * s.size;
    let best = null;
    s.hope = 0;
    for (const turn of [0, 0.5, -0.5, 1.2, -1.2, 2.1, -2.1, 3]) {
      const dir = s.dir.clone().applyAxisAngle(s.n, turn + r.r(-0.3, 0.3));
      const way = this.scout(s, dir, length);
      if (!way || way.far < 0.3 * s.size) continue;
      let score = way.far / length + r() * 0.9 - abs(turn) * 0.16;
      if (food) score -= (way.foot.distanceTo(food) / s.size) * 1.5;
      else if (small(s)) score -= (way.p.y / herd.box.fill) * 1.5;
      // The grown keep to the open, above all the one that is watched, but where moss hides them.
      else score -= herd.covered(way, s.size) * (s === herd.star ? 1 : 0.4) * (1 - this.hidden(s, way));
      if (!food) score += HOLD[Number(small(s))] * this.hidden(s, way);
      const appeal = this.appeal(s, way);
      s.hope = max(s.hope, appeal);
      if (!food && herd.pasture.best) score += (KEEN * appeal) / herd.pasture.best;
      if (!best || score > best.score) best = { ...way, score };
    }
    if (best) go(best.foot);
    return !!best;
  }

  // Between walks: a step or two, a turn on the spot, or nothing but picking.
  fidget(s) {
    const { r } = this;
    const k = r();
    const sign = r() < 0.5 ? -1 : 1;
    const act = { vf: 0, vs: 0, spin: 0, t: r.r(0.25, 0.8) };
    if (k < 0.3) act.vf = r.r(0.1, 0.24);
    else if (k < 0.38) act.vf = -r.r(0.06, 0.14);
    else if (k < 0.48) act.vs = sign * r.r(0.06, 0.14);
    else if (k < 0.74) Object.assign(act, { spin: sign * r.r(0.3, 0.9), vf: r.r(0, 0.08), t: r.r(0.5, 1.6) });
    s.act = act;
    s.rest = r.r(0.8, 6);
  }

  // One frame on foot at the asked speeds. Whatever holds the body back also stops the legs.
  tread(s, dt, { vf, vs, spin }) {
    const { herd } = this;
    const ease = dt * 2.2;
    const bound = !!s.way || s.lift - (s.over?.soft ?? 0) > 0.08 * s.size;
    s.vf = toward(s.vf, vf, ease);
    s.vs = toward(s.vs, vs, ease);
    s.spin = toward(s.spin, spin, dt * 7);
    const speed = hypot(s.vf, s.vs) + abs(s.spin) * 0.15;
    if (speed > 1e-3) {
      const aside = side.crossVectors(s.dir, s.n).clone();
      const dir = s.dir.clone().applyAxisAngle(s.n, s.spin * dt);
      const go = s.dir.clone().multiplyScalar(s.vf).addScaledVector(aside, s.vs).multiplyScalar(s.size * dt);
      const next = this.pace(s, go, dir, s.size, bound);
      const at = s.over ?? s;
      const room = next && !this.vain(s, next, at) && !(s.mode === 'graze' && this.poorer(s, next, at)) && this.room(s, next.p);
      if (!room) {
        for (const v of ['vf', 'vs', 'spin']) s[v] *= 0.7;
        s.act = null;
        s.stuck++;
        // Held up at the food it feeds.
        if (s.way && s.fed && s.foot.distanceTo(s.fed) < 1.5 * s.size) this.graze(s);
        else if (s.way) this.stray(s);
      } else {
        s.foot.copy(next.foot);
        s.what = next.what;
        s.over = next;
        // The legs keep time with the ground that passes under them.
        s.step = (s.step + (speed / STRIDE) * dt) % 1;
        const pace = min(1, dt * 10);
        [s.vf, s.vs, s.spin].forEach((v, i) => (s.stride[i] += ((v * STRIDE) / speed - s.stride[i]) * pace));
        s.dir.copy(dir);
        s.loose = 0.6;
      }
    }
    s.walk += (smooth(0.01, 0.06, speed) - s.walk) * min(1, dt * 9);
    if (s.loose <= 0 && s.size === s.fullSize) return;
    // The body follows the feet, a little softer than the ground is rough.
    s.loose -= dt;
    const over = (s.size === s.fullSize && s.over) || this.stand(s.foot, s.dir, s.size, bound);
    if (!over) return;
    const soft = min(1, dt * 9);
    s.n.lerp(over.n, min(soft, (TILT * dt) / max(s.n.angleTo(over.n), 1e-6))).normalize();
    s.dir.copy(along(s.dir, s.n) ?? over.dir);
    s.lift += (over.lift - s.lift) * soft;
    s.flex += (over.curl - s.flex) * soft;
    const p = s.foot.clone().addScaledVector(s.dir, -LEGS * s.size).addScaledVector(s.n, s.lift);
    // Rough ground and a landing leave the body a little behind; it catches up without a jolt.
    const behind = p.sub(s.pos);
    const most = (speed * 1.25 + 0.15) * s.size * dt;
    if (behind.length() > most) s.loose = max(s.loose, 0.2);
    else s.shifted = false;
    s.pos.add(behind.clampLength(0, most));
  }

  // Its way is blocked, or the food at the end of it is gone: it soon looks for another.
  stray(s) {
    Object.assign(s, { mode: 'graze', act: null, way: null, fed: null, given: false, sated: false, meal: false, t: this.r.r(0.2, 1), rest: 2 });
  }

  // Whether `s` may take its middle to `p`: never closer to anyone than it already is within reach of them.
  room(s, p) {
    const other = this.herd.inWay(p, s, GAP * 0.9, s.pos);
    if (other) this.bump(s, other);
    return !other;
  }

  // Whether the food that drew a swimmer is gone.
  jilted(s) {
    return s.goal.fed && !this.appeal(s, s.goal);
  }

  // How freely `s` can go on: it slows down before it reaches someone ahead.
  berth(s) {
    let free = 1;
    for (const o of this.herd.all) {
      const gap = o.pos.distanceTo(s.pos) - GAP * (s.size + o.size);
      if (o === s || gap > 0.3 * s.size) continue;
      if (side.copy(o.pos).sub(s.pos).dot(s.dir) > 0) free = min(free, max(0.15, gap / (0.3 * s.size)));
    }
    return free;
  }

  // Someone ran into `o`: it steps aside soon, and once in a long while it darts off.
  bump(s, o) {
    if (o.lies || o.mode !== 'graze') return;
    o.t = min(o.t, this.r.r(0.2, 3));
    if (this.calm <= 0 && this.r() < 0.12) this.dart(o);
  }

  walk(s, dt, food) {
    const { r } = this;
    s.t -= dt;
    if (s.leaf) return this.herd.blades.step(this, s, dt, food);
    if (s.given && !food.includes(s.fed)) this.stray(s);
    let ask = STILL;
    const { act } = s;
    if (act?.to) {
      const to = act.to.clone().sub(s.foot);
      const far = to.length() / s.size;
      // The steps of a way are too short for `along`.
      const flat = along(s.way ? to.normalize() : to, s.n);
      const there = far < (s.way ? 0.05 : 0.12) || !flat;
      act.t -= dt;
      if (there) s.way?.shift();
      const next = there && s.way?.[0];
      if (next && r() < 0.94) Object.assign(act, { to: next.foot, face: next.dir, t: 14 });
      else if (there || act.t < 0) {
        s.act = null;
        if (act.up && far < 0.3) {
          s.vel.copy(s.dir).multiplyScalar(s.vf * s.size);
          return this.herd.blades.mount(s, act.up, r);
        }
        s.rest = r() < 0.55 ? r.r(0, 0.4) : r.r(0.8, 3);
      } else {
        const face = act.face && along(act.face, s.n);
        const turn = bend(s.dir, face ?? flat, s.n);
        const pace = act.pace * (1 + 0.3 * sin(s.step * TAU * 0.5 + s.ph) + 0.2 * sin(s.t * 1.7 + s.ph));
        ask = { vf: pace * max(0, cos(turn)) ** 2 * min(1, 0.25 + far * 2) * this.berth(s), vs: 0, spin: clamp(turn * 2.2, -1.5, 1.5) };
        if (face) {
          // On a way it turns first and then goes, aside half as fast.
          const [off, go] = [bend(face, flat, s.n), abs(turn) < 0.3 ? pace * this.berth(s) : 0];
          Object.assign(ask, { vf: go * cos(off), vs: -0.5 * go * sin(off) });
        }
      }
    } else if (act) {
      ask = act;
      if ((act.t -= dt) < 0) s.act = null;
    } else if ((s.rest -= dt) < 0) {
      if (s.mode === 'walk') {
        if ((s.legs-- <= 0 && this.content(s)) || s.stuck > 5 || !this.leg(s, s.fed)) this.graze(s);
      } else if (s.t > 0) this.fidget(s);
    }
    if (s.mode === 'graze' && s.t < 0) this.decide(s, food);
    if (s.mode !== 'swim') this.tread(s, dt, ask);
  }

  // Whether it may as well stop here, after a few more steps at most.
  content(s) {
    return !!s.fed || s.legs < -4 || this.appeal(s, s) > PICKY * s.hope;
  }

  // Stay the longer the more there is, or look around and go on where there is nothing.
  graze(s) {
    const { r, herd } = this;
    const { pasture } = herd;
    s.found = this.appeal(s, s);
    s.mode = 'graze';
    s.act = null;
    s.meal = !!s.fed;
    s.bare = !s.meal && !s.found;
    s.t = s.fed ? r.r(8, 25) : s.bare ? r.r(0.5, 3) : r.r(9, 48) * mix(0.9, 2.6, clamp(s.found / pasture.best));
    s.rest = s.bare ? 9 : r.r(0.5, 4);
    s.fed = s.way = null;
    s.given = false;
  }

  // A place in the moss close by for one in the open, or null.
  den(s) {
    const { r, herd } = this;
    const { moss } = herd.planting;
    if (!moss.edge || s.leaf || s === herd.star || r() > HOME * (1 - this.hidden(s, s))) return null;
    for (let i = 0; i < TRIES; i++) {
      const at = moss.any(r)?.p;
      if (at?.distanceTo(s.foot) < NEARBY * s.size && this.stand(at, s.dir, s.size, true)) return at;
    }
    return null;
  }

  // Its patch is grazed: walk on, or swim.
  decide(s, food) {
    const { r, herd } = this;
    const nearest = food.length && !s.sated ? food.reduce((a, b) => (s.foot.distanceTo(b) < s.foot.distanceTo(a) ? b : a)) : null;
    const far = nearest ? s.foot.distanceTo(nearest) / s.size : 0;
    const close = nearest && far <= CLOSE && !s.leaf;
    s.den = nearest ? null : (s.den ?? this.den(s));
    const goal = close ? nearest : s.den;
    const way = goal && !(s.penned > 2) ? this.seek(s, goal) : (s.search = null);
    if (way === undefined) return;
    s.den = null;
    // Food close by that no walk leads to, or none that it could take, time and again.
    const lost = close && !way;
    // The young come from afar in stages, and look again after each.
    const long = small(s) && far > REACH;
    s.sated = !!nearest && !long;
    // The young that find nothing to graze where they are set out for a place that has it, as if it were given food.
    const bare = small(s) && !nearest && herd.pasture.best && !this.appeal(s, s);
    if (!bare) s.aim = null;
    else if (!s.aim || !this.appeal(s, s.aim)) s.aim = this.spot(s);
    // How often it set out and came no further than half its length.
    s.penned = s.camp?.distanceTo(s.foot) < 0.5 * s.size ? s.penned + 1 : 0;
    if (!s.penned) s.camp = s.foot.clone();
    const swimmers = herd.all.reduce((sum, o) => sum + (o.mode === 'swim' && !o.poured), 0);
    // From a leaf only where it is broad: around the stalks there is no room.
    if (swimmers < max(1, herd.all.length / 20) && !(s.leaf?.t < 0.5 && s.penned < 8)) {
      const usual = s.berried ? SWIMS.berried : SWIMS[s.stage];
      const found = herd.all.reduce((sum, o) => sum + o.found, 0) / herd.all.length;
      const urge = (s.aim ? 0.6 : found ? mix(HUNGRY, usual, clamp((2 * s.found) / found)) : usual) * (1 - 0.5 * this.hidden(s, s));
      // Who found no way on foot, time and again, swims out. Where moss hides it, it is in no hurry.
      const penned = s.penned > 7 + 40 * this.hidden(s, s);
      // To given food on foot when it is near, and by a swim from afar or from a leaf.
      const away = nearest && !close;
      if (lost || (away && r() < 0.6) || (!way && r() < urge) || penned) {
        const goal = this.haven(s, away || lost ? nearest : null);
        if (goal) return this.launch(s, goal);
        const out = penned && this.outward(s);
        // The young look from its mouth for a place outside first, or they would take hold in the nook again.
        const nook = s.pos.clone();
        const next = out && small(s) && this.haven({ ...s, nook, pos: out.at(-1), n: up, mode: 'swim', aim: s.aim ?? this.spot(s, { any: true }) });
        if (out && (next || !small(s))) {
          this.hover(s, { p: out.pop(), n: up.clone(), dir: s.dir.clone(), curl: 0 }, out);
          Object.assign(s, { next, nook });
          return;
        }
      }
    }
    s.mode = 'walk';
    s.stuck = 0;
    if (s.leaf) return this.herd.blades.wander(s, r);
    // Now and then to an empty shell close by, to pick at it.
    s.way = way;
    // Who cannot swim there now goes on as if there were none, and tries again.
    if (lost) s.sated = false;
    s.given = !!nearest && !lost;
    s.fed = s.given ? nearest : way ? null : herd.shells.near(s);
    s.legs = way ? way.length : s.fed ? min(ceil(s.foot.distanceTo(s.fed) / s.size) + 2, long ? 5 : Infinity) : floor(r.r(1, 6));
    s.rest = 0;
    // A leaf close by, when it has more to graze.
    const leaf = !s.fed && herd.blades.near(s);
    if (!leaf || r() > herd.pasture.worth({ ...s, n: up, what: LEAF }) / (herd.pasture.best + s.found)) return;
    if (this.herd.free(leaf.foot, s, GAP)) s.act = { to: leaf.foot, up: leaf.key, pace: 0.4, t: 14 };
  }

  // --- in the water -------------------------------------------------------------

  // Where a swim from `s` can lead: open water all the way, room to land, and worth the way. The young come to food far
  // off in stages, each the best of what is in their reach, and where nothing is they `climb` towards what they aim for.
  haven(s, near = null, gap = GAP, climb = false) {
    const { r, herd } = this;
    let best = null;
    // Who looks again on the way takes something closer, and only when that is in vain for long what is further.
    // Nobody stays in open water because nothing worth it is in reach: a way there may lead further, and back.
    const adrift = climb && s.afloat;
    const reach = small(s) ? min(adrift ? Infinity : REACH, max(8, abs(24 - s.wet))) * s.size : Infinity;
    // The grown push the small away from further off than they stand.
    if (small(s)) gap *= PUSH;
    const off = near ? near.distanceTo(s.pos) : 0;
    const stage = off > reach;
    const ahead = stage ? s.pos.clone().lerp(near, (0.7 * reach) / off) : near;
    const spread = stage ? 0.3 * reach : min(0.5, 1.5 * s.size);
    for (let i = 0; i < 16; i++) {
      const on = near && !climb && !(stage && i % 2) && 'floor';
      const spot = this.spot(s, on ? { near: ahead, spread, gap, on } : { gap, reach, any: climb });
      if (!spot || this.within(s, spot)) continue;
      const far = spot.p.distanceTo(s.pos) / s.size;
      if (far * s.size > reach) continue;
      if ((!near || (climb && !s.afloat)) && far < 3) continue;
      const path = this.route(s, spot);
      if (!path) continue;
      // Drawn by lot, each with the share that it deserves.
      const score = stage ? off - near.distanceTo(spot.p) : r() ** ((STAY + TOLL * far) / (STAY * this.open(s, spot)));
      if (score > (best?.score ?? (adrift ? -Infinity : 0))) best = { ...spot, path, gap, score, stage };
    }
    if (best || near) return best;
    if (s.afloat && small(s) && !(s.aim && this.appeal(s, s.aim))) s.aim = this.spot(s, { any: !herd.pasture.best });
    return s.aim ? this.haven(s, s.aim.foot, gap, true) : null;
  }

  // Whether that place is in or beside the nook that `s` is on its way out of.
  within({ nook, size, wet }, { p }) {
    return !!nook && wet < CAUGHT && p.distanceTo(nook) < AWAY * size;
  }

  // The points a swim passes: clear of where it starts, over what is in the way, and out from where it lands.
  route(s, spot) {
    const { ground, box } = this.herd;
    const { size } = s;
    const wide = max(WIDE * size, THIN);
    const lid = (p) => ((p.y = min(p.y, box.fill - 0.45 * size)), p);
    const last = lid(spot.p.clone().addScaledVector(spot.n, max(0.75 * size, 1.2 * wide)));
    const first = lid(s.pos.clone().addScaledVector(s.n, (s.mode === 'graze' ? 0.6 : 0.05) * size));
    // Out of a nook first.
    const tight = max(0.3 * size, 1.1 * wide) - ground.near(first.x, first.y, first.z);
    const out = tight > 0 && ground.hold(first.clone(), 0.1 * size);
    if (out) first.addScaledVector(out, tight);
    if (!ground.clear(last, last, wide)) return null;
    if (ground.clear(first, last, wide)) return s.mode === 'graze' ? [first, last] : [last];
    for (const rise of [0.5, 1, 1.8]) {
      const over = lid(first.clone().lerp(last, 0.5));
      over.y = min(max(first.y, last.y) + rise * size * 1.5, box.fill - 0.45 * size);
      if (ground.clear(first, over, wide) && ground.clear(over, last, wide)) return [first, over, last];
    }
    return null;
  }

  launch(s, goal) {
    const { r } = this;
    // From the ground it takes along the pace of its walk.
    if (s.mode !== 'swim' && s.mode !== 'dart') s.vel.copy(s.dir).multiplyScalar(s.vf * s.size);
    [s.vf, s.vs, s.spin] = [0, 0, 0];
    const sinking = goal.p.y < s.pos.y - 1.6 * hypot(goal.p.x - s.pos.x, goal.p.z - s.pos.z) && r() < 0.5 && !small(s);
    s.mode = 'swim';
    s.goal = goal;
    s.next = null;
    goal.fed = this.appeal(s, goal) > 0;
    s.what = goal.what;
    s.path = goal.path;
    s.act = null;
    s.sinks = sinking;
    s.cruise = sinking ? r.r(0.6, 0.85) : r.r(1.1, 2) * (s.stage === 'male' ? 1.15 : 1) * (s.berried ? 0.8 : 1);
    s.idle = r() < 0.25 ? r.r(0.8, 2.2) : 0;
    s.age = s.touching = s.late = 0;
    s.left = Infinity;
    // Of the ways it could stand there, the one that takes the least turning. A `perch` has room for one only.
    if (!goal.path.length) return;
    const swimming = goal.p.clone().sub(s.pos).normalize();
    const ways = goal.leaf ? [] : [0, 0.8, -0.8, 1.6, -1.6, 2.4, -2.4, PI].map((a) => this.stand(goal.foot, goal.dir.clone().applyAxisAngle(goal.n, a), s.size));
    const fit = ways.filter((way) => way && way.p.distanceTo(goal.p) < s.size && this.herd.free(way.p, s, goal.gap ?? GAP));
    const turn = (way) => way.dir.dot(swimming) + 0.4 * abs(way.n.y < 0.5 ? way.dir.y : 0) + r() * 0.7;
    if (fit.length) Object.assign(goal, fit.map((way) => [turn(way), way]).sort((a, b) => b[0] - a[0])[0][1]);
  }

  // The way out of a nook to where the water is more open, for a body that does not turn on it, or null. First where there
  // is most room.
  outward(s) {
    const { ground } = this.herd;
    const parts = [-0.4, 0, 0.4].map((k) => s.dir.clone().multiplyScalar(k * s.size));
    const room = (p) => min(...parts.map(({ x, y, z }) => ground.near(p.x + x, p.y + y, p.z + z))) / s.size;
    const at = s.pos.clone().addScaledVector(s.n, 0.2 * s.size);
    const [open, seen] = [[{ p: at, i: [0, 0, 0], room: room(at), gone: 0 }], new Set(['0,0,0'])];
    const enough = max(OPEN, 1.2 * open[0].room, (1.2 * THIN) / s.size);
    for (let k = 0; k < 80 && open.length; k++) {
      const next = open.reduce((best, o, j) => (o.room - 0.1 * o.gone > open[best].room - 0.1 * open[best].gone ? j : best), 0);
      const [from] = open.splice(next, 1);
      if (from.room > enough) {
        const points = [];
        for (let on = from; on.from; on = on.from) points.unshift(on.p);
        return points;
      }
      for (let c = 0; c < 27; c++) {
        const i = [c % 3, floor(c / 3) % 3, floor(c / 9)].map((x, q) => from.i[q] + x - 1);
        if (seen.has(i.join())) continue;
        seen.add(i.join());
        const p = new V3(...i).multiplyScalar(0.3 * s.size).add(at);
        const wide = room(p);
        // Past the others rather than through them.
        if (wide > min(BODY, from.room)) open.push({ p, i, room: wide, gone: from.gone + (this.herd.free(p, s, 0.4, from.p) ? 1 : 5), from });
      }
    }
    return null;
  }

  // A hold within reach of a swimmer's legs, on what is beside it. A film without food is none, nor is one that its body
  // would pass through a stone to.
  perch(s, gap) {
    const { r, herd } = this;
    const fits = (spot) => [0.35, 0.7].every((k) => {
      const [p, dir, n] = [[s.pos, spot.p], [s.dir, spot.dir], [s.n, spot.n]].map(([a, b]) => a.clone().lerp(b, k));
      return SPINE.every(([x, y]) => herd.ground.near(...p.clone().addScaledVector(dir, x * s.size).addScaledVector(n, y * s.size)) > 0);
    });
    // One that is caught in its nook also goes back to what it stood on.
    const [spread, most] = s.nook && s.wet > CAUGHT ? [0.9, 1.4] : [0.4, 0.7];
    for (let i = 0; i < 16; i++) {
      const foot = s.pos.clone().add(new V3(r.r(-1, 1), r.r(-1, 1), r.r(-1, 1)).multiplyScalar(spread * s.size));
      const spot = this.stand(foot, s.dir.clone().applyAxisAngle(s.n, r.r(-0.6, 0.6)), s.size);
      if (!spot || this.within(s, spot) || spot.p.distanceTo(s.pos) > most * s.size || (spot.what === FILM && !this.appeal(s, spot))) continue;
      if (fits(spot) && herd.free(spot.p, s, gap, s.pos)) return { ...spot, path: [], gap };
    }
    return null;
  }

  // Tread water at `spot`, once it got there by the points of `path`, until a place is free.
  hover(s, spot, path = []) {
    Object.assign(s, { mode: 'swim', goal: { ...spot }, what: BED, path, cruise: 0.6, idle: 0, age: 0, afloat: true, sinks: false, next: null });
    Object.assign(s, { act: null, penned: 0, vf: 0, vs: 0, spin: 0, left: Infinity, late: 0, touching: 0 });
    s.vel.set(0, 0, 0);
  }

  swim(s, dt) {
    const { herd } = this;
    const { size, goal } = s;
    s.age += dt;
    s.wet += dt;
    // The leaf that it swims to sways, and close by the same water carries the shrimp along.
    if (goal.leaf) {
      const blade = herd.blades.get(goal.leaf.key, size);
      const pose = blade && herd.blades.pose(blade, goal.leaf, size);
      if (pose && side.subVectors(pose.p, goal.p).length() < SWAY * size) {
        s.pos.addScaledVector(side, smooth(1, 0.3, goal.p.distanceTo(s.pos) / size));
        Object.assign(goal, pose);
      } else {
        // As the plant grew or was trimmed the leaf went, or jumped away: it stays here until it finds another place.
        Object.assign(goal, { p: s.pos.clone(), leaf: null });
        [s.afloat, s.path] = [true, []];
      }
    }
    // How far it still has to go, and for how long that has not become less.
    let left = 0;
    for (let i = 0; i <= s.path.length; i++) left += (s.path[i] ?? goal.p).distanceTo(s.path[i - 1] ?? s.pos) / size;
    [s.left, s.late] = left < s.left - 0.05 ? [left, 0] : [s.left, s.late + dt];
    // Out of the nook it goes on to the place that it saw.
    if (s.next && (left < 0.5 || s.late > 2.5)) {
      const { next } = s;
      s.next = null;
      // A leaf that it saw has swayed on since.
      const blade = next.leaf && herd.blades.get(next.leaf.key, size);
      if (blade) Object.assign(next, herd.blades.pose(blade, next.leaf, size));
      const bare = next.what === FILM && !this.appeal(s, next);
      if (left < 0.5 && !bare && (blade || !next.leaf) && herd.free(next.p, s, next.gap)) {
        s.afloat = false;
        return this.launch(s, next);
      }
    }
    // A place that someone took meanwhile or whose food is gone, a way that is blocked, or no place yet: look for another
    // now and then.
    const stalled = (s.late > 2.5 && left > TOUCH) || (small(s) && s.age > 14 && left > 4);
    const lost = s.afloat ? !s.next && floor(s.age) % 3 === 0 : stalled || !herd.free(goal.p, s, (goal.gap ?? GAP) * 0.96) || this.jilted(s);
    if (lost && floor(s.age * 2) !== floor((s.age - dt) * 2)) {
      // In a crowd it settles closer to the others after a while. The young take hold of the next best thing.
      s.balks += stalled;
      const gap = s.wet > 40 ? 0.3 : s.wet > 12 ? 0.42 : GAP;
      const other = ((s.balks > 1 || small(s)) && this.perch(s, gap)) || this.haven(s, null, gap);
      if (other) {
        s.afloat = false;
        this.launch(s, other);
      } else if (s.afloat ? !s.path.length || (stalled && small(s)) : s.balks > 9) {
        // Also one that is held off its place for long and sees no other from there.
        const out = this.outward(s);
        if (out) Object.assign(s, { afloat: true, goal: { ...goal, p: out.pop(), leaf: null }, path: out, left: Infinity, late: 0 });
      }
    }
    const last = !s.path.length;
    const at = s.path[0] ?? s.goal.p;
    const to = at.clone().sub(s.pos);
    const far = to.length() / size;
    if (!last && far < (s.path.length > 1 ? 0.55 : 0.3)) s.path.shift();
    to.normalize();
    // Never quite straight.
    const weave = 0.13 * min(1, far * 0.6);
    const aside = side.crossVectors(to, up).clone();
    to.addScaledVector(aside, weave * sin(s.age * 1.3 + s.ph)).addScaledVector(up, weave * 0.6 * sin(s.age * 0.9 + s.ph * 2)).normalize();
    const level = along(to, up);
    const ahead = along(s.dir, up) ?? heading(s.ph);
    // Out of a nook it goes as it stands, for there is no room to turn.
    const nook = s.afloat && !last;
    const facing = level && !last && !nook ? ahead.dot(level) : 1;
    let speed = min(s.cruise * (1 + 0.15 * sin(s.age * 0.8 + s.ph)), 0.2 + left * 1.5) * mix(0.25, 1, smooth(-0.3, 0.8, facing));
    if (s.idle > 0 && left > 2 && s.age > 1.6) {
      s.idle -= dt;
      speed *= 0.12;
    }
    // Close to its place it turns its feet to the surface before it touches.
    const near = last && !s.afloat ? smooth(1.05, 0.4, far) : 0;
    const steep = clamp(s.vel.y / (s.vel.length() + 0.25 * size), -1, 1);
    const pitch = clamp(steep * 0.75 + 0.16, -0.65, 0.7);
    const nose = far > 0.5 && level && !last ? level : ahead;
    const dir = nose.clone().multiplyScalar(cos(pitch)).addScaledVector(up, sin(pitch));
    const n = nose.clone().multiplyScalar(-sin(pitch)).addScaledVector(up, cos(pitch));
    attitude(q0, dir, n);
    if (nook) attitude(q0, s.dir, s.n);
    if (near > 0) q0.slerp(attitude(q1, s.goal.dir, s.goal.n), near);
    // Off the ground first, or the tail would sweep into it.
    const [was, room] = [[s.dir.clone(), s.n.clone()], last ? 1 : this.clearance(s)];
    const off = this.turn(s, q0, dt, mix(0.4, 2.4, smooth(0.2, 0.9, s.age)));
    // Between stones it turns no further than its body has room for, and goes on as it stands.
    if (room < 0.3 && this.clearance(s) < min(0.06, room)) [s.dir, s.n].forEach((v, i) => v.copy(was[i]));
    if (last && far < 0.4) speed *= smooth(0.9, 0.25, off);
    const settling = last && !s.afloat ? smooth(0.3, 1, far) : 1;
    // Thrust against drag: the water never lets it start, stop or turn at once.
    const push = to.multiplyScalar(speed * size).sub(s.vel).divideScalar(last ? 0.16 : 0.42);
    for (const o of herd.all) {
      const gap = s.pos.distanceTo(o.pos);
      const reach = GAP * PUSH * (size + o.size);
      if (o !== s && gap < reach) push.addScaledVector(s.pos.clone().sub(o.pos), (settling * (1 - gap / reach) * 24 * size) / max(gap, 0.01));
    }
    s.vel.addScaledVector(push.clampLength(0, 5 * size), dt);
    // What is close by must not squeeze it out of a nook like a dart.
    s.vel.clampLength(0, (s.afloat ? 1 : 3) * size);
    this.drift(s, dt, max(0.12, 0.015 / size) * min(1, 0.4 + s.age) * settling);
    s.swim = toward(s.swim, last && far < 0.6 && !s.afloat ? 0 : s.sinks ? 0.45 : 1, dt * 2.2);
    s.walk = toward(s.walk, 0, dt * 4);
    s.flex = toward(s.flex, last ? s.goal.curl * near : 0, dt * 1.2);
    s.step = (s.step + dt * mix(3, 6, min(1, s.vel.length() / size / 2))) % 1;
    if (!last || s.afloat || far > TOUCH) s.touching = 0;
    else if ((s.touching += dt) > 1.5 || (far < 0.08 && off < 0.2)) this.land(s);
  }

  // Body lengths between the body and what is solid.
  clearance({ pos, dir, n, size }) {
    const { ground } = this.herd;
    return min(...SPINE.map(([x, y]) => ground.near(...pos.clone().addScaledVector(dir, x * size).addScaledVector(n, y * size)))) / size;
  }

  // Move, and keep every part of the body `berth` clear of what is solid.
  drift(s, dt, berth) {
    const { ground } = this.herd;
    const { size } = s;
    s.pos.addScaledVector(s.vel, dt);
    for (const [x, y] of SPINE) {
      const p = s.pos.clone().addScaledVector(s.dir, x * size).addScaledVector(s.n, y * size);
      const lacks = berth * size - ground.near(p.x, p.y, p.z);
      const out = lacks > 0 && ground.hold(p, 0.1 * size);
      if (!out) continue;
      s.vel.addScaledVector(out, (lacks * 160 - 9 * min(0, s.vel.dot(out))) * dt);
      s.pos.addScaledVector(out, clamp(lacks - berth * size, 0, 0.4 * size * dt));
    }
  }

  // Out of what is solid, as far as a part of the body is in it.
  evade({ pos, dir, n, size }, dt) {
    const { ground } = this.herd;
    for (const [x, y] of SPINE) {
      const p = pos.clone().addScaledVector(dir, x * size).addScaledVector(n, y * size);
      const deep = -ground.near(p.x, p.y, p.z);
      const out = deep > 0 && ground.hold(p, 0.1 * size);
      if (out) pos.addScaledVector(out, min(deep, 3 * size * dt));
    }
  }

  // Turn the body towards `goal`, no faster than `most`, and return how far off it still is.
  turn(s, goal, dt, most) {
    attitude(q1, s.dir, s.n);
    const off = q1.angleTo(goal);
    s.whirl = min(toward(s.whirl, min(off * 4, most), dt * 9), off / max(dt, 1e-6));
    q1.rotateTowards(goal, s.whirl * dt);
    s.dir.set(1, 0, 0).applyQuaternion(q1);
    s.n.set(0, 1, 0).applyQuaternion(q1);
    return off;
  }

  land(s) {
    const { goal } = s;
    s.foot.copy(goal.foot);
    s.over = goal;
    s.lift = goal.lift;
    s.leaf = goal.leaf ?? null;
    Object.assign(s, { goal: null, path: null, nook: null, poured: false, whirl: 0, stuck: 0, balks: 0, wet: 0, loose: 1.5, vf: 0, vs: 0, spin: 0 });
    // Thrown off its walk to given food, it has come down elsewhere.
    if (s.given) s.fed = null;
    this.graze(s);
    if (goal.stage) s.t = this.r.r(...REST);
    // Come down askew, where its body does not fit, it soon goes on.
    if (!s.leaf && !this.stand(s.foot, s.dir, s.size)) s.t = 1;
  }

  // A tail flip: the tail folds under and throws the animal backwards, off the ground.
  dart(s) {
    const { ground } = this.herd;
    const { r } = this;
    if (s.mode === 'swim' || s.mode === 'dart' || s.mode === 'molt' || s.spent > 0) return false;
    for (const turn of [0, 0.5, -0.5, 1, -1]) {
      const way = s.dir.clone().applyAxisAngle(s.n, turn).multiplyScalar(-0.8).addScaledVector(s.n, 0.6).normalize();
      const from = s.pos.clone().addScaledVector(s.n, 0.25 * s.size);
      if (!ground.clear(from.clone().addScaledVector(way, 0.2 * s.size), from.clone().addScaledVector(way, 3.8 * s.size), 0.2 * s.size)) continue;
      Object.assign(s, { mode: 'dart', age: 0, flip: way, act: null, search: null, vf: 0, vs: 0, spin: 0, peak: r.r(8, 10) });
      s.vel.set(0, 0, 0);
      this.calm = r.r(...CALM);
      return true;
    }
    return false;
  }

  flee(s, dt) {
    s.age += dt;
    const flick = clamp(s.age / 0.06) * (s.age < 0.08 ? 1 : 0);
    if (flick) s.vel.lerp(s.flip.clone().multiplyScalar(s.peak * s.size), min(1, dt * 30));
    else s.vel.multiplyScalar(exp(-dt / 0.24));
    this.drift(s, dt, 0.12);
    s.flex = s.age < 0.1 ? toward(s.flex, 2.3, dt * 40) : toward(s.flex, 0, dt * 5);
    s.swim = toward(s.swim, 1, dt * 8);
    s.walk = 0;
    if (s.age < 0.7) return;
    // Then it glides out and swims to a place near by.
    s.what = BED;
    const goal = this.haven(s);
    if (goal) {
      this.launch(s, goal);
    } else if (s.age > 1) {
      this.hover(s, { p: s.pos.clone(), n: up.clone(), dir: s.dir.clone(), curl: 0 });
    }
  }

  // --- each frame -----------------------------------------------------------------

  // `pour` is where fresh water comes in, or null.
  step(dt, food, pour) {
    const { herd, r } = this;
    const { pasture } = herd;
    pasture.time += dt;
    this.calm -= dt;
    if (pour && !this.pouring) {
      const near = herd.all.filter((s) => hypot(s.pos.x - pour.x, s.pos.z - pour.z) < 1 && r() < 0.3);
      for (const s of near.slice(0, 2)) this.dart(s);
    }
    this.pouring = !!pour;
    this.due = (this.due % 1) + GLANCE * 60 * dt;
    this.glance(floor(this.due));
    const slow = herd.sluggish ? 0.4 : 1;
    const swimmers = herd.arrivals.length ? herd.all.concat(herd.arrivals) : herd.all;
    for (const s of swimmers) {
      if (s.mode === 'swim' || s.mode === 'dart') s.leaf = null;
      if (s.mode === 'molt' || (s.spent > 0 && s.mode === 'graze')) {
        herd.shells.rest(s, dt);
        continue;
      }
      if (s.mode === 'dart') this.flee(s, dt);
      else if (s.mode === 'swim') this.swim(s, dt * (herd.sluggish ? 0.6 : 1));
      else this.walk(s, dt * slow, food);
      const eats = (s.mode === 'graze' && s.meal) || (s.mode !== 'swim' && s.mode !== 'dart' && this.appeal(s, s) > 0);
      if (s.mode === 'graze') {
        if (eats) pasture.graze(s.foot, dt);
        // What it grazed is gone, with the tank's days or by the keeper's hand: it leaves before long.
        else if (!s.bare) [s.bare, s.t] = [true, min(s.t, r.r(0, 20))];
      }
      s.eats = toward(s.eats, Number(eats), dt * 3);
    }
  }
}
