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

A recent browser with WebAssembly and WebGL is required. Where WebAssembly is
missing or turned off, for example with JavaScript optimizations (JIT)
disabled, the page says so instead of loading. A start that takes more than 10
seconds shows a note while loading continues. An error, including lost WebGL
graphics, appears above the simulation until you dismiss it. Once the page has
started, dismissing moves the keyboard to **Speak tank controls**. A long error
scrolls from its first line. The simulation runs in the page and uses the same
engine as the terminal interface. The static files are the only hosting
requirement.

## Phones and narrow windows

On a phone or in a short window, a playback row stays above every tab with
**Play** or **Pause**, the clock and whether time is running, the speed, and
**More**. Tap **More**, whose arrow points right while closed, to step time or
manage saves and comparisons. What it opens scrolls with the content, and
**Dismiss** clears a message. Open **Tank care** from the tab row or with
**More care…** under the drawing, and tap **Overview**, **History** or
**Events** to leave it. In especially short windows the tabs scroll with the
content, but the playback row always stays in view. Roomier windows show the
playback controls in the top bar and Tank care in a sidebar. Overview uses two
columns when at least 580 logical points are available in the readings area
and one column below that. Charts use the available width.

Use **Interface size** above the simulation to magnify text and controls up
to 150%. The setting lasts for the browser tab session. Swipe within the
simulation to scroll. Charts in this layout are display-only, so a swipe that
starts on a chart scrolls the page and its legend cannot hide series.

## Tank drawing

The Overview opens with a side view of the tank drawn from the simulation
state. It shows the latest simulated hour, including the effects of care.
While time plays, one frame can advance several hours. A single tank's frame
stops after an hour that feeds or changes water, so its cue is drawn at every
speed. A comparison shows one drawing per side under the side's name.

| Cue | What it shows |
|---|---|
| Tank | Length and height from the tank geometry, water up to the fill height, a wooden hood and stand. A tank more than four times as long as it is high is drawn four times as long, and one more than twice as high as it is long is drawn twice as high. |
| Substrate | The bed shows the combined depth of the substrate layers. The top layer sets its colour and grain from sand, gravel, active planted soil or coarse porous rock. |
| Plants | Stem plants stand on the left and rosettes on the right. Their height or spread grows with the guild's biomass, up to the size drawn when the model's plant crowding index reaches 1. **Describe tank** gives that share as the biomass's percentage of the crowding level. They turn from green to brown as the guild's health index falls. A guild without biomass is not drawn. |
| Water | Haze seen through the tank's width, from the model's light extinction above clear water. Suspended algae tint it green, dissolved organics amber and fine detritus grey-brown. |
| Glass algae | A green film on the glass, thicker towards the side panes, from the share of the glass periphyton capacity in use. |
| Day and night | The hood glows and light shafts fall while the light is on at an intensity above zero and the hour is within the photoperiod, which is centred on noon. Otherwise the tank is dark. |
| Filter | A filter on the right with outflow streaks that speed up with turnover and slow as the filter clogs. It is absent when the filter is off. |
| Air | An air stone with rising bubbles while aeration is on, more of them at higher intensity. |
| Shrimp | Up to 24 shrimp split across the stages in proportion, with the rest shown as **+N** at the top left. Adults, sub-adults and juveniles differ in size, berried females carry yellow eggs and some shrimp climb stem plants. |
| Stress | Shrimp turn pale and move slowly when water quality crosses one of the model's stress thresholds. A line under the drawing names the causes, including free ammonia above the species' NH3 threshold, effective nitrite hazard above 0.5 mg N/L, dissolved oxygen below 5 mg/L, water above 30 °C, or water more than 4 °C below the species' optimal minimum. Without shrimp the line reads **Would stress shrimp**. |
| Dead shrimp | The page counts routine deaths and molt injuries from changes in the living population, allowing for shrimp added, hatched and removed alive. Up to six dead shrimp lie on their backs on the substrate and fade over 48 simulated hours, and the line under the drawing counts every death in that time. Deaths before a load or a fork are not shown. |
| Care | Food sinks for 6 simulated hours after a feed, and fresh water swirls in for 6 hours after a water change. Each cue starts when its action commits. Loading a save recovers cues from retained events. |

Plants, grains and shrimp are placed from the tank's seed, so the same tank
looks the same after a reload. The drawing has its own generator and never
uses the simulation's random numbers.

