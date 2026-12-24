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
    // The drawing loads beside the engine. Without it the page still works.
    const drawing = import('../tank/tank.js').catch((error) => ({ error }));
    const [engine, { start }] = await Promise.all([import('../tank_web.js'), import('./page.js')]);
    await engine.default();
    start(engine.Bridge, drawing, report);
    startup.hidden = true;
  } catch (error) {
    show(`Tank Simulation could not start. ${error}`);
    console.error(error);
  } finally {
    clearTimeout(slow);
  }
}
