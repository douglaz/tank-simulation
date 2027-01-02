// Broad leaves to stand on. They sway as the shader draws them, so whoever stands on one is placed anew each frame,
// by how far along the leaf it is, which way it heads and how far it has turned round the leaf's edge.
import * as THREE from 'three';
import { SWINGS, V3, clamp, mix, shared, smooth, sway } from './kit.js';
import { BED, LEAF, STONE } from './ground.js';
import { LEGS, STRIDE, attitude, toward } from './moves.js';
const { sin, cos, PI, abs, min, max, floor, atan2 } = Math;

const up = new V3(0, 1, 0);
const turned = new THREE.Quaternion();
// The blade is what is broad enough, as shares of the leaf from its root. The stalk below it only leads there.
const BLADE = [0.56, 0.88];
// Body lengths before the root of a leaf at which a shrimp steps on to it from the bed.
const RUNUP = 0.6;
// Up to this long, 1 = 10 cm, a shrimp keeps less room than a leaf sways.
const SMALL = 0.1;

export class Blades {
  // `list` holds the leaves as drawn, each with its key, at, turn, len, wide and root; `shape` is that of them all.
  constructor(list, ground, shape) {
    const P = shape.attributes.position;
    this.rib = [];
    for (let i = 0; i < P.count; i++) if (abs(P.getX(i)) < 1e-9) this.rib.push([P.getY(i), P.getZ(i)]);
    this.ground = ground;
    this.list = list;
    this.byKey = new Map(list.map((blade) => [blade.key, blade]));
    this.area = list.reduce((sum, { len, wide }) => sum + 1.4 * (BLADE[1] - BLADE[0]) * len * wide, 0);
  }

  // The leaf of that key, if it is still there and carries `size`.
  get(key, size) {
    const blade = this.byKey.get(key);
    return blade && 0.62 * blade.len > size && blade.wide > 0.3 * size ? blade : null;
  }

  // A point of the midrib, `t` of the leaf's length from its root. Before the root it is on the bed.
  point(blade, t) {
    const { rib } = this;
    const { at, turn, len, root } = blade;
    if (t < 0) {
      const out = new V3(0, 0, 1).applyQuaternion(turn);
      out.setY(0).normalize();
      const p = at.clone().addScaledVector(out, t * len);
      return p.setY(this.ground.floor(p.x, p.z));
    }
    const k = min(t, 1) * (rib.length - 1);
    const i = min(floor(k), rib.length - 2);
    const [a, b] = [rib[i], rib[i + 1]];
    const p = new V3(0, mix(a[0], b[0], k - i), mix(a[1], b[1], k - i)).multiplyScalar(len);
    return sway(p.applyQuaternion(turn).add(at), root);
  }

  // How a shrimp of that size stands there: `yaw` from heading outwards, `roll` round the edge from the upper side.
  pose(blade, { t, yaw, roll }, size) {
    const part = (body) => (body * size) / blade.len;
    const middle = t - part(LEGS * cos(yaw));
    const [mid, fore, rear] = [0, 0.32, -0.32].map((x) => this.point(blade, middle + part(x)));
    const rib = fore.clone().sub(rear).normalize();
    // Across the leaf, level, and up from it.
    const across = new V3(1, 0, 0).applyQuaternion(blade.turn);
    across.addScaledVector(rib, -across.dot(rib)).normalize();
    const n = rib.clone().cross(across);
    n.multiplyScalar(cos(roll)).addScaledVector(across, sin(roll)).normalize();
    const aside = rib.clone().cross(n);
    const dir = rib.clone().multiplyScalar(cos(yaw)).addScaledVector(aside, sin(yaw));
    // On the hollow side the body bridges the bend, and at the edge it stands half a leaf away from the rib.
    const bridge = max(0, fore.add(rear).multiplyScalar(0.5).sub(mid).dot(n));
    const lift = bridge + 0.02 * size + (t > BLADE[0] - 0.1 ? 0.5 * blade.wide * abs(sin(roll)) : 0);
    const p = mid.addScaledVector(aside, -LEGS * size * sin(yaw)).addScaledVector(n, lift);
    const tail = p.clone().addScaledVector(dir, -0.45 * size).sub(this.point(blade, middle - part(0.45 * cos(yaw))));
    const curl = clamp((tail.dot(n) / size - 0.02) / 0.23, -0.6, 0.35) * abs(cos(yaw));
    const foot = p.clone().addScaledVector(dir, LEGS * size);
    // Around the stalk it squeezes past what is there. The blade needs room to sway.
    return { p, dir, n, foot, what: LEAF, lift: 0, curl, room: t < 0.5 ? 0.08 : 0.24, root: blade.root };
  }