**Reduce motion** beside the drawing stops the animation. It starts ticked
when the browser asks for reduced motion (`prefers-reduced-motion`). While
time is playing, **Reduce motion** is unticked, and the drawing is on screen,
the drawing requests ambient repaints on a 33 ms interval and resumes where
it stopped. When time is paused, the drawing pauses with it—shrimp, bubbles,
and plants hold still and the drawing stops scheduling ambient repaints. When
time is playing with **Reduce motion** ticked, ambient motion stays frozen
while the drawing shows the latest simulated state on each redraw.
**Describe tank** speaks what the drawing shows when **Speak tank controls**
is on. It toggles the same description as text under the drawing when space
is limited. A single tank in a wide enough window always shows its
description beside the drawing.
A comparison shows both sides' descriptions under the drawings only once
**Describe tank** turns the text on, at any width. The drawing keeps its aspect ratio as it fits the
available width. Its height cap is 30% of the simulation canvas height,
bounded to 90–300 logical points.

## Quick actions

A single tank's Overview has one-tap care directly under the drawing. A
comparison uses its care plans instead.

| Button | What a tap queues for the next hour |
|---|---|
| **Feed 0.02 g** | One small feed. |
| **+5 shrimp** | Five adult shrimp. |
| **Light off** / **Light on** | Off sets the photoperiod to 0 h. On restores the last photoperiod and intensity above zero, or 8 h and 0.70 when the tank has none to return to. |
| **25% water change** | A water change with the source water selected in **Tank care**. |
| **Air off** / **Air on** | Off disables aeration. On restores the last intensity above zero, or 0.40. |

The selected source water starts as the one picked at setup, for a new tank or
comparison. A loaded save starts with `moderate`, or the first source in its
catalog when it has no `moderate`. Pick another in **Tank care** at any time.

The line below reads **Light: on** while the light is lit, **Light: night
(8h/d)** in the dark hours of its schedule and **Light: off** without one,
then whether air is on and any change waiting for the next hour. The line
under that confirms the last tap. It says the care is queued, and to press
Play if time is paused, then the hour it ran. Tapping a toggle again before
the hour runs takes the first tap out of the queue and leaves every setting as
it was, a custom photoperiod or zero intensity included. Two things end this
undo before the hour runs: loading a save, and queueing a newer setting for
the same light or air in **Tank care**. The next tap then toggles what is
queued instead. A save keeps the air intensity while air is off, but not the
photoperiod of a light that is off.

## Browser smoke test

Build the release bundle first, then run from the repository root with
Chromium, Node.js, ImageMagick and Tesseract from nixpkgs.

```sh
nix shell --inputs-from . nixpkgs#chromium nixpkgs#nodejs nixpkgs#imagemagick nixpkgs#tesseract \
    -c node crates/tank_web/smoke.mjs /path/to/screenshots
```

The test serves the bundle over loopback and waits up to 20 seconds for Chromium
to respond before opening the first page. It uses a 1280×900 desktop viewport,
360×780, 390×844 and 412×915 portrait viewports, and 844×390 and 915×412
landscape viewports. All five phone sizes use touch input. It first checks the
startup message with `WebAssembly` removed, the slow-start note while the server
holds the bundle, and the messages for errors at 390×844, which it dismisses by
key and by pointer, also while the startup message covers the page, to check
where the focus goes. An error still open when startup ends must keep the focus
on **Dismiss**, and a long one must show its first line. The test starts a tank
and checks that it plays at once: the clock advances and the drawing animates,
with **Pause**, the 1 hour/s speed and quick actions in view and **More** closed
on phones. It changes the speed, feeds the running tank and pauses. It then taps
every quick action, taking one light tap back, checks that the water change uses
the setup water, runs one hour, and checks the drawing, the status line and
later the save. It steps one day, queues Feed from Tank care, swipes through
History on phones, and verifies a save and load. On every size it also opens a
paused tank with the browser asking for reduced motion and checks that the
drawing is present and still, that **Describe tank** speaks its description,
that the drawing changes after one day, that a quick feed and then, a day later,
a quick water change each paint their own cue where it belongs and are the only
one described, that ambient motion stays still while playing with **Reduce
motion** ticked, that unticking **Reduce motion** while paused keeps the drawing
still, that clicking **Play** animates the drawing, that ticking and unticking
**Reduce motion** while playing freezes and restarts it, and that clicking
**Pause** freezes it again. The drawing is located by its hood and stand colour
and compared pixel by pixel; each cue is the only strong colour change between
the two dark hours it compares. At 1280×900 it also feeds at 7 days/s and checks
that a painted frame shows the cue in the hour of the feed. There it picks hard
shrimp water in Tank care before the load and checks that a quick water change
uses it and that the loaded tank selects moderate again. It replaces that tank
with one set up with hard shrimp water, which must use it at the speed chosen
before, and loads a save without moderate, which must use the first source left.
It then tabs into the simulation with speech on, hears **Speech settings**
announced and activates it to return to the checkbox. At 390×844 it checks
resizing with Tank care selected, changing a care action and its numeric field,
and magnifying the interface. At 844×390 it checks dismissing a load error, then
shortens the window at 150% and checks that the playback row holds its place and
works while History scrolls. At 1280×900, 390×844 and 844×390 it also runs a
comparison. At 1280×900 it hides TAN in the single tank first and checks, with
speech on, that side A's TAN is still shown. From a running tank it gives B a
weekly 30% water change, runs 30 days, checks that both sides reach the same
hour and that the summary shows the difference, views both charts, downloads,
reloads and keeps B. At 1280×900 it then picks hard shrimp water, compares
again, keeps A and checks that a quick water change still uses it. It keeps B
again from a file whose sides offer different source water and queues a quick
water change. It checks for two separate drawings at the size expected for the
viewport, scrolling to them in short windows. Each swipe holds the finger still
before release to prevent a fling. The desktop comparison also checks that both
drawings animate during playback and stay still when paused. The test saves
screenshots and fails on browser console errors. Pass size arguments such as
`1280x900` to run only those sizes.

