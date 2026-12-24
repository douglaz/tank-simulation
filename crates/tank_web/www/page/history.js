// Charts of the past and the event log.
import { button, fill, h, mark, pressed, reveal, sideName, write } from './dom.js';

const NS = 'http://www.w3.org/2000/svg';
const s = (tag, attributes = {}) => {
  const el = document.createElementNS(NS, tag);
  mark(el, attributes);
  return el;
};
const [HEIGHT, LEFT, RIGHT, TOP, BOTTOM] = [176, 40, 10, 10, 22];
const MORE_EVENTS = 100;
const FIRST_EVENTS = 40;

// Round steps that divide a range into two to four parts.
function ticks(low, high) {
  const rough = (high - low) / 3 || 1;
  const power = 10 ** Math.floor(Math.log10(rough));
  const step = [1, 2, 5, 10].map((m) => m * power).find((x) => x >= rough * 0.999);
  const list = [];
  for (let x = Math.ceil(low / step - 1e-9) * step; x <= high + step * 1e-6; x += step) list.push(x);
  return { list, step };
}

const plain = (value) => {
  const size = Math.abs(value);
  const digits = size >= 100 || Number.isInteger(value) ? 0 : size >= 10 ? 1 : size >= 1 ? 2 : 3;
  return value.toFixed(digits).replace('-', '−');
};

const tenth = (day) => String(Number(day.toFixed(1)));

function range(sides, shown) {
  const values = sides.flatMap(({ lines }) => lines.filter((_, line) => shown(line)).flat());
  let [low, high] = [Math.min(...values), Math.max(...values)];
  if (!values.length) [low, high] = [0, 1];
  // Readings that never come near zero, such as pH, get their own range.
  if (low >= 0 && low < high * 0.5) low = 0;
  const least = Math.max(high * 0.04, 1e-3);
  if (high - low < least) [low, high] = [Math.max(0, high - least), high + least];
  const pad = low > 0 ? (high - low) * 0.12 : 0;
  return [low - pad, high + (high - low) * 0.06];
}

