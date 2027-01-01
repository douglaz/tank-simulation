// What there is to graze, and where: the scene's grams for each kind of surface, spread over it as algae grow.
import { clamp, growth, mix } from './kit.js';
import { BED, FILM, GLASS, LEAF, STONE, WOOD } from './ground.js';
import { cellAt, paneOf, patchAt } from './panes.js';
const { exp, ceil, floor, max, min } = Math;

// Choices of the drawing, explained in docs/WEB.md. Food at which a shrimp eats half as fast as it can, g/m².
const HALF = 1;
// What food is worth to one that hangs under a surface or on a pane, against one that stands.
const [HANGING, CLINGING] = [0.16, 0.22];
// How much of a patch is left to one that comes right after another, and seconds until it is good again.
const LEFT = 0.4;
const REGROWN = 240;
// Seconds of grazing that empty a patch, and its width.
const EMPTIED = 30;
const PATCH = 0.25;

export class Pasture {
  constructor(box, moss) {
    Object.assign(this, { box, moss });
    this.size = [box.w, box.fill, box.d].map((x) => ceil(x / PATCH) + 1);
    this.rest();
    this.sow({ hard: [0, 0, 0, 0, 0], bed: 0, film: 0, leaves: 0, bare: 0 });
  }

  // `patches` say how the food lies on panes that were cleaned in part.
  sow(food, leafy = false, patches = []) {
    this.food = food;
    this.patches = patches;
    const most = (grams, hold) => (grams > food.bare ? (grams / (grams + HALF)) * hold : 0);
    // What the best places in this tank are worth.
    const [rock, panes] = [food.hard[4], max(...food.hard.slice(0, 4), ...patches.flat().map((patch) => patch.food))];
    this.best = max(most(food.bed, 1), most(rock * 3, 1), most(panes * 3, CLINGING), most(food.film, HANGING), leafy ? most(food.leaves, 1) : 0);
    this.kinds = { [BED]: food.bed, [STONE]: rock, [WOOD]: rock, [LEAF]: food.leaves, [FILM]: food.film };
  }

  // Nothing is grazed yet.
  rest() {
    this.time = 0;
    this.eaten = new Float32Array(this.size[0] * this.size[1] * this.size[2]);
    this.since = new Float32Array(this.eaten.length);
  }

  cell({ x, y, z }) {
    const { w, d } = this.box;
    const [X, Y, Z] = this.size;
    const at = (q, most) => clamp(floor(q / PATCH), 0, most - 1);
    return at(x + w / 2, X) + X * (at(y, Y) + Y * at(z + d / 2, Z));
  }

  // Grams per m² at a point of a surface. On the bed and below the water's surface it lies evenly.
  at(foot, n, what) {
    if (what === GLASS) {
      const pane = paneOf(n);
      const grams = patchAt(this.patches[pane], cellAt(pane, foot, this.box), 'food', this.food.hard[pane]);
      return grams * growth(foot, n, this.box);
    }
    const food = this.kinds[what] ?? 0;
    if (what === BED || what === FILM || what === LEAF) return food;
    // On moss lies what its leaves carry.
    return mix(food * growth(foot, n, this.box), this.food.leaves, this.moss.cover(foot, n));
  }

  // How far a patch is grazed down, 0 to 1.
  grazed(foot) {
    const c = this.cell(foot);
    return this.eaten[c] * exp((this.since[c] - this.time) / REGROWN);
  }

  graze(foot, dt) {
    const c = this.cell(foot);
    this.eaten[c] = min(1, this.grazed(foot) + dt / EMPTIED);
    this.since[c] = this.time;
  }

  // What a place is worth, 0 to 1: how fast one eats there, and how well it stands. Nothing where it is bare.
  // `share` is its length against a grown one. As in the engine, the weight to be held under the water's surface goes
  // with the cube of the length and the grip with its square.
  worth({ foot, n, what }, share = 1) {
    const food = this.at(foot, n, what);
    if (!(food > this.food.bare)) return 0;
    const left = food * (1 - (1 - LEFT) * this.grazed(foot));
    const hold = what === FILM ? min(1, HANGING / share) : n.y < 0 ? mix(CLINGING, HANGING, -n.y) : mix(CLINGING, 1, n.y);
    return (left / (left + HALF)) * hold;
  }
}