  // Whether a body has room there: some leaves lie against wood, or reach through a pane.
  // The tail bends out of the way, as far as it can. The small, whom a leaf carries as far as they are long, need room
  // wherever it sways to.
  fits({ p, dir, n, curl, room, root }, size) {
    return [-0.45, -0.2, 0, 0.2, 0.45].every((x) => {
      const at = p.clone().addScaledVector(dir, x * size).addScaledVector(n, 0.2 * size);
      const free = this.ground.near(at.x, at.y, at.z);
      if (free <= (x < -0.3 ? room - 0.23 * abs(curl) : room) * size) return false;
      if (size > SMALL) return true;
      const [wide, deep] = SWINGS.map((most) => most * shared.uFlow.value * max(0, at.y - root[1]));
      if (free > 2.2 * wide) return true;
      const rest = at.clone().multiplyScalar(2).sub(sway(at, root));
      return [-1, -0.5, 0, 0.5, 1].every((i) => [-1, 1].every((k) => this.ground.near(rest.x + i * wide, rest.y, rest.z + k * deep) > 0));
    });
  }

  // Whether the way between the bed and the blade is free.
  climbs(blade, size) {
    const foot = (-RUNUP * size) / blade.len;
    const ways = [foot, foot / 2, 0, 0.05, 0.1, 0.15, 0.2, 0.3, 0.4, 0.5];
    return ways.every((t) => this.fits(this.pose(blade, { t, yaw: 0, roll: 0 }, size), size));
  }

  // Any place on any leaf, or null where the leaf is too small or in the way of something.
  any(r, size) {
    const { key } = this.list[floor(r() * this.list.length)];
    const blade = this.get(key, size);
    if (!blade) return null;
    const leaf = { key, t: r.r(...BLADE), yaw: r() < 0.6 ? 0 : PI, roll: r() < 0.65 ? 0 : PI };
    const pose = this.pose(blade, leaf, size);
    return this.fits(pose, size) ? { ...pose, leaf } : null;
  }

  // The nearest leaf that `s` could walk on to, and where on the bed that starts.
  near(s) {
    if (s.what !== BED && s.what !== STONE) return null;
    let best = null;
    for (const { key, at, len, root } of this.list) {
      if (at.distanceTo(s.foot) > 3 * s.size || !this.get(key, s.size)) continue;
      const foot = this.point(this.byKey.get(key), (-RUNUP * s.size) / len);
      const far = foot.distanceTo(s.foot);
      if (best && far > best.far) continue;
      if (abs(foot.y - root[1]) < 0.3 * s.size && this.climbs(this.byKey.get(key), s.size)) best = { key, foot, far };
    }
    return best;
  }

  // From the bed at the root of a leaf up to its blade, if there is room to turn that way.
  mount(s, key, r) {
    const blade = this.get(key, s.size);
    if (!blade) return;
    const t = (-RUNUP * s.size) / blade.len;
    const { dir, n } = this.pose(blade, { t, yaw: 0, roll: 0 }, s.size);
    const yaw = atan2(s.dir.dot(dir.clone().cross(n)), s.dir.dot(dir));
    const leaf = { key, t, yaw, roll: 0, to: { t: r.r(...BLADE), yaw: 0, roll: 0 } };
    if (this.fits(this.pose(blade, leaf, s.size), s.size)) s.leaf = leaf;
  }

  // Another place on the leaf, now and then its other side, or down the stalk to the bed, tail first.
  wander(s, r) {
    const { key, t, roll } = s.leaf;
    const blade = this.get(key, s.size);
    const down = r() < 0.4 && roll < 1 && blade && this.climbs(blade, s.size);
    const goal = down ? -1 : r.r(...BLADE);
    // Only the blade has an edge to walk round.
    const over = t > BLADE[0] && !down && r() < 0.2 ? PI - roll : roll;
    s.leaf.to = { t: goal, yaw: !down && goal < t ? PI : 0, roll: over > 1 ? PI : 0 };
    s.act = null;
  }

  // Put `s` where its leaf is now. False when that is gone.
  cling(s) {
    const blade = this.get(s.leaf.key, s.size);
    const pose = blade && this.pose(blade, s.leaf, s.size);
    if (!pose || !this.fits(pose, s.size)) return false;
    const { p, dir, n, foot, curl } = pose;
    for (const [key, v] of Object.entries({ pos: p, dir, n, foot })) s[key].copy(v);
    s.flex = curl;
    return true;
  }

