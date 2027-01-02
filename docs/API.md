# HTTP API

The API provides local control and inspection of a running simulation.
Use matching TUI and server builds. At startup the TUI materializes the chosen
scenario locally and submits a save to `POST /load`.

The server gives no web page of another origin permission to read or change
the tank.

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
- `POST /scenarios/suitability`
- `GET /shrimp`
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

## Shrimp setup

`GET /shrimp` lists the engine profiles with `id`, common `name`, scientific
`species`, and `saltwater_development`. The catalog includes one biology
profile per species or documented trade identification. A tank has a single
profile and keeps it in its save.

`POST /scenarios/load` accepts `scenario_id` and optional `seed`,
`shrimp_profile_id`, `source_water_profile_id`, `fresh_exchange_acidity`, and
`moss` (`none`, `some` or `plenty`).
Omitted values use the scenario's startup defaults. Moss comes with these: in Rust,
`seeded_state` gives Medium Planted none. Use the same JSON with
`POST /scenarios/suitability` to preview the chosen water and maintained
temperature. It returns `suitable` and a `reasons` array of plain messages.
The preview leaves the current tank and queued actions intact.

The `bee_tank` and `sulawesi_tank` templates start with ten adults. The water
of `bee_tank` starts in balance with its active soil unless the request names
other source water or sets `fresh_exchange_acidity` to false.
`/snapshot` and `/snapshot/biology` include `shrimp_species_id`,
`shrimp_species_name` and `saltwater_larvae_count`. Larvae have a separate
capacity of 10,000 and are excluded from the adult, sub-adult and juvenile
counts. A `ShrimpHatched` event distinguishes larvae from juveniles in its
summary. `ShrimpLarvaeDied` uses the `SaltwaterRequired` cause. Sustained
pH or KH stress can add `UnsuitableWater` to hatch diagnostics.

## Input limits

Feed actions allow up to 100 g each and admission checks
the combined pending feed against the particulate pool's 1,000,000 g limit.
That check respects the order of feeds and siphons. Trims whose cuttings stay and wipes of the glass are
checked in the same way against the limit of fine detritus. At most 1,000 actions wait for the next
hour, and the next one is refused. The tank supports 10,000
shrimp across all three life stages. Temperature actions and source profiles
accept values above 0 °C through 40 °C. Water, ambient and heater temperatures
stored in saves must be above 0 °C and below 100 °C. Recorded settings,
geometry, chemistry and population share bounds at load and at hourly commit.
The clock ends at day 36,500, hour 23. That boundary can be saved and
loaded. It rejects further actions and advancement.

Lists in a save, and names in them, have bounds, far above what a tank reaches. Shells and patches of the glass are
the exception: the engine keeps them to theirs. An error names the list, and most give its length and the most that it
may have.

| List | Most allowed | Most in a tank |
| --- | ---: | --- |
| `queued_actions` | 1,000 | those of one hour; one rubbing of a pane is one |
| `plant_guilds` | 1 of each guild | 3 |
| `substrate_layers` | 16 | 2 |
| `habitat_registry` | 64 | 9 |
| `source_water_catalog` | 64, names of 64 bytes | 6, 16 bytes |
| `animal.egg_cohorts` | 4,000 | one for each night that eggs take, 21 to 34 as shipped |
| `animal.*.ages` | the shrimp of the stage | one for each day or molt that sets some apart |
| `animal.*.shells` | 32 | 32 |
| `glass_patches` | 6 for a pane | 6 |
| `event_log` | 1,000, summaries of 1,000 bytes, 32 causes | 200, some 210 bytes, 5 causes |
| `last_event_day` | 128, names of 100 bytes; a save may only hold names of events | 23, 32 bytes |
| `shrimp_params.species_name` | 100 bytes | 18 bytes |

`app_version`, `meta.scenario_id` and `meta.notes` may be as long as the body of a request.

A long step runs on a copy of the tank, beside the server's other work. Requests that read, `GET /save` included,
are answered at once with the tank as it was before the step. Requests that change the tank (`/actions`, `/time/step`,
`/load` and `/scenarios/load`) wait in line until it has ended, and then act on what it left. If a request fails, the
tank stays as it was. A step that runs goes on to its end if its client hangs up, and one that still waits in line is dropped.

What a tank refuses is HTTP 400, a full queue and a list that is too long included. A body that is not declared as JSON is
HTTP 415, one over 2 MiB is HTTP 413, and a failure of the server itself is HTTP 500.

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

`GET /events` returns `ShrimpDied` for routine mortality, with counts by life
stage, and `MoltFailure` for failed molts. It comes at once with a new cause, and again for
the same ones after `juvenile_molt_interval_days`, 12 to 15 as shipped. Molts that succeed come on most days and make no event.
The `MoltSucceeded` of files up to schema 28 stay in their log.

## Oxygen diagnostics

