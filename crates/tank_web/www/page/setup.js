// The first screen: which shrimp, in which tank. Everything else has a default.
import { button, fill, h, mark, picker, pressed, reveal, toggle, write } from './dom.js';
import { shrimpCard, shrimpPicker, stoneCards } from './look.js';

export function setupCard(box, { act, load }) {
  const tanks = h('div', { class: 'tanks', role: 'group', 'aria-label': 'Tank' });
  const title = h('h1', { id: 'setup-title', tabIndex: -1 }, 'Which shrimp?');
  const shrimp = shrimpPicker((id) => act({ do: 'shrimp', id }));
  const who = shrimpCard();
  const wants = h('p', { class: 'wants' });
  // What does not suit the shrimp and the one way to put it right, or what was changed to suit it.
  const reasons = h('ul');
  const fixing = h('p', { class: 'note' });
  const fix = button('', () => act({ do: 'fit' }), { class: 'strong' });
  const unfit = h('b');
  const mismatch = h('div', { class: 'unfit', role: 'status' }, unfit, reasons, fix, fixing);
  const fitted = h('p', { class: 'fitted', role: 'status' });
  const stone = stoneCards();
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
  const plantNote = h('p', { class: 'note', role: 'status', id: 'plant-note' });
  const switches = h('div', { class: 'fields' });
  const pickers = new Map();
  const seedField = h('label', { class: 'field' }, h('span', {}, 'Seed'), seed);
  const seedNote = 'The same seed, choices and timed care replay the same run.';
  const options = h(
    'details',
    {},
    h('summary', {}, 'Size, water and equipment'),
    fields,
    plantNote,
    switches,
    seedField,
    h('p', { class: 'note' }, seedNote),
  );
  const looks = h('details', {}, h('summary', {}, 'Stone'), stone.el);
  // Always in sight, with a word on whether this shrimp suits this tank.
  const verdict = button('', () => (mismatch.hidden ? fitted : mismatch).scrollIntoView({ block: 'center' }), {
    class: 'verdict',
  });
  box.append(
    title,
    shrimp.el,
    who.el,
    wants,
    h('h2', {}, 'Which tank?'),
    tanks,
    mismatch,
    fitted,
    options,
    looks,
    h('div', { class: 'pairing' }, compare, button('Load a save', load, { class: 'soft' })),
    back,
    h('div', { class: 'go' }, verdict, start),
  );

  const update = ({ setup, hasTank, look }) => {
    write(start, hasTank ? 'Replace your tank' : 'Start');
    const { notes, wants: cells } = setup.shrimp;
    shrimp.update(look);
    who.update(look, { notes });
    stone.update(look);
    const ranges = cells.map(({ label, wanted }) => (label === 'Temperature' ? `${wanted} °C` : `${label} ${wanted}`));
    write(wants, `Wants ${ranges.join(' · ')}`);
    const bad = setup.mismatch;
    const tank = setup.scenarios.find(({ selected }) => selected)?.name;
    reveal(mismatch, bad);
    if (bad) {
      write(unfit, `${setup.shrimp.name} will not do well in this water`);
      fill(reasons, bad.reasons, () => h('li'), write);
      reveal(fix, bad.fix);
      reveal(fixing, bad.fix);
      if (bad.fix) {
        write(fix, bad.fix.label);
        write(fixing, `Changes ${bad.fix.changes}. You can also start as it is.`);
      }
    }
    reveal(fitted, setup.changed);
    if (setup.changed) write(fitted, `Changed to suit ${setup.shrimp.name}: ${setup.changed}.`);
    const news = setup.changed ? `Now the ${tank}. See what changed` : `${look.line.name} · ${tank}`;
    write(verdict, bad ? 'This water does not suit it. See why' : news);
    mark(verdict, { 'data-bad': bad ? '' : null });
    verdict.disabled = !bad && !setup.changed;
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
    reveal(plantNote, setup.plant_note);
    if (setup.plant_note) write(plantNote, setup.plant_note);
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
