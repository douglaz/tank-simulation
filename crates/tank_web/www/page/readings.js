// Readings: the scale with its good part, and rows for one tank or for two.
import { fill, h, mark, reveal, write } from './dom.js';

const SPOKEN = { watch: ', outside the usual range', act: ', needs care' };
export const spoken = (cell) => `${cell.text}${SPOKEN[cell.grade] ?? ''}`;

const percent = (x) => `${(x * 100).toFixed(1)}%`;

export function band() {
  const good = h('i');
  const now = h('b');
  const el = h('span', { class: 'band', 'aria-hidden': 'true' }, good, now);
  const update = (cell) => {
    reveal(el, cell.good);
    if (!cell.good) return;
    good.style.left = percent(cell.good[0]);
    good.style.right = percent(1 - cell.good[1]);
    now.style.left = percent(Math.min(0.97, Math.max(0.03, cell.at)));
  };
  return { el, update };
}

const withUnit = (unit) => (unit ? ` ${unit}` : '');

// Rows for one tank: label, value, scale and what the reading means.
function single() {
  const el = h('dl', { class: 'rows' });
  const update = (rows) =>
    fill(
      el,
      rows,
      () => {
        const parts = {
          label: h('dt'),
          value: h('dd'),
          unseen: h('span', { class: 'unseen' }),
          band: band(),
        };
        parts.number = h('span');
        parts.note = h('dd', { class: 'note' });
        parts.value.append(parts.number, parts.unseen);
        return Object.assign(h('div', {}, parts.label, parts.value, parts.band.el, parts.note), { parts });
      },
      (row, { label, unit, note, cells: [cell] }) => {
        const { parts } = row;
        write(parts.label, label);
        write(parts.number, cell.text === 'Off' ? cell.text : cell.text + withUnit(unit));
        write(parts.unseen, SPOKEN[cell.grade]);
        mark(row, { 'data-grade': cell.grade });
        parts.band.update(cell);
        write(parts.note, note);
        reveal(parts.note, note);
      },
    );
  return { el, update };
}

// A table for two: each side's value and the difference.
function double() {
  const heads = [h('th', { scope: 'col' }), h('th', { scope: 'col' })];
  const body = h('tbody');
  const top = h('tr', {}, h('th', { scope: 'col' }, 'Reading'), ...heads, h('th', { scope: 'col' }, 'B − A'));
  const el = h('table', { class: 'pairs' }, h('thead', {}, top), body);
  const update = (rows, names) => {
    names.forEach((name, side) => write(heads[side], name));
    fill(
      body,
      rows,
      () => {
        const label = h('th', { scope: 'row' }, h('span'), h('small'));
        return h('tr', {}, label, h('td'), h('td'), h('td'));
      },
      (line, { label, unit, cells, difference }) => {
        const [head, a, b, gap] = line.children;
        write(head.firstChild, label);
        write(head.lastChild, unit);
        [a, b].forEach((el, side) => {
          write(el, cells[side].text);
          mark(el, { 'data-grade': cells[side].grade, 'aria-label': spoken(cells[side]) });
        });
        write(gap, difference);
      },
    );
  };
  return { el, update };
}

export function readings() {
  const [one, two] = [single(), double()];
  const el = h('div', {}, one.el, two.el);
  const update = (rows, names) => {
    const paired = names.length > 1;
    reveal(one.el, !paired);
    reveal(two.el, paired);
    if (paired) two.update(rows, names);
    else one.update(rows);
  };
  return { el, update };
}
