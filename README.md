# Tank Simulation

`tank-simulation` is a Rust workspace for a deterministic freshwater planted shrimp tank simulator. It models the aquarium as an ecosystem rather than a scripted event loop: water chemistry, biofilter succession, plant growth, algae pressure, detritus, ambient temperature, and `Neocaridina davidi` population dynamics all feed back on each other over time.

The current codebase is a strong v0.1 foundation. The engine, data layer, scenarios, TUI, and HTTP API are already separated cleanly, and the repository has meaningful automated coverage. The main remaining work is in the scientific core, not the architecture. A fuller review and next-step plan live in [docs/aquarium_sim_review_vnext.md](docs/aquarium_sim_review_vnext.md).

## What it does

The simulator currently supports:

- deterministic simulation with seed/save-load support
- configurable tank geometry and fill height
- source-water profiles with hardness, alkalinity, and tracked ions
- substrate presets and rooted plant guilds
- nitrogen cycling with distinct microbial groups
- dissolved oxygen, temperature, lighting, heater, filter, and aeration effects
- shrimp stocking and maintenance actions such as feeding, water changes, plant trimming, siphoning, and filter cleaning
- long-horizon scenario stepping through a terminal UI or over an HTTP API

Representative shipped presets include:

- scenarios: `nano_cycle`, `medium_planted`, `warm_room`
- source water: `soft_acidic`, `moderate`, `ro_like`, `hard_shrimp`
- plant guilds: `fast_stem`, `root_rosette`
- substrate presets: `inert_sand`, `inert_gravel`, `active_planted`, `coarse_porous`

## Workspace layout

- `crates/tank_core`: simulation engine, domain types, systems, save/load, events
- `crates/tank_data`: packaged preset data for scenarios, plants, substrate, process defaults, shrimp, and source water
- `crates/tank_scenarios`: scenario materialization and startup overrides
- `crates/tank_api`: Axum-based HTTP server that exposes snapshots, actions, stepping, scenarios, and save/load
- `crates/tank_tui`: terminal UI client that connects to `tank_api`
- `docs/`: scientific notes, design review, and implementation guidance
- `.beads/issues.jsonl`: authoritative backlog used with `br`

## Status

The project is intentionally engine-first and deterministic, and it already covers many of the behaviors that matter for a tank sim: cycling, oxygen stress, ambient temperature shifts, tank-size thermal response, source-water changes, substrate effects, and shrimp population outcomes.

The main known limitations are documented rather than hidden:

- several kinetics still need concentration-normalized treatment instead of total-mass treatment
- some grazing and detritus paths still need tighter mass conservation
- pH and carbonate chemistry are still simplified
- habitat-specific biofilms, denitrification, and deeper shrimp ecology are planned but not fully implemented

A structured scientific roadmap covering units/kinetics normalization, mass conservation, carbonate chemistry, habitat-aware ecology, shrimp life history, and calibration is tracked in `.beads/issues.jsonl` (use `br list --pretty` or `bv` to browse). For background on the review that motivated the roadmap, see [docs/aquarium_sim_review_vnext.md](docs/aquarium_sim_review_vnext.md) and [docs/scientific_specs.md](docs/scientific_specs.md).

## Quick start

### Prerequisites

- Rust toolchain with Cargo
- optionally, Nix for the provided development shell

The repository includes a simple `flake.nix` that provides stable Rust plus `rust-src`, `rust-analyzer`, `rustfmt`, and `clippy`.

```bash
nix develop
```

### Build and test

From the repository root:

```bash
cargo build
cargo test
```

### Run the API server

Start the simulation server in one terminal:

```bash
cargo run -p tank_api
```

Defaults:

- scenario: `nano_cycle`
- bind address: `127.0.0.1:3000`

You can also provide both explicitly:

```bash
cargo run -p tank_api -- warm_room 127.0.0.1:3000
```

### Run the TUI

Start the terminal UI in another terminal:

```bash
cargo run -p tank_tui -- http://127.0.0.1:3000
```

The TUI presents a startup configuration flow, materializes the chosen scenario with overrides, pushes that state to the API server, and then drives the simulation remotely.

## API overview

The API is intended for local control and inspection of a running simulation. Representative routes include:

- `GET /snapshot`
- `GET /snapshot/chemistry`
- `GET /snapshot/biology`
- `GET /snapshot/hardware`
- `GET /events`
- `POST /actions`
- `POST /time/step`
- `GET /scenarios`
- `POST /scenarios/load`
- `GET /source-water`
- `GET /save`
- `POST /load`

The full router is implemented in `crates/tank_api/src/routes.rs`.

`POST /time/step` accepts 1 through 8,760 hours. `GET /events` accepts
a `limit` of 0 through 200. JSON requests and compact API saves are limited
to 2 MiB. The API rejects changes that would make the current save larger
than that. If a queued batch prevents time from advancing, export it with
`GET /save`, set `queued_actions` to `[]`, and send it to `POST /load` to
resume from the saved tank and clock.

Chemistry snapshots report TAN, NH3, nitrite, and nitrate as mg N/L,
phosphate as mg P/L, dissolved inorganic carbon as mg C/L, and dissolved
oxygen as mg O₂/L. TDS and conductivity are estimates from the tracked ions.

A feed action accepts up to 100 g. Temperature actions and source profiles
accept values above 0 °C through 40 °C. The simulation supports up to 10,000
adult and juvenile shrimp combined.

