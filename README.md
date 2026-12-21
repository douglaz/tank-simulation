# Tank Simulation

`tank-simulation` is a Rust workspace for a deterministic freshwater planted shrimp tank simulator. It models the aquarium as an ecosystem rather than a scripted event loop: water chemistry, biofilter succession, plant growth, algae pressure, detritus, ambient temperature, and `Neocaridina davidi` population dynamics all feed back on each other over time.

The simulator has undergone a scientific-core upgrade across phases 2-5, resolving the main limitations of the original v0.1 foundation. The architecture overview and reading guide live in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), the canonical unit/display policy in [docs/UNITS.md](docs/UNITS.md), and parameter confidence annotations in [docs/PROVENANCE_STATUS.md](docs/PROVENANCE_STATUS.md).

## What it does

The simulator supports:

- deterministic simulation with seed/save-load support
- configurable tank geometry and fill height
- source-water profiles with hardness, alkalinity, and tracked ions
- substrate presets and rooted plant guilds
- nitrogen cycling with distinct microbial groups (AOB, NOB, comammox, decomposers) and phosphorus cycling through feed, the water, substrate and biomass
- carbonate equilibrium with temperature-corrected pKa1 and closed-form quadratic pH solver
- five-zone habitat registry (filter media, glass/hardscape, plant surfaces, substrate surface, substrate deep) with flow, oxygen, and light exposure modifiers
- stage-structured shrimp population (juvenile, sub-adult, adult) with per-stage reserves, molt cycle, reproduction, and mineral stress
- dissolved oxygen, temperature, lighting, heater, filter, and aeration effects
- parameter provenance with four-tier confidence metadata (literature, expert, heuristic, placeholder)
- envelope-based calibration harness with eight validation scenarios
- shrimp stocking and maintenance actions such as feeding, water changes, plant trimming (export or leave cuttings), siphoning, and filter cleaning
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
- `crates/tank_harness`: calibration harness and validation suite
- `docs/`: scientific documentation, contracts, and implementation guidance (see [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for reading guide)
- `.beads/issues.jsonl`: authoritative backlog used with `br`

## Scope and fidelity

The simulator is intentionally engine-first and deterministic. It aims to teach what it knows and flag what it is still approximating.

**What the simulator tracks.** Water includes nitrogen species, phosphate in mg P/L, dissolved inorganic carbon, alkalinity, O₂ and seven major ions including potassium. Nitrogen, carbon and phosphorus are independently balanced across tracked material and documented boundary flows. Oxygen reconciles gross sources and sinks. The development and calibration guard checks those budgets at 1e-6 mg per tick. See the [mass-flow map](docs/MASS_FLOW.md).

**What it estimates** — TDS and conductivity are derived from the seven tracked ions, explicitly omitting trace species, organics, and nitrogen/phosphorus species. GH and KH are ion-derived proxies. Free ammonia (NH3) is speciated from TAN using pH and temperature. All estimates are labeled as such in the TUI and API.

**Where the physics is simplified.** The water column is well mixed. The carbonate solve uses temperature-corrected pKa1, fixed pKa2 and carbonate alkalinity, with a pH 9.0 ceiling that preserves tracked alkalinity in the species projection. The hourly stage reports the implied DIC residual at the boundary. Hourly light and respiration use live carbon rates, alongside atmospheric CO₂ exchange. Shrimp and microfauna reduce assimilation when respiratory O₂ is limited. Reproductive readiness and hatch success follow their most limiting inputs. See the [carbonate contract](docs/carbonate_state_contract.md) and [scientific scope](docs/scientific_specs.md).

**Where parameters are provisional** — the [parameter provenance status](docs/PROVENANCE_STATUS.md) documents which values are literature-anchored, which are expert-curated, and which are heuristic calibration fits. Heuristic-tier parameters (some decomposer rates, plant growth ceilings, shrimp thermal thresholds) are calibrated to literature envelopes but not field-validated. Placeholder-tier parameters must be resolved before any scientific claim depends on them.

**Routine care.** The 180-day regression follows three seeds with 0.02 g of
feed per day and weekly 25% moderate-water changes. The fishless nano has a TAN
peak before its nitrite peak. Both remain below 0.25 mg N/L from day 31 in the
calibrated run. The planted, cooled warm-room, and cycled nano tanks recruit
offspring. Heat reduces recruitment, and early stocking, equipment loss, and
heavy feeding remain separate stress cases. See the [validation scenarios](docs/validation_scenarios.md).

Active planning lives in `.beads/issues.jsonl` (use `br list --pretty` or `bv` to browse). For background on the review that motivated the scientific-core upgrade, see [docs/aquarium_sim_review_vnext.md](docs/aquarium_sim_review_vnext.md).

## Quick start

### Prerequisites

- Rust toolchain with Cargo
- optionally, Nix for the provided development shell

The repository includes a simple `flake.nix` that provides stable Rust plus `rust-src`, `rust-analyzer`, and `clippy`.

```bash
nix develop
```

### Build and test

From the repository root:

```bash
cargo build --locked
cargo test --locked --workspace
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
- `GET /state`
- `GET /save`
- `POST /load`

`GET /snapshot` and `GET /snapshot/chemistry` report phosphate as
`phosphate_mg_p_per_l`. Legacy snapshot aliases retain the canonical
value's unit. `GET /state` exposes potassium as `water.potassium_mg_total`,
and source-water profiles use `potassium_mg_per_l`. Full state also includes
each stored organic vector (`n_mg`, `c_mg`, `p_mg`) and the compatibility
gram views. Those views count N+C and exclude P.

**Input limits.** Feed actions allow up to 100 g each and admission checks
the combined pending feed against the particulate pool's 1,000,000 g limit.
That check respects the order of feeds and siphons. The tank supports 10,000
shrimp across all three life stages. Temperature actions and source profiles
accept values above 0 °C through 40 °C. Water, ambient and heater temperatures
stored in saves must be above 0 °C and below 100 °C. Recorded settings,
geometry, chemistry and population share bounds at load and at hourly commit.
A negative oxygen carryover is floored with an explicit diagnostic recording
the signed correction. The clock ends at day 36,500, hour 23. That boundary can be saved and
loaded. It rejects further actions and advancement.

`POST /time/step` accepts 1 through 8,760 hours. `GET /events` accepts an optional
`limit` of 0 through 200. The API accepts JSON bodies up to 2 MiB and keeps
its compact save output within the same limit. Each JSON request body must
contain a single JSON value, with optional trailing whitespace. Malformed JSON,
trailing content, numbers beyond the JSON decoder's range (such as `1e400`),
and invalid save contents return HTTP 400. Other request type errors return
HTTP 422. For `/time/step`, a count that decodes as an unsigned 32-bit integer
but falls outside 1 through 8,760 returns HTTP 400. Counts such as `-1` and
`4294967296` fail request type decoding and return HTTP 422. A rejected advance
preserves the settled tank, clock and queued actions.

**Save compatibility.** `GET /save` writes schema 18. Older saves transfer the difference between the former juvenile
body mass and the measured hatch mass into the juvenile growth reserve.
The migration preserves tracked nitrogen, carbon, and phosphorus. All schema 2 saves are refused because earlier
builds used different units under that schema number. Schema 3 saves without a
recognizable reference-volume layout and the original-line schema 3 and 4
layouts are also refused. Open those files with the build that created them.
Later saves must record parameters whose defaults changed within a schema version.
Older queued actions are checked against current limits, including 100 g per
`Feed` and 40 °C for temperature changes. An over-limit action causes the
whole load to fail with the action and limit in the error. Current saves resume
deterministically on the same build and runtime with saved RNG and queued
actions. See the [unit contract](docs/UNITS.md).

**Recovering a blocked save.** Start with a copy of `GET /save`. For a failed
batch, set `queued_actions` to `[]` to discard it. For a save near 2 MiB that
cannot advance, shorten or clear optional `state.meta.notes` or remove older
entries from `state.event_log`. Keep the water, population, clock and seed
fields intact. Send the edited compact JSON to `POST /load`, then retry the
advance. If the pending batch was valid, leave it in the file when making room.

The full router is implemented in `crates/tank_api/src/routes.rs`.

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

CI runs the workspace gate, checks the Phase B validation bounds and recorded
calibration observations, and builds the Nix package. Run the same checks from the checkout.

```bash
nix develop -c cargo fmt --all -- --check
nix develop -c cargo clippy --workspace --all-targets -- -D warnings
nix develop -c cargo test --workspace
nix build
nix develop -c cargo run --locked -p tank_harness --bin calibration_report -- --output-dir artifacts/calibration/latest
```

The extended startup and husbandry matrix exercises 180 days per case.

```bash
nix develop -c cargo test -p tank_core --test scenario_sweep long_scenario_sweep -- --ignored
```

The JSON report uses trace paths relative to its bundle and is reproducible
apart from `generated_at`. Phase B's reference reports and change notes are under [docs/traces/v0.7_phase_b](docs/traces/v0.7_phase_b).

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