  // Stand on the bed again. False when there is no hold.
  leave(moves, s) {
    const ground = moves.stand(s.foot, s.dir, s.size);
    if (!ground) return false;
    Object.assign(s, { leaf: null, what: ground.what, over: ground, loose: 1.5, vf: 0, vs: 0, spin: 0, stuck: 0, legs: 2, rest: 0 });
    s.foot.copy(ground.foot);
    return true;
  }

  // One frame on a leaf that sways: turn, go along it or round its edge, and stay with it.
  step(moves, s, dt, food) {
    const { r } = moves;
    const { leaf } = s;
    const blade = this.get(leaf.key, s.size);
    // As the plant grows or is trimmed its leaf may go, or jump away by lengths.
    const gone = !blade || this.pose(blade, leaf, s.size).p.distanceTo(s.pos) > 1.5 * s.size;
    const goal = gone && moves.haven(s);
    if (goal) return moves.launch(s, goal);
    if (gone) return moves.hover(s, { p: s.pos.clone().addScaledVector(s.n, 0.3 * s.size), n: up.clone(), dir: s.dir.clone(), curl: 0 });
    const { to } = leaf;
    const next = { ...leaf };
    let speed = 0;
    // Slower where the way bends, until the body has turned.
    const pace = 0.35 * clamp(1.1 - 7 * (leaf.behind ?? 0), 0.15, 1);
    if (to) {
      const foot = -(RUNUP * s.size) / blade.len;
      const end = max(to.t, foot);
      const off = atan2(sin(to.yaw - leaf.yaw), cos(to.yaw - leaf.yaw));
      next.yaw += clamp(off, -1.2 * dt, 1.2 * dt);
      if (abs(off) < 0.3 && leaf.t > BLADE[0] - 0.05) next.roll = toward(leaf.roll, to.roll, 0.5 * dt);
      if (abs(off) < 0.3 && next.roll === to.roll) next.t = toward(leaf.t, end, (pace * s.size * dt) / blade.len);
      speed = 0.15 * min(1, abs(off)) + (next.t !== leaf.t ? pace : 0) + (next.roll !== leaf.roll ? 0.2 : 0);
      if (next.t === end && next.roll === to.roll && abs(off) < 0.05) {
        leaf.to = null;
        if (to.t < 0 && this.leave(moves, s)) return;
        moves.graze(s);
      }
    } else {
      // The leaf sways against something: it has had enough of this one.
      if (s.penned < 8 && !this.fits({ ...this.pose(blade, leaf, s.size), room: 0.05 }, s.size)) [s.penned, s.t, s.camp] = [8, 0, s.foot.clone()];
      if (s.t < 0) return moves.decide(s, food);
    }
    let pose = this.pose(blade, next, s.size);
    if (speed && !(this.fits(pose, s.size) && moves.room(s, pose.p))) {
      speed = 0;
      pose = this.pose(blade, leaf, s.size);
      // Someone or something is in the way for long: it stays where it is.
      if ((s.stuck += dt) > 3) {
        if (leaf.t <= 0 && this.leave(moves, s)) return;
        moves.graze(s);
        [leaf.to, s.stuck, s.t] = [null, 0, r.r(2, 8)];
      }
    } else Object.assign(leaf, { t: next.t, yaw: next.yaw, roll: next.roll });
    s.step = (s.step + (speed / STRIDE) * dt) % 1;
    s.walk += (smooth(0.01, 0.06, speed) - s.walk) * min(1, dt * 9);
    [to?.t < 0 ? -STRIDE : STRIDE, 0, 0].forEach((v, i) => (s.stride[i] += (v - s.stride[i]) * min(1, dt * 10)));
    leaf.behind = moves.turn(s, attitude(turned, pose.dir, pose.n), dt, 2);
    s.foot.copy(pose.foot);
    s.what = leaf.t < 0 ? BED : LEAF;
    s.flex = toward(s.flex, pose.curl, dt * 3);
    s.lift = 0;
    // It catches up softly with where the leaf has it.
    const wanted = pose.p.sub(s.pos).multiplyScalar(7).clampLength(0, 0.8 * s.size);
    s.pos.addScaledVector(s.vel.lerp(wanted, min(1, dt * 12)), dt);
    // Where a stronger flow carries the leaf into something solid, the shrimp stays outside.
    moves.evade(s, dt);
  }
}
