// What the side sheet can show, apart from charts and care.
import { button, h, reveal, sideName, toggle, write } from './dom.js';
import { lineCards, plantCards, shrimpCard, stoneCards } from './look.js';
import { readings } from './readings.js';

const names = (view) => view.sides.map(({ name }, index) =>
  view.stage === 'compare' ? sideName(name, index) : name,
);
const heading = (text) => h('h3', {}, text);

export function waterPanel() {
  const rows = readings();
  return { el: rows.el, update: (view) => rows.update(view.panel, names(view)) };
}

export function shrimpPanel({ closeUp, canWatch }) {
  const rows = readings();
  const needs = readings();
  const who = shrimpCard();
  const lines = lineCards();
  const watch = button('Watch one up close', closeUp, { class: 'strong' });
  const about = h('p', { class: 'note' });
  const el = h(
    'div',
    {},
    who.el,
    watch,
    heading('What it wants'),
    needs.el,
    heading('In this tank'),
    rows.el,
    heading('Colour line'),
    about,
    lines.el,
  );
  const update = (view) => {
    const { shrimp } = view.sides[view.side];
    rows.update(view.panel, names(view));
    who.update(view.look, shrimp);
    needs.update(
      shrimp.wants.map((cell) => ({ ...cell, note: `Wants ${cell.wanted}`, cells: [cell] })),
      [''],
    );
    lines.update(view.look);
    write(about, `Only drawn, and remembered by this browser. The tank keeps its species, ${shrimp.name}.`);
    const { adults, sub_adults, juveniles } = view.scene.shrimp;
    watch.disabled = !canWatch() || adults + sub_adults + juveniles === 0;
  };
  return { el, update };
}

export function plantsPanel() {
  const rows = readings();
  const plants = plantCards();
  const stone = stoneCards();
  const el = h(
    'div',
    {},
    rows.el,
    heading('Species in this tank'),
    plants.el,
    heading('Stone'),
    stone.el,
  );
  const update = (view) => {
    rows.update(view.panel, names(view));
    stone.update(view.look);
    plants.update(view.scene.plants.map((plant) => plant.guild), view.look.kind);
  };
  return { el, update };
}

function keepButtons(act) {
  const buttons = [0, 1].map((side) => button('', () => act({ do: 'keep', side }), { class: 'soft' }));
  const el = h('div', { class: 'pairing' }, ...buttons);
  const update = (view) => {
    reveal(el, view.stage === 'compare');
    if (view.stage === 'compare')
      view.sides.forEach(({ name }, side) => write(buttons[side], `Keep ${sideName(name, side)}`));
  };
  return { el, update };
}

const KEEPING = 'Keeping a side ends the comparison and carries on with that tank. Its care rules stop.';

export function summaryPanel({ act, download }) {
  const rows = readings();
  const since = h('p', { class: 'note' });
  const keep = keepButtons(act);
  const files = downloads(download);
  const el = h('div', {}, since, rows.el, heading('Files'), files.el, heading('End the comparison'), keep.el);
  el.append(h('p', { class: 'note' }, KEEPING));
  const update = (view) => {
    if (view.stage !== 'compare') return;
    write(since, `Since the comparison started at ${view.panel.since}.`);
    rows.update(view.panel.rows, names(view));
    files.update(view);
    keep.update(view);
  };
  return { el, update };
}

function downloads(download) {
  const save = button('', () => download(false), { class: 'soft' });
  const csv = button('Download CSV', () => download(true), { class: 'soft' });
  const el = h('div', { class: 'pairing' }, save, csv);
  const update = (view) => {
    const paired = view.stage === 'compare';
    write(save, paired ? 'Download comparison' : 'Download save');
    // Wait for the running sides to share an hour.
    save.disabled = csv.disabled = paired && !view.synchronized;
    reveal(csv, paired);
  };
  return { el, update };
}

export function tankPanel({ act, download, load, reduced, onReduced }) {
  const files = downloads(download);
  const compare = button('Compare from here', () => act({ do: 'compare' }), { class: 'soft' });
  const keep = keepButtons(act);
  const still = toggle('Reduce motion', onReduced);
  still.input.checked = reduced();
  const rows = readings();
  const status = h('p', { class: 'note' });
  const seed = h('p', { class: 'seed' }, 'Seed ', h('b'));
  const described = h('p', { class: 'note' });
  const about = h('p', { class: 'note' });
  const el = h(
    'div',
    {},
    files.el,
    h('div', { class: 'pairing' }, button('Load a save', load, { class: 'soft' }), compare),
    keep.el,
    button('Set up a new tank', () => act({ do: 'new_tank' }), { class: 'soft wide' }),
    about,
    still.el,
    heading('Equipment'),
    status,
    rows.el,
    heading('Replay'),
    seed,
    h('p', { class: 'note' }, 'The same seed, choices and timed care replay the same run.'),
    heading('What the tank shows'),
    described,
  );
  const update = (view) => {
    const paired = view.stage === 'compare';
    files.update(view);
    reveal(compare, !paired);
    keep.update(view);
    write(
      about,
      paired
        ? KEEPING
        : 'The tank lives in this tab: download a save before you close it. ' +
            'Compare runs two copies side by side, so you can try different care.',
    );
    write(status, view.equipment);
    rows.update(view.panel, names(view));
    write(seed.lastChild, view.seed);
    write(described, view.describe);
  };
  return { el, update };
}
