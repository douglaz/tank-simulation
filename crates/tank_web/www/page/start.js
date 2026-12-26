// Starts the page, or says why it cannot.
const $ = (id) => document.getElementById(id);
const startup = $('startup');
const show = (text) => {
  startup.textContent = text;
  startup.hidden = false;
};

// Errors after startup show above the simulation, which may have stopped with them.
const problem = $('problem');
export const report = (text) => {
  problem.firstElementChild.textContent =
    `${text} If the simulation stops responding, reload the page. ` +
    'In a hardened browser, allowing JavaScript JIT (optimizations) for this site may help.';
  problem.hidden = false;
  problem.firstElementChild.scrollTop = 0;
};
problem.lastElementChild.addEventListener('click', () => {
  problem.hidden = true;
  // Hiding the focused button would drop the keyboard's place on the page.
  const fallback = [document.querySelector('#tank.on'), $('setup-title'), $('play')]
    .find((el) => el?.checkVisibility());
  fallback?.focus();
});
addEventListener('error', (event) => {
  // Browsers report this harmless layout notice as an error.
  if (event.message?.startsWith('ResizeObserver loop')) return;
  report(`Something went wrong: ${event.message || event.error || 'unknown error'}.`);
});
addEventListener('unhandledrejection', (event) => {
  report(`Something went wrong: ${event.reason?.message || event.reason || 'unknown error'}.`);
});

// The shape of the tank that setup opens with, Medium planted, as the engine will give it.
const FIRST = { size_cm: [60, 30, 36], fill_cm: 32, substrate_cm: 9, substrate: 'ActivePlanted', rocky: false };
const HEAD_START_MS = 250;
const quality = new URLSearchParams(location.search).get('quality') ?? 'full';

// Browsers can turn WebAssembly off, for example with JavaScript optimizations disabled.
const wasm = (() => {
  try {
    const empty = new WebAssembly.Module(Uint8Array.of(0, 97, 115, 109, 1, 0, 0, 0));
    return new WebAssembly.Instance(empty) instanceof WebAssembly.Instance;
  } catch {
    return false;
  }
})();

if (!wasm) {
  show(
    'Tank Simulation needs WebAssembly, which this browser has turned off or does not support. ' +
      'Enable WebAssembly (in some browsers, JavaScript optimizations or JIT) or use another browser.',
  );
} else {
  show('Loading Tank Simulation…');
  const slow = setTimeout(
    () =>
      show(
        'Still loading Tank Simulation. This is taking longer than usual; ' +
          'a slow connection or a browser running WebAssembly without optimizations can cause this.',
      ),
    10000,
  );
  try {
    let loading = true;
    // The largest file comes behind the many small ones, for the drawing has work to do meanwhile.
    const page = import('./page.js');
    const engine = Promise.all([import('../tank_web.js'), page]).then(async ([module]) => {
      await module.default();
      loading = false;
      return module;
    });
    // The drawing loads beside the engine, and while that takes long it builds the tank that setup opens with. Another
    // tank would be built when the engine asks for it. Without the drawing the page still works.
    const seed = Math.floor(Math.random() * 2 ** 53);
    const drawing = import('../tank/tank.js')
      .then(async ({ TankView }) => {
        // An engine that is there first shows its setup card before the drawing takes the main thread.
        const wait = new Promise((ready) => setTimeout(ready, HEAD_START_MS));
        await Promise.race([wait, engine.then(() => new Promise((ready) => requestAnimationFrame(() => requestAnimationFrame(ready))))]);
        const first = { ...FIRST, layout_seed: ((seed % 2 ** 32) ^ (seed / 2 ** 32)) >>> 0 };
        const view = TankView.ahead($('tank'), { quality }, first, () => loading);
        return view.then((first) => ({ TankView, first }), (error) => ({ TankView, error }));
      })
      .catch((error) => ({ error }));
    const [{ Bridge }, { start }] = await Promise.all([engine, page]);
    start(Bridge, seed, quality, drawing, report);
    startup.hidden = true;
  } catch (error) {
    show(`Tank Simulation could not start. ${error}`);
    console.error(error);
  } finally {
    clearTimeout(slow);
  }
}