Add `--measure` to play a single tank and a comparison to at least day 180 at 7 days/s
in the desktop viewport. It prints the longest frame gap and the number of
frames over 50 ms for each run.

## Compare two care plans

Ask "what if I did X instead of Y?" by running two copies of one tank side by
side. Use **Compare from here** beside the clock, or under **More** on a
phone, to fork the running tank into sides **A** and **B**. Both start from
the same state, seed, random-number position and queued care. On the setup
screen, **Start a comparison** does the same with a new tank. Both open
paused, so you can plan each side's care before pressing **Play**.

**Care plans** replaces Tank care, in the sidebar or as a tab on phones.
Choose **Side A** or **Side B**, rename it (up to 12 characters), and use the
usual care fields with the same ranges and checks:

- **Queue for next hour** applies the action once, as in a single tank.
- **Add rule** repeats it every N days (1–365) at hour H (0–23), starting on
  the current day. A side holds up to 12 rules. **Edit** loads a rule back
  into the fields for **Update rule**; **Remove** deletes it. Rules can change
  at any time, including while playing.

Before each simulated hour a side applies its one-off actions in the order
they were queued, then each rule due at that hour in list order. A rule is due
when the clock reads its hour on its start day or a whole number of intervals
later.

The time controls advance both sides to the same hour and share the frame
slice. The side that is behind runs its next hour first, so the clocks differ
by at most one hour mid-batch and match when the batch ends. If a side fails,
for example because the engine rejects a rule's action, it stops at that hour
with the error shown and the other side carries on. A failed hour, whether a
rule is rejected or the hour itself fails, queues none of that hour's rules,
so the side keeps only the one-off actions queued before it; **Keep** on a
stopped side runs those first.
Playing to at least day 180 at 7 days/s in the smoke test's headless Chromium, with
software rendering at 1280×900 and 2.6× pixel density, keeps the median frame
at 16.7 ms. Over 22 runs on one machine the slowest frame of a comparison
ranged from 66.6 to 216.7 ms, with 0.1–6.7% of frames over 50 ms. Over 14 runs
the slowest frame for a single tank ranged from 50.1 to 100.0 ms, with at most
1.4% of frames over 50 ms. The comparison had 0.86% of frames over 50 ms,
against 0.48% on pre-M8 master (`227b269`) in alternating runs. Those runs
compare two revisions with different code, so they measure the combined
effect of M8. A separate diagnostic build that skipped painting the drawings
during playback recorded 22 slow frames in four runs, against 38 with the
drawings and 16 on master.

- **Overview** lists A, B and B − A for every reading. Below 440 points of
  width each reading's values are stacked under its label.
- **History** overlays both sides on the same charts. B uses a lighter shade
  of each colour and dashed lines. **Care actions** marks every action each
  side applied, up to the latest 960 per side.
- **Events** lists both event logs from the comparison's start, newest first,
  each line tagged with its side.
- **Summary** compares the 13 metrics below.
- **Keep A** or **Keep B** ends the comparison and continues with that side as
  the normal tank, with its chart history. Its rules stop running. The
  selected source water stays selected if that side offers it, else the side
  starts with the water a loaded save would.

### Summary metrics