export function historyPanel({ charts, refresh }) {
  const hidden = new Set();
  let chart = charts[0].id;
  let events = FIRST_EVENTS;
  let view = null;
  let at = null;
  let atDay = null;

  const choose = h('div', { class: 'chips', role: 'group', 'aria-label': 'Chart' });
  charts.forEach(({ id, title }) =>
    choose.append(
      button(title, () => {
        chart = id;
        at = atDay = null;
        refresh();
      }),
    ),
  );
  const svg = s('svg', { role: 'img', height: HEIGHT, tabindex: 0 });
  const legend = h('div', { class: 'legend' });
  const caption = h('p', { class: 'note' });
  const inspection = h('p', { class: 'unseen', role: 'status' });
  const list = h('ol', { class: 'events' });
  const none = h('p', { class: 'note' }, 'No events yet.');
  const more = button(
    'Show earlier events',
    () => {
      events += MORE_EVENTS;
      refresh();
    },
    { class: 'soft wide' },
  );
  const el = h('div', {}, choose, svg, legend, caption, inspection, h('h3', {}, 'Events'), list, none, more);

  const draw = () => {
    if (!view) return;
    const { sides, series, unit, care, title } = view;
    const width = svg.clientWidth || 340;
    const shown = (line) => !hidden.has(series[line]) || series.length < 2;
    const [low, high] = range(sides, shown);
    const first = Math.min(...sides.map(({ days }) => days[0]));
    const last = Math.max(...sides.map(({ days }) => days.at(-1)), first + 1 / 24);
    const x = (day) => LEFT + ((day - first) / (last - first)) * (width - LEFT - RIGHT);
    const y = (value) => TOP + (1 - (value - low) / (high - low)) * (HEIGHT - TOP - BOTTOM);
    const parts = [];
    const text = (content, attributes) => {
      const el = s('text', attributes);
      el.textContent = content;
      parts.push(el);
    };
    const { list: marks, step } = ticks(low, high);
    const digits = Math.max(0, -Math.floor(Math.log10(step) + 1e-9));
    for (const value of marks) {
      parts.push(s('path', { class: 'grid', d: `M${LEFT} ${y(value)}H${width - RIGHT}` }));
      text(value.toFixed(digits), { x: LEFT - 6, y: y(value) + 4, 'text-anchor': 'end' });
    }
    text(`Day ${tenth(first)}`, { x: LEFT, y: HEIGHT - 4 });
    text(`Day ${tenth(last)}`, { x: width - RIGHT, y: HEIGHT - 4, 'text-anchor': 'end' });
    // Care actions as ticks along the bottom, one row per side.
    care.forEach((days, side) => {
      const top = HEIGHT - BOTTOM - 6 * (2 - side);
      const d = days.map((day) => `M${x(day).toFixed(1)} ${top}v5`).join('');
      if (d) parts.push(s('path', { class: 'care', d, 'data-side': side }));
    });
    sides.forEach(({ days, lines }, side) =>
      lines.forEach((values, line) => {
        if (!shown(line)) return;
        const d = values
          .map((v, i) => `${i ? 'L' : 'M'}${x(days[i]).toFixed(1)} ${y(v).toFixed(1)}`)
          .join('');
        parts.push(s('path', { class: 'line', d, 'data-line': line, 'data-side': side }));
      }),
    );
    // The reading under the pointer, or the latest.
    const day = atDay ?? (at === null ? null : first + ((at - LEFT) / (width - LEFT - RIGHT)) * (last - first));
    const place = sides.map(({ days }) => {
      if (day === null) return days.length - 1;
      let best = 0;
      days.forEach((d, i) => Math.abs(d - day) < Math.abs(days[best] - day) && (best = i));
      return best;
    });
    if (day !== null) {
      const cross = x(Math.min(last, Math.max(first, day))).toFixed(1);
      parts.push(s('path', { class: 'cross', d: `M${cross} ${TOP}V${HEIGHT - BOTTOM}` }));
    }
    sides.forEach(({ days, lines }, side) =>
      lines.forEach((values, line) => {
        const [cx, cy] = [x(days[place[side]]), y(values[place[side]])];
        if (shown(line))
          parts.push(s('circle', { class: 'end', cx, cy, r: 4, 'data-line': line, 'data-side': side }));
      }),
    );
    svg.replaceChildren(...parts);
    mark(svg, { viewBox: `0 0 ${width} ${HEIGHT}` });

    const value = (side, line) => plain(sides[side].lines[line][place[side]]);
    const names = sides.map(({ name }, i) => sides.length > 1 ? sideName(name, i) : name);
    const summary = series.map((name, line) =>
      sides.map((_, i) => `${names[i]} ${name} ${value(i, line)}`.trim()).join(', '),
    );
    const when = day === null ? 'now' : `near day ${tenth(Math.min(last, Math.max(first, day)))}`;
    const reading = `${title} chart, ${when}: ${summary.join('; ')} ${unit}`.trim();
    mark(svg, { 'aria-label': reading });
    write(inspection, atDay === null ? '' : reading);
    fill(
      legend,
      series,
      () => {
        const el = button('', () => {
          const name = el.firstChild.textContent;
          if (!hidden.delete(name)) hidden.add(name);
          draw();
        });
        el.append(h('span'), h('b'));
        return el;
      },
      (el, name, line) => {
        write(el.firstChild, name);
        write(el.lastChild, sides.map((_, side) => value(side, line)).join(' / ') + (unit && ` ${unit}`));
        mark(el, { 'data-line': line });
        pressed(el, shown(line));
        el.disabled = series.length < 2;
      },
    );
    const lines =
      sides.length > 1 ? `${names[0]} solid, ${names[1]} dashed. Ticks mark care. ` : '';
    write(
      caption,
      `${lines}Values are ${when === 'now' ? 'current' : when}. Point or use arrow keys on the chart.`,
    );
  };

  const point = (event) => {
    atDay = null;
    at = event.clientX - svg.getBoundingClientRect().left;
    draw();
  };
  const leave = () => {
    at = null;
    draw();
  };
  svg.addEventListener('pointermove', point);
  svg.addEventListener('pointerdown', point);
  svg.addEventListener('pointerleave', leave);
  svg.addEventListener('pointercancel', leave);
  svg.addEventListener('keydown', (event) => {
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
    event.preventDefault();
    const days = [...new Set(view.sides.flatMap(({ days }) => days))].sort((a, b) => a - b);
    const i = atDay === null ? days.length - 1 : days.findIndex((day) => day >= atDay);
    const next = i + (event.key === 'ArrowLeft' ? -1 : 1);
    atDay = days[Math.min(days.length - 1, Math.max(0, next))];
    at = null;
    draw();
  });
  svg.addEventListener('blur', () => {
    atDay = null;
    draw();
  });
  new ResizeObserver(draw).observe(svg);

  const update = ({ panel }) => {
    view = panel;
    charts.forEach(({ id }, index) => pressed(choose.children[index], id === panel.id));
    draw();
    fill(
      list,
      panel.events,
      () => h('li', {}, h('small'), h('p')),
      (item, { side, clock, severity, text }) => {
        const tags = [clock, side, severity === 'Info' ? '' : severity];
        write(item.firstChild, tags.filter(Boolean).join(' · '));
        write(item.lastChild, text);
        mark(item, { 'data-severity': severity });
      },
    );
    reveal(none, !panel.eventCount);
    reveal(more, panel.eventCount > panel.events.length);
  };
  return { el, update, showing: () => ({ chart, events }) };
}
