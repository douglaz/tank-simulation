// Drives the built page in Chromium through the browser's own input.
// node crates/tank_web/smoke.mjs SCREENSHOT_DIR [--gpu] [JOURNEY ...]
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { mkdir, mkdtemp, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { availableParallelism, tmpdir } from 'node:os';
import { extname, join, relative, resolve, sep } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';

const words = process.argv.slice(2);
const gpu = words.includes('--gpu');
const [output, ...chosen] = words.filter((word) => word !== '--gpu');
assert(output, 'Usage: node crates/tank_web/smoke.mjs SCREENSHOT_DIR [--gpu] [JOURNEY ...]');
await mkdir(output, { recursive: true });

// --- the bundle over loopback -----------------------------------------------

const TYPES = {
  '.html': 'text/html',
  '.js': 'text/javascript',
  '.css': 'text/css',
  '.wasm': 'application/wasm',
  '.webp': 'image/webp',
  '.woff2': 'font/woff2',
};
const root = resolve('dist');
const server = createServer(async (request, response) => {
  const { pathname } = new URL(request.url, 'http://localhost');
  // `/late/` holds the engine back and `/broken/` spoils it, to see what the page says.
  const [, fault, rest] = pathname.match(/^\/(?:(late|broken)\/)?(.*)$/);
  const file = resolve(root, rest || 'index.html');
  const engine = file.endsWith('.wasm');
  if (engine && fault === 'late') await delay(11500);
  const body = file.startsWith(root + sep) && (await readFile(file).catch(() => null));
  if (!body) return response.writeHead(404).end();
  response.writeHead(200, { 'Content-Type': TYPES[extname(file)] ?? 'text/plain' });
  response.end(engine && fault === 'broken' ? body.subarray(0, 1000) : body);
});
await new Promise((ready) => server.listen(0, '127.0.0.1', ready));
const base = `http://127.0.0.1:${server.address().port}/`;

// --- the browser ------------------------------------------------------------

const workspace = await mkdtemp(join(tmpdir(), 'tank-smoke-'));
const drawing = gpu
  ? ['--use-angle=vulkan', '--ignore-gpu-blocklist', '--enable-gpu']
  : ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'];
const browsers = new Set();

async function openBrowser(name) {
  const home = join(workspace, name);
  await mkdir(join(home, 'files'), { recursive: true });
  const child = spawn(
    'chromium',
    ['--headless=new', '--remote-debugging-pipe', '--no-first-run', '--disable-background-networking']
      .concat(drawing)
      .concat(['--disable-crash-reporter', '--user-data-dir=profile', 'about:blank']),
    {
      cwd: home,
      detached: true,
      // A short path for Chromium's socket, with its files still kept in the workspace.
      env: { ...process.env, TMPDIR: '/proc/self/cwd', XDG_CONFIG_HOME: home, XDG_CACHE_HOME: home },
      stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'],
    },
  );
  const gone = new Promise((done) => child.once('close', done));
  const stop = async () => {
    try {
      process.kill(-child.pid, 'SIGKILL');
    } catch (error) {
      if (error.code !== 'ESRCH') throw error;
    }
    await gone;
    browsers.delete(stop);
  };
  browsers.add(stop);
  const waiting = new Map();
  const listeners = [];
  let id = 0;
  let partial = '';
  child.on('error', (error) => waiting.forEach(({ fail }) => fail(error)));
  child.stdio[3].on('error', () => {}); // A command that gets no answer has its own deadline.
  child.stdio[4].setEncoding('utf8').on('data', (chunk) => {
    const frames = (partial + chunk).split('\0');
    partial = frames.pop();
    for (const frame of frames) {
      const message = JSON.parse(frame);
      if (!message.id) listeners.forEach((listen) => listen(message));
      else if (message.error) waiting.get(message.id)?.fail(new Error(message.error.message));
      else waiting.get(message.id)?.done(message.result);
    }
  });
  const send = (method, params = {}, sessionId) =>
    new Promise((done, fail) => {
      const key = ++id;
      const timer = setTimeout(() => fail(new Error(`No answer to ${method}`)), 45000);
      const settle = (how) => (value) => {
        clearTimeout(timer);
        waiting.delete(key);
        how(value);
      };
      waiting.set(key, { done: settle(done), fail: settle(fail) });
      child.stdio[3].write(JSON.stringify({ id: key, method, params, sessionId }) + '\0');
    });
  return { send, stop, listen: (listen) => listeners.push(listen), files: join(home, 'files') };
}

// Helpers inside the page. Controls are found by the name that a screen reader says.
const HELPERS = `
  const T = window.tankPage, $ = (q) => document.querySelector(q) ?? {}, $$ = (q) => [...document.querySelectorAll(q)];
  const all = (q) => [...document.querySelectorAll(q)].filter((e) => e.checkVisibility({ visibilityProperty: true }));
  const nameOf = (e) => (e.getAttribute('aria-label') ?? e.labels?.[0]?.querySelector('span')?.textContent
    ?? e.labels?.[0]?.textContent ?? e.textContent).trim();
  const named = (name, box = 'body') => all(box + ' :is(button, input, select, summary)').find((e) => nameOf(e) === name)
    ?? all(box + ' button').find((e) => nameOf(e).startsWith(name));`;

async function openPage(browser, { size, path = '', reduced, before }) {
  const [width, height] = size.split('x').map(Number);
  const touch = width < 1000;
  const { targetId } = await browser.send('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.send('Target.attachToTarget', { targetId, flatten: true });
  const send = (method, params) => browser.send(method, params, sessionId);
  const errors = [];
  const cuts = new Set();
  let crashed = false;
  browser.listen(({ method, params, sessionId: from }) => {
    if (from !== sessionId) return;
    if (method === 'Runtime.exceptionThrown')
      crashed = errors.push(params.exceptionDetails.exception?.description);
    if (method === 'Runtime.consoleAPICalled' && ['error', 'warning', 'assert'].includes(params.type))
      errors.push(params.args.map((a) => a.value ?? a.description).join(' '));
    if (method === 'Log.entryAdded' && params.entry.level === 'error') {
      const { source, text, url = '' } = params.entry;
      errors.push(`${text} ${url}`);
      if (source === 'network' && text.includes('net::ERR_NETWORK_CHANGED')) cuts.add(errors.at(-1));
    }
  });
  for (const domain of ['Runtime', 'Page', 'Log']) await send(`${domain}.enable`);
  await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: touch });
  if (touch) await send('Emulation.setTouchEmulationEnabled', { enabled: true });
  if (reduced)
    await send('Emulation.setEmulatedMedia', {
      features: [{ name: 'prefers-reduced-motion', value: 'reduce' }],
    });
  if (before) await send('Page.addScriptToEvaluateOnNewDocument', { source: before });
  await browser.send('Browser.setDownloadBehavior', { behavior: 'allow', downloadPath: browser.files });

  const run = async (js) => {
    const { result, exceptionDetails } = await send('Runtime.evaluate', {
      expression: `(async () => { ${HELPERS} ${js} })()`,
      awaitPromise: true,
      returnByValue: true,
    });
    assert(!exceptionDetails, `${js}\n${exceptionDetails?.exception?.description}`);
    return result.value;
  };
  const get = (expression) => run(`return ${expression};`);
  const until = async (expression, what = expression, ms = 20000) => {
    const end = Date.now() + ms;
    for (;;) {
      const value = await get(expression);
      if (value) return value;
      assert(Date.now() < end, `Still waiting: ${what}`);
      assert(!crashed || /problem/.test(expression), 'an error on the page');
      await delay(40);
    }
  };
  const press = async (x, y, during) => {
    if (touch) {
      await send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x, y }] });
      await during?.();
      await send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
    } else {
      const mouse = (type) => send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 });
      await mouse('mousePressed');
      await during?.();
      await mouse('mouseReleased');
    }
  };
  // Drag from one point to another in one jump, with the pointer that this page has.
  const drag = async ([x, y], [toX, toY]) => {
    const at = { touch: (x, y) => ({ touchPoints: [{ x, y }] }), mouse: (x, y) => ({ x, y, button: 'left', buttons: 1, clickCount: 1 }) };
    const move = (type, name) => (x, y) => send(`Input.dispatch${type === 'touch' ? 'Touch' : 'Mouse'}Event`, { type: name, ...at[type](x, y) });
    if (touch) {
      await move('touch', 'touchStart')(x, y);
      await move('touch', 'touchMove')(toX, toY);
      // At rest before it lifts: a tap straight after a flick does not count in the browser.
      await run('await new Promise((ready) => setTimeout(ready, 100))');
      await move('touch', 'touchMove')(toX, toY);
      await send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
    } else {
      await move('mouse', 'mousePressed')(x, y);
      await move('mouse', 'mouseMoved')(toX, toY);
      await move('mouse', 'mouseReleased')(toX, toY);
    }
  };
  // Tap a control where it is drawn, so that one under something else fails.
  const tap = async (name, box = 'body', during) => {
    const end = Date.now() + 20000;
    let at;
    do {
      at = await find(name, box);
    } while (at === 'is disabled' && Date.now() < end);
    assert(Array.isArray(at), `“${name}” ${at}`);
    await press(...at, during);
    await until('window.tapped', `the tap on “${name}”`);
  };
  const find = (name, box) =>
    run(`const e = named(${JSON.stringify(name)}, '${box}');
      if (!e) return 'is not on screen'; if (e.disabled) return 'is disabled';
      e.scrollIntoView({ block: 'nearest', behavior: 'instant' });
      await Promise.all($('#sheet').getAnimations().map((a) => a.finished));
      const r = e.getBoundingClientRect(), x = r.x + r.width / 2, y = r.y + r.height / 2;
      const top = document.elementFromPoint(x, y);
      if (!e.contains(top) && !top?.closest('label')?.contains(e)) return 'is under ' + (top?.id || top?.className);
      window.tapped = false; addEventListener('click', () => (window.tapped = true), { once: true, capture: true });
      return [x, y];`);
  const type = (name, text) =>
    run(`const e = named(${JSON.stringify(name)}); e.focus(); e.value = ${JSON.stringify(String(text))};
      e.dispatchEvent(new Event('change', { bubbles: true })); e.blur();`);
  const pick = (name, label) =>
    run(`const e = named(${JSON.stringify(name)});
      const index = [...e.options].findIndex((o) => o.textContent.startsWith(${JSON.stringify(label)}));
      if (index < 0) throw Error('No option ' + ${JSON.stringify(label)});
      e.selectedIndex = index; e.dispatchEvent(new Event('change', { bubbles: true }));`);
  const key = async (name, code = name) => {
    const text = name === ' ' || name === 'Enter' ? { text: name === 'Enter' ? '\r' : ' ' } : {};
    await send('Input.dispatchKeyEvent', { type: 'keyDown', key: name, code, ...text });
    await send('Input.dispatchKeyEvent', { type: 'keyUp', key: name, code });
  };
  const shot = async (name) => {
    const { data } = await send('Page.captureScreenshot', { format: 'png' });
    if (name) await writeFile(join(output, `${name}.png`), data, 'base64');
    return data;
  };
  // How many different colours a coarse copy of the picture holds: a blank tank has a handful.
  const colours = async () =>
    run(`const image = new Image();
      image.src = 'data:image/png;base64,${await shot()}';
      await image.decode();
      const c = new OffscreenCanvas(96, 64).getContext('2d'); c.drawImage(image, 0, 0, 96, 64);
      const d = c.getImageData(0, 0, 96, 64).data, seen = new Set();
      for (let i = 0; i < d.length; i += 4) seen.add((d[i] >> 4) * 256 + (d[i + 1] >> 4) * 16 + (d[i + 2] >> 4));
      return seen.size;`);
  const load = (text, delayed = false) =>
    run(`if (${delayed}) {
      const read = File.prototype.arrayBuffer;
      File.prototype.arrayBuffer = function () {
        File.prototype.arrayBuffer = read;
        window.pendingRead = new Promise((ready) => window.releaseRead = ready).then(() => read.call(this));
        return window.pendingRead;
      };
    }
    const files = new DataTransfer(); files.items.add(new File([${JSON.stringify(text)}], 'save.json'));
    $('#file').files = files.files; $('#file').dispatchEvent(new Event('change'));`);
  const saved = async (button) => {
    const known = new Set(await readdir(browser.files));
    await tap(button);
    for (let i = 0; i < 200; i++) {
      const fresh = (await readdir(browser.files)).find((f) => !known.has(f) && /\.(json|csv)$/.test(f));
      if (fresh) {
        const text = await readFile(join(browser.files, fresh), 'utf8');
        await rm(join(browser.files, fresh));
        if (text) return { name: fresh, text };
      }
      await delay(50);
    }
    assert.fail(`${button} saved no file`);
  };
  // Nothing may stick out sideways or lie over something else, and every control is at least 44 px high.
  const fits = async (where) => {
    const wrong =
      await run(`// A pressed button is drawn smaller. The browser lets go of it some time after a tap, and only then does it grow back.
      const moving = () => ($('#dock button:active').tagName ? ['a press'] : [...$('#sheet').getAnimations(),
        ...$('#dock').getAnimations({ subtree: true })].map((a) => a.transitionProperty ?? a.animationName ?? 'an animation'));
      for (const end = performance.now() + 10000; moving().length; await new Promise(requestAnimationFrame))
        if (performance.now() > end) return ['still moving after 10 s: ' + moving()];
      const over = document.documentElement.scrollWidth > innerWidth ? ['the page scrolls sideways'] : [];
      const parts = all('#top > *, #bottom > *').map((e) => [e.id, e.getBoundingClientRect()]);
      parts.forEach(([a, r], i) => parts.slice(i + 1).forEach(([b, s]) => {
        if (r.left < s.right && s.left < r.right && r.top < s.bottom && s.top < r.bottom) over.push(a + ' overlaps ' + b); }));
      return over.concat(all('button, select, summary, input:not([type=checkbox]), .switch').flatMap((e) => {
        const r = e.getBoundingClientRect(), bad = [];
        if (r.right > innerWidth + 1 || r.left < -1) bad.push(nameOf(e) + ' sticks out');
        if (r.height < 43.5 || r.width < 43.5) bad.push(nameOf(e) + ' is ' + r.width.toFixed() + 'x' + r.height.toFixed());
        return bad; }));`);
    assert.deepEqual(wrong, [], `${size} ${where}`);
  };
  const drawn = () => until("$('#tank.on').id && T?.tank?.box && !T.tank.fresh", 'the first picture');
  const hour = () => get('T.view.day * 24 + T.view.hour');
  // The names of the player buttons that show as pressed.
  const inForce = () => get("all('#run [aria-pressed=true]').map(nameOf).join()");
  const step = async (button, hours) => {
    const from = await hour();
    await tap(button);
    await until(`!T.view.stepping && T.view.day * 24 + T.view.hour === ${from + hours}`, `${button} to end`);
  };
  await send('Page.navigate', { url: `${base}${path}?quality=${gpu ? 'full' : 'test'}` });
  // Where the network of this machine changed while the page loaded, it is loaded once more. Any other error stays.
  const end = Date.now() + 20000;
  const up = "$('#startup').hidden ? !!T?.tank || $('#flat').hidden === false : /could|needs|Still/.test($('#startup').textContent)";
  while (!cuts.size && Date.now() < end && !(await get(up))) await delay(40);
  if (cuts.size) {
    // The other files that were cut off with it tell so too.
    await delay(500);
    console.log(`     loaded again after ERR_NETWORK_CHANGED: /${path}`);
    errors.splice(0, errors.length, ...errors.filter((text) => !cuts.has(text)));
    await send('Page.reload');
  }
  const close = () => browser.send('Target.closeTarget', { targetId });
  return {
    ...{ run, get, until, tap, drag, type, pick, key, press, shot, colours, load, saved, fits, drawn, hour, step, inForce },
    ...{ errors, send, close, snapshot: () => get('T.tank.snapshot') },
  };
}

// --- what is checked --------------------------------------------------------

const shrimpIn = ({ shrimp }) => shrimp.females + shrimp.males + shrimp.subAdults + shrimp.juveniles;

