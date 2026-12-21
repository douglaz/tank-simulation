# HTTP API

The API provides local control and inspection of a running simulation.
Use matching TUI and server builds. At startup the TUI materializes the chosen
scenario locally and submits a save to `POST /load`. A server rejects a save
with a schema newer than it supports.

Routes include the following.

- `GET /snapshot`
- `GET /snapshot/chemistry`
- `GET /snapshot/biology`
- `GET /snapshot/hardware`
- `GET /snapshot/biofilter`
- `GET /snapshot/environment`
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

## Input limits

Feed actions allow up to 100 g each and admission checks
the combined pending feed against the particulate pool's 1,000,000 g limit.
That check respects the order of feeds and siphons. The tank supports 10,000
shrimp across all three life stages. Temperature actions and source profiles
accept values above 0 °C through 40 °C. Water, ambient and heater temperatures
stored in saves must be above 0 °C and below 100 °C. Recorded settings,
geometry, chemistry and population share bounds at load and at hourly commit.
The clock ends at day 36,500, hour 23. That boundary can be saved and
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

## Oxygen diagnostics

The engine floors negative dissolved-oxygen carryover
at zero. Its budget ledger records the signed correction as
`clamp:do_floor_debt` in milligrams when budget tracking is enabled.
Debug builds enable tracking by default. Release builds can enable it with
`TANK_BUDGET_GUARD=1`. An enabled engine trace also records the correction
as a stage note. HTTP responses expose settled oxygen values. The API has no
budget-ledger or stage-trace endpoint.

## Save compatibility

`GET /save` writes schema 19. Saves carry hourly cold-stress
accumulation, stage molt timers, RNG state and queued actions. Schema 18 already
uses active dry nitrifier biomass and stores the excess juvenile body mass in
the growth reserve. Its reserve and molt state carry forward as stored.
Earlier scientific schemas can migrate if all three nitrifier inventories are
zero. A nonzero inventory cannot be converted exactly because both the biomass
basis and the rate's dependence on filter maturity changed. Open schema 17
saves with build `1c1f66b` and earlier saves with the build that created them.
Eligible saves validate the original juvenile reserve, then transfer the
difference between the former juvenile body mass and hatch mass to that reserve,
preserving nitrogen, carbon and phosphorus. Schema 2 and ambiguous original
layouts remain unsupported in this build.
Older queued actions are checked against current limits, including 100 g per
`Feed` and 40 °C for temperature changes. An over-limit action causes the
whole load to fail with the action and limit in the error. Current saves resume
deterministically on the same build and runtime with saved RNG and queued
actions. Recognized scientific schema 3 and 4 saves default an omitted
`state.animal.maturation_accum` to zero. See the [unit contract](UNITS.md).

## Recovering a blocked save

Start with a copy of `GET /save`. For a failed
batch, set `queued_actions` to `[]` to discard it. For a save near 2 MiB that
cannot advance, shorten or clear optional `state.meta.notes` or remove older
entries from `state.event_log`. Keep the water, population, clock and seed
fields intact. Send the edited compact JSON to `POST /load`, then retry the
advance. If the pending batch was valid, leave it in the file when making room.

See the [router implementation](../crates/tank_api/src/routes.rs).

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
