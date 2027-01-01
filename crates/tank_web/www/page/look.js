// The colour line and the stone to draw. They belong to this browser, not to the save.
import { button, fill, h, pressed, reveal, write } from './dom.js';
import { GROUPS, PLANTS, SPECIES, STONES, VARIETIES, mossOf } from '../tank/species.js';

const KEY = 'tank-look';
// Colour lines on the first sheet of pictures; the second holds the rest.
const FIRST_SHEET = VARIETIES.filter(({ sp }) => sp === 'neo').length;
// Cards shown of a group before "Show all".
const FEW = 6;
const MOST_FOUND = 12;
const stones = Object.keys(STONES);

// Every colour line with the engine's species it belongs to.
const LINES = VARIETIES.map((line, index) => {
  const { id: species, group, latin } = SPECIES[line.sp];
  return { ...line, species, group, latin, index };
});
const linesOf = (species) => LINES.filter((line) => line.species === species);

// The line chosen for each species, and the stone for each kind of tank.
const chosen = { lines: {}, stones: {} };
try {
  const { variety, stone, ...saved } = JSON.parse(localStorage.getItem(KEY)) ?? {};
  Object.assign(chosen.lines, saved.lines);
  Object.assign(chosen.stones, saved.stones);
  // Before there were other species, one line and one stone were kept.
  if (variety) chosen.lines[SPECIES.neo.id] ??= variety;
  if (stone) chosen.stones.planted ??= stone;
} catch {
  /* Without storage a choice lasts until a reload. */
}

const FITTING = { planted: 'ryuoh', soft: 'ohko', lake: 'lava' };

// How to draw a tank with `species`: `rocky` when it is a lake bed.
export function lookOf(species, rocky) {
  const lines = linesOf(species);
  const usual = species === SPECIES.neo.id ? 'sakura' : lines[0]?.id;
  const named = (wanted) => LINES.find(({ id }) => id === wanted);
  const line = lines.find(({ id }) => id === chosen.lines[species]) ?? named(usual) ?? LINES[0];
  const kind = rocky ? 'lake' : ['bee', 'tiger', 'stream'].includes(line.group) ? 'soft' : 'planted';
  const stone = stones.includes(chosen.stones[kind]) ? chosen.stones[kind] : FITTING[kind];
  return { line, kind, stone };
}

let changed = () => {};
export const onLook = (listener) => (changed = listener);

function choose(part, key, id) {
  chosen[part][key] = id;
  try {
    localStorage.setItem(KEY, JSON.stringify(chosen));
  } catch {
    /* As above. */
  }
  changed();
}

// One picture from a sheet of `columns` by `rows`.
function picture(sheet, index, columns, rows) {
  const el = h('span', { class: `picture ${sheet}` });
  const [x, y] = [index % columns, Math.floor(index / columns)];
  el.style.backgroundPosition = `${(x / (columns - 1)) * 100}% ${(y / Math.max(1, rows - 1)) * 100}%`;
  return el;
}

const card = (item, picture, onpick, ...more) => {
  const el = button('', onpick, { class: 'card' });
  el.append(picture, h('span', {}, item.name), ...more);
  return el;
};

// Cards by ID, built when first shown and kept, so that a press never loses its button.
function deck(label, make) {
  const el = h('div', { class: 'cards', role: 'group', 'aria-label': label });
  const made = new Map();
  let shown = '';
  const update = (items, selected) => {
    const key = items.map(({ id }) => id).join();
    for (const item of items) if (!made.has(item.id)) made.set(item.id, make(item));
    if (key !== shown) {
      shown = key;
      const focused = document.activeElement;
      el.replaceChildren(...items.map(({ id }) => made.get(id)));
      // A card that moved keeps the focus.
      if (el.contains(focused)) focused.focus();
    }
    for (const { id } of items) pressed(made.get(id), id === selected);
  };
  return { el, update };
}

const linePicture = ({ index }) =>
  index < FIRST_SHEET ? picture('shrimp', index, 4, 5) : picture('caridina', index - FIRST_SHEET, 6, 9);

// The colour lines of the tank's species.
export function lineCards() {
  const { el, update } = deck('Colour line', (line) =>
    card(line, linePicture(line), () => choose('lines', line.species, line.id)),
  );
  return { el, update: ({ line }) => update(linesOf(line.species), line.id) };
}

