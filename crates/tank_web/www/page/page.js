// The page around the tank: the engine's clock, the controls and what is open.
import { button, fill, h, mark, pressed, reveal, sideName, write } from './dom.js';
import { carePanel } from './care.js';
import { gestures } from './gestures.js';
import { historyPanel } from './history.js';
import { lookOf, onLook } from './look.js';
import { plantsPanel, shrimpPanel, summaryPanel, tankPanel, waterPanel } from './panels.js';
import { band, spoken } from './readings.js';
import { setupCard } from './setup.js';

const $ = (id) => document.getElementById(id);
// Text that changes faster than this cannot be read.
const TEXT_MS = 120;
const NOTICE_MS = 4500;
const MESSAGE_MS = 6000;
// About three times what the words on an empty shell take to read.
const TOLD_MS = 30000;
// Hours pass too fast to follow day and night from this speed on.
const [HOUR, DAY] = [3600, 86400];
// Up to this width the sheet covers the controls or rises from the bottom.
const NARROW = 980;

const icon = (paths, width = 24) => `<svg viewBox="0 0 ${width} 24" aria-hidden="true">${paths}</svg>`;
const MENU = icon('<path d="M5 7h14M5 12h14M5 17h14"/>');
// The signs of cassette and music players.
const PAUSE = icon('<path d="M2 4h5v16H2zM11 4h5v16h-5z"/>', 18);
const SKIP = icon('<path d="M2 4l12 8-12 8zM16 4h3v16h-3z"/>', 21);
const forward = (n) =>
  icon(Array.from({ length: n }, (_, i) => `<path d="M${2 + i * 11} 4l11 8-11 8z"/>`).join(''), 4 + n * 11);
const DOCK = [
  [
    'Feed',
    '<path d="M7 4h10l-1.5 5h-7z"/><path d="M9 13v.01M13 12.500v.01M15.500 15v.01M11 16.500v.01M8 19v.01M13.500 20v.01" stroke-width="2.400"/>',
  ],
  [
    'Shrimp',
    '<path d="M19 6.500c-6-2.600-12.600.4-13.400 6.200-.4 3 1.400 5.300 4.400 5.800"/><path d="M19 6.500c1 2.600-.5 4.800-3.200 5.200-2.700.4-4.300 1.500-4.200 3.600"/><path d="M10 18.500l-3.500 1.800M10 18.500l-1.200 3M19 6.500l2.500-3M19 6.500l3 .3M14 12.200l1 2.800M11.800 13.800l1.600 2.700"/>',
  ],
  ['Light', '<path d="M4 6h16v3H4z"/><path d="M7 13l-1.500 6M12 13v7M17 13l1.500 6"/>'],
  [
    'Water',
    '<path d="M12 3.500c3.500 4.300 5.700 7.300 5.700 10.300a5.700 5.700 0 0 1-11.400 0c0-3 2.200-6 5.700-10.300z"/><path d="M9.300 14.500a2.800 2.800 0 0 0 2.300 2.600"/>',
  ],
  [
    'Air',
    '<circle cx="9" cy="17" r="3"/><circle cx="15.500" cy="11" r="2.300"/><circle cx="10" cy="6" r="1.700"/>',
  ],
  [
    'Glass',
    '<path d="M4 4h11v16H4z"/><path d="M7 8l3-1M7 12l2-.7"/><path d="M20.500 6v14M12.500 11.500h6v5h-6z" fill="#141918"/>',
  ],
  [
    'Details',
    '<path d="M5 7h14M5 12h14M5 17h14"/><circle cx="9" cy="7" r="1.800" fill="#141918"/><circle cx="15" cy="12" r="1.800" fill="#141918"/><circle cx="8" cy="17" r="1.800" fill="#141918"/>',
  ],
];
// Of `view.quick`, the taps with a button of their own. Those for the panes and the filter follow.
const TAPS = 5;
const TICK = icon('<path d="M5 12.500l4.500 4.500L19 7.500"/>');
const UNDO = icon('<path d="M9 5L4.500 9.500 9 14"/><path d="M5 9.500h9a5 5 0 0 1 0 10h-3"/>');
const RUBBING = 'Rub the glass. Two fingers, or one beside it, move the view.';
const STOPPED = 'The drawing has stopped. The simulation carries on.';
const TABS = [
  ['compare', 'Summary'],
  ['water', 'Water'],
  ['shrimp', 'Shrimp'],
  ['plants', 'Plants'],
  ['history', 'History'],
  ['care', 'Care'],
];

