# Browser interface

Pick a scenario and configure its water, equipment and starting stock. The
seed is shown on setup and beside the tank clock. Enter a previous seed and
use the same settings and timed actions to replay a run.

## Build and run locally

From the repository root, build the release bundle in the Nix development shell.

```sh
nix develop -c sh crates/tank_web/build.sh
```

Serve the resulting `dist/` directory over HTTP. With Python 3 installed, run
the following command and open <http://127.0.0.1:8000/>.

```sh
python3 -m http.server 8000 --bind 127.0.0.1 --directory dist
```

A recent browser with WebAssembly and WebGL is required. The simulation runs
in the page and uses the same engine as the terminal interface. The static
files are the only hosting requirement.

## Phones and narrow windows

In portrait on a phone, open **Tank care** from the tab row and tap
**Overview**, **History** or **Events** to leave it. The header and time
controls wrap, the readings stack vertically, and charts fill the available
width. Swipe up to see more readings or charts. The layout switches to a care
sidebar at widths of 720 CSS pixels and above.

## Browser smoke test

Build the release bundle first, then run from the repository root with
Chromium, Node.js, ImageMagick and Tesseract from nixpkgs.

```sh
nix shell --inputs-from . nixpkgs#chromium nixpkgs#nodejs nixpkgs#imagemagick nixpkgs#tesseract \
    -c node crates/tank_web/smoke.mjs /path/to/screenshots
```

The test serves the bundle over loopback and exercises the desktop layout
and 390×844 and 412×915 portrait viewports with touch input. It starts a tank,
steps one day, queues Feed, opens History, swipes through the phone charts,
and verifies a save and load. It saves screenshots at each step and fails
on browser console errors.

## Keyboard and spoken controls

Keyboard focus starts on **Speak tank controls** above the simulation. Turn
it on with Space. Tab into the simulation, then use Tab or Shift+Tab to move between
controls and Enter or Space to activate buttons. The page uses your browser's
speech synthesis to announce the focused controls. Activate **Speech settings**
inside the simulation to return focus to the checkbox.

## Time, care and saves

Step 1 hour, 1 day or 7 days, or press Play and choose a speed. Each frame
starts hours within a 5 ms slice. Each hour runs to completion and can take
longer than the slice. Stop a step or pause playback to keep the hours already
completed. Batches advance through any remaining hours at the simulation's
clock limit. Care actions are queued for the next simulated hour.
History gets coarser as the tank ages and always includes the current reading.
The slowest single hour in release Wasm took 5.7 ms in Chromium across
360-day runs of all three presets, each with and without daily care.

Download JSON to keep the tank, its seed, and any queued care actions. Load
JSON accepts [save schema 19](API.md#save-compatibility).
Taking a care or time action, or using the tank setup buttons, cancels an older
file load that is still pending.
The browser reads saves up to 1 MiB and downloads compact JSON within the same
limit. The largest compact save measured in the 360-day runs was 44,349 bytes.
The download checks the limit when you request it. A save loaded near the limit
can grow beyond it as time advances or you queue care, in which case the browser
shows an error and the tank remains open.
The tank lives in the current tab, so download a save before closing or
reloading the page. Chart history starts from the loaded tank's clock.

The event log shows the engine's recent events, including hatches, failed
molts and water-quality warnings. Routine deaths and successful molts have
no individual entries in the current engine. The chemistry labels follow
the [unit policy](UNITS.md). Replays on the same build and runtime are
deterministic. Native and browser floating-point calculations can differ in
the last digits.

## GitHub Pages

The **Browser bundle** CI job builds the release files on pull requests.
To publish, set **Settings → Pages → Source** to **GitHub Actions** and
manually run **Deploy browser to Pages** from the Actions tab. The workflow
uploads the same `dist/` directory and deploys it to the repository's Pages
site at `/tank-simulation/`. The bundle uses relative asset URLs so it also
works at the local server's root.
