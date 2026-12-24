// Small helpers that change the page only where something is new, so that a
// button is never replaced between a press and its release.

// Build an element: properties, `on…` listeners, `aria-…`/`data-…` attributes, then children.
export function h(tag, props = {}, ...children) {
  const el = document.createElement(tag);
  for (const [name, value] of Object.entries(props)) {
    if (name.includes('-') || name === 'role' || name === 'for') el.setAttribute(name, value);
    else el[name === 'class' ? 'className' : name] = value;
  }
  el.append(...children);
  return el;
}

export const button = (text, onclick, props = {}) =>
  h('button', { type: 'button', onclick, ...props }, ...(text ? [text] : []));

export function write(el, text) {
  text = String(text ?? '');
  if (el.textContent !== text) el.textContent = text;
}

// Set attributes. Null and undefined remove them.
export function mark(el, attributes) {
  for (const [name, value] of Object.entries(attributes)) {
    if (value === null || value === undefined) el.removeAttribute(name);
    else if (el.getAttribute(name) !== String(value)) el.setAttribute(name, value);
  }
}

export function reveal(el, shown) {
  if (el.hidden === !!shown) el.hidden = !shown;
}

// Keep one child of `box` per item: `make` builds a missing one, `update` fills each in.
export function fill(box, items, make, update) {
  while (box.children.length > items.length) box.lastElementChild.remove();
  items.forEach((item, index) => {
    if (!box.children[index]) box.append(make(index));
    update(box.children[index], item, index);
  });
}

export const pressed = (el, on) => mark(el, { 'aria-pressed': !!on });

export function sideName(name, index) {
  const letter = index === 0 ? 'A' : 'B';
  return name === letter ? name : `${letter} · ${name}`;
}

// A labelled select. `set(options, index)` fills it.
export function picker(label, onpick) {
  const select = h('select', { onchange: () => onpick(select.selectedIndex) });
  const el = h('label', { class: 'field' }, h('span', {}, label), select);
  let shown = '';
  const set = (options, index) => {
    if (options.join('\n') !== shown) {
      shown = options.join('\n');
      select.replaceChildren(...options.map((text) => h('option', {}, text)));
    }
    if (select.selectedIndex !== index) select.selectedIndex = index;
  };
  return { el, select, set };
}

export function toggle(label, onchange) {
  const input = h('input', { type: 'checkbox', role: 'switch', onchange: () => onchange(input.checked) });
  return { el: h('label', { class: 'switch' }, h('span', {}, label), input), input };
}