// Every shrimp by group or by name. One tap picks the species and its colour line.
export function shrimpPicker(pick) {
  const search = h('input', { type: 'search', autocomplete: 'off', placeholder: 'Common or Latin name' });
  let group = null;
  let all = false;
  let look = null;
  const groups = h('div', { class: 'groups', role: 'group', 'aria-label': 'Kind of shrimp' });
  for (const [id, name] of Object.entries(GROUPS)) {
    const open = () => {
      [group, all] = [id, false];
      search.value = '';
      draw();
    };
    groups.append(button(name, open, { value: id }));
  }
  const cards = deck('Shrimp', (line) => {
    const onpick = () => {
      choose('lines', line.species, line.id);
      pick(line.species);
    };
    return card(line, linePicture(line), onpick, h('i', {}, line.latin));
  });
  const note = h('p', { class: 'note', role: 'status' });
  const showAll = () => {
    const before = [...cards.el.children];
    all = true;
    draw();
    // The button goes away, so the first new card takes the focus.
    [...cards.el.children].find((el) => !before.includes(el))?.focus();
  };
  const more = button('', showAll, { class: 'soft wide' });
  search.addEventListener('input', () => draw());

  function draw() {
    const words = search.value.toLowerCase().split(/\s+/).filter(Boolean);
    const matches = ({ name, latin, group }) => {
      const text = `${name} ${latin} ${GROUPS[group]}`.toLowerCase();
      return words.every((word) => ` ${text}`.includes(` ${word}`));
    };
    const found = LINES.filter((line) => (words.length ? matches(line) : line.group === group));
    let shown = found.slice(0, words.length ? MOST_FOUND : all ? found.length : FEW);
    // The shrimp in use stays in sight.
    if (!words.length && found.includes(look.line) && !shown.includes(look.line))
      shown = [look.line, ...shown.slice(0, FEW - 1)];
    cards.update(shown, look.line.id);
    for (const el of groups.children) pressed(el, !words.length && el.value === group);
    const rest = found.length - shown.length;
    const told = found.length ? rest && `${rest} more. Type more of the name.` : 'No shrimp by that name.';
    reveal(note, words.length && told);
    write(note, note.hidden ? '' : told);
    write(more, `Show all ${found.length}`);
    reveal(more, rest && !words.length);
  }

  const update = (next) => {
    const { species, group: its } = next.line;
    if (species !== look?.line.species && !search.value) [group, all] = [its, all && group === its];
    look = next;
    draw();
  };
  const label = h('label', { class: 'field' }, h('span', { class: 'unseen' }, 'Search shrimp'), search);
  return { el: h('div', { class: 'picker' }, label, groups, cards.el, note, more), update };
}

// Name, Latin name, adult size and what the engine says about the species.
export function shrimpCard() {
  const title = h('p', { class: 'now' }, h('span'), ' ', h('i'));
  const about = h('p', { class: 'note' });
  const notes = h('div');
  const update = ({ line }, { notes: told }) => {
    write(title.firstChild, line.name);
    write(title.lastChild, line.latin);
    const { female, male } = SPECIES[line.sp];
    const span = (cm) => cm.map((x) => x.toFixed(1)).join('–');
    write(about, `${line.mark}. Females ${span(female)} cm, males ${span(male)} cm.`);
    fill(notes, told, () => h('p', { class: 'warn' }), write);
  };
  return { el: h('div', { class: 'who' }, title, about, notes), update };
}

export function stoneCards() {
  const note = h('p', { class: 'note' });
  let kind = 'planted';
  const { el, update } = deck('Stone', (stone) =>
    card(stone, stone.picture(), () => choose('stones', kind, stone.id)),
  );
  const items = stones.map((id, index) => ({
    id,
    name: STONES[id].name,
    picture: () => picture('flora', 5 + index, 4, 2),
  }));
  return {
    el: h('div', {}, note, el),
    update: (look) => {
      kind = look.kind;
      write(note, `${STONES[look.stone].note}. Stone is only drawn: it does not change the simulated water.`);
      update(items, look.stone);
    },
  };
}

const STEMS = ['rotala', 'ludwigia', 'hygrophila'];
const MOSSES = ['java', 'christmas'];

// The plants drawn for each guild the tank holds.
export function plantCards() {
  const box = h('div');
  const all = Object.entries(PLANTS).map(([id, { name, note }], index) => {
    const moss = MOSSES.indexOf(id);
    const text = h('div', {}, h('b', {}, h('i', {}, name)), h('p', {}, `${note}.`));
    const el = h('div', { class: 'plant' }, moss < 0 ? picture('flora', index, 4, 2) : picture('moss', moss, 2, 1), text);
    box.append(el);
    return [moss < 0 ? (STEMS.includes(id) ? 'FastStem' : 'RootFeedingRosette') : 'Moss', el, id];
  });
  const none = h('p', { class: 'note' }, 'No plants in this tank.');
  box.append(none);
  const update = (guilds, kind) => {
    const other = mossOf(kind) === 'java' ? 'christmas' : 'java';
    for (const [guild, el, id] of all) el.hidden = !guilds.includes(guild) || id === other;
    none.hidden = guilds.length > 0;
  };
  return { el: box, update };
}