// The longest first, so that they end together.
const journeys = {
  // Options, looks and close-up on a phone.
  async phone(open) {
    const page = await open({ size: '412x915' });
    await page.drawn();
    assert.equal(await page.get('T.tank.constructor.worlds'), 1, 'the world built ahead is not that of the first tank');
    // The page names every module, so that nothing waits for a chain of them, and no other. What a link names always
    // loads, so the imports in the files tell which ones are used.
    const links = await page.get("$$('head link[rel=modulepreload]').map((e) => e.getAttribute('href')).sort()");
    const { imports } = JSON.parse(await page.get("$('script[type=importmap]').textContent"));
    const used = new Set(['page/start.js']);
    for (const name of used)
      for (const [, , to] of (await readFile(join(root, name), 'utf8')).matchAll(/\b(?:from|import)\s*\(?\s*(['"])([^'"\s]+\.js|three)\1/g)) {
        const mapped = Object.entries(imports).find(([from]) => (from.endsWith('/') ? to.startsWith(from) : to === from));
        used.add(relative(root, mapped ? join(root, mapped[1], to.slice(mapped[0].length)) : resolve(root, name, '..', to)));
      }
    assert.deepEqual(links, [...used].slice(1).sort());
    await page.tap('Size, water and equipment');
    await page.type('Seed', '77');
    let last = (await page.snapshot()).size;
    // The smallest and the largest tank that the options allow.
    for (const end of ['0', 'e.options.length - 1']) {
      await page.run(`for (const e of all('#setup select')) { e.selectedIndex = ${end};
        e.dispatchEvent(new Event('change', { bubbles: true })); }`);
      await page.until(`!T.tank.fresh && T.tank.snapshot.size.join() !== '${last}'`, 'the preview');
      const { size, plants } = await page.snapshot();
      last = size;
      assert(Object.values(plants).every(Number.isFinite));
      assert((await page.colours()) > 40, `a ${size} tank is not blank`);
    }
    await page.fits('options');
    await page.tap('Medium planted');
    await page.tap('Show all 13');
    await page.tap('Blue Dream');
    await page.tap('Stone');
    await page.tap('Ohko');
    await page.fits('looks');
    await page.tap('Start');
    await page.tap('Pause');
    assert.deepEqual(await page.get('[T.tank.snapshot.variety, T.tank.snapshot.stone, T.view.seed]'), [
      'dream',
      'ohko',
      '77',
    ]);
    await page.fits('tank');
    await page.until('!T.asked', 'the whole tank to settle');
    const rightEdge = `(() => {
      const { box, camera } = T.tank, V = camera.position.constructor;
      return new V(box.w / 2, box.bed, box.d / 2).project(camera).x;
    })()`;
    assert(await page.get(rightEdge) > 1, 'the phone opens close enough to crop the edges of the tank');
    await page.shot('phone-tank');
    await page.drag([310, 420], [100, 420]);
    await page.until(`${rightEdge} < 1`, 'the far edge of the tank to pan into view');
    await page.tap('Details');
    await page.fits('water');
    await page.shot('phone-water');
    await page.tap('Shrimp');
    await page.tap('Watch one up close');
    await page.until('T.tank.snapshot.near > 0.95', 'the close-up');
    assert.match(await page.get("$('#near').textContent"), /Blue Dream Neocaridina davidi/);
    await page.shot('phone-close');
    await page.tap('Whole tank');
    await page.until('T.tank.snapshot.near < 0.05', 'the whole tank');
    // A new visit remembers the look, which no save holds.
    await page.send('Page.reload');
    await page.until('window.tankPage?.view.stage === "setup"', 'the reload');
    await page.drawn();
    assert.equal((await page.snapshot()).variety, 'dream');
  },

  // A tap picks the shrimp under the finger, and the browser's click after it presses no control that the tap made appear.
  async touch(open) {
    const page = await open({ size: '360x740' });
    await page.drawn();
    await page.tap('Start');
    await page.tap('Pause');
    await page.run('T.tank.shrimpAt = () => T.tank.herd.all[0];');
    await page.press(180, 300);
    await page.until("named('Whole tank')", 'the button that lets go');
    const under = await page.run("const r = $('#whole').getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2];");
    await page.tap('Whole tank');
    const settled = () => page.run("await new Promise((ready) => setTimeout(ready, 500)); return !!T.tank.followed && named('Whole tank') === $('#whole');");
    const mouse = (type) => page.send('Input.dispatchMouseEvent', { type, x: under[0], y: under[1], button: 'left', clickCount: 1 });
    const click = async () => (await mouse('mousePressed'), await mouse('mouseReleased'));
    const letGo = (how) => page.until("!T.tank.followed && $('#near').hidden", `the whole tank by ${how}`);
    await page.press(...under);
    assert(await settled(), 'the tap that picked a shrimp let it go');
    await page.press(...under);
    await letGo('touch');
    // At once after the first, as a quick second tap.
    await page.press(...under);
    await page.press(...under);
    await letGo('a quick second tap');
    await click();
    assert(await settled(), 'the mouse let go of the shrimp that it picked');
    await click();
    await letGo('mouse');
    await page.press(...under);
    await page.run("$('#whole').focus()");
    await page.key('Enter');
    await letGo('keyboard');
    // A panel that such a tap closes uncovers what lies below it, and a tap still takes the cursor out of a field.
    await page.run('T.tank.shrimpAt = () => null');
    await page.tap('Details');
    await page.tap('Care');
    await page.run("$('#care-value').focus(); window.pressed = 0; addEventListener('click', () => window.pressed++, true);");
    await page.press(180, 200);
    await page.until("$('#sheet').hidden", 'the panel to close');
    assert.deepEqual(await page.run("await new Promise((ready) => setTimeout(ready, 500)); return [window.pressed, document.activeElement.id];"), [0, 'tank']);
    const [saved, hour] = [await page.get('T.bridge.file(false)'), await page.hour()];
    await page.step('Skip ahead, +1 hour', 1);
    await page.load(saved, true);
    await page.run(`const { setTimeout } = window;
      window.setTimeout = (what, ms) => setTimeout(what, ms === 1000 ? 20000 : ms);`);
    await page.press(180, 220, async () => {
      await page.run('releaseRead(); await pendingRead; await new Promise(requestAnimationFrame);');
      assert.equal(await page.hour(), hour + 1, 'the file waits for the held touch');
    });
    await page.until(`T.view.day * 24 + T.view.hour === ${hour}`, 'the file to load as the finger lifts', 6000);
    await page.step('Skip ahead, +1 hour', 1);
    await page.load(saved, true);
    await page.run(`const canvas = $('#tank');
      canvas.setPointerCapture = () => {};
      window.finger = (type, id) => canvas.dispatchEvent(new PointerEvent(type, {
        pointerType: 'touch', pointerId: id, isPrimary: id === 1, bubbles: true, clientX: 180, clientY: 220,
      }));
      finger('pointerdown', 1); finger('pointerdown', 2); finger('pointerup', 1);
      releaseRead(); await pendingRead; await new Promise(requestAnimationFrame);`);
    assert.equal(await page.hour(), hour + 1, 'the file waits for the last finger');
    await page.run("finger('pointerup', 2); delete $('#tank').setPointerCapture");
    await page.until(`T.view.day * 24 + T.view.hour === ${hour}`, 'the file to load as the last finger lifts');
  },

  // Shrimp with other needs: a mismatch and its fix, both new tanks, a save, and two species side by side.
  async species(open) {
    const page = await open({ size: '412x915' });
    await page.drawn();
    const tank = () => page.get("$('.tank[aria-pressed=true]').firstChild.textContent");
    // A tank that someone picked stays, with a way out.
    await page.tap('Nano cycle');
    await page.tap('Bee and Taiwan bee');
    await page.tap('Crystal Black');
    assert.equal(await tank(), 'Nano cycle');
    await page.tap('This water does not suit it');
    assert.match(await page.get("$('.unfit').textContent"), /KH .* is above the .* that suits Bee shrimp/);
    await page.fits('mismatch');
    await page.shot('species-mismatch');
    await page.tap('Use the bee tank instead');
    assert.deepEqual([await tank(), await page.get("$('.unfit').hidden")], ['Bee tank', true]);
    await page.tap('Start');
    await page.tap('Pause');
    const look = async () => {
      const { variety, stone, substrate } = await page.snapshot();
      return [variety, stone, substrate];
    };
    assert.deepEqual(await look(), ['cbs', 'ohko', 'ActivePlanted']);
    // A death that nobody saw leaves a body of this species.
    await page.run(`T.tank.show({ ...T.view.scene, dead: [{ opacity: 1 }] }, { key: T.tank.key, alive: false });`);
    assert.equal((await page.snapshot()).shrimp.dead, 1);
    await page.tap('Details');
    await page.tap('Shrimp', '#tabs');
    assert.match(await page.get("$('#panel').textContent"), /Caridina logemanni.*Wants /);
    assert.equal(await page.get("$$('#panel .card').length"), 17, 'only lines of this species');
    await page.tap('Panda');
    await page.fits('shrimp');
    await page.tap('Close');
    await page.tap('Menu');
    const save = await page.saved('Download save');

    // Nothing picked yet: the tank that suits comes with the shrimp.
    await page.tap('Set up a new tank');
    await page.run(`const e = $('.picker input'); e.value = 'caridina spong'; e.dispatchEvent(new Event('input'));`);
    await page.tap('Harlequin');
    assert.equal(await tank(), 'Sulawesi tank');
    assert.match(await page.get("$('.fitted').textContent"), /Changed to suit Harlequin: Tank: Sulawesi tank/);
    await page.tap('Replace your tank');
    await page.tap('Pause');
    assert.deepEqual(await look(), ['spongicola', 'lava', 'DarkGravel']);
    // Dark lines keep the pale gravel, on which they show.
    await page.run(`const { VARIETIES } = await import('./tank/species.js');
      T.tank.show(T.view.scene, { key: 'pale', look: { stone: 'lava', line: VARIETIES.find(({ id }) => id === 'holthuisi') } });`);
    assert.deepEqual(await look(), ['holthuisi', 'lava', 'InertGravel']);
    await page.shot('species-lake');
    await page.load(save.text);
    await page.until("T.view.message?.text === 'Save loaded.'", 'the save to load');
    assert.deepEqual(await look(), ['panda', 'ohko', 'ActivePlanted']);

    // A comparison may hold two species: each side has its own needs and look.
    const pair = await page.run(`const make = async (id) => {
        for (const command of [{ do: 'new_tank' }, { do: 'shrimp', id }, { do: 'fit' }, { do: 'start', compare: false }, { do: 'pause' }])
          T.act(command);
        // Their days start at different hours.
        T.act({ do: 'step', hours: 24 - T.view.hour });
        while (T.view.stepping) await new Promise(requestAnimationFrame);
        T.act({ do: 'compare' });
        return JSON.parse(T.bridge.file(false)); };
      const lake = await make('caridina_dennerli'), planted = await make('caridina_multidentata');
      return JSON.stringify({ ...lake, sides: [lake.sides[0], planted.sides[1]] });`);
    await page.load(pair);
    await page.until("T.view.message?.text === 'Comparison loaded.'", 'the comparison to load');
    assert.deepEqual(await look(), ['dennerli', 'lava', 'DarkGravel']);
    await page.tap('Show B');
    assert.deepEqual(await look(), ['amano', 'ryuoh', 'ActivePlanted']);
    const [a, b] = await page.get('T.view.sides.map(({ shrimp }) => shrimp.wants[1].wanted)');
    assert.notEqual(a, b, 'each side is judged by its own shrimp');
  },

  // One tank from the first screen through every kind of care.
  async desktop(open) {
    const page = await open({ size: '1440x860' });
    await page.drawn();
    assert.equal(await page.get('document.activeElement.id'), 'setup-title');
    await page.fits('setup');
    await page.tap('Start');
    await page.until("$('#time').textContent > '07:00:01'", 'time to run after Start');
    assert.equal(await page.get('nameOf(document.activeElement)'), 'Play in real time');
    // End everyone's meal, which can last longer than a slow renderer has.
    const starts = await page.run('return T.tank.herd.all.map((s) => ((s.t = 0), s.pos.x));');
    assert.equal(starts.length, 10);
    const places = JSON.stringify(starts);
    await page.until(
      `T.view.running && T.tank.herd.all.some((s, i) => Math.abs(s.pos.x - ${places}[i]) > 0.02)`,
      'shrimp to move while time runs',
    );
    for (const pace of ['1 day', '7 days', '1 hour']) {
      const from = await page.hour();
      await page.tap(`Fast forward, ${pace}/s`);
      assert.equal(await page.inForce(), `Fast forward, ${pace}/s`);
      await page.until(`T.view.day * 24 + T.view.hour > ${from}`, `time to run at ${pace} per second`);
    }
    await page.tap('Play in real time');
    assert.equal(await page.inForce(), 'Play in real time');
    await page.tap('Pause');
    assert.equal(await page.inForce(), 'Pause');
    await page.until('!T.view.running && !T.asked', 'the page to rest while paused');
    const new_ = await page.snapshot();
    assert(new_.plants.stems > 0 && new_.plants.crypts > 0 && new_.plants.tufts > 0, 'plants are drawn');
    // At these speeds days have gone by, and some may have died.
    const living = () => page.get('T.view.scene.shrimp.adults + T.view.scene.shrimp.sub_adults + T.view.scene.shrimp.juveniles');
    assert.equal(shrimpIn(new_), await living());
    assert((await page.colours()) > 60, 'the tank is not blank');
    await page.shot('desktop-tank');

    // Every quick action, and each switch taken back by a second tap.
    for (const [name, queued] of [
      ['Feed', /feed/i],
      ['+5 shrimp', /shrimp/i],
      ['25% water change', /water/i],
    ]) {
      await page.tap(name);
      assert.match(await page.get('T.view.queued.join()'), queued);
    }
    for (const name of ['Light', 'Air']) {
      const before = await page.get('T.view.queued.length');
      const on = await page.get(`named('${name}').getAttribute('aria-pressed')`);
      await page.tap(name);
      assert.notEqual(await page.get(`named('${name}').getAttribute('aria-pressed')`), on);
      assert.equal(await page.get('T.view.queued.length'), before + 1);
      await page.tap(name);
      assert.equal(await page.get('T.view.queued.length'), before, `${name} is taken back`);
    }
    await page.step('Skip ahead, +1 hour', 1);
    assert.equal(await page.get('T.view.queued.length'), 0);
    const cared = await page.snapshot();
    assert.equal(shrimpIn(cared), await living());
    assert(shrimpIn(cared) > shrimpIn(new_), 'the new shrimp are drawn');
    assert(cared.food > 0, 'the food is drawn');
    assert.equal(await page.get('T.tank.water.pour'), 1, 'the water change is drawn while paused');
    await page.step('Skip ahead, +1 day', 24);
    // Females that lose their eggs may be drawn as males next.
    await page.run(`const { scene } = T.view;
      for (const n of [4, 2]) { T.tank.show({ ...scene, shrimp: { ...scene.shrimp, adults: 4, females: n, berried: n },
        lengths: [Array(4).fill(1), ...scene.lengths.slice(1)] },
        { key: T.tank.key, alive: false }); T.tank.herd.pose(); }`);
    // A scene that arrives while leaves are still growing towards the last one is drawn too.
    await page.run(`const { scene } = T.view;
      for (const size of [0.9, 0.5]) T.tank.show({ ...scene, plants: scene.plants.map((p) => ({ ...p, size })) },
        { key: T.tank.key, alive: false }); T.act({ do: 'dismiss' }); T.tank.changed = true;`);
    await page.until('T.tank.growing === null && T.tank.grown.stems.share === 0.5', 'the latest plants');

    // The flow of the filter is one tap, and the same again takes it back.
    await page.tap('Details');
    await page.tap('Care');
    const flow = () => page.get("[$('#panel .chips [aria-pressed=true]').textContent, T.view.queued.join()]");
    assert.deepEqual(await flow(), ['Normal', '']);
    await page.tap('Normal');
    await page.tap('Gentle');
    assert.deepEqual(await flow(), ['Gentle', 'Filter flow 2 volumes/h']);
    await page.shot('desktop-flow');
    await page.tap('Gentle');
    assert.deepEqual(await flow(), ['Normal', '']);
    // Every action of the form; the engine's texts name them.
    const kinds = await page.get("[...named('Action').options].map((o) => o.textContent)");
    assert(kinds.length >= 8);
    for (const kind of kinds) {
      await page.pick('Action', kind);
      await page.tap('Queue for next hour');
      assert.equal(await page.get('T.view.message?.ok ?? true'), true, kind);
    }
    assert.equal(await page.get('T.view.queued.length'), kinds.length);
    await page.fits('care');
    await page.shot('desktop-care');
    // The form begins with what this tank has, waiting care included. What the person typed stays through an update.
    const value = () => page.get("$('#care-value').value");
    const type = (text) => page.run(`$('#care-value').value = '${text}'; $('#care-value').dispatchEvent(new Event('input'));`);
    await page.pick('Action', 'Feed');
    assert.equal(`Feed ${await value()} g`, await page.get('T.view.quick[0].label'));
    await page.pick('Action', 'Heater');
    const heat = (to) => page.run(`T.act({ do: 'care', side: 0, form: { kind: ${kinds.indexOf('Heater setpoint')}, value: '${to}' } });`);
    await heat(26.5);
    assert.equal(await value(), '26.5', 'the heater that waits');
    await type('21');
    await heat(23);
    assert.equal(await value(), '21', 'a typed value is overwritten');
    await page.run("T.act({ do: 'new_tank' }); T.act({ do: 'back' });");
    await page.tap('Details');
    await page.tap('Care');
    assert.equal(await value(), '21', 'a look at the setup page takes the typed value');
    await page.pick('Action', 'Heater');
    assert.equal(await value(), '23');
    await page.pick('Action', 'Aeration');
    for (const _ of [1, 2]) {
      await page.run("T.act({ do: 'quick', side: 0, index: 4, part: 0 })");
      assert.equal(await page.get("named('Air pump on').checked"), await page.get('T.view.air'), 'the switch of the pump');
    }
    // A strength typed while the pump is off switches it on, unless the person has set the switch. Once queued it follows the tank.
    const air = async () => [await page.get("named('Air pump on').checked"), await page.get('T.view.air')];
    const tapAir = () => page.run("T.act({ do: 'quick', side: 0, index: 4, part: 0 })");
    if (await page.get('T.view.air')) await tapAir();
    await type('0.6');
    await page.tap('Queue for next hour');
    assert.deepEqual(await air(), [true, true], 'the typed strength was queued as off');
    await tapAir();
    assert.deepEqual(await air(), [false, false], 'the queued strength holds the switch');
    await page.run("named('Air pump on').click(); named('Air pump on').click();");
    await type('0.3');
    await page.tap('Queue for next hour');
    assert.deepEqual(await air(), [false, false], 'the switch that the person set');
    await tapAir();
    await type('0');
    await page.tap('Queue for next hour');
    assert.deepEqual(await air(), [false, false], 'a strength of 0 leaves the switch on');
    await page.pick('Action', 'Feed');
    await type('much');
    await page.tap('Queue for next hour');
    assert.equal(await page.get("$('#message').dataset.ok"), 'false', 'a bad amount is refused');
    assert.equal(await page.get("$('#alarm').textContent"), await page.get('T.view.message.text'));
    await page.tap('Dismiss message');

    for (const tab of ['Water', 'Shrimp', 'Plants', 'History']) {
      await page.tap(tab);
      assert((await page.get("$('#panel').textContent.length")) > 80, tab);
      await page.fits(tab);
    }
    await page.step('Skip ahead, +7 days', 168);
    for (const chart of await page.get("[...$('.chips').children].map(nameOf)")) {
      await page.tap(chart, '#panel');
      assert(await page.get("all('#panel .line').every((l) => !/NaN/.test(l.outerHTML))"));
    }
    assert((await page.get("$('.events').children.length")) > 0);
    await page.shot('desktop-history');

    // A save brings the same tank back.
    await page.key('Escape');
    await page.tap('Menu');
    const save = await page.saved('Download save');
    // Deaths before a load are not shown again. What was bought counts from the load on.
    const scene = () => page.run('const { dead, bought, ...rest } = T.view.scene; return rest;');
    const [then, state] = [await page.hour(), await scene()];
    await page.step('Skip ahead, +1 day', 24);
    await page.load(save.text);
    await page.until("T.view.message?.text === 'Save loaded.'", 'the save to load');
    assert.equal(await page.hour(), then);
    assert.deepEqual(await scene(), state);
    assert.equal(await page.get('T.view.scene.bought'), 0);
    await page.load('{"nonsense": 1}');
    await page.until("$('#message').dataset.ok === 'false'", 'a broken save to be refused');
    assert.equal(await page.hour(), then, 'a refused save changes nothing');
    await page.tap('Dismiss message');
  },

  // The first minutes in real time and the player buttons, at every size.
  async player(open) {
    for (const size of ['1440x860', '412x915', '360x740', '915x412']) {
      const page = await open({ size });
      await page.drawn();
      const hinted = () => page.get("$('#hint').checkVisibility()");
      await page.run("T.act({ do: 'start', compare: true });");
      assert.deepEqual([await page.inForce(), await hinted()], ['Pause', false], 'a comparison waits');
      await page.run("T.act({ do: 'new_tank' });");
      await page.tap('Start');
      assert.deepEqual(await page.get('[T.view.hour, T.view.scene.lights_on]'), [7, true], 'the first hour of light');
      assert.match(await page.get("$('#hint').innerText"), /Time runs as in life.*1 hour\/s/);
      await page.tap('Feed');
      await page.fits('with the hint');
      await page.tap('Pause');
      assert.equal(await hinted(), false, 'time does not run');
      await page.tap('Fast forward, 1 hour/s');
      assert.equal(await page.inForce(), 'Fast forward, 1 hour/s', 'a speed starts time');
      const key = "getComputedStyle($('#run [aria-pressed=true]'))";
      assert.notEqual(await page.get(`${key}.color`), 'rgb(244, 241, 232)');
      assert.equal(await page.get(`${key}.backgroundColor`), 'rgb(244, 241, 232)', 'clear under the pointer too');
      await page.fits('playing');
      assert.equal(await hinted(), false);
      await page.tap('Pause');
      await page.fits('paused');
      await page.run("T.act({ do: 'new_tank' }); T.act({ do: 'start', compare: true });");
      await page.fits('comparison');
      await page.run("localStorage.clear()");
      await page.close();
    }

    // Care shows at once, long before the engine runs the hour, and only once.
    const page = await open({ size: '1100x700' });
    await page.drawn();
    await page.tap('Start');
    await page.until('T.tank.snapshot.day > 0.9', 'the lamp to come on', 60000);
    const dawn = await page.get('T.tank.now.sky');
    assert(dawn > 0.45 && dawn < 0.6, `at seven the room is half light: ${dawn}`);
    assert.match(await page.get("$('#day').getAttribute('aria-label')"), /^Light from 07:00 to 17:00, now 07:/);
    // Software drawing can take seconds for one frame.
    const soon = gpu ? 1000 : 20000;
    for (const [name, sign] of [
      ['Feed', 'T.tank.snapshot.food === 12'],
      ['Feed', 'T.tank.snapshot.food === 24'],
      ['+5 shrimp', 'T.tank.herd.all.length === 15'],
      ['25% water change', 'T.tank.water.pour > 0.9'],
      ['Air', 'T.tank.water.air.visible && T.tank.now.air > 0.1'],
      ['Air', '!T.tank.water.air.visible && T.tank.now.air < 0.1'],
      ['Light', 'T.tank.now.day < 0.3'],
      ['Light', 'T.tank.now.day > 0.7'],
      ['Light', 'T.tank.now.day < 0.3'],
    ]) {
      await page.tap(name);
      await page.until(sign, `${name} to show`, soon);
      if (name !== 'Air') assert.match(await page.get("$('#toast').textContent"), /Readings follow at 08:00|undone/);
    }
    assert.equal(await page.hour(), 7, 'the engine has not run yet');
    assert.match(await page.get("$('#describe').textContent"), /lights off.*15 shrimp.*Food sinking.*Fresh water/);
    // Each hour has its frame, but at an hour a second slow drawing can hide one from `until`.
    await page.run(`const look = () => {
      if (T.view.hour !== 8) return requestAnimationFrame(look);
      named('Pause').click();
      window.ran = true;
    }; look();`);
    await page.tap('Fast forward, 1 hour/s');
    await page.until('window.ran', 'the hour to run');
    assert.deepEqual(await page.get('[T.view.queued.length, T.tank.herd.all.length, T.tank.snapshot.food]'), [0, 15, 24]);
    const minutes = await page.get("$('#time').textContent");
    await page.step('Skip ahead, +1 hour', 1);
    assert.equal(await page.get("$('#time').textContent.slice(3)"), minutes.slice(3), 'a step keeps the minutes');
    // The lamp follows the bar to the minute, between two hours of the engine.
    await page.run(`const kind = JSON.parse(T.bridge.constructor.catalog()).care.findIndex((c) => /photoperiod/i.test(c.label));
      const from = (T.bridge.clock(0) % 86400) / 3600 + 4 / 3600;
      T.act({ do: 'care', side: 0, form: { kind, value: String(24 - 2 * from) } }); T.act({ do: 'speed', rate: 1 });`);
    await page.until('T.tank.now.day > 0.5', 'the lamp to follow the bar', 30000);
    const [clock, [from]] = await page.get('[T.bridge.clock(0) % 86400, T.view.lit]');
    assert(clock >= from * 3600 && clock < 10 * 3600, `lit at ${clock} s, light from ${from} h`);
    // The room has its own light, by the clock of the tank: how bright are the wall beside the tank and the water?
    const light = await page.run(`const { tank } = T, { key, state } = tank, gl = tank.renderer.getContext();
      const at = (hour, lights_on, steady = false) => {
        tank.show({ ...state, lights_on }, { key, alive: false, steady });
        tank.frame(0, hour);
        return [0.985, 0.5].map((x) => {
          const p = new Uint8Array(4 * 64);
          gl.readPixels(gl.drawingBufferWidth * x - 4, gl.drawingBufferHeight * 0.55, 8, 8, gl.RGBA, gl.UNSIGNED_BYTE, p);
          return p.reduce((sum, v, i) => sum + (i % 4 < 3 ? v : 0), 0) / 192;
        });
      };
      const seen = { day: at(15, false), night: at(23, false), evening: at(21, true), noon: at(12, true), dusk: at(17.5, false), held: at(3, false, true) };
      // Another tank is in its own light in its first picture, also while time runs.
      tank.show({ ...state, lights_on: false }, { key: key + 'b', alive: true });
      tank.frame(0.001, 23);
      return { ...seen, other: [tank.now.sky, tank.now.day] };`);
    const { day, night, evening, noon, dusk, held, other } = light, told = JSON.stringify(light);
    assert(day[0] > 90 && day[1] > 40 && night[0] < 40, `by day the room is bright without the lamp: ${told}`);
    assert(evening[0] < 0.6 * day[0] && evening[1] > 1.5 * day[1], `the lamp leaves the room dark at night: ${told}`);
    assert(noon[1] > 1.5 * day[1], `the lamp is the brighter light: ${told}`);
    assert(dusk[0] < day[0] - 15 && dusk[0] > night[0] + 15, `dusk comes by the clock: ${told}`);
    assert.deepEqual([held, other], [noon, [0, 0]], `fast days hold both lights, another tank is dark at once: ${told}`);
    // Two feeds in one hour, as by two rules, come in one picture and are two portions. One that is taken back is gone,
    // unless there are more than are drawn.
    assert.deepEqual(await page.run(`const { tank } = T, { key, state } = tank;
      tank.water.pellets = [];
      return [2, 1, 4, 3].map((n) => {
        tank.show({ ...state, fed: 1, given: [[state.given[0][0] + 1, n], ...state.given.slice(1)] }, { key, alive: false });
        return tank.water.pellets.length;
      });`), [24, 12, 36, 36]);
  },

  // In the close-up, leaves and twigs give way, and the view goes round what stays in front.
  async close(open) {
    const page = await open({ size: '900x600' });
    await page.drawn();
    // The same tank in every round, and the same shrimp in the same place: against one in the shade a trace of wood
    // would count for much.
    await page.run(`T.act({ do: 'seed', text: '42' });`);
    await page.tap('Start');
    await page.tap('Pause');
    const [wood, leaf, stayed, mirrored] = await page.run(`
      const THREE = await import('three'), { rng, shared } = await import('./tank/kit.js'), { Swap } = await import('./tank/swap.js');
      const { tank } = T, { herd, renderer, camera, ground, eye, world } = tank, frame = tank.frame.bind(tank);
      tank.frame = () => false;
      shared.uTime.value = 0;
      herd.clear();
      herd.r = rng(5);
      herd.sync(T.view.scene, true);
      const [s] = herd.all.filter(({ stage }) => stage === 'female').sort((a, b) => a.pos.y - b.pos.y);
      // Move on, and draw only the last frames: each takes long without a graphics card.
      const draw = tank.draw.bind(tank);
      const run = (frames, drawn = 0) => {
        for (let i = frames; i > 0; i--) {
          tank.draw = i > drawn ? () => {} : draw;
          frame(0.05);
        }
      };
      tank.alive = true;
      tank.follow(s);
      run(60);
      // The shrimp with something held before the lens: how much of the change is left when that gives way.
      const { samples } = tank.q, target = new THREE.WebGLRenderTarget(240, 160, { samples });
      const middle = tank.middle(s), { x, y } = middle.clone().project(camera);
      const left = (material) => {
        const held = new THREE.Mesh(new THREE.PlaneGeometry(0.2, 0.2), material);
        held.position.lerpVectors(camera.position, middle, 0.6);
        held.quaternion.copy(camera.quaternion);
        world.add(held);
        const { geometry } = held, swap = new Swap(held, [geometry, geometry], new THREE.Box3().setFromObject(held));
        tank.swaps.add(swap);
        const [free, given, taken] = [[false, 1], [true, 1], [true, 0]].map(([visible, near]) => {
          [held.visible, shared.uWatch.value.w] = [visible, near];
          draw(false);
          renderer.setRenderTarget(target);
          renderer.render(tank.scene, camera);
          renderer.setRenderTarget(null);
          const pixels = new Uint8Array(144);
          renderer.readRenderTargetPixels(target, x * 120 + 117, y * 80 + 77, 6, 6, pixels);
          return pixels;
        });
        world.remove(held);
        tank.swaps.delete(swap);
        const apart = (a) => a.reduce((sum, value, i) => sum + Math.abs(value - free[i]), 0);
        // Unless it hides something, there is nothing to give way.
        return apart(taken) > 0 ? apart(given) / apart(taken) : 1;
      };
      const trunk = [...tank.swaps].find(({ mesh }) => mesh.parent === world);
      // Without a root of its own the leaf would sway out of the picture.
      shared.uFlow.value = 0;
      const [wood, leaf] = [trunk.plain, tank.leafMaterials.crypt].map(left);
      // A twig comes in front of a shrimp that stands still: the view stays for a moment, and then goes round it.
      // Nothing was in front of it before: where it stopped, some wood can have been for a while.
      tank.herd.move = () => {};
      eye.crossed = 0;
      const { way } = eye, stayed = [];
      let first;
      ground.crossed = (p, from) => Number(from.clone().sub(p).angleTo((first ??= from.clone().sub(p))) < 0.3);
      for (const frames of [4, 20]) {
        run(frames);
        stayed.push(eye.way === way);
      }
      // The water's surface is drawn from below only while the picture shows it, so not beside a
      // shrimp low in the tank. From high above one, as round a twig, it can be in the picture.
      tank.wayTo = () => new THREE.Vector3(0, 0.37, 1);
      const { water } = tank, { refresh } = water, mirrored = [];
      let times;
      water.refresh = function (...rest) { times++; refresh.apply(this, rest); };
      for (const spot of [s, false]) {
        tank.follow(spot);
        run(60);
        times = 0;
        run(4, 4);
        mirrored.push(times > 0 === (!spot && ${gpu}));
      }
      return [wood, leaf, stayed, mirrored];`);
    assert(wood < 0.1 && leaf < 0.1, `wood hides ${wood} and a leaf ${leaf} of the shrimp`);
    assert.deepEqual(stayed, [true, false], 'a twig in front');
    assert.deepEqual(mirrored, [true, true], 'mirrored in the whole tank, not below it');
  },

  // An empty shell lies where a shrimp stood, a shrimp is seen to get out of one, and the page says once what it is.
  async molt(open) {
    const page = await open({ size: '900x600' });
    await page.drawn();
    await page.tap('Start');
    await page.tap('Pause');
    const seen = await page.run(`
      const { tank } = T, { herd } = tank, { shells } = herd, show = tank.show.bind(tank);
      const { key } = tank, scene = { ...tank.state, dead: [], shells: [] };
      const draw = (more, how) => (show({ ...scene, ...more }, { key, alive: false, ...how }), herd.pose());
      const drawn = () => [herd.counts.dead, Object.values(shells.casts).reduce((sum, { mesh }) => sum + mesh.count, 0)];
      const shell = (key, left = 1) => ({ key, stage: 'adult', length: 0.95, left });
      tank.frame = () => false;
      draw({ dead: [{ opacity: 1 }] });
      const dead = drawn();
      draw({ shells: [shell('x')] });
      const [lies] = shells.all, one = drawn();
      const bright = () => Math.max(...['female', 'male'].map((kind) => (shells.casts[kind].mesh.count ? shells.casts[kind].aShell.getY(0) : 0)));
      const fresh = bright();
      draw({ shells: [shell('x', 0.1)] });
      const fades = [bright() < 0.5 * fresh, shells.all[0] === lies];
      draw({});
      const gone = drawn();
      // Each of these lies near the shrimp that shed it.
      const from = [], shed = shells.shed.bind(shells);
      shells.shed = (...all) => { const shell = shed(...all); from.push(shell.by); return shell; };
      draw({ shells: ['p', 'q', 'r', 's', 't', 'u'].map((key) => shell(key)) });
      const near = Math.max(...shells.all.map(({ pos }, i) => Math.hypot(from[i].pos.x - pos.x, from[i].pos.z - pos.z) / from[i].size));
      // Time that flies shows no act. At an hour a second one of these finds the room.
      draw({ shells: [shell('y')] }, { alive: true });
      const quick = [shells.all[0].t === Infinity, shells.all[0].seen];
      let act = null;
      for (let i = 0; i < 20 && !act; i++) {
        draw({ shells: [shell('a' + i)] }, { alive: true, speed: 3600 });
        const [shed] = shells.all, s = shed.by, from = s?.pos.clone();
        let [most, out] = [0, null];
        for (let n = 0; n < 500; n++) {
          const was = s.pos.clone(), acting = s.mode === 'molt';
          herd.move(0.05, [], null);
          if (!acting) { if (out) break; continue; }
          most = Math.max(most, s.pos.distanceTo(was) / s.size / 0.05);
          if (s.mode !== 'molt') out = s.pos.clone();
        }
        if (!out) continue;
        for (let n = 0; n < 60; n++) herd.move(0.05, [], null);
        act = { most, off: out.distanceTo(shed.pos) / s.size, stirs: s.pos.distanceTo(out) / s.size, picks: s.eats };
      }
      // The next night's shells may take the place of one that a shrimp is still in.
      let stuck = null;
      const grown = herd.all.filter((s) => !s.young);
      for (let i = 0; i < 80 && stuck === null; i++) {
        const s = grown[i % grown.length];
        for (const other of herd.all) other.fresh = other !== s;
        draw({ shells: [shell('b' + i)] }, { alive: true, speed: 3600 });
        for (let n = 0; n < 60; n++) herd.move(0.05, [], null);
        if (s.mode !== 'molt') continue;
        draw({}, { alive: true, speed: 3600 });
        stuck = s.mode === 'molt' || s.fresh;
      }
      for (const s of herd.all) s.fresh = false;
      // A pause, a leap of the clock and the other side of a comparison, each in the middle of an act.
      let nights = 0, hours = 100;
      const clock = (list, how, more) => draw({ shells: list, ...more }, { alive: true, speed: 60, hours, ...how });
      const run = (n) => { for (let i = 0; i < n; i++) herd.move(0.05, [], null); };
      const paused = { alive: false, speed: 0 };
      const acting = () => {
        for (let i = 0; i < 80; i++) {
          clock([], paused);
          for (const s of herd.all) [s.spent, s.fresh] = [0, false];
          clock([shell('c' + ++nights)]);
          run(160);
          const [o] = shells.all;
          if (o.t > 0 && o.t < 11) return [o, o.by];
        }
      };
      const now = () => 'c' + nights;
      let [o, s] = acting();
      clock([shell(now())], paused);
      const pause = [s.mode, o.t < 11];
      hours += 168;
      clock([shell(now())], paused);
      const leap = [s.mode, o.t === Infinity, o.seen];
      [o, s] = acting();
      run(200);
      const rests = s.spent > 0;
      hours += 7;
      clock([shell(now())], paused);
      const rested = s.spent <= 0;
      acting();
      clock([{ ...shell(now()), length: 0.7 }, shell('d'), shell('e')], { key: key + '1' });
      const aside = [shells.all.map((o) => [o.t === Infinity, o.high, o.share]), herd.all.some((s) => s.mode === 'molt' || s.fresh)];
      // Back from a side whose shells were taken out, they lie where they did.
      const both = [shell('m'), shell('n')], lay = () => shells.all.map(({ pos }) => pos.toArray().join());
      clock(both, paused);
      const before = lay().join();
      clock([]);
      clock(both, { ...paused, key: key + '1' });
      const back = [lay().join() === before];
      clock([], { ...paused, key: key + '2' });
      clock([], { key: key + '2' });
      clock(both, { ...paused, key: key + '1' });
      back.push(lay().join() === before);
      // One that sinks lands with a pause, and stays there.
      clock([]);
      const some = ['f', 'g', 'h', 'i', 'j', 'k'].map((key) => shell(key));
      clock(some);
      run(3);
      clock(some, paused);
      run(1);
      const sunk = Math.max(...shells.all.map((o) => o.high));
      // With reduced motion a new one is there at once, though the clock runs.
      clock([shell('l')], { alive: false, reduced: true });
      const reduced = shells.all[0].seen;
      // They rest on the ground or the cushion of a tuft, not above it and not in a stone beside it.
      let [hover, buried] = [0, 0];
      for (let i = 0; i < 40; i++) {
        clock([], paused);
        clock(Array.from({ length: 12 }, (_, k) => shell(i + ' ' + k)), paused);
        for (const { spot: { leaf, p }, size } of shells.all) {
          const above = (y) => (leaf ? 0 : herd.ground.near(p.x, y, p.z) / size);
          if (above(p.y - herd.planting.holds(p)) > 0.15) hover++;
          if (above(p.y) < -0.15) buried++;
        }
      }
      // The one that sheds is the one that lays, and nobody loses or gets eggs while as many carry them, nor by a look at
      // the other side of a comparison where more do, or none.
      const carry = (berried, name, count, side = '') => {
        from.length = 0;
        clock(Array.from({ length: count }, (_, k) => shell(name + k)), { ...paused, key: key + side }, { shrimp: { ...scene.shrimp, berried } });
        return [herd.all.filter((s) => s.berried), [...from]];
      };
      carry(0, '', 0);
      const [first, shedders] = carry(2, 'A', 3), [same, others] = carry(2, 'B', 4);
      carry(4, '', 0, '1');
      const [again] = carry(2, 'B', 4);
      carry(0, '', 0, '1');
      const [anew] = carry(2, 'B', 4), [more, last] = carry(3, 'C', 2);
      const third = more.find((s) => !first.includes(s)), [left] = carry(1, '', 0);
      const stay = (list) => list.length === 2 && first.every((s) => list.includes(s));
      const eggs = [stay(same), stay(again), stay(anew), first.every((s) => shedders.includes(s)), !others.some((s) => first.includes(s)), last.includes(third), left[0] === third,
        !carry(1, 'D', scene.shrimp.adults)[1].includes(third)];
      // In running water one fades away once its stock is gone.
      draw({ shells: [shell('z')] }, { alive: true });
      draw({}, { alive: true });
      for (let n = 0; n < 100; n++) herd.move(0.05, [], null);
      herd.pose();
      const late = drawn();
      return { dead, one, near, fades, gone, quick, act, stuck, late, pause, leap, rests, rested, aside, back, sunk, reduced, hover, buried, eggs };`);
    assert.equal(seen.stuck, false, 'nobody stays in a shell that is gone');
    assert.deepEqual([seen.pause, seen.leap], [['molt', true], ['graze', true, 1]], 'a pause holds the act, a leap ends it');
    assert.deepEqual([seen.rests, seen.rested], [true, true], 'nobody keeps still for longer than the clock says');
    assert.deepEqual(seen.aside, [[[true, 0, 0.7], [true, 0, 0.95], [true, 0, 0.95]], false], 'those of another tank lie there');
    assert.deepEqual(seen.back, [true, true], 'the shells of the other side are where they were');
    assert.deepEqual([seen.sunk, seen.reduced], [0, 1], 'in place at once');
    assert.deepEqual(seen.eggs, Array(8).fill(true), 'eggs that jump, or are not where a shell was shed');
    assert.deepEqual([seen.hover, seen.buried], [0, 0], 'shells that hang above the ground, and in it');
    assert.deepEqual([seen.dead, seen.one, seen.gone, seen.late], [[1, 0], [0, 1], [0, 0], [0, 0]], 'a shell is no dead shrimp');
    assert(seen.near < 3, `the shell lies ${seen.near} lengths from its shrimp`);
    assert.deepEqual(seen.fades, [true, true], 'it fades where it lies');
    assert.deepEqual(seen.quick, [true, 1], 'the shell is simply there');
    const { most, off, stirs, picks } = seen.act;
    assert(off > 0.5 && off < 2, `it ends ${off} lengths from its shell`);
    assert(most < 5, `it moves at ${most} lengths a second`);
    assert(stirs < 0.02 && picks < 0.01, `it keeps still afterwards, but moved ${stirs}`);
    await page.send('Page.reload');
    await page.drawn();
    await page.tap('Start');
    await page.tap('Pause');
    const told = () => page.get("$('#say').textContent.includes('is an empty shell')");
    assert.equal(await told(), false);
    await page.step('Skip ahead, +7 days', 168);
    await page.step('Skip ahead, +7 days', 168);
    await page.until("T.view.scene.shells.length && $('#say').textContent.includes('is an empty shell')", 'the word on the shell');
    await page.run('const now = performance.now.bind(performance); performance.now = () => now() + 31000;');
    await page.step('Skip ahead, +1 hour', 1);
    assert.equal(await told(), false, 'it is said once');
    await page.close();
  },

  async calm(open) {
    const page = await open({ size: '412x915' });
    await page.drawn();
    await page.run("T.act({ do: 'seed', text: '42' });");
    await page.tap('Start');
    await page.tap('Pause');
    await page.run("for (let i = 0; i < 12; i++) T.act({ do: 'quick', side: 0, index: 1 });");
    await page.step('Skip ahead, +1 hour', 1);
    const hour = await page.hour();
    const save = JSON.parse(await page.get('T.bridge.file(false)'));
    const old = 'Shrimp died: 2 adult, 0 sub-adult, 0 juvenile';
    save.state.event_log.unshift({ day: 0, hour: 0, kind: 'ShrimpDied', severity: 'Warning', cause_codes: ['RoutineMortality'], summary: old });
    save.state.process_params.shrimp_base_mortality_per_day = 0.035;
    await page.tap('Details');
    await page.tap('History');
    for (const severity of ['Info', 'Warning']) {
      if (severity === 'Warning') save.state.water.temperature_c = save.state.environment.ambient_temp_c = 34;
      await page.load(JSON.stringify(save));
      await page.until(`T.view.day * 24 + T.view.hour === ${hour} && T.view.message?.text === 'Save loaded.'`, 'the prepared tank to load');
      await page.run("T.act({ do: 'step', hours: 24 });");
      await page.until(`!T.view.stepping && T.view.day * 24 + T.view.hour === ${hour + 24}`, 'the next night and its History');
      const deaths = "$$('.events li').filter((li) => li.lastChild.textContent.startsWith('Shrimp died:'))";
      // The words follow the clock a little later.
      await page.until(`${deaths}.length > 1`, 'the night just passed to have a row of its own');
      const rows = await page.get(`${deaths}.map((li) => [li.dataset.severity, li.lastChild.textContent])`);
      assert.deepEqual([rows[0][0], rows.at(-1)], [severity, ['Warning', old]]);
      if (severity === 'Info') {
        const [title, detail] = await page.get("[$('#say b').textContent, $('#say span').textContent]");
        assert.notEqual(title, 'Recent shrimp deaths.');
        assert.match(detail, /died lately of age or chance\./);
      }
      await page.fits('losses in History');
      await page.shot(`log-${severity.toLowerCase()}`);
    }
  },

  // Shrimp are as long as their brood has grown, and nobody jumps on the day it becomes a sub-adult.
  async young(open) {
    const page = await open({ size: '900x600' });
    await page.drawn();
    const sizes = await page.run(`const { tank } = T, { herd } = tank;
      const scene = { ...T.view.scene,
        shrimp: { adults: 0, females: 0, berried: 0, sub_adults: 0, juveniles: 1 }, lengths: [[], [], [0.2]] };
      const show = (hours, alive) => tank.show(scene, { key: 'sizes', hours, alive });
      show(1, false);
      const s = herd.all[0], before = s.size;
      scene.lengths[2][0] = 0.5;
      show(2, true);
      for (let i = 0; i < 30; i++) herd.move(0.05, []);
      const running = s.size / before;
      scene.lengths[2][0] = 0.6;
      show(170, false);
      return [herd.all[0] === s, running, s.size / s.fullSize];`);
    assert(sizes[0] && sizes[2] === 1, 'a paused skip shows the same shrimp at its current length');
    assert(sizes[1] > 1 && sizes[1] < 1.06, 'a running young shrimp grows gradually');
    const [mature, larger, lean, few, joined, aside, born, grown, older, crowd] = await page.run(`const { herd } = T.tank;
      const lengths = ([sub_adults, juveniles, adults = []], another = false) => {
        const shrimp = { adults: adults.length, females: adults.length / 2, berried: 0, sub_adults: sub_adults.length, juveniles: juveniles.length };
        herd.sync({ ...T.view.scene, shrimp, lengths: [adults, sub_adults, juveniles], dead: [] }, true, another !== true, another === true);
        return herd.all.map((s) => [s.seed, s.size, s.stage]).sort((a, b) => b[1] - a[1]);
      };
      herd.clear();
      const adults = [[0.8, 0.8], [1, 1], [0.9, 0.9], [], [0.8, 0.8], [1, 1, 0.8, 0.8]].map((adults) => lengths([[], [], adults]));
      adults.splice(3, 1);
      adults.push(lengths([[], [], [0.8, 0.8, 0.8, 0.8]], true));
      herd.clear();
      return [...adults, ...[[[], [0.2, 0.12]], [[], [0.874, 0.12]], [[0.874], [0.12]], [[0.874], [0.3, 0.12, 0.12]]].map(lengths)];`);
    for (const i of [0, 1]) assert(Math.abs(larger[i][1] / mature[i][1] - 1 / 0.8) < 1e-6, 'an adult grows on');
    assert.deepEqual(larger.map(([seed]) => seed), mature.map(([seed]) => seed), 'the same adults have grown');
    assert.deepEqual(lean, larger, 'nobody shrinks');
    for (const [seed, size] of few) assert(joined.some((s) => s[0] === seed && s[1] === size), 'nobody changes when larger ones are bought');
    const shrunk = aside.map(([seed, size]) => (size / joined.find((s) => s[0] === seed)[1]).toFixed(6)).sort();
    assert.deepEqual(shrunk, ['0.800000', '0.800000', '1.000000', '1.000000'], 'those of another tank have their own lengths');
    for (const day of [born, grown, older, crowd]) for (const s of day) s.pop();
    assert(Math.abs(grown[0][1] / born[0][1] - 0.874 / 0.2) < 1e-6, 'it is drawn as long as it has grown');
    assert.equal(grown[0][0], born[0][0], 'the same one has grown');
    assert.deepEqual(older, grown, 'nobody changes on the day it becomes a sub-adult');
    assert(crowd[1][1] > 2 * crowd[2][1], 'the largest brood is the longest');
    // The other side of a comparison has fewer, and meanwhile a female of this one lays: back here all are as they were.
    const [there, , again] = await page.run(`const { herd } = T.tank;
      herd.clear();
      return [[12, 4], [4, 1], [12, 5]].map(([adults, berried], i) => {
        const shrimp = { adults, females: adults / 2, berried, sub_adults: 0, juveniles: 4 };
        herd.sync({ ...T.view.scene, shrimp, lengths: [Array(adults).fill(1), [], Array(4).fill(0.3)], dead: [] }, true, false, i > 0);
        return Object.fromEntries(herd.all.map((s) => [s.seed, !!s.berried]));
      });`);
    const carriers = (herd) => Object.values(herd).filter(Boolean).length;
    assert.deepEqual(Object.keys(again).sort(), Object.keys(there).sort(), 'the same shrimp are back after a look at the other side');
    assert(Object.keys(there).every((k) => again[k] || !there[k]) && carriers(again) === 5, 'who carried eggs still does, and one more');
    // A look at a side just like this one and back changes nobody, also after the colony has grown and with reduced motion.
    const [mine, ...looks] = await page.run(`const { tank } = T, { scene } = T.view;
      const draw = (side, adults, berried) => {
        const shrimp = { adults, females: adults / 2, berried, sub_adults: 0, juveniles: 4 };
        tank.show({ ...scene, shrimp, lengths: [Array(adults).fill(1), [], Array(4).fill(0.3)], dead: [] }, { key: 'eggs:' + side, alive: false, steady: true, reduced: true });
        return tank.herd.all.map((s) => s.seed + ' ' + !!s.berried).sort();
      };
      // The first two clutches hatch, so those who carry are not the first in line.
      draw('a', 12, 4);
      return [draw('a', 14, 2), draw('b', 14, 2), draw('a', 14, 2)];`);
    assert.deepEqual(looks, [mine, mine], 'a look at the other side leaves shrimp and eggs as they are');
    // Adults, sub-adults, juveniles, those ever bought who stayed, and adults not full-grown. In three hours all grow up by a stage and a
    // brood hatches: in the second one is bought, in the third one is taken out again. In the last one is bought as a sub-adult goes.
    const hours = await page.run(`const { herd } = T.tank;
      return [[2, 0, 0, 0], [1, 1, 0, 0], [2, 1, 0, 1], [2, 1, 1, 1], [3, 1, 1, 1], [5, 1, 1, 2], [6, 1, 1, 2, 1], [7, 0, 1, 3, 1]].map(([adults, sub_adults, juveniles, bought, short = 0], i) => {
        const shrimp = { adults, females: 1, berried: 0, sub_adults, juveniles }, lengths = [Array(adults).fill(1).fill(0.75, adults - short), Array(sub_adults).fill(0.7), Array(juveniles).fill(0.2)];
        herd.sync({ ...T.view.scene, shrimp, lengths, bought: T.view.scene.bought + bought, dead: [] }, !i);
        return herd.all.map((s) => [s.seed, s.young ? s.stage : 'adult', !!s.poured]);
      });`);
    const fresh = hours.slice(1).map((now, i) => now.filter(([seed]) => !hours[i].some((s) => s[0] === seed)).map(([, ...s]) => s.join(' ')));
    const hatched = 'juvenile false';
    assert.deepEqual(fresh, [['subAdult false'], ['adult true'], [hatched], [hatched], ['adult true', hatched], [hatched], ['adult true']], 'only bought adults swim down from the surface');
    for (const i of [4, 5])
      for (const [was, is] of [['subAdult', 'adult'], ['juvenile', 'subAdult']]) {
        const [seed] = hours[i - 1].find((s) => s[1] === was);
        assert.equal(hours[i].find((s) => s[0] === seed)?.[1], is, `the ${was} of the hour before is a stage older`);
      }
    // Two are bought and one that lived here is taken out. And one is bought where the others have lost weight since they grew.
    const poured = await page.run(`const { herd } = T.tank;
      return [[[1, 1], [1, 1, 1], 2], [[1, 1], [0.92, 0.92], 0, [1, 0.92, 0.92], 1]].map((steps) => {
        herd.clear();
        let bought = T.view.scene.bought;
        const draw = (adults, more) => herd.sync({ ...T.view.scene, shrimp: { adults: adults.length, females: 1, berried: 0, sub_adults: 0, juveniles: 0 }, lengths: [adults, [], []], bought: (bought += more), dead: [] }, !more);
        draw(steps[0], 0);
        for (let i = 1; i < steps.length; i += 2) draw(steps[i], steps[i + 1]);
        return herd.all.filter((s) => s.poured).map((s) => s.share);
      });`);
    assert.deepEqual(poured, [[1, 1], [1]], 'as many full-grown ones swim in as were bought and stayed');
    const full = await page.run(`const { herd } = T.tank;
      herd.clear();
      const scene = { ...T.view.scene, bought: herd.bought, dead: [], lengths: [Array(60).fill(1), [], []],
        shrimp: { adults: 60, females: 30, berried: 0, sub_adults: 0, juveniles: 0, hidden: 1 } };
      herd.sync(scene, true);
      const residents = herd.all.map((s) => [s, s.pos.clone()]);
      herd.star = herd.all.at(-1);
      const bought = { ...scene, bought: scene.bought + 1, shrimp: { ...scene.shrimp, hidden: 2 } };
      herd.sync(bought, false);
      herd.sync(bought, false);
      const seen = [...herd.all, ...(herd.arrivals ?? [])].filter((s) => s.poured && s.pos.y >= herd.box.fill - s.size);
      return [seen.length, residents.every(([s, p]) => herd.all.includes(s) && s.pos.equals(p))];`);
    assert.deepEqual(full, [1, true], 'a purchase swims in once without displacing anyone already visible');
    const undone = await page.run(`const { herd } = T.tank;
      const scene = { ...T.view.scene, bought: herd.bought - 1, dead: [], lengths: [Array(60).fill(1), [], []],
        shrimp: { adults: 60, females: 30, berried: 0, sub_adults: 0, juveniles: 0, hidden: 1 } };
      herd.sync({ ...scene, bought: scene.bought + 2 }, false);
      const before = herd.arrivals.length;
      for (const more of [1, 0]) herd.sync({ ...scene, bought: scene.bought + more }, false);
      for (let i = 0; i < 40; i++) herd.finishArrivals(0.05);
      return [before, herd.arrivals.length];`);
    assert.deepEqual(undone, [2, 0], 'those given back one after the other do not swim on');
    const fades = await page.run(`const { herd } = T.tank;
      herd.clear();
      const draw = (n, still) => herd.sync({ ...T.view.scene, dead: [],
        shrimp: { adults: 0, females: 0, berried: 0, sub_adults: 0, juveniles: n, hidden: 20 },
        lengths: [[], [], Array(n).fill(0.3)] }, still);
      draw(62, true); const old = herd.all.slice(); draw(63, false);
      const added = herd.all.find(s => !old.includes(s));
      const first = added.opacity;
      herd.fade(0.6);
      const full = added.opacity;
      draw(62, false);
      const leaving = herd.departures.length;
      herd.fade(0.6);
      return [first, full, leaving, herd.departures.length, herd.all.every(s => old.includes(s))];`);
    assert.deepEqual(fades, [0, 1, 1, 0, true], 'a changing sample fades shrimp in and out and keeps those already on screen');
    const watched = await page.run(`const { herd } = T.tank;
      herd.clear();
      const draw = (lengths) => herd.sync({ ...T.view.scene, dead: [], lengths: [lengths, [], []],
        shrimp: { adults: lengths.length, females: 1, berried: 0, sub_adults: 0, juveniles: 0, hidden: 20 } }, true);
      draw([1, 0.9, 0.75]);
      const s = (herd.star = herd.all.find(s => s.share === 0.75));
      draw([1, 0.9, 0.75]);
      const same = s.share;
      draw([1, 0.9]);
      herd.star = null;
      return [same, s.share, herd.all.includes(s)];`);
    assert.deepEqual(watched, [0.75, 0.9, true], 'the one being watched stays in a changing sample at its own length');
    const lengths = await page.run(`const { herd } = T.tank, { SPECIES, VARIETIES } = await import('./tank/species.js');
      const shrimp = { adults: 0, females: 0, berried: 0, sub_adults: 0, juveniles: 0 };
      herd.clear();
      herd.sync({ ...T.view.scene, shrimp: { ...shrimp, juveniles: 1 }, lengths: [[], [], [0.4]], dead: [] }, true);
      herd.sync({ ...T.view.scene, shrimp, lengths: [[], [], []], dead: [{ opacity: 1 }] }, true);
      const [s] = herd.dead, { share } = s;
      // Its length, and the same share of one of its luck grown up in that species.
      const drawn = () => { const [least, most] = SPECIES[herd.variety.sp].male; return [s.size, (share * (least + s.luck * (most - least))) / 10]; };
      const own = drawn();
      herd.dress(VARIETIES.find(({ sp }) => sp !== herd.variety.sp));
      return [own, drawn()];`);
    for (const [drawn, due] of lengths) assert(Math.abs(drawn / due - 1) < 1e-6, `a dead young one is ${drawn} long, not ${due}`);
    assert(Math.abs(lengths[0][0] / lengths[1][0] - 1) > 0.01, 'the other species has another length');
  },

  // Shrimp walk on whatever holds them, the glass included, and swim now and then, without a jump or a hop.
  async moves(open) {
    const page = await open({ size: '900x600' });
    await page.drawn();
    await page.run(`T.act({ do: 'seed', text: '42' });`);
    await page.tap('Start');
    await page.until('T.tank.alive', 'the shrimp to start');
    await page.tap('Pause');
    await page.until('!T.tank.alive', 'the pause to reach the shrimp');
    // In three calls, for on a busy machine one would take longer than an answer may.
    await page.run(`
      const { rng, shared, V3 } = await import('./tank/kit.js'), { FILM, GLASS, WOOD } = await import('./tank/ground.js');
      const { herd, ground, world, swaps } = T.tank, was = new Map();
      T.tank.frame = () => false;
      // The same walk in every run: leaves sway by these, and food changes by the hour.
      [shared.uTime.value, shared.uFlow.value] = [0, 1];
      const over = (grams) => Array(5).fill(grams);
      // The front pane is all but wiped, the others are not.
      const food = { ...T.view.scene.food, hard: over(0.23).with(0, 0.023), leaves: 0.58, bed: 0.14, film: 0 };
      herd.clear();
      herd.r = rng(5);
      herd.moves.calm = 30;
      const shrimp = { adults: 40, females: 20, sub_adults: 5, juveniles: 15, berried: 5 };
      const lengths = [Array(40).fill(1), Array(5).fill(0.9), Array(15).fill(0.4)];
      herd.sync({ ...T.view.scene, shrimp, lengths, dead: [], food }, true);
      const seen = { speed: 0, jolt: 0, turn: 0, dart: 0, deep: 0, off: 0, swims: 0, glass: 0, front: 0, wood: 0, onWood: 0, lit: 0, offers: 0, offered: 0, bark: 0, sway: 0, up: 0, down: 0, walk: 0, squeezed: 0, landed: 0 };
      const most = (what, value) => (seen[what] = Math.max(seen[what], value));
      const before = ({ mode, what, n }) => mode !== 'swim' && what === GLASS && n.z < -0.75;
      for (let i = 0; i < 3600; i++) {
        shared.uTime.value += 1 / 60;
        herd.move(1 / 60, []);
        for (const s of herd.all) {
          const { size, mode, pos, dir, n, foot, what } = s, old = was.get(s);
          const now = { pos: pos.clone(), dir: dir.clone(), n: n.clone(), mode, v: new V3() };
          was.set(s, now);
          const water = mode === 'swim' || mode === 'dart';
          seen.swims += water / 3600 / herd.all.length;
          const blade = s.leaf && herd.blades.get(s.leaf.key, size);
          if (!water && !blade) most('off', Math.abs(ground.near(...foot)) / size);
          // Whoever stands on a leaf stays with it while it sways.
          if (blade && !s.leaf.to) most('sway', herd.blades.pose(blade, s.leaf, size).p.distanceTo(pos) / size);
          for (const x of [-0.4, -0.2, 0, 0.2, 0.4]) {
            const at = pos.clone().addScaledVector(dir, x * size).addScaledVector(n, 0.2 * size);
            // The tail bends out of the way.
            if (x >= -0.2 || Math.abs(s.flex) < 0.1) most('deep', -ground.near(...at) / size);
          }
          if (!old) continue;
          now.v.subVectors(pos, old.pos).multiplyScalar(60 / size);
          const dart = mode === 'dart' || old.mode === 'dart';
          most(dart ? 'dart' : 'speed', now.v.length());
          if (!dart && i > 1) most('jolt', now.v.distanceTo(old.v) * 60);
          most('turn', Math.max(dir.angleTo(old.dir), n.angleTo(old.n)) * 60);
        }
      }
      // The way out of the drawn wood is the way out of what the shrimp feel.
      const { position: P, normal: N } = [...swaps].find(({ mesh }) => mesh.parent === world).mesh.geometry.attributes;
      for (let i = 0; i < P.count; i++) {
        const [p, n] = [P, N].map((a) => new V3().fromBufferAttribute(a, i));
        const [out, into] = [0.04, -0.04].map((far) => ground.solid(...p.clone().addScaledVector(n, far)));
        seen.bark += (out > into) / P.count;
      }
      // Most of the places that a shrimp is offered on wood are in the light.
      for (let i = 0; i < 60000 && seen.offers < 300; i++) {
        const spot = herd.moves.spot(herd.all[0]);
        if (spot?.what === WOOD) [seen.offers, seen.offered] = [seen.offers + 1, seen.offered + (spot.n.y > 0) / 300];
      }
      // A pause holds a swimmer where it is and as large as it is, and one that finds no way on foot swims away.
      const { moves } = herd, { leg, haven, room } = moves;
      const [s, goal] = herd.all.map((o) => [o, o.mode === 'graze' && moves.haven(o)]).find(([, to]) => to);
      moves.launch(s, goal);
      for (let i = 0; i < 30; i++) herd.move(1 / 60, []);
      const at = s.pos.clone(), size = (s.size *= 0.9);
      T.tank.show({ ...T.view.scene, shrimp, lengths, dead: [], food }, { key: T.tank.key, alive: false, steady: false });
      seen.held = herd.all.includes(s) && s.mode === 'swim' && s.pos.distanceTo(at) === 0 && s.size === size;
      moves.leg = (o, ...rest) => o !== s && leg.call(moves, o, ...rest);
      moves.room = (o, ...rest) => o !== s && room.call(moves, o, ...rest);
      moves.haven = (o, ...rest) => (o === s && o.mode !== 'swim' ? null : haven.call(moves, o, ...rest));
      for (let i = 0; i < 12000; i++) {
        const stood = herd.all.map((o) => !!o.leaf);
        herd.move(1 / 20, []);
        herd.all.forEach((o, k) => o.mode === 'walk' && stood[k] !== !!o.leaf && seen[o.leaf ? 'up' : 'down']++);
        if (i === 600) at.copy(s.pos);
        seen.out ||= i > 600 && s.pos.distanceTo(at) > s.size;
        most('front', herd.all.filter(before).length);
        for (const { mode, what, n } of herd.all) if (mode !== 'swim' && what === WOOD) [seen.onWood, seen.lit] = [seen.onWood + 1, seen.lit + (n.y > 0)];
      }
      // Every walk that starts on a leaf's stalk comes to an end.
      const { blades } = herd, on = (o) => blades.list.find(({ key }) => blades.get(key, o.size) && blades.climbs(blades.get(key, o.size), o.size));
      const climber = herd.all.find((o) => o !== s && on(o)), { key } = on(climber);
      for (let i = 0; i < 40; i++) {
        climber.leaf = { key, t: 0.3, yaw: 0, roll: 0 };
        climber.mode = 'walk';
        blades.cling(climber);
        blades.wander(climber, herd.r);
        let steps = 0;
        while (climber.leaf?.to && steps < 2400) steps += 1, blades.step(moves, climber, 1 / 20, food);
        most('walk', steps / 20);
        // Once it is off the leaf its back turns with calm.
        for (let k = 0; k < 30 && !climber.leaf; k++) {
          const n = climber.n.clone();
          moves.tread(climber, 1 / 60, { vf: 0, vs: 0, spin: 0 });
          most('turn', n.angleTo(climber.n) * 60);
        }
      }
      // Whoever steps on to a leaf has room there, and whoever swims to one lands where it has swayed to.
      const leaves = blades.list.filter(({ key }) => blades.get(key, climber.size) && blades.climbs(blades.get(key, climber.size), climber.size));
      for (const blade of leaves) {
        for (let a = 0; a < 6; a++) {
          climber.leaf = null;
          climber.dir.set(Math.cos(a), 0, Math.sin(a));
          blades.mount(climber, blade.key, herd.r);
          seen.squeezed += !!climber.leaf && !blades.fits(blades.pose(blade, climber.leaf, climber.size), climber.size);
        }
        const leaf = { key: blade.key, t: 0.8, yaw: 0, roll: 0 }, goal = { ...blades.pose(blade, leaf, climber.size), leaf, path: [] };
        if (!blades.fits(goal, climber.size) || !herd.free(goal.p, climber, 0.54)) continue;
        climber.pos.copy(goal.p).addScaledVector(goal.n, 2 * climber.size);
        moves.launch(climber, goal);
        for (let i = 0; i < 600 && climber.goal === goal; i++) {
          shared.uTime.value += 1 / 60;
          moves.swim(climber, 1 / 60);
        }
        if (climber.leaf === leaf) [seen.landed, seen.sway] = [seen.landed + 1, Math.max(seen.sway, blades.pose(blade, leaf, climber.size).p.distanceTo(climber.pos) / climber.size)];
      }
      // One that is held off its place looks for another, and so does one whose leaf jumps away as the plant grows.
      const home = moves.haven(climber);
      moves.launch(climber, home);
      for (let i = 0; i < 600 && climber.goal === home; i++) {
        climber.path = [];
        climber.pos.copy(home.p).addScaledVector(home.n, 0.33 * climber.size);
        moves.swim(climber, 1 / 60);
      }
      seen.freed = climber.goal !== home;
      Object.assign(climber, { mode: 'graze', leaf: { key: leaves[0].key, t: 0.8, yaw: 0, roll: 0 } });
      blades.cling(climber);
      climber.pos.y += 3 * climber.size;
      blades.step(moves, climber, 1 / 60, food);
      seen.freed &&= climber.mode === 'swim';
      // Also when it sees nowhere to go yet.
      Object.assign(climber, { mode: 'graze', leaf: { key: leaves[0].key, t: 0.8, yaw: 0, roll: 0 } });
      blades.cling(climber);
      climber.pos.y += 3 * climber.size;
      moves.haven = () => null;
      blades.step(moves, climber, 1 / 60, food);
      delete moves.haven;
      seen.freed &&= climber.mode === 'swim';
      // Nor does a leaf that jumps carry off who is about to land on it.
      const jumps = leaves[0], tip = { key: jumps.key, t: 0.8, yaw: 0, roll: 0 }, aim = { ...blades.pose(jumps, tip, climber.size), leaf: tip, path: [] };
      climber.leaf = null;
      climber.pos.copy(aim.p).addScaledVector(aim.n, 0.3 * climber.size);
      moves.launch(climber, aim);
      const here = climber.pos.clone();
      jumps.at.x += 3 * climber.size;
      moves.swim(climber, 1 / 60);
      jumps.at.x -= 3 * climber.size;
      seen.kept = climber.pos.distanceTo(here) < 0.1 * climber.size && climber.afloat;
      window.walked = { seen, shrimp, food, over };`);
    const seen = await page.run(`
      const { rng, V3 } = await import('./tank/kit.js'), { BED, FILM, GLASS, STONE, WOOD } = await import('./tank/ground.js');
      const { herd } = T.tank, { seen, shrimp, food, over } = window.walked;
      // Food decides: the same shrimp on clean and on green panes, and below still, old water.
      seen.under = {}; // the share under the water's surface
      seen.long = {}; // standing on the back and on the front pane, for whatever reason
      const wiped = { hard: [0.01, 1.5, 1.5, 1.5, 1.5] };
      for (const [name, more] of [['clean', { hard: over(0) }], ['green', { hard: over(1.5) }], ['filmed', { film: 0.6 }], ['wiped', wiped]]) {
        [seen[name], seen.under[name], seen.long[name]] = [0, 0, [0, 0]];
        // Few find the film, so that one walk alone says little of it.
        const steps = name === 'filmed' ? 7200 : 2400;
        for (let i = 0; i < steps; i++) {
          if (i % 2400 === 0) {
            herd.clear();
            herd.sync({ ...T.view.scene, shrimp, lengths: [Array(40).fill(1), [], []], dead: [], food: { ...food, ...more } }, true);
          }
          herd.move(1 / 20, []);
          const there = ({ mode, what }) => mode === 'graze' && what === (name === 'filmed' ? FILM : GLASS);
          seen[name] += herd.all.filter((s) => there(s) && s.eats > 0.5).length / steps / herd.all.length;
          seen.under[name] += herd.all.filter(({ mode, what }) => mode === 'graze' && what === FILM).length / steps / herd.all.length;
          for (const { mode, what, n } of herd.all)
            if (mode !== 'swim' && what === GLASS && Math.abs(n.z) > 0.75) seen.long[name][Number(n.z < 0)]++;
        }
      }
      // They spread over the tank where leaves have as much food as stones and wood. One walk alone says little.
      for (let walk = 1; walk <= 8; walk++) {
        herd.clear();
        herd.r = rng(walk);
        herd.sync({ ...T.view.scene, shrimp, lengths: [Array(40).fill(1), [], []], dead: [], food: { ...food, leaves: 0.23 } }, true);
        for (let i = 0; i < 1200; i++) {
          herd.move(1 / 20, []);
          for (const { mode, what } of herd.all)
            if (mode !== 'swim' && mode !== 'dart') for (const [name, kind] of [['glass', GLASS], ['wood', WOOD]]) seen[name] += (what === kind) / 9600 / herd.all.length;
        }
      }
      // Food on the bed below the stone or the wood that one grazes on: it goes the way that is there, or swims.
      const { ground, box, herd: { moves } } = T.tank, none = { adults: 0, females: 0, sub_adults: 0, juveniles: 0, berried: 0 };
      [seen.sets, seen.comes, seen.hop, seen.onFoot, seen.behind] = [0, 0, 0, 0, 0];
      for (let i = 0; i < 40; i++) {
        const r = (herd.r = rng(i)), young = i % 4 > 1;
        herd.clear();
        herd.sync({ ...T.view.scene, shrimp: { ...none, ...(young ? { juveniles: 1 } : { adults: 1, females: 1 }) }, lengths: young ? [[], [], [0.4]] : [[1], [], []], dead: [], food }, true);
        const [s] = herd.all, at = new V3();
        for (let far = 0, spot; !(far > 1.5 && far < 5);) {
          if ((spot = moves.spot(s))?.what !== [STONE, WOOD][i % 2]) continue;
          at.set(spot.foot.x + r.r(-4, 4) * s.size, 0, spot.foot.z + r.r(-4, 4) * s.size);
          at.y = ground.floor(at.x, at.z) + 0.018;
          const open = Math.abs(at.x) < 0.45 * box.w && Math.abs(at.z) < 0.4 * box.d && moves.stand(at, new V3(1, 0, 0), s.size)?.what === BED;
          far = open ? at.distanceTo(spot.foot) / s.size : 0;
          if (far > 1.5 && far < 5) moves.place(s, spot);
        }
        Object.assign(s, { t: 0, rest: 0, sated: false });
        const near = () => s.mode !== 'swim' && s.foot.distanceTo(at) < 1.5 * s.size;
        seen.sets++;
        let swam = false;
        for (let k = 0; k < 3600 && !near(); k++) {
          const was = s.pos.clone();
          // It grows on the way, and its body keeps up with its feet.
          if (young && k % 300 === 0) s.fullSize *= 1.01;
          herd.move(1 / 60, [at]);
          if (s.way) seen.behind = Math.max(seen.behind, s.pos.distanceTo(s.foot) / s.size);
          swam ||= s.mode === 'swim';
          seen.hop = Math.max(seen.hop, was.distanceTo(s.pos) / s.size);
        }
        seen.comes += near();
        seen.onFoot += young && near() && !swam;
      }
      // The food goes while it is on its way there.
      const [s] = herd.all;
      seen.astray = 0;
      for (let i = 0; i < 40; i++) {
        herd.r = rng(i);
        moves.place(s, moves.spot(s, { on: 'floor' }) ?? s.over);
        const at = s.foot.clone().add(new V3((i % 2 ? 3 : -3) * s.size, 0, 0));
        s.t = 0;
        for (let k = 0; k < 300 && !s.way; k++) herd.move(1 / 60, [at]);
        if (!s.way) continue;
        // Every other one is startled just then, and does not feed where it comes down.
        const flips = i % 4 > 1 && moves.dart(s);
        herd.move(1 / 60, []);
        for (let k = 0; flips && k < 3600 && s.mode !== 'graze'; k++) herd.move(1 / 60, []);
        seen.flips = (seen.flips ?? 0) + !!flips;
        seen.astray += (flips ? s.meal || s.mode !== 'graze' : s.way) ? 100 : 1;
      }
      return seen;`);
    const stuck = await page.run(`
      const { rng, shared, V3 } = await import('./tank/kit.js'), { FILM, GLASS, STONE } = await import('./tank/ground.js');
      const { herd, ground } = T.tank, { moves } = herd, { shrimp, food } = window.walked, seen = { wet: 0, wait: 0, stood: 0, leaps: 0, turned: 0, swum: 0, nearer: 0, grazes: 0, landed: 0, tight: 0, swept: 0 };
      const crowd = { ...T.view.scene, shrimp, lengths: [Array(40).fill(1), Array(5).fill(0.9), Array(15).fill(0.4)], dead: [], food };
      const start = (scene, seed) => (herd.clear(), (herd.r = rng(seed)), herd.sync(scene, true), herd.all);
      // All look for a way to food at once: nobody stands and waits for long.
      for (const s of start(crowd, 7)) s.t = 0;
      const fed = herd.all.map((s) => s.foot.clone().addScaledVector(s.dir, 3 * s.size)).map(({ x, z }) => new V3(x, ground.floor(x, z) + 0.018, z));
      for (let i = 0; i < 900; i++) {
        herd.move(1 / 60, fed);
        for (const s of herd.all) {
          s.held = s.search && s.t < 0 ? (s.held ?? 0) + 1 / 60 : 0;
          seen.wait = Math.max(seen.wait, s.held);
        }
      }
      // One in a nook, whose every way out ends at the stone, takes hold of what is beside it.
      const one = { ...crowd, shrimp: { adults: 1, females: 1, sub_adults: 0, juveniles: 0, berried: 0 }, lengths: [[1], [], []] };
      for (let i = 0; i < 6; i++) {
        const [s] = start(one, i);
        let spot;
        while (spot?.what !== STONE) spot = moves.spot(s);
        moves.place(s, spot);
        const behind = () => ({ ...spot, p: spot.p.clone().addScaledVector(spot.n, -2 * s.size), path: [] });
        moves.haven = behind;
        s.pos.addScaledVector(s.n, 0.3 * s.size);
        moves.launch(s, behind());
        let k = 0;
        while (k < 3600 && s.mode === 'swim') herd.move(1 / 60, []), k++;
        delete moves.haven;
        seen.wet = Math.max(seen.wet, k / 60);
      }
      // Whoever takes hold of what is beside it does so the way it has room for.
      for (let i = 0; i < 40; i++) {
        const [s] = start(one, i), goal = { ...moves.spot(s), path: [] }, dir = goal.dir?.clone();
        if (!dir || goal.leaf) continue;
        moves.launch(s, goal);
        seen.turned = Math.max(seen.turned, dir.angleTo(goal.dir));
      }
      // One that swims off beside something solid does not turn into it.
      const [s] = start(one, 1), r = herd.r, { w, d } = T.tank.box;
      const room = () => Math.min(...[[-0.45, 0.2], [-0.2, 0.2], [0, 0.2], [0.2, 0.2], [0.46, 0.27]].map(([x, y]) => ground.near(...s.pos.clone().addScaledVector(s.dir, x * s.size).addScaledVector(s.n, y * s.size)))) / s.size;
      for (let i = 0; i < 4000; i++) {
        const a = r() * 7, x = r.r(-0.45, 0.45) * w, z = r.r(-0.45, 0.45) * d;
        s.pos.set(x, ground.floor(x, z) + r.r(0.1, 1.5) * s.size, z);
        [s.dir, s.n].forEach((v, k) => v.set(...[[Math.cos(a), 0, Math.sin(a)], [0, 1, 0]][k]));
        const was = room();
        if (was < 0.01 || was > 0.05) continue;
        const p = s.pos.clone().addScaledVector(new V3(-s.dir.z, 0, s.dir.x), (i % 2 ? 4 : -4) * s.size);
        moves.hover(s, { p, n: s.n.clone(), dir: s.dir.clone(), curl: 0 }, [p.clone()]);
        Object.assign(s, { afloat: false, age: 1, whirl: 2.4 });
        moves.swim(s, 1 / 60);
        seen.tight++;
        seen.swept = Math.max(seen.swept, was - room());
      }
      // A hatchling goes to food at the other end of the tank in stages, each within half a minute. So it does to the
      // wood when nothing else has anything to graze.
      const small = { ...one, shrimp: { ...one.shrimp, adults: 0, females: 0, juveniles: 1 }, lengths: [[], [], [0.12]] };
      const bare = { ...small, food: { ...food, hard: [0, 0, 0, 0, 0.3], bed: 0, film: 0, leaves: 0 } };
      for (let i = 0; i < 12; i++) {
        const given = i < 6, [s] = start(given ? small : bare, i % 6), { box } = T.tank;
        moves.place(s, moves.spot(s, { near: new V3(-0.4 * box.w, 0, 0.3 * box.d), on: 'floor' }) ?? s.over);
        const at = new V3(0.2 * box.w, 0, 0.3 * box.d);
        at.y = ground.floor(at.x, at.z) + 0.018;
        const far = at.distanceTo(s.foot);
        const there = () => (given ? at.distanceTo(s.foot) < 0.1 * far : s.mode === 'graze' && s.eats > 0);
        for (let k = 0, wet = 0; k < 7200 && !there(); k++) {
          herd.move(1 / 20, given ? [at] : []);
          wet = s.mode === 'swim' ? wet + 1 / 20 : 0;
          seen.swum = Math.max(seen.swum, wet);
        }
        seen[given ? 'nearer' : 'grazes'] += given ? at.distanceTo(s.foot) < 0.5 * far : there();
      }
      // One whose leaf went while it swam lands, however far off the only food is.
      for (let i = 0; i < 6; i++) {
        const [s] = start({ ...bare, food: { ...bare.food, hard: [0, 0, 0, 0, 0], film: 0.6 } }, i), { box } = T.tank;
        s.pos.set((0.1 * i - 0.3) * box.w, 0.6 * box.fill, 0.1 * box.d);
        moves.hover(s, { p: s.pos.clone(), n: new V3(0, 1, 0), dir: s.dir.clone(), curl: 0 });
        for (let k = 0; k < 1800 && s.mode === 'swim'; k++) herd.move(1 / 20, []);
        seen.landed += s.mode !== 'swim';
      }
      // The film that one swims to is gone after a leap of time: it goes elsewhere.
      const filmed = { ...one, food: { ...food, film: 0.6 } };
      for (let i = 0; i < 20; i++) {
        const [s] = start(filmed, i);
        let goal;
        for (let k = 0; k < 400 && goal?.what !== FILM; k++) goal = moves.haven(s);
        if (goal?.what !== FILM) continue;
        seen.leaps++;
        moves.launch(s, goal);
        for (let k = 0; k < 30; k++) herd.move(1 / 60, []);
        herd.sync({ ...one, food: { ...food, film: 0 } }, i % 2 > 0, i % 2 > 0);
        for (let k = 0; k < 1800 && s.mode === 'swim'; k++) herd.move(1 / 60, []);
        seen.stood += s.what === FILM;
      }
      // A newborn on a leaf that sways beside wood or stone stays out of it, and keeps the leaf.
      const [newborn] = start(small, 1), { blades } = herd, { size } = newborn;
      Object.assign(seen, { leaves: 0, kept: 0, sunk: 0, beside: 0, carried: 0, led: 0, adrift: 0, near: 9, home: 0, tops: 0, over: 0 });
      for (const blade of blades.list.filter(({ key }) => blades.get(key, size))) for (const t of [0.6, 0.72, 0.84]) {
        const leaf = { key: blade.key, t, yaw: 0, roll: 0 }, pose = blades.pose(blade, leaf, size);
        if (!blades.fits(pose, size) || ground.near(...pose.p) > 0.08) continue;
        Object.assign(newborn, { mode: 'graze', leaf, t: 99 });
        blades.cling(newborn);
        for (let i = 0; i < 300 && newborn.leaf === leaf; i++) {
          if (i === 60) blades.wander(newborn, herd.r);
          shared.uTime.value += 1 / 20;
          blades.step(moves, newborn, 1 / 20, []);
          seen.sunk = Math.max(seen.sunk, -moves.clearance(newborn));
        }
        [seen.leaves, seen.kept] = [seen.leaves + 1, seen.kept + (newborn.leaf === leaf)];
      }
      // Nor is one that sees nowhere to go carried through the pane beside its leaf when the flow gets stronger.
      const nowhere = Object.assign(Object.create(moves), { haven: () => null, outward: () => null });
      for (const blade of blades.list.filter(({ key }) => blades.get(key, size))) {
        const leaf = { key: blade.key, t: 0.72, yaw: 0, roll: 0 }, { x } = blade.at;
        shared.uFlow.value = 0.6;
        blade.at.x += T.tank.box.w / 2 - 0.04 - blades.pose(blade, leaf, size).p.x;
        Object.assign(newborn, { mode: 'graze', leaf, t: 99, penned: 0 });
        seen.beside += blades.cling(newborn);
        for (let i = 0; i < 240 && newborn.leaf; i++, shared.uTime.value += 1 / 60) {
          shared.uFlow.value = Math.min(3, shared.uFlow.value + 1 / 30);
          blades.step(nowhere, newborn, 1 / 60, []);
          seen.carried = Math.max(seen.carried, newborn.leaf ? -moves.clearance(newborn) : 0);
        }
        [blade.at.x, shared.uFlow.value] = [x, 1];
      }
      // One that found no way out of a nook on foot comes down outside it.
      const [lost] = start({ ...bare, food: { ...bare.food, hard: [0, 0, 0, 0, 0] } }, 2);
      for (let i = 0; i < 4000 && seen.led < 20; i++) {
        const at = moves.spot(lost, { any: true });
        if (!at || at.leaf || ground.near(at.p.x, at.p.y + 0.6 * size, at.p.z) > 0.45 * size) continue;
        moves.place(lost, at);
        moves.decide(Object.assign(lost, { penned: 9, camp: at.foot }), []);
        if (lost.mode !== 'swim' || !lost.afloat) continue;
        seen.led++;
        for (let k = 0; k < 600 && lost.mode === 'swim'; k++) herd.move(1 / 20, []);
        seen.adrift += lost.mode === 'swim';
        seen.near = Math.min(seen.near, lost.pos.distanceTo(at.p) / size);
      }
      // Nor does it go back to its old place from a mouth that is four lengths off.
      for (let i = 0; i < 40; i++) {
        const at = moves.spot(lost, { on: 'floor' }) ?? lost.over, mouth = at.p.clone().addScaledVector(at.n, 4.2 * size);
        moves.place(lost, at);
        Object.assign(Object.create(moves), { outward: () => [mouth], spot: () => at }).decide(Object.assign(lost, { penned: 9, camp: at.foot }), []);
        seen.home += !!lost.next;
      }
      // Nobody walks over the top of a pane to hang where there is no film.
      const [climber] = start(one, 1), { box } = T.tank;
      for (let i = 0; i < 12; i++) {
        const spot = moves.stand(new V3((i / 12 - 0.45) * box.w, box.fill - 0.3 * climber.size, -box.d / 2), new V3(1, 0.3, 0), climber.size);
        if (spot?.what !== GLASS) continue;
        moves.place(climber, spot);
        Object.assign(climber, { mode: 'walk', t: 99, act: { to: spot.foot.clone().add(new V3(1.5, 0.3, 0.8).multiplyScalar(climber.size)), pace: 0.4, t: 14 } });
        for (let k = 0; k < 300 && climber.what !== FILM; k++) herd.move(1 / 20, []);
        seen.tops++;
        seen.over += climber.what === FILM;
      }
      return seen;`);
    const said = JSON.stringify(seen);
    assert(seen.clean < 0.001 && seen.green > 0.15 && seen.filmed > 0.06, `not where their food is: ${said}`);
    assert(seen.under.green < 0.001, `they hang where there is no film: ${said}`);
    const front = ([back, front]) => front / back;
    assert(front(seen.long.green) > 0.4 && front(seen.long.wiped) < 0.2, `a wiped pane does not empty: ${said}`);
    assert(seen.speed < 4 && seen.jolt < 90 && seen.turn < 3 && seen.dart < 12, `a jump: ${said}`);
    assert(seen.swims > 0.002 && seen.swims < 0.06, `too much or too little in the water: ${said}`);
    assert(seen.glass > 0.1 && seen.glass < 0.22 && seen.wood > 0.1, `not spread over the tank: ${said}`);
    assert(seen.front <= 3 && seen.lit > 0.55 * seen.onWood && seen.offers === 300 && seen.offered > 0.72, `not where the light and the keeper's cloth leave food: ${said}`);
    assert(seen.held && seen.out && seen.freed && seen.kept && seen.walk < 100, `moved in a pause, or stuck for good: ${said}`);
    assert(seen.up && seen.down && seen.landed && !seen.squeezed && seen.sway < 0.1, `not on leaves, or not with them: ${said}`);
    assert(seen.deep < 0.02 && seen.off < 0.12, `in or off something solid: ${said}`);
    assert(seen.bark > 0.8, `wood turned inside out: ${said}`);
    assert(seen.comes >= 0.7 * seen.sets && seen.hop < 0.08, `no way down to food close by: ${said}`);
    assert(seen.onFoot >= 10 && seen.behind < 0.5, `the young do not walk down to food: ${said}`);
    assert(stuck.wait < 2 && stuck.wet < 30 && stuck.leaps > 10 && !stuck.stood, `waits, treads water or goes where nothing is left: ${JSON.stringify(stuck)}`);
    assert(stuck.turned < 1e-6 && stuck.tight > 9 && stuck.swept < 0.005, `turns into what is beside it: ${JSON.stringify(stuck)}`);
    assert(stuck.swum > 1 && stuck.swum < 30 && stuck.nearer > 3 && stuck.grazes > 3 && stuck.landed === 6, `a hatchling swims far, or not to its food: ${JSON.stringify(stuck)}`);
    assert(stuck.leaves > 9 && stuck.kept > 0.8 * stuck.leaves && stuck.sunk < 0.05 && stuck.beside > 9 && stuck.carried < 0.02, `a newborn walks from its leaf or is carried into wood: ${JSON.stringify(stuck)}`);
    assert(stuck.led === 20 && !stuck.adrift && stuck.near > 3 && !stuck.home && stuck.tops > 5 && !stuck.over, `back into its nook, or under a bare surface: ${JSON.stringify(stuck)}`);
    assert(seen.astray > 5 && seen.astray <= 40 && seen.flips > 2, `goes on to food that is gone: ${said}`);
  },

  // A keeper rubs the front pane with the mouse or a finger. The glass clears along the stroke in the next picture and
  // the view stays, one rubbing is one care action, and after it a drag looks around again.
  async rub(open) {
    for (const size of ['1440x860', '412x915', '360x740']) {
      const page = await open({ size });
      await page.drawn();
      await page.tap('Nano cycle');
      await page.tap('Start');
      await page.tap('Pause');
      await page.until('!T.tank.fresh && !T.asked && T.tank.now.front === T.tank.targets().front', 'the paused tank to be drawn');
      // Nothing but the glass may differ between two pictures: strong algae, and nobody on the way.
      await page.run(`const { tank } = T, { show } = tank;
        tank.show = ({ algae: [front, ...others], patches: [parts, ...more], ...scene }, how) => show.call(tank, { ...scene,
          algae: [0.6, ...others], patches: [parts.map((p) => ({ ...p, algae: (p.algae * 0.6) / front })), ...more],
          shrimp: { ...scene.shrimp, females: 0, adults: 0, sub_adults: 0, juveniles: 0 }, lengths: [[], [], []] }, how);
        tank.show(tank.state, { key: tank.key, alive: false }); tank.frame(0);`);
      const middle = await page.get(`(() => { const { left, right, top, bottom } = $('#tank').getBoundingClientRect();
        return { x: (left + right) / 2, y: (top + bottom) / 2 - 40, wide: Math.min(right - left, 900) }; })()`);
      const [from, to] = [-0.2, 0.2].map((x) => [middle.x + x * middle.wide, middle.y]);
      // How green the picture is, on the stroke and well above it.
      const green = () => page.run(`const { tank } = T; tank.changed = true; tank.frame(0);
        const c = new OffscreenCanvas(${size.replace('x', ', ')}).getContext('2d'); c.drawImage(tank.renderer.domElement, 0, 0, ${size.replace('x', ', ')});
        return [${middle.y}, ${middle.y - 90}].map((y) => { const d = c.getImageData(${from[0] + 30}, y - 4, ${to[0] - from[0] - 60}, 8).data;
          let sum = 0; for (let i = 0; i < d.length; i += 4) sum += d[i + 1] - d[i + 2]; return sum / d.length * 4; });`);
      const yaw = () => page.get('[T.tank.aim.yaw, T.tank.aim.pan]');
      const view = await yaw();
      await page.tap('Clean glass');
      await page.tap('Rub', '#parts');
      assert.match(await page.get("$('#rub p').textContent"), /Rub the glass/);
      await page.fits('rubbing');
      const before = await green();
      // Two points far apart, as of a fast swipe.
      const cells = () => page.get(`(T.view.scene.patches[0].find((p) => p.algae === 0)?.cells ?? []).map((row) => row.toString(2).padStart(32, '0'))`);
      await page.drag(from, to);
      const after = await green();
      assert(before[0] - after[0] > 4 && before[0] - after[0] > 4 * Math.abs(before[1] - after[1]), `${size}: ${before} to ${after}`);
      await page.until('T.view.queued.length === 1', 'the rubbing among the care');
      assert.doesNotMatch(await page.get("$('#toast').hidden ? '' : $('#toast').textContent"), /Rubbing/);
      const rows = (await cells()).filter((row) => row.includes('1'));
      assert(rows.length >= 2 && rows.every((row) => /^0*1{5,}0*$/.test(row)), `a stroke with gaps: ${rows}`);
      await page.drag(from.with(1, from[1] + 60), to.with(1, to[1] + 60));
      await page.until('T.view.scene.patches[0].find((p) => p.algae === 0).cells.filter(Boolean).length > 3', 'the second stroke');
      assert.deepEqual([await page.get('T.view.queued.length'), await yaw()], [1, view]);
      if (size !== '360x740') await page.shot(`rub-${size}`);
      // A finger that stays after two of them zoomed neither wipes nor turns the view.
      await page.run(`const canvas = $('#tank'), { setPointerCapture } = canvas;
        canvas.setPointerCapture = () => {};
        const go = (type, pointerId, x) => canvas.dispatchEvent(new PointerEvent('pointer' + type, { pointerId, clientX: x, clientY: ${middle.y} }));
        go('down', 8, 100); go('down', 9, 200); go('move', 9, 220); go('move', 9, 200); go('up', 9, 200); go('move', 8, 160); go('up', 8, 160);
        T.tank.shrimpAt = () => { window.chosen = true; };
        go('down', 8, 100); go('down', 9, 200); go('up', 9, 200); go('up', 8, 100);
        delete T.tank.shrimpAt;
        canvas.setPointerCapture = setPointerCapture;`);
      assert.deepEqual([await page.get('T.view.queued.length'), await yaw()], [1, view], 'after a pinch');
      assert.equal(await page.get('window.chosen'), undefined, 'two fingers that touch choose no shrimp');
      await page.tap('Undo', '#rub');
      await page.until('T.tank.panes.now.every((x) => x === 1)', 'the glass to be as before the rubbing');
      assert.deepEqual([await page.get('T.view.queued'), await page.get('T.view.scene.patches[0]')], [[], []]);
      await page.drag(from, to);
      await page.until('T.view.queued.length === 1', 'the rubbing after the one taken back');
      // The hour turns while rubbing stays on: a stroke inside what was rubbed before is a new wipe.
      for (const off of [-30, 30]) await page.drag(from.with(1, from[1] + off), to.with(1, to[1] + off));
      await page.tap('Fast forward, 1 hour/s');
      await page.until('!T.view.queued.length', 'the hour to turn');
      await page.tap('Pause');
      await page.drag([from[0] + 40, from[1]], [to[0] - 40, to[1]]);
      await page.until('T.view.queued.length === 1', 'the stroke in the next hour');
      await page.tap('Done', '#rub');
      await page.drag(from, to);
      assert.notDeepEqual(await yaw(), view, 'the view does not turn again');
      assert.equal(await page.get('T.view.queued.length'), 1);
      await page.step('Skip ahead, +1 hour', 1);
      assert(await page.get('T.view.scene.patches[0].length > 1 && !T.view.queued.length'));
      await page.close();
    }
    // On a phone two fingers bring each cell of the pane clear of the controls, from a turned view too.
    for (const [size, yaw] of [['360x740', 0], ['412x915', 0.62], ['915x412', 0]]) {
      const page = await open({ size });
      await page.drawn();
      await page.tap('Start');
      await page.tap('Pause');
      await page.run(`T.tank.aim.yaw = ${yaw}`);
      await page.tap('Clean glass');
      await page.tap('Rub', '#parts');
      await page.run(`const canvas = $('#tank');
        window.clear = (x, y) => document.elementFromPoint(x, y) === canvas;
        canvas.setPointerCapture = () => {};
        window.go = (type, pointerId, clientX, clientY) =>
          canvas.dispatchEvent(new PointerEvent('pointer' + type, { pointerId, clientX, clientY }));
        // Place the view at its goal at once.
        window.settle = () => [1, 2, 3].forEach(() => { T.tank.placeCamera(); Object.assign(T.tank.view, T.tank.aim); });
        const { now } = T.tank.panes, wiped = new Set();
        window.two = (dx, dy) => {
          const before = String(now), steps = Math.max(Math.abs(dx), Math.abs(dy)) / 5;
          go('down', 1, 90, 300); go('down', 2, 210, 300);
          for (let i = 1; i <= steps; i++) for (const x of [90, 210]) go('move', x === 90 ? 1 : 2, x + (dx * i) / steps, 300 + (dy * i) / steps);
          go('up', 1, 0, 0); go('up', 2, 0, 0);
          settle();
          return String(now) === before;
        };
        window.wipe = () => {
          for (let y = 2; y < innerHeight; y += 12) for (let x = 2; x < innerWidth; x += 12)
            if (clear(x, y) && !T.tank.beside({ x, y })) { go('down', 1, x, y); go('up', 1, x, y); }
          now.forEach((x, i) => { if (i % 4 === 0 && x === 0) wiped.add(i); });
          return wiped.size;
        };
        settle();`);
      let wiped = await page.get('wipe()');
      assert(wiped > 0 && wiped < 640, `cells clear of the controls at first: ${wiped}`);
      const [on, back, down] = [[-290, 0], [290, 0], [0, 170]];
      for (const [dx, dy] of [[900, -900], on, on, down, back, back, down, on, on]) {
        assert(await page.get(`two(${dx}, ${dy})`), 'two fingers wipe nothing');
        wiped = await page.get('wipe()');
      }
      assert.equal(wiped, 640, `cells at ${size}`);
      // The engine keeps no patches of a pane that is even again.
      await page.until("T.view.queued[0]?.includes(', 100% of it rubbed') && !T.view.scene.patches[0].length", 'a clean pane');
      assert.equal(await page.get('T.view.queued.length'), 1, 'one care action');
      await page.tap('Undo', '#rub');
      await page.until('!T.view.queued.length && T.view.scene.algae[0] > 0', 'all of it to be taken back');
      // One pointer beside the pane, or the arrow keys, move the view too.
      const at = () => page.get('[T.tank.aim.pan, T.tank.aim.rise]');
      await page.run('T.tank.aim.pan = T.tank.view.pan = NaN');
      await page.run("$('#tank').focus()");
      await page.key('0');
      await page.until('T.tank.view.pan === 0 && T.tank.camera.position.x === 0', 'a view that is a number again');
      await page.run(`T.tank.home(); settle();
        const beside = [...Array(innerHeight).keys()].map((y) => ({ x: 180, y })).find((p) => clear(p.x, p.y) && T.tank.beside(p));
        go('down', 1, beside.x, beside.y); go('move', 1, beside.x + 40, beside.y + 40); go('up', 1, beside.x + 40, beside.y + 40);
        settle(); $('#tank').focus()`);
      const [pan, rise] = await at();
      assert(pan < 0 && rise > 0, `the view after a drag beside the pane: ${[pan, rise]}`);
      await page.key('ArrowRight');
      await page.key('ArrowDown');
      const keyed = await at();
      assert(keyed[0] > pan && keyed[1] < rise, `the view after two arrow keys: ${keyed}`);
      assert.equal(await page.get('T.view.queued.length'), 0, 'neither wipes');
      await page.close();
    }
    // Beside a shrimp the view stays with it, so rubbing lets go of it and shows the pane.
    const phone = await open({ size: '412x915', reduced: true });
    await phone.drawn();
    for (const name of ['Start', 'Pause', 'Details', 'Shrimp', 'Watch one up close']) await phone.tap(name);
    await phone.until('T.tank.snapshot.near > 0.95', 'the close-up');
    await phone.run('T.tank.aim.yaw = 0.5');
    await phone.tap('Clean glass');
    await phone.tap('Rub', '#parts');
    await phone.until('T.tank.snapshot.near < 0.05', 'the whole tank');
    assert.deepEqual(await phone.get("[$('#near').hidden, T.tank.aim.yaw]"), [true, 0]);
    // Two fingers of the browser's own touch input, the second a little later.
    const fingers = (type, ...at) =>
      phone.send('Input.dispatchTouchEvent', { type, touchPoints: at.map((x, id) => ({ x, y: 400, id })) });
    await fingers('touchStart', 100);
    await fingers('touchStart', 100, 200);
    for (const by of [20, 40, 60]) await fingers('touchMove', 100 - by, 200 - by);
    await fingers('touchEnd');
    await phone.until('T.tank.camera.position.x > 0.1', 'two fingers to move the view');
    // With reduced motion one frame has to bring a view that was pushed too far to its edge.
    const beyond = await phone.run('T.tank.move(0, 9999); T.tank.frame(0); return T.tank.view.rise - T.tank.aim.rise');
    assert.equal(beyond, 0, 'the picture stays beyond the edge');
    assert.equal(await phone.get('T.view.queued.length'), 0, 'two fingers wipe nothing');
    await phone.run("$('#tank').focus()");
    await phone.key('0');
    await phone.until('T.tank.camera.position.x === 0', 'the view from the front');
    await phone.drag([160, 400], [200, 400]);
    await phone.until('T.view.queued.length === 1', 'the stroke after both are lifted');
    // A finger that stays down while the rubbing is taken back goes on with nothing.
    await phone.run(`const canvas = $('#tank');
      canvas.setPointerCapture = () => {};
      window.go = (type, pointerId, clientX) =>
        canvas.dispatchEvent(new PointerEvent('pointer' + type, { pointerId, clientX, clientY: 400 }));
      go('down', 8, 100); go('move', 8, 140);`);
    await phone.tap('Undo', '#rub');
    const clean = 'T.tank.panes.now.every((x) => x === 1)';
    await phone.until(clean, 'the glass as before the stroke');
    await phone.run("go('move', 8, 200)");
    assert(await phone.get(clean), 'the stroke goes on after Undo');
    // It still counts, so that another beside it moves the view and wipes nothing.
    await phone.run("go('down', 9, 240); go('move', 9, 280); go('up', 9, 280); go('up', 8, 200)");
    assert(await phone.get(clean), 'the second of two fingers rubs');
    await phone.run("go('down', 8, 160); go('move', 8, 200)");
    await phone.until('T.view.queued.length === 1', 'the stroke');
    // That finger stays down through Done. Its stroke is over, and the next one rubs.
    await phone.tap('Done', '#rub');
    await phone.tap('Clean glass');
    await phone.tap('Rub', '#parts');
    const left = await phone.get('String(T.tank.panes.now)');
    await phone.run("go('move', 8, 260); go('up', 8, 260)");
    assert.equal(await phone.get('String(T.tank.panes.now)'), left, 'a stroke from before Done goes on');
    await phone.run("go('down', 8, 260); go('move', 8, 300); go('up', 8, 300)");
    await phone.until('T.view.queued.length === 2', 'a stroke after it');
    // Nor does it rub the other tank of a comparison.
    await phone.run("T.act({ do: 'new_tank' }); T.act({ do: 'start', compare: true }); T.act({ do: 'pause' })");
    await phone.tap('Clean glass');
    await phone.tap('Rub', '#parts');
    await phone.run("go('down', 8, 100); go('move', 8, 140); $$('button.side').find((e) => e.ariaPressed !== 'true').click()");
    await phone.until(clean, 'the glass of the other tank');
    await phone.run("go('move', 8, 200); go('up', 8, 200)");
    assert(await phone.get(clean), 'the stroke goes on in the other tank');
    await phone.close();
    // The same by keyboard, with a part by its name.
    const page = await open({ size: '1100x700' });
    await page.drawn();
    await page.tap('Start');
    await page.tap('Pause');
    await page.run("named('Clean glass').focus()");
    await page.key('Enter');
    await page.run("named('Upper half').focus()");
    await page.key('Enter');
    await page.run("named('Front', '#panes').focus()");
    await page.key('Enter');
    assert.deepEqual(await page.get('T.view.queued'), ['Clean glass 1 · front pane, upper half']);
    // A rubbing takes all that it passes, also where that wipe came first: it stays clean when the wipe is taken back.
    await page.tap('Rub', '#parts');
    // Until the first picture after Start the pane lies lower, and a drag from beside it moves the view.
    await page.until('!T.tank.beside({ x: 550, y: 200 })', 'the tank in its place');
    await page.drag([550, 200], [550, 420]);
    await page.until('T.view.queued.length === 2', 'the rubbing after the upper half');
    await page.tap('Upper half', '#parts');
    await page.tap('Front', '#panes');
    await page.until('T.view.queued.length === 1', 'the upper half to be taken back');
    const rubbed = await page.get('T.view.scene.patches[0].find((p) => p.algae === 0).cells.map(Boolean)');
    assert(rubbed.slice(0, 10).some(Boolean) && rubbed.slice(10).some(Boolean), `only a part of the stroke is clean: ${rubbed}`);
    await page.key('Escape');
    assert.equal(await page.get('nameOf(document.activeElement)'), 'Clean glass');
  },

  // A keeper wipes one pane by its button: it looks clean at once, the others stay, and a second tap takes it back.
  async glass(open) {
    for (const [size, reduced] of [['1440x860'], ['412x915', true], ['915x412'], ['360x740']]) {
      const page = await open({ size, reduced });
      await page.drawn();
      await page.tap('Nano cycle');
      await page.tap('Start');
      await page.tap('Pause');
      await page.until('!T.tank.fresh && !T.tank.alive && T.tank.now.front === T.tank.targets().front', 'the paused tank to be drawn');
      const algae = () => page.get('[T.tank.now.front, T.tank.now.back, T.tank.now.left, T.tank.now.right, T.tank.now.rock]');
      const tall = await page.get("$('#dock').getBoundingClientRect().height");
      await page.tap('Clean glass');
      assert.deepEqual(await page.get("all('#panes button').map(nameOf)"), [
        ...['Front', 'Back', 'Left', 'Right', 'All'].map((name) => `${name}, light green`),
        'Done',
      ]);
      await page.fits('panes');
      assert((await page.get("$('#dock').getBoundingClientRect().height")) <= tall, 'the choice covers more of the tank');
      const before = await algae();
      assert(before.every((share) => share > 0.05));
      // The note gives way to a lasting line after some seconds, which a slow renderer may take for one frame.
      await page.run(`window.said = []; new MutationObserver(() => said.push($('#toast').textContent))
        .observe($('#toast'), { childList: true, characterData: true, subtree: true });`);
      await page.tap('Left, light green', '#panes');
      await page.until('T.tank.now.left === 0 && !T.asked', 'the wiped pane to look clean');
      assert.deepEqual(await algae(), before.with(2, 0));
      assert.match(await page.get("$('#describe').textContent"), /Front, back and right panes: light green. Left pane: clean/);
      assert.match((await page.get('said')).join(), /Clean left pane. Readings follow at/);
      assert.equal(await page.get("named('Left, clean').getAttribute('aria-pressed')"), 'true');
      if (reduced === undefined || size === '412x915') await page.shot(`glass-${size}`);
      await page.tap('Left, clean', '#panes');
      assert.deepEqual([await page.get('T.view.queued.length'), await page.get("nameOf($('#panes').children[2])")], [0, 'Left, light green']);
      await page.tap('Left, light green', '#panes');
      await page.tap('Done', '#panes');
      await page.step('Skip ahead, +1 hour', 1);
      const { glass, algae: [front, , left] } = await page.get('T.view.scene');
      assert.deepEqual([glass, left < 0.01 && front > 0.05], [['light green', 'light green', 'clean', 'light green'], true]);
      await page.close();
    }

    // By keyboard, and back to where it started.
    const page = await open({ size: '1100x700' });
    await page.drawn();
    await page.tap('Start');
    await page.tap('Pause');
    const at = () => page.get('nameOf(document.activeElement)');
    await page.run("named('Clean glass').focus()");
    await page.key('Enter');
    assert.equal(await at(), 'Front, thin film');
    await page.key('Tab');
    await page.key('Enter');
    assert.deepEqual([await at(), await page.get('T.view.queued.join()')], ['Back, clean', 'Clean glass 1 · back pane']);
    await page.key('Escape');
    assert.equal(await at(), 'Clean glass');
    // A pane wiped while time runs is clean in the next picture too.
    assert.deepEqual(await page.run(`const { tank } = T, { key, state } = tank;
      tank.show({ ...state, algae: [1, 1, 1, 1, 1] }, { key, alive: false });
      tank.frame(0);
      const given = (n) => [...state.given.slice(0, 2), [1e6, n]];
      tank.show({ ...state, algae: [0, 1, 1, 1, 1], given: given(1) }, { key, alive: true });
      const wiped = [tank.now.front, tank.now.back];
      // And one wiped a little while algae still come in goes to what is left. What a night takes does not end that.
      tank.show({ ...state, algae: [0.1, 0.1, 1, 1, 1] }, { key, alive: false });
      tank.frame(0);
      tank.show({ ...state, algae: [1, 1, 1, 1, 1] }, { key, alive: true });
      tank.show({ ...state, algae: [0.99, 0.8, 1, 1, 1] }, { key, alive: true });
      const night = [tank.now.front, tank.now.back];
      tank.show({ ...state, algae: [0.98, 0.8, 1, 1, 1], given: given(1) }, { key, alive: true });
      return [...wiped, ...night, tank.now.front];`), [0, 1, 0.1, 0.1, 0.98]);
  },

  // Two tanks with different care, on a phone held sideways.
  async sideways(open) {
    const page = await open({ size: '844x390' });
    await page.drawn();
    await page.tap('Start a comparison');
    await page.tap('Details');
    await page.tap('Care');
    await page.type('Name of this side', 'Fed daily');
    await page.pick('Action', 'Feed');
    await page.type('Every … days (1–365)', '1');
    await page.tap('Add rule');
    const value = () => page.get("$('#care-value').value");
    const usual = await value();
    await page.tap('Edit rule 1');
    await page.run("$('#care-value').value = '0.5'");
    await page.type('At hour (0–23)', '9');
    await page.tap('Update rule 1');
    assert.equal(await value(), usual, 'the amount of the rule stays in the form');
    await page.tap('Edit rule 1');
    assert.equal(await value(), '0.5');
    // The rule under edit, with what was typed, survives a look at the setup page.
    await page.run("$('#care-value').value = '0.7'; T.act({ do: 'new_tank' }); T.act({ do: 'back' });");
    await page.tap('Details');
    await page.tap('Care');
    assert.deepEqual([await value(), await page.get("!!named('Update rule 1')")], ['0.7', true], 'the setup page ends the edit');
    await page.tap('Cancel edit');
    assert.match(await page.get("$('.rules li span').textContent"), /09:00/);
    await page.type('Every … days (1–365)', '0');
    await page.tap('Add rule');
    assert.equal(await page.get("$('#message').dataset.ok"), 'false', 'a rule every 0 days is refused');
    await page.tap('Dismiss message');
    await page.type('Every … days (1–365)', '2');
    await page.tap('Add rule');
    await page.tap('Remove rule 2');
    assert.equal(await page.get('T.view.panel.length'), 1);
    await page.fits('rules');
    await page.tap('Close');
    assert.equal(await page.get("$('#vitals .side b').textContent"), 'A · Fed daily');
    await page.step('Skip ahead, +7 days', 168);
    await page.fits('both tanks');
    await page.shot('sideways-both');
    // The shrimp of the other side set out from where these are, or go along with the leaf that they stand on.
    await page.run(`const { tank } = T, { show, herd } = tank;
      tank.show = (...now) => {
        const was = herd.all.map((s) => [s, s.pos.clone()]);
        show.apply(tank, now);
        window.kept ??= was.filter(([s, p]) => herd.all.includes(s) && s.pos.distanceTo(p) < 0.1 * s.size).length / was.length;
      };`);
    await page.tap('Show B');
    assert.equal(await page.get('T.view.side'), 1);
    assert((await page.get('window.kept')) > 0.8, 'the shrimp leapt when the side was switched');
    const [a, b] = await page.get('T.view.sides.map((s) => JSON.stringify(s.vitals))');
    assert.notEqual(a, b, 'different care gives different readings');
    await page.tap('Summary');
    await page.shot('sideways-summary');
    const csv = await page.saved('Download CSV');
    assert(csv.text.split('\n').length > 160);
    const save = await page.saved('Download comparison');
    await page.tap('History');
    assert((await page.get('document.querySelectorAll(\'.line[data-side="1"]\').length')) > 0);
    await page.run("$('#panel svg[role=img]').focus()");
    await page.key('ArrowLeft');
    assert.match(await page.get("$('#panel [role=status]').textContent"), /near day/);
    await page.load('{"broken": true}');
    await page.until("T.view.message?.ok === false", 'a refused comparison load');
    assert.equal(await page.get('T.view.side'), 1);
    await page.tap('Dismiss message');
    await page.tap('Close');
    await page.load(save.text, true);
    // The file waits a second at most, which a slow renderer can take to answer.
    await page.run(`const { setTimeout } = window;
      window.setTimeout = (what, ms) => setTimeout(what, ms === 1000 ? 20000 : ms);`);
    await page.tap('Feed', 'body', async () => {
      await page.run('releaseRead(); await pendingRead; await new Promise(requestAnimationFrame);');
      assert.equal(await page.get('T.view.side'), 1, 'the pending file waits for the tap');
    });
    assert.equal(await page.get('T.view.side'), 1);
    assert.deepEqual(await page.get('T.view.queued'), ['Feed 0.02 g']);
    await page.tap('Summary');
    // The tank in view goes on as it is when it is kept, and when a comparison starts from it.
    const herd = () => page.get("T.tank.herd.all.map((s) => [s.seed, s.berried, ...s.pos.toArray()].join(' '))");
    const there = await herd();
    await page.tap('Keep B');
    assert.equal(await page.get('T.view.stage'), 'tank');
    assert(there.length > 0);
    assert.deepEqual(await herd(), there, 'the kept side draws the same shrimp');
    await page.run("T.act({ do: 'compare' })");
    assert.equal(await page.get('T.view.stage'), 'compare');
    assert.deepEqual(await herd(), there, 'the comparison begins with the same shrimp');
    const comparison = JSON.parse(save.text);
    comparison.sides[1].stopped = '<sample>';
    comparison.sides[0].rules[0].action = { CleanGlass: { pane: 'Front', fraction: 1, part: { Cells: Array(20).fill(255) } } };
    await page.load(JSON.stringify(comparison));
    // A comparison is in view already, so its name tells when the file was read.
    await page.until("T.view.sides[0].name === 'Fed daily'", 'the comparison to load');
    assert.equal(await page.get('T.view.stage'), 'compare');
    // A rule that rubs keeps its cells while its days are edited.
    await page.tap('Care');
    await page.tap('Edit rule 1');
    await page.tap('Queue for next hour');
    assert.deepEqual(await page.get('T.view.queued'), ['Clean glass 1 · front pane, 25% of it rubbed']);
    await page.type('Every … days (1–365)', '3');
    await page.tap('Update rule 1');
    assert.match(await page.get("$('.rules li span').textContent"), /front pane, 25% of it rubbed · every 3 days/);
    assert.equal(await page.get("all('#panel option').some((o) => o.textContent === 'As rubbed')"), false);
    await page.tap('B', '#pair');
    assert.equal(await page.get("$('#say span').textContent"), '<sample>');
    assert.equal(await page.get("!!document.querySelector('#say sample')"), false);
    // A stroke on the side that has stopped clears the glass in the picture, and the engine's refusal brings it back.
    await page.run("$('#shut').click()");
    await page.tap('Clean glass');
    await page.tap('Rub', '#parts');
    await page.run(`const { panes } = T.tank, { wipe } = panes;
      panes.wipe = (cells) => { const fresh = wipe.call(panes, cells); window.cleared = Math.min(...panes.now); return fresh; };`);
    const [wide, high] = await page.get('[innerWidth, innerHeight]');
    await page.drag([wide * 0.4, high * 0.4], [wide * 0.6, high * 0.4]);
    await page.until('window.cleared === 0 && T.tank.panes.now.every((x) => x === 1)', 'the refused stroke to go');
    await page.until("!$('#toast').hidden && $('#toast').dataset.ok === 'false'", 'the reason for the refusal');
    assert.equal(await page.get("$('#toast').textContent"), 'B has stopped: <sample>');
  },

  // With reduced motion the picture changes only when the tank does.
  async still(open) {
    const page = await open({ size: '360x780', reduced: true });
    await page.drawn();
    await page.tap('Nano cycle');
    await page.fits('setup');
    await page.tap('Start');
    await page.tap('Pause');
    await page.until('!T.asked', 'the page to rest');
    const [picture, frames] = [await page.shot('still'), await page.get('T.frames')];
    await delay(400);
    assert.equal(await page.get('T.frames'), frames, 'nothing is drawn at rest');
    assert.equal(await page.shot(), picture);
    await page.step('Skip ahead, +1 day', 24);
    await page.until('!T.asked', 'the page to rest again');
    assert.notEqual(await page.shot(), picture);
    // A film on the water shows from above, and goes with the engine's.
    const filmed = async (film) => {
      await page.run(`const { scene } = T.view; T.tank.aim.pitch = 0.36;
        T.tank.show({ ...scene, food: { ...scene.food, film: ${film} } }, { key: T.tank.key, alive: false, reduced: true }); T.tank.changed = true;
        dispatchEvent(new Event('resize')); await new Promise(requestAnimationFrame);`);
      await page.until('!T.asked', 'the film to be drawn');
      return page.shot();
    };
    const [calm, dull, again] = [await filmed(0), await filmed(0.4), await filmed(0)];
    assert(calm !== dull && calm === again, 'the film does not show on the water');
    await page.run('T.tank.home()');
    await page.until('!T.asked', 'the view from in front');
    const drawn = await page.get('T.frames');
    await page.run("$('#tank').focus()");
    await page.key('ArrowRight');
    await page.until('T.tank.view.pan !== 0 && !T.asked', 'the view to turn');
    assert((await page.get('T.frames')) - drawn <= 3, 'the view turns without gliding');
    await page.fits('tank');
    await page.tap('Menu');
    await page.fits('menu');
    await page.tap('Set up a new tank');
    await page.tap('Back to your tank');
    assert.equal(
      await page.hour(),
      await page.get("+$('#date').textContent.slice(4) * 24 + parseInt($('#time').textContent)"),
    );
  },

  // The keyboard alone starts a tank, looks around and closes the sheet.
  async keyboard(open) {
    const page = await open({ size: '1100x700' });
    await page.drawn();
    const tabTo = async (name) => {
      for (let i = 0; i < 40; i++) {
        await page.key('Tab');
        if (await page.get(`/^${name}/.test(nameOf(document.activeElement))`)) return;
      }
      assert.fail(`Tab never reaches ${name}`);
    };
    await tabTo('Show all');
    await page.key('Enter');
    assert.match(await page.get('nameOf(document.activeElement)'), /^Orange Sakura/, 'the first new card');
    // Another pick from the short list drops the last one, which moves the picked card.
    await page.key('Enter');
    await page.run("$('.groups button').click()");
    await tabTo('Wild type');
    await page.key('Enter');
    await page.until("!nameOf($('.picker .card')).startsWith('Orange')", 'the short list without the last pick');
    assert.match(await page.get('nameOf(document.activeElement)'), /^Wild type/, 'the picked card');
    await tabTo('Warm room');
    await page.key('Enter');
    await tabTo('Start$');
    assert.equal(await page.get('getComputedStyle(document.activeElement).outlineStyle'), 'solid');
    await page.key('Enter');
    await page.until('T.view.running', 'Enter to start the tank');
    for (const running of [false, true]) {
      await page.key(' ', 'Space');
      await page.until(`T.view.running === ${running}`, 'Space to pause and go on');
    }
    for (const name of ['Fast forward, 1 hour', 'Fast forward, 1 day', 'Fast forward, 7 days']) {
      await tabTo(name);
      await page.key('Enter');
      assert((await page.inForce()).startsWith(name));
    }
    // Space on the button in force pauses, and then goes on at its speed.
    for (const name of ['Pause', 'Fast forward, 7 days/s', 'Pause']) {
      await page.key(' ', 'Space');
      assert.equal(await page.inForce(), name);
    }
    await page.run('document.activeElement.blur()');
    await page.key(' ', 'Space');
    assert.equal(await page.inForce(), 'Fast forward, 7 days/s');
    await tabTo('Pause');
    await page.key('Enter');
    assert.equal(await page.inForce(), 'Pause');
    const from = await page.hour();
    await page.run("$('#tank').focus()");
    await tabTo('Skip ahead');
    await page.key('Enter');
    await page.until(`T.view.day * 24 + T.view.hour === ${from + 1}`, 'the hour to be skipped');
    await tabTo('Details');
    await page.key('Enter');
    await page.until("$('#sheet-title') === document.activeElement", 'focus in the sheet');
    await page.key('Escape');
    assert.equal(await page.get('nameOf(document.activeElement)'), 'Details');
    assert.equal(await page.get("document.activeElement.getAttribute('aria-expanded')"), 'false');
    await page.run("$('#tank').focus()");
    await page.key('ArrowRight');
    await page.until('Math.abs(T.tank.view.yaw) > 0.01', 'the arrow keys to turn the tank');
    assert.match(await page.get("$('#describe').textContent"), /Day \d/);
  },

  // What the page says when something is missing or fails.
  async faults(open) {
    const startup = "!$('#startup').hidden && $('#startup').textContent";
    const late = open({ size: '412x915', path: 'late/' });
    const bare = await open({ size: '412x915', before: 'delete globalThis.WebAssembly;' });
    assert.match(await bare.until(startup), /needs WebAssembly/);
    await bare.shot('no-wasm');
    const broken = await open({ size: '412x915', path: 'broken/' });
    assert.match(
      await broken.until(`/could not/.test($('#startup').textContent) && $('#startup').textContent`),
      /could not start/,
    );
    broken.expected = /WebAssembly|wasm/i;

    const flat = await open({
      size: '412x915',
      before: `const get = HTMLCanvasElement.prototype.getContext;
        HTMLCanvasElement.prototype.getContext = function (kind, ...rest) {
          return /webgl/.test(kind) ? null : get.call(this, kind, ...rest); };`,
    });
    assert.match(await flat.until("!$('#flat').hidden && $('#flat').textContent"), /needs WebGL 2/);
    await flat.tap('Start');
    await flat.until("$('#time').textContent > '07:00:01'", 'time to run without a picture');
    await flat.tap('Fast forward, 1 hour/s');
    await flat.until('T.view.hour >= 8', 'the engine to run without a picture');
    await flat.shot('no-webgl');
    flat.expected = /WebGL context/;

    // The graphics go once while the page still loads, and once more while it runs.
    const lost = await open({
      size: '1100x700',
      before: `const get = HTMLCanvasElement.prototype.getContext;
        HTMLCanvasElement.prototype.getContext = function (...of) {
          const context = get.apply(this, of);
          if (/webgl/.test(of[0]) && !globalThis.gone) {
            globalThis.gone = context.getExtension('WEBGL_lose_context');
            setTimeout(() => gone.loseContext());
          }
          return context; };`,
    });
    await lost.until("/stopped/.test($('#flat').textContent) && !$('#flat').hidden", 'the message about the early loss');
    await lost.tap('Draw the tank again');
    await lost.drawn();
    await lost.tap('Start');
    await lost.tap('Pause');
    await lost.run("T.tank.renderer.getContext().getExtension('WEBGL_lose_context').loseContext()");
    await lost.until("!$('#flat').hidden && !$('#problem').hidden", 'the message about the lost picture');
    await lost.tap('Dismiss');
    await lost.tap('Draw the tank again');
    await lost.drawn();
    await delay(900);
    assert((await lost.colours()) > 60, 'the tank is drawn again');
    await lost.run("setTimeout(() => { throw Error('on purpose'); })");
    await lost.until(
      "/on purpose/.test($('#problem').textContent) && !$('#problem').hidden",
      'an error to show',
    );
    lost.expected = /Context Lost|on purpose|graphics stopped/i;

    const waiting = await late;
    assert.match(
      await waiting.until("/Still loading/.test($('#startup').textContent) && $('#startup').textContent"),
      /slow/,
    );
    await waiting.until("$('#startup').hidden", 'a slow start to end');
  },

  // Stems starve in the bee tank's soft water, and no tank starts that way.
  async stems(open) {
    const page = await open({ size: '412x915' });
    await page.drawn();
    const note = () => page.get("$('#plant-note').hidden ? '' : $('#plant-note').textContent");
    await page.tap('Size, water and equipment');
    await page.tap('Bee tank');
    await page.run(`const e = $('#setup select[data-id=plants]');
      e.selectedIndex = [...e.options].findIndex(({ text }) => text === 'Stem plants');
      e.dispatchEvent(new Event('change', { bubbles: true }));`);
    await page.until("!$('#plant-note').hidden", 'the note about stems');
    assert.match(await note(), /Stem plants may shrink in water this soft/);
    await page.fits('stems');
    for (const tank of ['Nano cycle', 'Warm room', 'Bee tank', 'Sulawesi tank', 'Medium planted']) {
      await page.tap(tank);
      assert.equal(await note(), '', tank);
    }
  },

  // Moss is chosen like the plants, grows on stones and wood, carries the shrimp that stand in it and hides many of them.
  async moss(open) {
    const page = await open({ size: '412x915' });
    await page.drawn();
    const fronds = () => page.get('T.tank.snapshot.plants.fronds');
    const some = await fronds();
    assert(some > 0, 'this tank starts with moss');
    await page.tap('Size, water and equipment');
    for (const [amount, right] of [['None', '=== 0'], ['Plenty', `> ${3 * some}`]]) {
      await page.pick('Moss', amount);
      await page.until(`T.tank.snapshot.plants.fronds ${right}`, `${amount} of the moss`);
    }
    assert.match(await page.get("$('#plant-note').textContent"), /^Moss may thin out/);
    await page.fits('moss');
    await page.tap('Start');
    await page.tap('Pause');
    const { changed, lifted, above, hides, covers, settles, jump, hang, sinks, early, late } = await page.get(`(() => {
      const t = T.tank, { herd, planting, ground } = t, { moss } = planting, gl = t.renderer.getContext();
      const draw = (fronds, shrimp = true) => {
        for (const [kind, { mesh }] of planting.meshes) if (/^(java|under)/.test(kind)) mesh.visible = fronds;
        herd.group.visible = shrimp;
        t.changed = true; t.frame(0);
        const all = new Uint8Array(4 * gl.drawingBufferWidth * gl.drawingBufferHeight);
        gl.readPixels(0, 0, gl.drawingBufferWidth, gl.drawingBufferHeight, gl.RGBA, gl.UNSIGNED_BYTE, all);
        return all;
      };
      const unlike = (a, b) => a.filter((x, i) => Math.abs(x - b[i]) > 12).length;
      // Greener, for its shadows alone change the picture too.
      const green = (a, i) => 2 * a[i] - a[i - 1] - a[i + 1];
      const [grown, gone] = [draw(true), draw(false)];
      const changed = grown.filter((_, i) => i % 4 === 1 && green(grown, i) - green(gone, i) > 24).length;
      // Sixty are placed anew twenty times: how many of them stand where moss hides them. None do without moss. Food draws
      // them first, and the soil of a new tank has more than its stones. Here it has as little as they.
      const food = { ...T.view.scene.food, bed: 0.14 };
      const scene = { ...T.view.scene, food, shrimp: { adults: 18, females: 9, sub_adults: 27, juveniles: 15, berried: 3 }, lengths: [Array(18).fill(1), Array(27).fill(0.7), Array(15).fill(0.35)] };
      const away = (s) => herd.moves.hidden(s, s) > 0.5;
      let hides = 0;
      for (let i = 0; i < 20; i++) {
        herd.sync({ ...scene, shrimp: { ...scene.shrimp, adults: 0, females: 0, sub_adults: 0, juveniles: 0, berried: 0 }, lengths: [[], [], []] }, true);
        herd.sync(scene, true);
        hides += herd.all.filter(away).length / 20;
      }
      // And how much of such shrimp the picture covers.
      const places = moss.spots.filter(({ p, n }) => moss.depth(p, n) > 0.1);
      for (const [i, s] of herd.all.entries()) {
        const from = (i * 37) % places.length;
        for (const { p } of [...places.slice(from), ...places.slice(0, from)]) {
          const at = herd.moves.stand(p, s.dir, s.size);
          if (!at || herd.moves.hidden(s, at) < 0.5) continue;
          herd.settle(s, at);
          break;
        }
      }
      const middle = (of) => herd.all.map(of).sort((a, b) => a - b)[30];
      const [bare, seen] = [false, true].map((fronds) => unlike(draw(fronds), draw(fronds, false)));
      herd.group.visible = true;
      const [lifted, above] = [middle((s) => s.over.soft), middle((s) => ground.near(...s.pos))];
      // A body off its feet, as in a molt or after a landing, stays where it is in a pause.
      // Those put by hand above stand up to a fifth of a millimetre off, which the first pause takes up.
      const high = (s) => s.pos.clone().sub(s.foot).dot(s.n);
      const put = herd.all.map(high);
      herd.regrown();
      const settles = Math.max(...herd.all.map((s, i) => Math.abs(high(s) - put[i])));
      for (const s of herd.all) s.pos.addScaledVector(s.n, 0.1);
      const before = herd.all.map(high);
      herd.regrown();
      const jump = Math.max(...herd.all.map((s, i) => Math.abs(high(s) - before[i])));
      for (const s of herd.all) s.pos.addScaledVector(s.n, -0.1);
      // All of it is cut, and a pause comes while they sink.
      const { edge } = moss;
      moss.edge = 0;
      herd.regrown(false);
      for (let i = 0; i < 4; i++) herd.move(0.03, 0, 0);
      herd.regrown();
      const hang = Math.max(...herd.all.filter((s) => s.mode !== 'swim' && s.mode !== 'dart' && !s.leaf).map((s) => high(s) - s.over.lift + s.over.soft));
      // One on its way into the moss comes down on what is left of it.
      moss.edge = edge;
      const swimmer = herd.all.find((s) => !s.leaf && herd.moves.stand(s.foot, s.dir, s.size, true)?.soft > 0.02);
      const goal = herd.moves.stand(swimmer.foot, swimmer.dir, swimmer.size, true);
      const deep = goal.p.clone();
      Object.assign(swimmer, { goal, mode: 'swim', afloat: false });
      moss.edge = 0;
      herd.regrown(false);
      const sinks = [goal.soft, deep.sub(goal.p).dot(goal.n)];
      Object.assign(swimmer, { goal: null, mode: 'graze' });
      moss.edge = edge;
      // A new cushion carries nobody before its fronds are on the screen.
      const growing = planting.grow({ moss: { share: 0.01, health: 1 } });
      let early = 0;
      for (const shown = planting.drawn; !growing.next().done; ) early += moss.edge !== edge || planting.drawn !== shown;
      return { changed, hides, covers: 1 - seen / bare, lifted, above, settles, jump, hang, sinks, early, late: moss.edge < edge };
    })()`);
    assert(changed > 2000, `the moss is in the picture: ${changed}`);
    assert(lifted > 0.02 && above > 0.02, `the shrimp stands in the moss, not under it: ${lifted}, ${above}`);
    // 16 with the draw of moss as shelter and 2 without it.
    assert(hides > 8, `of sixty shrimp moss hides ${hides}`);
    assert(covers > 0.15, `fronds stand before those that moss hides: ${covers}`);
    assert(settles < 0.005, `the first pause moves nobody that one can see: ${settles}`);
    assert(jump < 1e-6, `a pause moves nobody while the moss stays as it is: ${jump}`);
    assert(hang < 0.005, `nobody hangs over moss that is cut: ${hang}`);
    assert(sinks[0] === 0 && sinks[1] > 0.02, `a swimmer comes down on the cut moss: ${sinks}`);
    assert(early === 0 && late, `the cushion changes with its fronds: ${early}, ${late}`);
  },
};

// --- running them -----------------------------------------------------------

for (const name of chosen) assert(Object.hasOwn(journeys, name), `No journey ${name}: ${Object.keys(journeys).join(', ')}`);
for (const signal of ['SIGINT', 'SIGTERM'])
  process.once(signal, async () => {
    await clean();
    process.exit(1);
  });
async function clean() {
  await Promise.all([...browsers].map((stop) => stop()));
  await rm(workspace, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  server.closeAllConnections();
  server.close();
}

const queue = chosen.length ? chosen : Object.keys(journeys);
let failed = 0;
async function worker() {
  for (let name; (name = queue.shift());) {
    const started = Date.now();
    const browser = await openBrowser(name);
    const pages = [];
    try {
      await journeys[name](async (options) => {
        pages.push(await openPage(browser, options));
        return pages.at(-1);
      });
      for (const { errors, expected } of pages)
        assert.deepEqual(errors.filter((text) => !expected?.test(text)), [], 'console errors');
      console.log(`ok   ${name} ${((Date.now() - started) / 1000).toFixed(1)} s`);
    } catch (error) {
      failed++;
      console.log(
        `FAIL ${name} ${((Date.now() - started) / 1000).toFixed(1)} s\n${error.stack.split('\n    at ').slice(0, 5).join('\n    at ')}`,
      );
      for (const [i, page] of pages.entries()) {
        await page.shot(`failed-${name}-${i}`).catch(() => {});
        if (page.errors.length) console.log(`  console: ${page.errors.join('\n  ')}`);
      }
    } finally {
      await browser.stop();
    }
  }
}
try {
  await Promise.all(Array.from({ length: Math.max(2, Math.min(4, availableParallelism() >> 1)) }, worker));
} finally {
  await clean();
}
process.exitCode = failed ? 1 : 0;
