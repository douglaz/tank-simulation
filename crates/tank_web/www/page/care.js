// The full care form: any action once, and in a comparison also on a schedule.
import { button, fill, h, picker, pressed, reveal, toggle, write } from './dom.js';

const CALM = 'A gentle flow leaves the surface calm, and a film can gather on it. Strong flow or air breaks it up.';

export function carePanel({ catalog, act, tap, side }) {
  let view = null;
  // The rule being edited, by its place in the side's list.
  let editing = null;
  let shownSide = null;

  const kind = picker('Action', (index) => pick(index));
  const value = h('input', { type: 'text', inputMode: 'decimal', autocomplete: 'off', id: 'care-value' });
  const caption = h('span');
  const range = h('small', { id: 'care-range' });
  value.setAttribute('aria-describedby', 'care-range');
  const amount = h('label', { class: 'field' }, caption, value, range);
  const source = picker('Source water', (index) => {
    form.source = view.sources[index].id;
    act({ do: 'source', side: side(), id: form.source });
  });
  const enabled = toggle('Air pump on', () => (switched = true));
  const pane = picker('Pane', () => {});
  const part = picker('Part of the pane', () => {});
  const form = { source: '' };
  // The person has changed the value or the switch, which then stays as it is. Else both follow the tank.
  let typed = false;
  let switched = false;
  value.addEventListener('input', () => {
    typed = true;
    // Who gives the pump a strength wants it on, unless the switch says what the person or a rule has set.
    if (switched || editing !== null || !catalog.care[kind.select.selectedIndex].switch) return;
    switched = enabled.input.checked = true;
  });

  // One tap sets the flow. The same again within the hour takes it back, and the flow that is set needs none.
  const flows = catalog.flows.map((name, index) =>
    button(name, () => {
      const { on, waits } = flowsOf(view)[index];
      if (waits || !on) tap(index);
    }),
  );
  const flowsOf = ({ quick }) => quick.slice(-catalog.flows.length);
  const calm = h('p', { class: 'note' });
  const flow = h(
    'fieldset',
    {},
    h('legend', {}, 'Filter flow'),
    h('div', { class: 'chips' }, ...flows),
    calm,
  );

  const pick = (index) => {
    const { field, range: hint } = catalog.care[index];
    kind.set(
      catalog.care.map(({ label }) => label),
      index,
    );
    write(caption, field);
    write(range, hint);
    typed = switched = false;
    suit();
    pane.set(catalog.panes, 0);
    part.set(catalog.parts, 0);
    draw();
  };
  const suit = () => {
    const now = view?.opening[kind.select.selectedIndex] ?? '';
    if (!typed && value.value !== now) value.value = now;
    if (!switched) enabled.input.checked = !!view?.air;
  };
  const read = () => ({
    kind: kind.select.selectedIndex,
    value: value.value,
    source: form.source,
    enabled: enabled.input.checked,
    pane: pane.select.selectedIndex,
    part: part.select.selectedIndex,
  });

  const queue = h('button', { type: 'submit', class: 'strong' }, 'Queue for next hour');
  const every = h('input', { type: 'number', min: 1, max: 365, value: 7, inputMode: 'numeric' });
  const at = h('input', { type: 'number', min: 0, max: 23, value: 0, inputMode: 'numeric' });
  const add = button('', () => {
    const rule = { side: side(), index: editing, form: read(), every: every.value, at: at.value };
    // A rule that was refused stays in the form.
    if (act({ do: 'rule', ...rule }).ok) stop();
  });
  add.className = 'soft';
  const cancel = button('Cancel edit', () => stop(), { class: 'soft' });
  const plan = h(
    'fieldset',
    {},
    h('legend', {}, 'Or repeat it'),
    h(
      'div',
      { class: 'pairing' },
      h('label', { class: 'field' }, h('span', {}, 'Every … days (1–365)'), every),
      h('label', { class: 'field' }, h('span', {}, 'At hour (0–23)'), at),
    ),
    h('div', { class: 'pairing' }, add, cancel),
  );
  const rename = h('input', { type: 'text', maxLength: catalog.nameChars, autocomplete: 'off' });
  rename.addEventListener('change', () => act({ do: 'rename', side: side(), name: rename.value }));
  const name = h('label', { class: 'field' }, h('span', {}, `Name of this side`), rename);

  const waiting = h('ul', { class: 'plain' });
  const nothing = h('p', { class: 'note' }, 'Nothing is waiting. The tank shows care at once, and its readings follow on the hour.');
  const rules = h('ol', { class: 'rules' });
  const noRules = h('p', { class: 'note' }, 'No rules yet. A rule repeats one action on this side only.');
  const ruleBox = h('div', {}, h('h3', {}, 'Rules'), rules, noRules);
  const el = h(
    'form',
    { onsubmit: submit, noValidate: true },
    name,
    flow,
    kind.el,
    amount,
    source.el,
    enabled.el,
    pane.el,
    part.el,
    queue,
    plan,
    h('h3', {}, 'Waiting for the hour'),
    waiting,
    nothing,
    ruleBox,
  );

  function submit(event) {
    event.preventDefault();
    const { ok } = act({ do: 'care', side: side(), form: read(), index: editing });
    // A setting that was queued is the tank's own now, and follows it again.
    const index = kind.select.selectedIndex;
    if (!ok || editing !== null || !(catalog.care[index].switch || Number(value.value) === Number(view.opening[index]))) return;
    typed = switched = false;
    draw();
  }
  function stop() {
    leave();
    draw();
  }
  // The values of a rule go with it.
  function leave() {
    if (editing !== null) typed = switched = false;
    editing = null;
  }
  // What was typed, and a rule under edit, go with the tank that they were for.
  function reset(gone) {
    if (!gone) return;
    leave();
    typed = switched = false;
  }
  function edit(index) {
    const rule = view.panel[index];
    pick(rule.form.kind);
    editing = index;
    value.value = rule.form.value;
    if (rule.form.source) form.source = rule.form.source;
    enabled.input.checked = rule.form.enabled;
    pane.select.selectedIndex = rule.form.pane;
    // A rule from a file may clean cells that have no name. They stay unless a part is chosen.
    part.set(rule.form.part < catalog.parts.length ? catalog.parts : [...catalog.parts, 'As rubbed'], rule.form.part);
    every.value = rule.every;
    at.value = rule.at;
    draw();
    value.focus();
  }

  function draw() {
    const chosen = catalog.care[kind.select.selectedIndex];
    if (editing === null) suit();
    if (editing === null) part.set(catalog.parts, part.select.selectedIndex % catalog.parts.length);
    reveal(source.el, chosen.source);
    reveal(enabled.el, chosen.switch);
    reveal(pane.el, chosen.glass);
    reveal(part.el, chosen.glass);
    write(add, editing === null ? 'Add rule' : `Update rule ${editing + 1}`);
    reveal(cancel, editing !== null);
    if (!view) return;
    add.disabled = editing === null && view.panel?.length >= catalog.maxRules;
    source.set(
      view.sources.map(({ name }) => name),
      Math.max(
        0,
        view.sources.findIndex(({ id }) => id === form.source),
      ),
    );
  }

  const update = (next) => {
    const paired = next.stage === 'compare';
    if (shownSide !== next.side || !paired) leave();
    shownSide = next.side;
    view = next;
    if (editing !== null && editing >= view.panel.length) leave();
    if (editing === null) form.source = view.source;
    for (const part of [name, plan, ruleBox]) reveal(part, paired);
    const taps = flowsOf(view);
    reveal(flow, taps[0].available);
    taps.forEach(({ on }, index) => pressed(flows[index], on));
    // A file, a rule or the form may set a flow that no button has.
    const other = taps.some(({ on }) => on) ? '' : `Now ${Number((view.turnovers ?? 0).toFixed(1))} tank volumes an hour. `;
    write(calm, taps.some(({ waits }) => waits) ? 'From the next hour. Tap it again to undo.' : other + CALM);
    if (document.activeElement !== rename) rename.value = view.sides[view.side].name;
    draw();
    fill(
      waiting,
      view.queued,
      () => h('li'),
      (item, text) => write(item, text),
    );
    reveal(nothing, !view.queued.length);
    if (!paired) return;
    fill(
      rules,
      view.panel,
      (index) => {
        const remove = button('Remove', () => {
          stop();
          act({ do: 'remove_rule', side: side(), index });
        });
        return h(
          'li',
          {},
          h('span'),
          button('Edit', () => edit(index)),
          remove,
        );
      },
      (item, { text }, index) => {
        write(item.firstChild, text);
        item.children[1].setAttribute('aria-label', `Edit rule ${index + 1}`);
        item.children[2].setAttribute('aria-label', `Remove rule ${index + 1}`);
      },
    );
    reveal(noRules, !view.panel.length);
  };
  pick(0);
  return { el, update, reset };
}
