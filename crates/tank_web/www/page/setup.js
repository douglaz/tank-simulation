// The first screen: pick a tank and start it. Everything else has a default.
import { button, fill, h, picker, pressed, reveal, toggle, write } from './dom.js';
import { stoneCards, varietyCards } from './look.js';

export function setupCard(box, { act, load }) {
  const tanks = h('div', { class: 'tanks', role: 'group', 'aria-label': 'Tank' });
  const title = h('h1', { id: 'setup-title', tabIndex: -1 }, 'Pick a tank');
  const seed = h('input', { type: 'text', inputMode: 'numeric', autocomplete: 'off', maxLength: 24, id: 'seed' });
  seed.addEventListener('change', () => act({ do: 'seed', text: seed.value }));
  const begin = (compare) => {
    if (document.activeElement === seed) act({ do: 'seed', text: seed.value });
    act({ do: 'start', compare });
  };
  const start = button('Start', () => begin(false), { class: 'strong', id: 'start' });
  const compare = button('Start a comparison', () => begin(true), { class: 'soft' });
  const back = button('Back to your tank', () => act({ do: 'back' }), { class: 'soft wide' });
  const fields = h('div', { class: 'fields' });
  const switches = h('div', { class: 'fields' });
  const pickers = new Map();
  const seedField = h('label', { class: 'field' }, h('span', {}, 'Seed'), seed);
  const seedNote = 'The same seed, choices and timed care replay the same run.';
  const options = h(
    'details',
    {},
    h('summary', {}, 'Size, water and equipment'),
    fields,
    switches,
    seedField,
    h('p', { class: 'note' }, seedNote),
  );
  const looks = h(
    'details',
    {},
    h('summary', {}, 'Shrimp and stone'),
    h('p', { class: 'note' }, 'These are only drawn, and this browser remembers them.'),
    varietyCards(),
    ...stoneCards(),
  );
  box.append(
    title,
    tanks,
    h('div', { class: 'go' }, start),
    h('div', { class: 'pairing' }, compare, button('Load a save', load, { class: 'soft' })),
    back,
    options,
    looks,
  );

  const update = ({ setup, hasTank }) => {
    write(start, hasTank ? 'Replace your tank' : 'Start');
    reveal(back, hasTank);
    fill(
      tanks,
      setup.scenarios,
      (index) => {
        const { id } = setup.scenarios[index];
        const el = button('', () => act({ do: 'scenario', id }), { class: 'tank' });
        el.dataset.id = id;
        el.append(h('b'), h('span'));
        return el;
      },
      (el, { name, about, selected }) => {
        write(el.firstChild, name);
        write(el.lastChild, about);
        pressed(el, selected);
      },
    );
    for (const { id, label, options, selected } of setup.fields) {
      if (!pickers.has(id)) {
        const made = picker(label, (index) => act({ do: 'pick', field: id, index }));
        made.select.dataset.id = id;
        pickers.set(id, made);
        fields.append(made.el);
      }
      pickers.get(id).set(options, selected ?? -1);
    }
    for (const { id, label, selected } of setup.switches) {
      if (!pickers.has(id)) {
        const made = toggle(label, (on) => act({ do: 'pick', field: id, index: Number(on) }));
        made.input.dataset.id = id;
        pickers.set(id, made);
        switches.append(made.el);
      }
      pickers.get(id).input.checked = selected === 1;
    }
    if (document.activeElement !== seed) seed.value = setup.seed;
  };
  return { update, focus: () => title.focus() };
}
