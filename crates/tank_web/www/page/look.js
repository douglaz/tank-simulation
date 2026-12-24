// The variety and stone to draw. They belong to this browser, not to the save.
import { button, fill, h, pressed, write } from './dom.js';
import { LATIN, PLANTS, STONES, VARIETIES } from '../tank/species.js';

const KEY = 'tank-look';
// The engine models Neocaridina, so only its varieties are offered.
export const OFFERED = VARIETIES.filter((variety) => variety.sp === 'neo');
const stones = Object.keys(STONES);

export const look = { variety: 'sakura', stone: 'ryuoh' };
try {
  const saved = JSON.parse(localStorage.getItem(KEY)) ?? {};
  if (OFFERED.some((variety) => variety.id === saved.variety)) look.variety = saved.variety;
  if (stones.includes(saved.stone)) look.stone = saved.stone;
} catch {
  /* Without storage the choice lasts until a reload. */
}

export const variety = () => OFFERED.find((variety) => variety.id === look.variety);
export const latin = LATIN.neo;

const listeners = new Set();
export const onLook = (listener) => listeners.add(listener);

function choose(change) {
  Object.assign(look, change);
  try {
    localStorage.setItem(KEY, JSON.stringify(look));
  } catch {
    /* As above. */
  }
  for (const listener of listeners) listener();
}

// One picture from a sheet of `columns` by `rows`.
function picture(sheet, index, columns, rows) {
  const el = h('span', { class: `picture ${sheet}` });
  const [x, y] = [index % columns, Math.floor(index / columns)];
  el.style.backgroundPosition = `${(x / (columns - 1)) * 100}% ${(y / (rows - 1)) * 100}%`;
  return el;
}

function cards(label, items, selected) {
  const box = h('div', { class: 'cards', role: 'group', 'aria-label': label });
  const update = () =>
    fill(
      box,
      items,
      (index) => button('', items[index].pick, { class: 'card' }),
      (el, item) => {
        if (!el.firstChild) el.append(item.picture, item.name);
        pressed(el, item.id === selected());
      },
    );
  onLook(update);
  update();
  return box;
}

export const varietyCards = () =>
  cards(
    'Shrimp variety',
    OFFERED.map((item, index) => ({
      ...item,
      picture: picture('shrimp', index, 4, 5),
      pick: () => choose({ variety: item.id }),
    })),
    () => look.variety,
  );

export function stoneCards() {
  const note = h('p', { class: 'note' });
  const update = () =>
    write(note, `${STONES[look.stone].note}. Stone is only drawn: it does not change the simulated water.`);
  onLook(update);
  update();
  const items = stones.map((id, index) => ({
    id,
    name: STONES[id].name,
    picture: picture('flora', 5 + index, 4, 2),
    pick: () => choose({ stone: id }),
  }));
  return [note, cards('Stone', items, () => look.stone)];
}

const STEMS = ['rotala', 'ludwigia', 'hygrophila'];

// The plants drawn for each guild the tank holds.
export function plantCards() {
  const box = h('div');
  const all = Object.entries(PLANTS).map(([id, { name, note }], index) => {
    const text = h('div', {}, h('b', {}, h('i', {}, name)), h('p', {}, `${note}.`));
    const el = h('div', { class: 'plant' }, picture('flora', index, 4, 2), text);
    box.append(el);
    return [STEMS.includes(id) ? 'FastStem' : 'RootFeedingRosette', el];
  });
  const none = h('p', { class: 'note' }, 'No plants in this tank.');
  box.append(none);
  const update = (guilds) => {
    for (const [guild, el] of all) el.hidden = !guilds.includes(guild);
    none.hidden = guilds.length > 0;
  };
  return { el: box, update };
}
