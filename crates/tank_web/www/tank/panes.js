// Panes that were cleaned only in part: how the growth lies on a grid of cells, as the engine has it.
import * as THREE from 'three';
import { clamp, shared } from './kit.js';
const { abs, floor, hypot, max, min } = Math;

const [COLUMNS, ROWS] = [32, 20];
// Half the width of the scraper, 5 cm, and the least in cells, so that a stroke leaves no gaps on a large pane.
const [HALF_WIDTH, LEAST_CELLS] = [0.25, 1.1];
const has = (cells, column, row) => (cells[row] >>> column) & 1;

// Which pane a surface that faces along `n` is on: the front, the back, the left or the right one.
export const paneOf = (n) => (abs(n.z) > abs(n.x) ? Number(n.z > 0) : 2 + Number(n.x < 0));

export function cellAt(pane, { x, y, z }, { w, d, fill }) {
  const along = pane < 2 ? x / w : z / d;
  const at = (share, count) => clamp(floor(share * count), 0, count - 1);
  return [at(along + 0.5, COLUMNS), at(1 - y / fill, ROWS)];
}

// The value of the patch that holds a cell, or `even` on a pane without patches.
export function patchAt(patches, [column, row], what, even) {
  const patch = patches?.find(({ cells }) => has(cells, column, row));
  return patch ? patch[what] : even;
}

// The cells that a stroke over the front pane passes, a number per row.
export function stroke(from, to, { w, fill }) {
  const [wide, high] = [w / COLUMNS, fill / ROWS];
  const reach = max(HALF_WIDTH, LEAST_CELLS * max(wide, high));
  const [dx, dy] = [to.x - from.x, to.y - from.y];
  const length = dx * dx + dy * dy || 1;
  return Array.from({ length: ROWS }, (_, row) => {
    let bits = 0;
    for (let column = 0; column < COLUMNS; column++) {
      const [x, y] = [(column + 0.5) * wide - w / 2 - from.x, fill - (row + 0.5) * high - from.y];
      const t = clamp((x * dx + y * dy) / length);
      if (hypot(x - t * dx, y - t * dy) <= reach) bits |= 1 << column;
    }
    return bits >>> 0;
  });
}

// What the algae on each cell are to the mean of their pane, drawn from a small picture with a pane in each colour.
export class Panes {
  constructor() {
    this.now = new Float32Array(COLUMNS * ROWS * 4).fill(1);
    this.goal = this.now.slice();
    this.texture = new THREE.DataTexture(new Uint16Array(this.now.length), COLUMNS, ROWS, THREE.RGBAFormat, THREE.HalfFloatType);
    this.texture.minFilter = this.texture.magFilter = THREE.LinearFilter;
    shared.uCells.value = this.texture;
    this.paint();
  }

  each(pane, act) {
    for (let i = pane; i < this.now.length; i += 4) act(i, ((i - pane) / 4) % COLUMNS, floor(i / 4 / COLUMNS));
  }

  aim({ patches, algae }) {
    for (let pane = 0; pane < 4; pane++) {
      const mean = algae[pane];
      this.each(pane, (i, column, row) => {
        this.goal[i] = mean > 0 ? patchAt(patches?.[pane], [column, row], 'algae', mean) / mean : 1;
      });
    }
  }

  // Go part of the way to the goal, or all of it. Returns whether some is left.
  step(share, pane = null) {
    let [moved, left] = [false, false];
    for (let i = pane ?? 0; i < this.now.length; i += pane === null ? 1 : 4) {
      const gap = this.goal[i] - this.now[i];
      if (!gap) continue;
      moved = true;
      if (share >= 1 || abs(gap) < 0.004) this.now[i] = this.goal[i];
      else {
        this.now[i] += gap * share;
        left = true;
      }
    }
    if (moved) this.paint();
    return left;
  }

  // Wipe `cells` of the front pane in the picture, ahead of the engine. Returns those that were not clean.
  wipe(cells) {
    const fresh = cells.map((bits, row) => {
      for (let column = 0; column < COLUMNS; column++) if (!this.goal[(row * COLUMNS + column) * 4]) bits &= ~(1 << column);
      return bits >>> 0;
    });
    this.each(0, (i, column, row) => {
      if (has(cells, column, row)) this.now[i] = this.goal[i] = 0;
    });
    this.paint();
    return fresh.some(Boolean) ? fresh : null;
  }

  paint() {
    const { data } = this.texture.image;
    this.now.forEach((x, i) => { data[i] = THREE.DataUtils.toHalfFloat(min(x, 6e4)); });
    this.texture.needsUpdate = true;
    shared.uUneven.value = this.now.some((x) => x !== 1);
  }
}

// GLSL: the four panes' values at `at`, 0 to 1 from the first column and from the top, smoothed over the cells.
export const LIE = `uniform sampler2D uCells; uniform bool uUneven; vec4 lie(vec2 at) { if (!uUneven) return vec4(1.);
  vec2 size = vec2(${COLUMNS}., ${ROWS}.), p = at * size - .5, i = floor(p), f = p - i, g = 1. - f;
  vec2 b = (4. - 6. * f * f + 3. * f * f * f) / 6., c = (4. - 6. * g * g + 3. * g * g * g) / 6.;
  vec2 l = g * g * g / 6. + b, r = c + f * f * f / 6.;
  vec2 m = (i - .5 + b / l) / size, n = (i + 1.5 + (r - c) / r) / size;
  return l.y * (l.x * texture2D(uCells, m) + r.x * texture2D(uCells, vec2(n.x, m.y)))
    + r.y * (l.x * texture2D(uCells, vec2(m.x, n.y)) + r.x * texture2D(uCells, n)); }`;