// `drawing` gives the class of the view and the first view, or why there is none.
export function start(Bridge, seed, quality, drawing, report) {
  const catalog = JSON.parse(Bridge.catalog());
  const bridge = new Bridge(String(seed));
  const motion = matchMedia('(prefers-reduced-motion: reduce)');
  const fullSheet = matchMedia('(max-width: 19.9em), (max-height: 20.5em)');
  let reduced = motion.matches;
  let view = null;
  let side = 0;
  let open = null;
  let lastTab = 'water';
  let opener = null;
  // Names the tank on screen, so that another one appears at once instead of growing out of it.
  let session = 0;
  let tank = null;
  let letGo = () => {};
  let frames = 0;

  // --- commands -------------------------------------------------------------

  // The tank just started, so its lamp comes on instead of being on.
  let dawn = false;
  const NEW_TANK = ['start', 'compare'];
  // These draw another tank, or another page, while the one that runs lives on.
  const SAME_TANK = ['shrimp', 'fit', 'scenario', 'pick', 'seed', 'new_tank', 'back', 'keep'];

  // Send a command. Returns what it told the user, if anything.
  function act(command) {
    const stage = view?.stage;
    // A comparison that starts from the tank in view, or ends with it, draws the same shrimp.
    const stays = (stage === 'tank' && command.do === 'compare') || (command.do === 'keep' && command.side === side);
    bridge.run(JSON.stringify({ do: 'dismiss' }));
    bridge.run(JSON.stringify(command));
    dawn = command.do === 'start';
    refresh(true, [...NEW_TANK, ...SAME_TANK].includes(command.do), SAME_TANK.includes(command.do), stays);
    if (view.stage !== stage) entered(stage);
    return view.message ?? { ok: true };
  }

  // Another screen: put the keyboard where its work starts.
  function entered(before) {
    if (view.stage !== 'compare' && lastTab === 'compare') lastTab = 'water';
    choosePane(false);
    if (view.stage === 'setup') {
      close();
      setup.focus();
    } else if (view.stage === 'compare' && innerWidth > NARROW) show('care');
    else if (before === 'setup') $('play').focus();
    else if (open === 'compare') show('water');
    else if (open && (document.activeElement === document.body || !document.activeElement?.checkVisibility()))
      $('sheet-title').focus();
    follow(false);
  }

  function download(csv) {
    const text = bridge.file(csv);
    refresh();
    if (text === undefined) return;
    const name = csv
      ? 'tank-comparison.csv'
      : view.stage === 'compare'
        ? 'tank-comparison.json'
        : 'tank-save.json';
    const url = URL.createObjectURL(new Blob([text], { type: csv ? 'text/csv' : 'application/json' }));
    h('a', { href: url, download: name }).click();
    act({ do: 'downloaded' });
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }

  // A ready file waits for a control click already in progress. The click
  // can then supersede the file before it replaces the tank.
  let pressing;
  function endPress(press) {
    clearTimeout(press.timer);
    if (pressing === press) pressing = null;
    press.release();
  }
  addEventListener('pointerdown', (event) => {
    const tankTouch = event.pointerType === 'touch' && event.target === $('tank');
    if (tankTouch && pressing?.touches) {
      pressing.touches.add(event.pointerId);
      return;
    }
    if (!event.isPrimary || event.button !== 0 || pressing?.touches) return;
    if (pressing) endPress(pressing);
    const press = { id: event.pointerId };
    press.done = new Promise((resolve) => { press.release = resolve; });
    if (tankTouch) press.touches = new Set([event.pointerId]);
    else press.timer = setTimeout(() => endPress(press), 1000);
    pressing = press;
  }, true);
  addEventListener('pointercancel', (event) => {
    if (!pressing?.touches && pressing?.id === event.pointerId) endPress(pressing);
  }, true);
  // Let the canvas finish the gesture before a ready file can replace the tank.
  const lift = ({ pointerId }) => {
    const press = pressing;
    if (press?.touches?.delete(pointerId) && !press.touches.size) endPress(press);
  };
  addEventListener('pointerup', lift);
  addEventListener('pointercancel', lift);
  addEventListener('lostpointercapture', lift);
  addEventListener('click', () => {
    const press = pressing;
    if (press && !press.touches) setTimeout(() => endPress(press), 0);
  }, true);

  const load = () => $('file').click();
  $('file').addEventListener('change', async ({ target }) => {
    const [file] = target.files;
    if (!file) return;
    // Clear this selection now. An older read must not clear a newer selection.
    target.value = '';
    const token = bridge.begin_load(file.size);
    if (token === undefined) {
      refresh();
      return;
    }
    const contents = await file.arrayBuffer().then(
      (bytes) => new Uint8Array(bytes),
      (error) => `Could not read the file. ${error.message}`,
    );
    while (pressing) await pressing.done;
    const loaded = typeof contents === 'string'
      ? bridge.fail_load(token, contents)
      : bridge.finish_load(token, contents);
    if (loaded === undefined) return;
    const stage = view.stage;
    if (loaded) side = 0;
    refresh(true, loaded);
    if (view.stage !== stage) entered(stage);
  });

  // --- what is on screen ----------------------------------------------------

  const { closeUp, canWatch } = {
    canWatch: () => !!tank,
    closeUp: () => {
      if (innerWidth <= NARROW) close();
      follow(true);
    },
  };
  const setup = setupCard($('setup'), { act, load });
  const context = { act, download, load, closeUp, canWatch };
  const panels = {
    water: waterPanel(),
    shrimp: shrimpPanel(context),
    plants: plantsPanel(),
    history: historyPanel({ charts: catalog.charts, refresh: () => refresh() }),
    care: carePanel({ catalog, act, tap: (flow) => quick(TAPS + catalog.panes.length + flow), side: () => side }),
    compare: summaryPanel(context),
    tank: tankPanel({ ...context, reduced: () => reduced, onReduced: setReduced }),
  };

  function setReduced(on) {
    reduced = on;
    document.body.classList.toggle('still', on);
    panels.tank.el.querySelector('[role=switch]').checked = on;
    if (view) refresh();
  }
  motion.addEventListener('change', () => setReduced(motion.matches));
  document.body.classList.toggle('still', reduced);

  // The hint about speed stays until this browser's first press of a speed button.
  const HINT = 'tank-speed-known';
  let hinting = true;
  try {
    hinting = !localStorage.getItem(HINT);
  } catch {
    /* Without storage it comes back after a reload. */
  }
  $('hint').innerHTML = `Time runs as in life. To speed it up, press <b>${forward(2)} ${catalog.speeds[1].label}</b>.`;
  function speed(rate) {
    if (hinting) {
      hinting = false;
      try {
        localStorage.setItem(HINT, 'yes');
      } catch {
        /* As above. */
      }
    }
    act({ do: 'speed', rate });
  }

  // A sign with its caption below.
  const player = (box, sign, { label, name }, onclick, props) => {
    const el = button('', onclick, { title: name, 'aria-label': name, ...props });
    el.innerHTML = sign;
    el.append(h('span', {}, label));
    $(box).append(el);
  };
  player('run', PAUSE, { label: 'Pause', name: 'Pause' }, () => act({ do: 'pause' }), { id: 'pause' });
  catalog.speeds.forEach((item, index) => {
    const { rate } = item;
    const props = index ? {} : { id: 'play' };
    player('run', forward(index + 1), item, () => speed(rate), { value: rate, ...props });
  });
  for (const item of catalog.steps) player('steps', SKIP, item, () => act({ do: 'step', hours: item.hours }));
  DOCK.forEach(([name, paths], index) => {
    const el = button('', () => (index < TAPS ? quick(index) : index === TAPS ? choosePane(true) : open ? close() : show(lastTab)));
    el.innerHTML = icon(paths);
    el.append(h('span', {}, name));
    $('care').append(el);
  });
  const glass = $('care').children[TAPS];
  mark(glass, { 'aria-label': 'Clean glass', title: 'Clean glass', 'aria-expanded': false });
  catalog.panes.forEach((name, index) => {
    $('panes').append(button('', () => quick(TAPS + index)));
    $('panes').lastElementChild.append(h('b', {}, name), h('span'));
  });
  const done = () => {
    const el = button('', () => choosePane(false));
    el.innerHTML = TICK;
    el.append(h('span', {}, 'Done'));
    return el;
  };
  $('panes').append(done());
  // What the pane buttons clean, one of the catalog's parts, or after them rubbing by hand.
  let part = 0;
  const RUB = catalog.parts.length;
  [...catalog.parts, 'Rub'].forEach((name, index) => $('parts').append(button(name, () => choosePart(index))));
  const undo = button('', () => {
    letGo();
    act({ do: 'unrub', side, pane: 0 });
    again = false;
  });
  undo.innerHTML = UNDO;
  undo.append(h('span', {}, 'Undo'));
  $('rub').append(undo, done());

  function choosePart(index) {
    const rubbed = document.body.classList.contains('rubbing');
    part = index;
    again = false;
    const on = !$('parts').hidden;
    const rubbing = on && part === RUB;
    const held = $('dock').contains(document.activeElement);
    document.body.classList.toggle('glass', on);
    document.body.classList.toggle('rubbing', rubbing);
    if (rubbed && !rubbing) letGo();
    // Beside a shrimp the view stays with it, so that nothing else could move it.
    if (rubbing && tank?.followed) {
      follow(false);
      tank.home();
    }
    reveal($('rub'), rubbing);
    reveal($('panes'), on && !rubbing);
    write($('rub').firstElementChild, rubbing ? RUBBING : '');
    if (held && rubbing) $('rub').lastElementChild.focus();
    refresh();
    fit();
  }

  // Whether the next stroke goes on with the rubbing before, which is one care action.
  let again = false;
  // Whether the engine's answer to a stroke is still to be read.
  let stroke = false;
  function rubGlass(from, to) {
    const cells = tank?.rub(from, to);
    wake();
    if (!cells) return;
    bridge.run(JSON.stringify({ do: 'rub', side, pane: 0, cells, again }));
    again = stroke = true;
    // The picture is ahead. The words and the shrimp follow with the next readable refresh, and so does the glass as it
    // was if the engine refused the stroke.
    [drawnKey, textDue] = ['', true];
  }

  // The panes take the place of the care buttons, so that they cover no more of the tank.
  function choosePane(on) {
    if ($('parts').hidden === !on) return;
    const held = $('dock').contains(document.activeElement) || $('parts').contains(document.activeElement);
    reveal($('parts'), on);
    reveal($('care'), !on);
    choosePart(0);
    if (held) (on ? $('panes').firstElementChild : glass).focus();
    fit();
  }
  $('menu-top').innerHTML = MENU;
  for (const el of document.querySelectorAll('[data-open]'))
    el.addEventListener('click', () => (open === el.dataset.open ? close() : show(el.dataset.open)));
  $('contrast').addEventListener('click', () =>
    view.stage === 'compare' ? show('compare') : act({ do: 'compare' }),
  );
  $('shut').addEventListener('click', () => close());
  $('whole').addEventListener('click', () => {
    follow(false);
    $('tank').focus();
  });
  const messageBox = $('message');
  let messageOpener;
  messageBox.addEventListener('focusin', (event) => {
    if (!messageBox.contains(event.relatedTarget)) messageOpener = event.relatedTarget;
  });
  messageBox.lastElementChild.addEventListener('click', () => act({ do: 'dismiss' }));

  let noticeUntil = 0;
  let noticeTimer = 0;
  function quick(index) {
    act({ do: 'quick', side, index, part: part % RUB });
    tell();
  }

  function tell() {
    noticeUntil = performance.now() + NOTICE_MS;
    toast();
    clearTimeout(noticeTimer);
    noticeTimer = setTimeout(toast, NOTICE_MS + 50);
  }

  function show(panel) {
    if (!open) opener = document.activeElement;
    open = panel;
    if (panel !== 'tank') lastTab = panel;
    const { el } = panels[panel];
    if ($('panel').firstChild !== el) {
      $('panel').replaceChildren(el);
      $('sheet').scrollTop = 0;
    }
    reveal($('sheet'), true);
    document.body.classList.add('sheet');
    refresh();
    fit();
    $('sheet-title').focus({ preventScroll: true });
  }

  function close() {
    if (!open) return;
    open = null;
    reveal($('sheet'), false);
    document.body.classList.remove('sheet');
    refresh();
    if (opener?.isConnected && opener.checkVisibility({ visibilityProperty: true }))
      opener.focus({ preventScroll: true });
  }

  function choose(next) {
    if (next === side) return;
    letGo();
    side = next;
    again = false;
    refresh();
  }

  addEventListener('keydown', (event) => {
    if (event.key === 'Escape') {
      if (!$('parts').hidden && (!open || $('bottom').contains(document.activeElement))) choosePane(false);
      else if (open) close();
      else follow(false);
    }
    // Space on the player button in force has nothing else to do.
    const free =
      [document.body, $('tank'), $('sheet-title')].includes(event.target) ||
      event.target.matches('#run [aria-pressed=true]');
    if (event.key !== ' ' || !free || view.stage === 'setup') return;
    event.preventDefault();
    if (event.repeat) return;
    spaced = true;
    act({ do: view.running ? 'pause' : 'play' });
  });
  // Some browsers press the focused button when Space comes up.
  let spaced = false;
  addEventListener('keyup', (event) => {
    if (event.key === ' ' && spaced) event.preventDefault();
    spaced = false;
  });

  // --- drawing the page from the engine's view ------------------------------

  let textAt = 0;
  let textDue = false;

  // `replace` when another tank is drawn, `same` when the one that ran lives on, and `stays` when it is still in view.
  function refresh(text = true, replace = false, same = false, stays = false) {
    // Only readable refreshes need the open panel's rows.
    const panel = (text && open) || '';
    view = JSON.parse(bridge.view(JSON.stringify({ ...panels.history.showing(), panel, side, part: part % RUB })));
    if (replace && view.message?.ok !== false) {
      session++;
      panels.care.reset(!same);
    }
    const setting = view.stage === 'setup';
    if (!setting) side = view.side;
    if (stays && view.message?.ok !== false) tank?.rename(drawnAs());
    view.look = lookOf((setting ? view.setup : view.sides[side]).shrimp.id, view.scene.rocky);
    drawTank();
    if (text) {
      textAt = performance.now();
      textDue = false;
      if (document.body.dataset.stage !== view.stage) document.body.dataset.stage = view.stage;
      write($('describe'), view.describe);
      write($('flat').firstElementChild, tank ? '' : `${flatText} ${view.describe}`);
      drawMessage();
      reveal($('setup'), setting);
      reveal($('top'), !setting);
      reveal($('bottom'), !setting);
      if (setting) setup.update(view);
      else drawControls();
      fit();
    } else textDue = true;
    wake();
  }

  // The clock runs on between the engine's hours, which `view` follows.
  let clockAt = 0;
  function drawClock() {
    clockAt = performance.now();
    const at = bridge.clock(side);
    const two = (n) => String(Math.floor(n)).padStart(2, '0');
    const [day, hour] = [`Day ${Math.floor(at / DAY)}`, two((at % DAY) / HOUR)];
    const time = `${hour}:${two((at % HOUR) / 60)}`;
    write($('date'), day);
    write($('time').firstChild, time);
    write($('time').lastChild, view.speed < 60 ? `:${two(at % 60)}` : '');
    // A tab's name need not count minutes that nobody can read.
    const title = `${day} · ${view.playing && view.speed >= HOUR ? `${hour}:00` : time} · Tank Simulation`;
    if (document.title !== title) document.title = title;
    const [lit, hand] = $('day').children;
    reveal(lit, view.lit);
    if (view.lit) {
      lit.style.left = `${(view.lit[0] / 24) * 100}%`;
      lit.style.right = `${100 - (view.lit[1] / 24) * 100}%`;
    }
    hand.style.left = `${(((at % DAY) / DAY) * 100).toFixed(2)}%`;
    const [on, off] = (view.lit ?? []).map((h) => Math.round(h * 60)).map((m) => `${two(m / 60)}:${two(m % 60)}`);
    const light = view.lit ? `Light from ${on} to ${off}` : 'Light off all day';
    mark($('day'), { role: 'img', 'aria-label': `${light}, now ${time}` });
  }

  // The line on the first empty shell in a tank stays long enough to read, and does not come back.
  let news = {};
  function toldNow() {
    const now = performance.now();
    if (news.in !== session) {
      news = { in: session, until: now + TOLD_MS };
      setTimeout(refresh, TOLD_MS + 50);
    }
    return now < news.until;
  }

  function drawControls() {
    const { sides, scene, playing, stepping, stage, speed } = view;
    const paired = stage === 'compare';
    const now = sides[side];
    drawClock();
    const [title, detail] = now.stopped ? [`Stopped at ${now.hour}.`, now.stopped] : [now.title, now.detail];
    write($('say').firstElementChild, title);
    write($('say').lastElementChild, now.shell && !now.stopped && toldNow() ? `${detail} ${now.shell}`.trim() : detail);
    announce('state', title);
    const { hidden } = scene.shrimp;
    write($('more'), `${hidden} more shrimp live here`);
    reveal($('more'), hidden > 0);

    mark($('vitals'), { 'data-paired': paired || null });
    if (paired) drawPair(sides);
    else drawVitals(now.vitals);

    // While hours are skipped, Pause stops them.
    const doing = stepping ? `Stop. ${view.status}` : 'Pause';
    mark($('pause'), { 'aria-label': doing, title: doing });
    write($('pause').lastChild, stepping ? 'Stop' : 'Pause');
    for (const el of $('run').children)
      pressed(el, el.id === 'pause' ? !view.running : playing && Number(el.value) === speed);
    // It is true only while time runs.
    const hint = hinting && playing;
    reveal($('hint'), hint);
    mark($('run'), { 'aria-describedby': hint ? 'hint' : null });
    reveal($('steps'), !playing && $('parts').hidden);
    for (const el of $('steps').children) el.disabled = stepping;

    view.quick.slice(0, TAPS).forEach(({ label, available, on }, index) => {
      const el = $('care').children[index];
      el.disabled = !available;
      const name = on === null ? label : DOCK[index][0];
      mark(el, { 'aria-label': name, title: label, 'aria-pressed': on === null ? null : on });
    });
    const [first, ...others] = scene.glass;
    view.quick.slice(TAPS, TAPS + catalog.panes.length).forEach(({ label, on }, index) => {
      const el = $('panes').children[index];
      const all = others.every((words) => words === first) ? first : 'mixed';
      const words = scene.glass[index] ?? all;
      write(el.lastChild, words);
      mark(el, { 'aria-label': `${catalog.panes[index]}, ${words}`, title: label, 'aria-pressed': on });
    });
    [...$('parts').children].forEach((el, index) => pressed(el, index === part));
    undo.disabled = !view.rubbed[0];
    mark($('care').lastElementChild, { 'aria-expanded': !!open });
    write($('contrast'), paired ? 'Summary' : 'Compare');
    for (const el of document.querySelectorAll('[data-open]')) mark(el, { 'aria-expanded': open === 'tank' });
    // The picture shows a stroke that was taken. One that was refused needs a word.
    if (stroke && view.notice?.ok === false) tell();
    else toast();
    stroke = false;
    if (open) drawSheet(paired);
  }

  function drawVitals(vitals) {
    const box = $('vitals');
    if (box.dataset.shape !== 'one') {
      box.dataset.shape = 'one';
      box.replaceChildren();
    }
    fill(
      box,
      vitals,
      () => {
        const el = button('', () => show('water'));
        el.band = band();
        el.append(h('span'), h('strong', {}, h('b'), h('small')), el.band.el);
        return el;
      },
      (el, cell) => {
        write(el.children[0], cell.label);
        write(el.children[1].firstChild, cell.text + (cell.unit === '°C' ? '°' : ''));
        write(el.children[1].lastChild, cell.unit === '°C' ? '' : cell.unit);
        el.band.update(cell);
        mark(el, { 'data-grade': cell.grade, 'aria-label': `${cell.label} ${spoken(cell)} ${cell.unit}` });
      },
    );
  }

  // Both sides at once: each row shows its tank when pressed.
  function drawPair(sides) {
    const box = $('vitals');
    if (box.dataset.shape !== 'two') {
      box.dataset.shape = 'two';
      const heads = sides[0].vitals.map(({ label }) => h('span', {}, label));
      box.replaceChildren(h('div', { class: 'heads', 'aria-hidden': 'true' }, h('span'), ...heads));
      for (const index of [0, 1]) {
        const cells = sides[0].vitals.map(() => h('strong'));
        box.append(button('', () => choose(index), { class: 'side' }));
        box.lastElementChild.append(h('b'), ...cells);
      }
    }
    sides.forEach(({ name, title, vitals, stopped }, index) => {
      const row = box.children[index + 1];
      write(row.firstChild, sideName(name, index));
      vitals.forEach((cell, i) => {
        write(row.children[i + 1], cell.text);
        mark(row.children[i + 1], { 'data-grade': cell.grade });
      });
      pressed(row, index === side);
      const values = vitals.map((cell) => `${cell.label} ${spoken(cell)} ${cell.unit}`.trim()).join(', ');
      mark(row, { 'aria-label': `Show ${sideName(name, index)}. ${stopped ? 'Stopped.' : title} ${values}` });
    });
  }

  function drawSheet(paired) {
    const tabs = TABS.filter(([id]) => paired || id !== 'compare');
    const menu = open === 'tank';
    write($('sheet-title'), menu ? 'Tank' : tabs.find(([id]) => id === open)?.[1]);
    reveal($('tabs'), !menu);
    fill(
      $('tabs'),
      tabs,
      () => button('', ({ currentTarget }) => show(currentTarget.value)),
      (el, [id, label]) => {
        el.value = id;
        write(el, label);
        pressed(el, id === open);
      },
    );
    reveal($('pair'), paired);
    if (paired)
      fill(
        $('pair'),
        view.sides,
        (index) => button('', () => choose(index)),
        (el, { name }, index) => {
          write(el, sideName(name, index));
          pressed(el, index === side);
        },
      );
    panels[open].update(view);
  }

  let messageTimer = 0;
  let told = '';
  function drawMessage() {
    const { message } = view;
    const box = messageBox;
    const restoreFocus = !message && box.contains(document.activeElement);
    reveal(box, message);
    if (restoreFocus) {
      if (messageOpener?.checkVisibility()) messageOpener.focus();
      else if (open) $('sheet-title').focus();
      else if (view.stage === 'setup') setup.focus();
      else $('play').focus();
    }
    const key = message ? `${message.ok} ${message.text}` : '';
    if (key === told) return;
    told = key;
    clearTimeout(messageTimer);
    if (!message) {
      write($('alarm'), '');
      return;
    }
    write(box.firstElementChild, message.text);
    box.firstElementChild.scrollTop = 0;
    mark(box, { 'data-ok': message.ok });
    if (message.ok) {
      write($('alarm'), '');
      announce('message', message.text);
      messageTimer = setTimeout(() => {
        // An error may have come since, not shown yet.
        if (view.message?.ok !== false) bridge.run('{"do":"dismiss"}');
        refresh();
      }, MESSAGE_MS);
    } else write($('alarm'), message.text);
  }

  // The last tap and what it did, or when the readings follow the care given so far.
  function toast() {
    const { notice, following = [], running, speed } = view;
    const recent = notice && performance.now() < noticeUntil;
    const list = following.length > 3 ? `${following.length} actions` : following.join(', ');
    const slow = !running || speed < HOUR;
    const waiting = slow && view.follow && following.length ? `Readings follow at ${view.follow}: ${list}` : '';
    const text = recent ? notice.text : waiting;
    reveal($('toast'), text && view.stage !== 'setup');
    if (!text) return;
    write($('toast'), text);
    mark($('toast'), { 'data-ok': !recent || notice.ok });
    if (recent) announce('notice', text);
  }

  // Tell a screen reader what is new, at most once each.
  const spokenLast = {};
  function announce(topic, text) {
    if (spokenLast[topic] === text) return;
    spokenLast[topic] = text;
    write($('live'), text);
  }

  // --- the drawing ----------------------------------------------------------

  let flatText = 'The tank is being drawn.';
  let drawnKey = '';

  const drawnAs = () => `${session}:${view.stage === 'compare' ? side : 0}`;

  function drawTank() {
    if (!tank) return;
    const { scene, stage, playing, speed, look, day, hour } = view;
    const key = drawnAs();
    const stopped = stage === 'compare' && view.sides[side].stopped !== null;
    const alive = !reduced && (stage === 'setup' || (playing && !stopped));
    const steady = playing && !stopped && speed >= DAY;
    // Hours that pass in a step, or faster than a day a second, leave no time to watch food sink.
    const sinking = playing && !steady;
    const now = JSON.stringify([key, alive, steady, sinking && speed, reduced, look.line.id, look.stone, scene]);
    if (now === drawnKey) return;
    drawnKey = now;
    tank.show(scene, { key, alive, steady, sinking, reduced, look, dawn, speed: sinking ? speed : 0, hours: day * 24 + hour });
    dawn = false;
    drawFollowed();
  }

  let fitted = '';
  function flat(text, again = false) {
    tank?.dispose();
    tank = null;
    drawnKey = '';
    fitted = '';
    flatText = text;
    reveal($('flat'), true);
    reveal($('flat').lastElementChild, again);
    $('tank').classList.remove('on');
    $('tank').tabIndex = -1;
    $('tank').setAttribute('aria-hidden', 'true');
    if (again && ($('tank') === document.activeElement || $('near').contains(document.activeElement)))
      $('flat').lastElementChild.focus();
    drawFollowed();
    refresh();
  }

  // `again` keeps the button that asks for another try.
  async function raise(again = false) {
    const built = await drawing;
    const { TankView, error } = built;
    try {
      if (!TankView || (!again && error)) throw error;
      const canvas = $('tank');
      // The view built ahead serves once. Kept, it would hold its world after another is drawn.
      const fresh = built.first ?? new TankView(canvas, { quality });
      built.first = null;
      if (fresh.renderer.getContext().isContextLost()) throw Error('The graphics stopped before the first picture.');
      canvas.addEventListener('webglcontextlost', (event) => {
        event.preventDefault();
        if (tank !== fresh) return;
        report("The browser stopped the tank's graphics (WebGL context lost).");
        flat(STOPPED, true);
      }, { once: true });
      tank = fresh;
      canvas.tabIndex = 0;
      canvas.removeAttribute('aria-hidden');
      if ($('flat').contains(document.activeElement)) canvas.focus({ preventScroll: true });
      reveal($('flat'), false);
      letGo = lookAround(canvas);
      fit();
      refresh();
    } catch (error) {
      console.warn(error);
      if ($('tank').getContext('webgl2')?.isContextLost()) flat(STOPPED, true);
      else flat('This browser cannot draw the tank: it needs WebGL 2. Everything else works.', again);
    }
  }
  // A canvas keeps its lost context, so drawing again takes a new one.
  $('flat').lastElementChild.addEventListener('click', () => {
    const old = $('tank');
    const canvas = old.cloneNode();
    old.replaceWith(canvas);
    raise(true);
  });

  const lookAround = (canvas) =>
    gestures(canvas, {
      tank: () => tank,
      moved: () => wake(),
      rub: () => (document.body.classList.contains('rubbing') ? rubGlass : null),
      tap: (x, y) => {
        const shrimp = tank?.shrimpAt(x, y);
        if (shrimp) follow(shrimp);
        else if (open) close();
      },
    });
  onLook(() => refresh());

  function follow(who) {
    if (who && document.body.classList.contains('rubbing')) choosePane(false);
    tank?.follow(who);
    drawFollowed();
    wake();
  }

  const STAGES = { female: 'female', male: 'male', subAdult: 'sub-adult', juvenile: 'juvenile' };
  let followed = '';
  function drawFollowed() {
    const now = tank?.followed;
    const stage = now ? (now.berried ? 'female with eggs' : (STAGES[now.stage] ?? '')) : '';
    const { name, latin } = view.look.line;
    const label = now ? `${name} ${latin} ${stage}` : '';
    if (label === followed) return;
    followed = label;
    reveal($('near'), now);
    document.body.classList.toggle('near', !!now);
    if (!now) return;
    $('near').firstElementChild.replaceChildren(h('b', {}, name), ' ', h('i', {}, latin), stage && ` ${stage}`);
  }

  // Tell the drawing which edges the page covers.
  function fit() {
    const covered = !!open && fullSheet.matches;
    for (const id of ['view', 'top', 'bottom']) $(id).inert = covered;
    if (!tank) return;
    const [w, hgt] = [innerWidth, innerHeight];
    const edge = (id) => ($(id).hidden ? null : $(id).getBoundingClientRect());
    const covering = view.stage === 'setup' ? $('setup') : open ? $('sheet') : null;
    const cover = covering && { left: covering.offsetLeft, top: covering.offsetTop };
    const beside = cover && cover.left > 0;
    const [top, bottom] = [edge('top'), view.stage === 'setup' ? null : edge('run')];
    const narrow = w <= NARROW;
    // The player above the dock covers more than one row does.
    const stacked = bottom && edge('dock').top >= bottom.bottom;
    const insets = {
      top: narrow && top && hgt > 520 ? Math.min(top.bottom, hgt * 0.3) : 20,
      right: beside ? w - cover.left : 0,
      bottom:
        cover && !beside ? hgt - cover.top : bottom ? (narrow || stacked ? Math.max(0, hgt - bottom.top) : 62) : 20,
    };
    insets.roam = document.body.classList.contains('rubbing');
    const ratio = Math.min(devicePixelRatio || 1, narrow ? 1.75 : 2);
    const now = JSON.stringify([w, hgt, insets, ratio]);
    if (now === fitted) return;
    fitted = now;
    tank.resize(w, hgt, insets, ratio);
    wake();
  }
  addEventListener('resize', () => {
    fit();
    wake();
  });
  fullSheet.addEventListener('change', fit);

  // --- time -----------------------------------------------------------------

  let asked = false;
  let before = 0;
  function wake() {
    if (asked || document.hidden) return;
    asked = true;
    requestAnimationFrame(frame);
  }
  document.addEventListener('visibilitychange', () => {
    bridge.rest();
    before = 0;
    wake();
  });

  // Runs while time runs or something still moves, then stops until `wake`.
  function frame(now) {
    asked = false;
    const dt = before ? Math.min(now - before, 200) / 1000 : 0.016;
    before = now;
    frames++;
    const changed = bridge.tick();
    const readable = performance.now() - textAt >= TEXT_MS;
    if (changed) refresh(readable || !view.running);
    // A lamp, of either side, goes on or off between two hours too.
    else if ((textDue && readable) || view.switch?.some((at, i) => at && bridge.clock(i) >= at)) refresh();
    else if (view.running && performance.now() - clockAt >= TEXT_MS) drawClock();
    // Setup shows its tank at noon.
    const moving = tank?.frame(dt, view.stage === 'setup' ? 12 : (bridge.clock(side) % DAY) / HOUR);
    if (tank && !tank.fresh) $('tank').classList.add('on');
    drawFollowed();
    if (moving || view.running || textDue) wake();
    else before = 0;
  }

  refresh();
  if ($('problem').hidden) setup.focus();
  // Let the setup card appear before the drawing takes the main thread.
  requestAnimationFrame(() => setTimeout(raise, 0));

  // For tests and for looking into problems.
  window.tankPage = {
    act,
    bridge,
    get view() {
      return view;
    },
    get tank() {
      return tank;
    },
    get frames() {
      return frames;
    },
    get asked() {
      return asked;
    },
  };
}