The current save schema is 4. Schemas 2 and 3 can still load. Water
temperature, ambient temperature, and heater
setpoint may be above 40 °C in a save, up to the liquid-water model's
exclusive 100 °C limit. The oxygen saturation lookup uses its 40 °C endpoint
above 40 °C. Queued actions must meet current limits, including the 40 °C cap.
Load and hourly advances check the same model bounds in `tank_core::bounds`.
Organic and other biomass pools support up to 1,000,000 g per pool. Active
nitrifier limits are 5,000 g each for AOB and comammox and 2,500 g for NOB,
converted from the legacy bounds. Load validates pending actions in order.
A failed advance preserves the state, clock and queue. Schema 2 restores
missing egg cohorts from the saved berried count
and defaults untracked plant litter and cold stress to zero. Load drops
empty cohorts and requires the remaining cohorts to match the berried count,
with at most one cohort per hour of the species' gestation period.

The clock starts at day 0 and ends at day 36,500, hour 23, about 100 simulated
years later. Loads beyond that day, advances past the final hour, and new
actions submitted at the final hour return a clock error. The final hour
can be saved and loaded.

### Biofilter calibration

Nitrifier pools and JSON snapshot fields use grams of active dry biomass.
The TUI shows those pools in milligrams. Growth is the realized oxidation
rate times the yield and the remaining fraction of a shared 6 mg biomass
capacity, less hourly decay. The capacity is fitted to allow both AOB and
NOB to grow through the feed-driven peaks. Maturity tracks the fraction of
capacity occupied. A full filter wipe removes 90% of active nitrifiers,
leaving residual tank biofilm to recolonize.

| Guild | Fitted Vmax (mg N / g biomass / h) | Yield (g biomass / mg N) | Fitted decay (/h) | Substrate K (mg N total) | Oxygen K (mg O₂ total) |
| --- | ---: | ---: | ---: | ---: | ---: |
| AOB | 300 | 0.00018 measured | 0.003 | 0.50 | 1.0 |
| NOB | 480 | 0.00006 measured | 0.0015 | 0.30 | 1.0 |
| Comammox | 120 | 0.00010 provisional | 0.002 | 0.15 | 1.5 |

The AOB and NOB yields use measured volatile suspended solids as a proxy
for dry biomass. Measured culture growth and yield imply about 161 and
388 mg N/(g VSS h) for AOB and NOB, respectively. The fitted rates are
within the scale of those measurements and the EPA's two-step process
coefficients. Aerobic NOB lysis has been measured at 0.07/day, compared
with the fitted 0.036/day loss of active NOB in the tank model.
[Liu and Wang, 2012](https://doi.org/10.1016/j.watres.2012.08.006)
[Blackburne et al., 2007](https://doi.org/10.2175/106143007X212139)
[EPA Nutrient Control Design Manual, §4.5](https://nepis.epa.gov/Exe/ZyPURL.cgi?Dockey=P1008KTD.TXT)
[Vadivelu et al., 2006](https://pubmed.ncbi.nlm.nih.gov/16673416/)

Comammox oxidizes TAN directly to nitrate. Its fitted Vmax is 40% of AOB's.
The published culture rate of 14.8 µmol N/(mg protein h) is about 207 mg N/
(g protein h). That rate is reported on a protein basis. The 120 model
value and 0.10 g/g N yield are estimates for active dry biomass. The
culture's 0.84 µM TAN half-saturation corresponds to about 0.13 mg N in
the 10.8 L nano. The model uses 0.15 mg N. Other K values retain the
earlier fitted totals. These constants still act on amounts in the tank.
[Kits et al., 2017](https://doi.org/10.1038/nature23679)

The default inoculum is 0.25 mg AOB, 0.125 mg NOB and 0.05 mg comammox.
The fishless nano starts with fitted trace amounts of 0.0002, 0.018 and
0.00003 mg respectively. Its clearance target comes from observed aquarium
succession over three to eight weeks. [McKnight et al., 2025](https://doi.org/10.1093/ismeco/ycaf212)

Loading schema 2 or 3 multiplies saved Vmax by 200 for AOB and comammox
and 400 for NOB, and divides the corresponding biomass by the same factor.
This preserves each guild's starting saturation rate. The earlier
physical-scale default yields carry forward as recorded. Other legacy
yields convert with their corresponding pools. The old default NOB and
comammox decay values move to the calibrated values. Recorded half-saturation
inputs are retained. The new shared capacity and simultaneous use of available
TAN and oxygen govern subsequent growth and oxidation.

## Player actions and simulation controls

The current action model supports:

- feeding
- partial water changes with source-water selection
- plant trimming
- detritus siphoning
- filter cleaning
- shrimp add/remove
- photoperiod changes
- light intensity changes
- heater setpoint changes
- ambient temperature changes
- aeration changes

Snapshots expose chemistry, hardware, shrimp population, plant biomass, algae/periphyton, detritus, biofilter state, and recent events for inspection or UI rendering.

## Testing

CI runs `cargo fmt`, Clippy, and the workspace tests on pushes to `master` and on pull requests.

The repository already contains broad automated coverage across the core engine, scenario materialization, save/load behavior, and end-to-end flows. Existing tests cover areas such as:

- cycling and nitrification behavior
- dissolved oxygen dynamics
- deterministic stepping
- event logging
- water changes and source-water handling
- substrate and plant interactions
- shrimp population and reproduction behavior
- tank-size thermal response
- API/TUI-facing scenario and startup behavior

Run the full suite with:

```bash
cargo test
```

The extended startup and husbandry sweep covers 180 simulated days per case.

```bash
nix develop -c cargo test -p tank_core --test scenario_sweep long_scenario_sweep -- --ignored --nocapture
```

## Backlog and planning

Active planning lives in beads rather than ad hoc documents. Use `br` to inspect the backlog:

```bash
br ready
br show <id>
br list --pretty
br graph
br dep tree <id>
```

The authoritative backlog file is `.beads/issues.jsonl`.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT License ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.