All values cover the time since the comparison started, observed at every
hourly boundary including the start. Final values are each side's latest
reading. IDs match the [experiment runner's metrics](EXPERIMENTS.md#metrics)
where one exists.

| Metric | ID | Meaning |
|---|---|---|
| Peak TAN | `peak_tan_mg_n_per_l` | Highest total ammonia nitrogen, mg N/L |
| Peak nitrite | `peak_nitrite_mg_n_per_l` | Highest nitrite, mg N/L |
| Final nitrate | `final_nitrate_mg_n_per_l` | Latest nitrate, mg N/L |
| Min dissolved oxygen | `min_do_mg_per_l` | Lowest dissolved oxygen, mg O₂/L |
| pH range | `ph_range` | Highest minus lowest pH |
| Adults, Sub-adults, Juveniles | `final_adult_shrimp_count`, `final_sub_adult_shrimp_count`, `final_juvenile_shrimp_count` | Latest living count in each stage |
| Shrimp survival | `shrimp_survival_fraction` | Living shrimp plus those removed alive, divided by those present at the start, added or hatched since, shown as a percentage. The engine provides the hatch count for each completed hour. A dash means no shrimp entered. |
| Plant biomass | `final_plant_biomass_g` | Latest total plant biomass, g |
| Algae biomass | `final_algae_biomass_g` | Latest suspended algae plus periphyton, g |
| Water changed | `water_changed_l` | Sum of each water change's percentage of the water volume at the hour it was applied, L |
| Food added | `food_added_g` | Sum of Feed amounts, modeled feed g |

### Comparison files

**Download comparison** saves `tank-comparison.json`, a small wrapper around
two standard saves. It is available once both running sides reach the same
hour, so not while one side is an hour behind mid-batch:

```json
{
  "format": "tank-comparison",
  "version": 1,
  "start_hour": 24,
  "sides": [
    {
      "name": "A",
      "rules": [],
      "totals": { "peak_tan_mg_n_per_l": 0.11, "...": 0.0 },
      "stopped": null,
      "save": { "schema_version": 21, "...": "a standard save" }
    },
    {
      "name": "B",
      "rules": [
        {
          "action": { "WaterChangePercent": { "percent": 30.0, "source_profile_id": "moderate" } },
          "every_days": 7,
          "at_hour": 0,
          "from_day": 1
        }
      ],
      "totals": { "...": 0.0 },
      "stopped": null,
      "save": { "...": "a standard save" }
    }
  ]
}
```

`start_hour` counts hours from day 0, 00:00. `totals` holds the running
values behind the summary: peak TAN and nitrite, minimum DO, minimum and
maximum pH, shrimp entrants, hatched and removed counts, litres changed and
grams fed; the counts and sums stop at the largest values a file may hold.
`stopped` holds the error that stopped a side. Each `save` is the same
document **Download JSON** writes, with any queued one-off care.

**Load JSON** opens a file whose `format` is exactly `tank-comparison` and
that has `version`, `start_hour` and `sides` as a comparison, and anything else
as a single save. It checks each save as usual, the names, the rules (each
water change must use a source in that side's catalog), the totals (finite,
nonnegative and within what the clock allows), and that running sides share
one hour.
Totals continue from the file. Charts and care markers restart from the
loaded clock. The file must stay within the 1 MiB browser limit; two 360-day
saves fit comfortably.

**Download CSV** saves `tank-comparison.csv` with one row per chart point and
side, ordered by hour and then side. The columns are `hour` and `day` since
day 0, `side` (`A` or `B`), `tan_mg_n_per_l`, `nitrite_mg_n_per_l`,
`nitrate_mg_n_per_l`, `do_mg_per_l`, `ph`, `water_temperature_c`,
`total_shrimp_count`, `adults_count`, `sub_adults_count`, `juveniles_count`,
`plants_g` and `algae_g`. Rows follow the bounded chart history, which gets
coarser as the comparison ages.

## Keyboard and spoken controls

Keyboard focus starts on **Speak tank controls** above the simulation. Turn
it on with Space. Tab to **Interface size**, then into the simulation. Use Tab
or Shift+Tab to move between controls and Enter or Space to activate buttons. The page uses your browser's
speech synthesis to announce the focused controls. Activate **Speech settings**
inside the simulation to return focus to the checkbox.

## Time, care and saves

**Start tank** and **Replace tank** start time at once. The initial speed is
**1 hour/s**, slow enough to watch day turn to night and see quick care take
effect. Switch to **1 day/s** or **7 days/s** at any time. The page keeps your
choice for every tank you open until you reload it. A loaded save or a new
comparison waits for **Play**. While paused, step 1 hour, 1 day or 7 days. Each
frame starts hours within a 5 ms slice. Each hour runs to completion and can
take longer than the slice. Stop a step or pause playback to keep the hours
already completed. Batches advance through any remaining hours at the
simulation's clock limit. Care actions are queued for the next simulated hour.
History gets coarser as the tank ages and always includes the current reading.
The slowest single hour in release Wasm took 5.7 ms in Chromium across 360-day
runs of all three presets, each with and without daily care.

Download JSON to keep the tank, its seed, and any queued care actions. Load
JSON accepts [save schema 21 and migrates schemas 19 and 20](API.md#save-compatibility).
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
molts, routine deaths, successful molts and water-quality warnings. Routine
deaths and successful molts report one count per life stage for the day.
The chemistry labels follow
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