The engine floors negative dissolved-oxygen carryover
at zero. Its budget ledger records the signed correction as
`clamp:do_floor_debt` in milligrams when budget tracking is enabled.
Debug builds and `TANK_BUDGET_GUARD=1` enable the per-tick conservation check.
Call `Engine::enable_budget_tracking` to retain ledger entries.
An enabled engine trace also records the correction
as a stage note. HTTP responses expose settled oxygen values. The API has no
budget-ledger or stage-trace endpoint.

## Save compatibility

`GET /save` writes schema 35. The API, browser and TUI migrate schema 19–34 saves
on load. Older (< 19) and newer (> 35) saves are
refused with an error that names the supported version. A missing or invalid
version produces an error naming `schema_version`. A terminal that knows
only an older schema than the API writes cannot back a tank up for that reason, so upgrade the two together. Migrating a schema 19 save
populates the M9 biological parameter defaults, initializes shrimp ionic
acclimation baselines (`acclimated_gh_d`, `acclimated_kh_d`,
`acclimated_tds_mg_per_l`) from the loaded tank's water so no spurious osmotic
shock occurs on load, and sets `exchangeable_ammonia_mg_n_total` to `0.0` on
existing substrate layers. Both older schemas migrate the saved plant recovery
rate to `plant_health_response_per_day`, which controls health in both directions.
The separate decline rate is discarded. Migration to schema 22 uses Neocaridina
identity, original stage masses and inactive pH and KH limits. It also sets
larval counts, chronic water stress and soil exchange acidity to zero.
Soil acidity is separate from the existing exchangeable ammonium pool.
Up to schema 22 the glass and the hardscape were one habitat, `GlassHardscape`. Migration to schema 23 divides its
algae and decomposers among `FrontGlass`, `BackGlass`, `LeftGlass`, `RightGlass` and `Hardscape` by area, and
refuses a file that holds a stock under both `GlassHardscape` and `BackGlass`.
Schema 24 adds `glass_patches`, empty in older saves. A pane without an entry is even; one that has grown even may keep
its patches until the next midnight. For a pane that was
[cleaned in part](REALISM_M25.md#the-state) it holds 2 to 6 patches, each with its `cells`, 20 numbers of 32 bits, and
with `algae` and `biofilm` as multiples of the pane's mean. The patches of a pane must cover each cell once, and their
means must be 1.
Schema 25 adds `animal.digesting` and `microfauna.digesting`, the part of the last meal that is not yet digested, in mg of
N, C and P. Older saves load with nothing to digest: their tanks breathed the whole meal out at midnight.
Schema 26 puts `ages` in the place of `maturation_accum` in each stage of `animal`: the broods, each with its `count`, the `days`
of the stage that they have behind them and `stored_g`, the body that each has in store. It also adds `animal.fed`, the shares of the full
appetite that `given` and `found` food met in the last days. In an older save the young of a stage are spread over the ages
around their mean, so that they grow up over time, and all count as fed. Neocaridina with the former 18 and 12
days to grow up get 36 and 24, in any water; other days stay as they are. A `maturation_accum` that is missing, below 0, above the count of its stage or not a
number is refused, and so is a body of less than 1 mg of N, C and P together per g. A file is also refused if a brood in it has no shrimp, if
it has more than 3660 days behind it and more than its stage takes, or if what a stage holds in reserve is worth over 1,000,000 g of shrimp.
Schema 27 adds `shrimp_params.mature_mass_g`, the mass at which a shrimp matures, and `ages` of `adult` now counts the days since then and
the body grown since then. In an older save every species gets five twelfths of its adult mass for it and at most a fifth for
`sub_adult_mass_g`, and what the bodies lose by that goes to the store of the same shrimp, so [nobody changes weight](REALISM_M29.md#saves).
Adults are taken to be of all ages up to a year.
Schema 28 adds `eggs` to each of `egg_cohorts`: how many each female of it laid. A clutch of an older save gets as many as the adults would lay now,
and more than `base_clutch_size` are refused. It also adds `microbe.surface_film_biomass_g`, the [film on the water](REALISM_M30.md) in g, 0 in older saves.
The snapshot shows the film as `surface_film_g_per_m2`.
Schema 29 puts `molts` into each of `ages`, from 0 to 5, in the place of one molt timer for each stage. In an older save all shrimp stand anywhere
between two molts, so that [no wave of them](REALISM_M31.md#saves) sheds on the first night.
Each stage also gets `shells`, the empty ones in the tank, and `animal` gets `shed_last_night`, by stage. Older saves have none of either. A shell with nothing left, or a night with none, is refused.
Schema 30 adds `tissue_mg_per_g` to each of `plant_guilds`, the [nitrogen and phosphorus](REALISM_M33.md#the-term) of a gram of its tissue: 10 to 28 and 0.8 to 4 mg.
Plants of older saves start with 28 and 4, which is what they had. Other values are refused.
Schema 31 adds `animal.digesting_given`, what is left of the [food given by hand](REALISM_M36.md), in mg of N, C and P. In older saves it is part of
`animal.digesting`, where it stays and is digested by midnight.
Schema 32 puts `animal.given_by_hour` in the place of `daily_food_consumed_g`: the given food that the colony ate in each hour of
[the last day](REALISM_M37.md), 24 numbers in g from 00:00 on, each from 0 to 1,000,000. What an older save had counted since midnight goes to the first.
Schema 34 adds `organic_matter` to each of `substrate_layers`, what the microbes of a [soil](REALISM_M49.md) live on, in mg of N, C and P. An older save
gets what its kind and depth of soil has left at its age. Any in sand, gravel or rock is refused.
Schema 35 adds `detritus.origins`, the parts of `fine_detritus` that are [crumbs of given food, bodies and feces](REALISM_M50.md), in mg of N, C and P, and
`feces_worth`, 0 to 1. The rest is litter, and in an older save all of it is. `animal.fed` gets `worth`, what a gram of the found food was worth, and `most`, the food of
a day that a grown shrimp can hold at most. `shrimp_params` gets `hatchling_loss_cm2_per_day`, the surface that a shrimp of 120 mg [clears of hatchlings](REALISM_M50.md#hatchlings-lost-in-a-crowd) in a night, 8 in an older save.
A save may hold `shrimp_params.juvenile_days_at_c`, [the days of juveniles at three temperatures](REALISM_M53.md), and then `animal.juvenile_pace`, how much faster than in the first of them they grow by the water of the last midnight. One without them is as valid, and its young grow as before.
Since [M39](REALISM_M39.md) `animal.spawn_progress_accum` counts the females that wait for their molt, up to half of the adults, and up to 1 in a tank with fewer than two. A build from before then refuses more than 1.
A saved tank keeps its water and goes on in [the air of a room](REALISM_M28.md#saves).
A save keeps the `instability_ph_swing` it was written with.
JSON and in-memory save loaders check raw ranges before rebuilding habitats.
Both reject pH outside 5.5–9.0, out-of-range indices and habitat exposures,
negative bicarbonate, and per-habitat algae or decomposer biomass outside
0–1,000,000 g. Errors name the offending field. Habitat reconstruction uses
the stored aggregate biomass to reconcile in-range pools with the current
registry. JSON loading also rebuilds carbonate caches and adjusts the
stability pH baseline if carbonate values change. Rust's direct
`SaveFile::into_engine` preserves admitted carbonate values and the baseline.
Save admission and hourly engine boundaries also reject water totals whose
carbonate equilibrium would put bicarbonate above the storage ceiling.
`GET /snapshot` also surfaces `shrimp_osmotic_stress_index` (`0–1`) alongside
`shrimp_molt_stress_index` and `shrimp_condition_index`.
`shrimp_molted_last_night` counts the shrimp that shed their shell last midnight and lived, whether or not the shells still lie in the tank.

Readers require a supported schema version. `SaveFile::from_json` and `SaveFile::from_value` are the only
ways to read a save in Rust. `SaveFile` itself is not `Deserialize`, so nothing goes around their checks. The terminal
client reads a save of its server through them too, and no more than 16 MiB of it. Current readers preserve positive
decomposer stock at trace scale and use a glass pool if no habitat clears
the allocation cutoff.

New engines apply the hourly state bounds before the first save. Rust callers
of `SaveFile::from_engine` receive an error if state or queued actions supplied
to the engine would prevent the resulting save from loading. Export captures
the engine snapshot directly.

Saves record hourly cold stress, the molts of each brood, RNG state and queued
actions. The loader validates queued actions in order against the same limits
as live submission. An invalid action causes the whole load to fail with the
action and limit in the error. Valid saves resume deterministically on the same
build and runtime. The TUI displays the API's rejection reason when a load
fails. See the [unit contract](UNITS.md).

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
- filter flow, in volumes of the filled tank per hour, 0 to 20: `{"ChangeFilterFlow": {"turnovers_per_hour": 2.0}}`.
  A tank whose filter is off keeps it off.
- glass cleaning, of one pane or all four: `{"CleanGlass": {"pane": "Front", "fraction": 1.0}}`. `part` limits it to
  `"Middle"` (half the width and half the height), `"UpperHalf"`, `"LowerHalf"` or `{"Cells": [...]}`: 20 numbers, one
  per row from the water line to the bottom, whose 32 bits are the columns. The lowest bit is at the left end of the
  tank on the front and back pane, and at the back on the left and right one. No cells at all are refused.
- shrimp add/remove
- photoperiod changes
- light intensity changes
- heater setpoint changes
- ambient temperature changes
- aeration changes

Snapshots expose chemistry, hardware, shrimp population, plant biomass, algae/periphyton, detritus, biofilter state, and recent events for inspection or UI rendering.
