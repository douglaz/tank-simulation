# Scientific Inventory

> Historical record. See the [architecture guide](ARCHITECTURE.md) for current references.

This note inventories what the simulator means today, as inspected on 2026-03-27. It is intentionally descriptive, not prescriptive: it records current storage semantics, units, invariants, shortcuts, and test locks so later beads can cite one repo-local reference instead of rediscovering them in code. The prescriptive naming and display policy that future refactors should follow lives in [UNITS.md](UNITS.md), and the prescriptive closed-loop material-routing policy for consumers and maintenance actions lives in [MASS_FLOW.md](MASS_FLOW.md).

Quick orientation:

- `WaterState` stores almost everything as absolute totals for the whole tank. Only `temperature_c` and `ph` are not totals.
- Nitrogen pools are stored as elemental nitrogen (`mg N total` internally, `mg N/L` after dividing by volume), not ion-mass equivalents.
- Source-water presets are per-liter inputs. `TankState`, snapshots, and save files store the post-materialization totals.
- The backlog comment mentions 19 integration tests, but the repository currently has 21 test files on disk: 19 under `crates/tank_core/tests/` and 2 under `crates/tank_scenarios/tests/`.

## 1. Pool Catalog

### 1.1 Water-state storage

| Field name | Location | Unit | Meaning | Compartment | Known shortcuts |
| --- | --- | --- | --- | --- | --- |
| `temperature_c` | `crates/tank_core/src/types/water.rs:11`, `crates/tank_core/src/systems/temperature.rs` | `deg C` | Bulk mixed-water temperature used by thermal, dissolved-oxygen, NH3, chemistry, and shrimp logic. | Water column | Single well-mixed temperature; no stratification, substrate thermal inertia, or glass-thickness effect despite `geometry.glass_thickness_mm`. |
| `ammonia_total_mg_n_total` | `crates/tank_core/src/types/water.rs:12`, consumed in `nitrogen_cycle.rs`, `plant_growth.rs`, `algae_growth.rs`, `shrimp.rs`, `events.rs` | `mg N total` | Whole-tank TAN store. | Water column | Stored as elemental N total, not `NH4+`/`NH3` ion mass and not concentration. |
| `nitrite_mg_n_total` | `crates/tank_core/src/types/water.rs:13` | `mg N total` | Whole-tank nitrite-as-nitrogen store. | Water column | Snapshot/API names read like `NO2- mg/L`, but storage is `mg N total`. |
| `nitrate_mg_n_total` | `crates/tank_core/src/types/water.rs:14` | `mg N total` | Whole-tank nitrate-as-nitrogen store. | Water column | Snapshot/API names read like `NO3- mg/L`, but storage is `mg N total`. |
| `phosphate_mg_p_total` | `crates/tank_core/src/types/water.rs:15` | `mg P total` | Whole-tank orthophosphate proxy used by plants and algae. | Water column | Stored as elemental P total, not `PO4` ion mass. |
| `dissolved_oxygen_mg_total` | `crates/tank_core/src/types/water.rs:16` | `mg O2 total` | Whole-tank dissolved-oxygen mass. | Water column | Well-mixed total; no gas-phase O2 store and no supersaturation cap beyond Euler-step heuristics. |
| `dissolved_inorganic_carbon_mg_c_total` | `crates/tank_core/src/types/water.rs:17` | `mg C total` | Lumped DIC store used by plant/algae growth and the current pH shortcut. | Water column | Current code still does not split this into `CO2(aq)`, `HCO3-`, and `CO3--`; the approved replacement keeps DIC authoritative and derives speciation each chemistry resolve, documented in [carbonate_state_contract.md](carbonate_state_contract.md). |
| `dissolved_organic_carbon_mg_c_total` | `crates/tank_core/src/types/water.rs:18` | `mg C total` | Lumped dissolved organic carbon pool produced from fine-detritus breakdown and shrimp dissolved-carbon excretion, then consumed by decomposers. | Water column | One bulk DOC pool; no lability classes or compartment split. |
| `dissolved_organic_nitrogen_mg_n_total` | `crates/tank_core/src/types/water.rs:19` | `mg N total` | Lumped dissolved organic nitrogen pool produced from feed/detritus dissolution and mineralized to TAN. | Water column | One bulk DON pool; no amino/urea distinction. |
| `alkalinity_meq_total` | `crates/tank_core/src/types/water.rs:20` | `meq total` | Whole-tank alkalinity store used by the current pH shortcut and nitrification budget. | Water column | Current code stores it alongside explicit bicarbonate mass, so the two are only loosely coupled. The approved replacement makes alkalinity a co-equal solver input with DIC and temperature; see [carbonate_state_contract.md](carbonate_state_contract.md). |
| `calcium_mg_total`, `magnesium_mg_total` | `crates/tank_core/src/types/water.rs:21-22` | `mg total` | Whole-tank calcium and magnesium totals, mainly used for GH and shrimp mineral stress. | Water column | Only Ca and Mg feed GH; no carbonate-complexation or precipitation. |
| `sodium_mg_total`, `potassium_mg_total` | `crates/tank_core/src/types/water.rs:23-24` | `mg total` | Whole-tank sodium and potassium totals, only exposed through TDS/conductivity heuristics. | Water column | Tracked but not biologically active in current logic. |
| `bicarbonate_mg_total`, `chloride_mg_total`, `sulfate_mg_total` | `crates/tank_core/src/types/water.rs:25-27` | `mg total` | Tracked anions used for TDS/conductivity, bicarbonate bookkeeping, and future chemistry extensions. | Water column | Current code mixes bicarbonate as an explicit mass and does not solve it from carbonate equilibrium. The approved replacement reclassifies bicarbonate as a derived cache overwritten from solved `HCO3-`; chloride still does not modulate nitrite toxicity. |
| `ph` | `crates/tank_core/src/types/water.rs`, recomputed in `chemistry.rs` and `water_change.rs` | `pH units` | Stored display/logic pH derived from carbonate equilibrium solve over DIC, alkalinity, and temperature. | Water column | **Upgraded**: the former log-linear shortcut has been replaced by a closed-form quadratic carbonate equilibrium solver with temperature-corrected pKa1 (Harned & Davis 1943). See [carbonate_state_contract.md](carbonate_state_contract.md). |

### 1.2 Substrate and detritus storage

| Field name | Location | Unit | Meaning | Compartment | Known shortcuts |
| --- | --- | --- | --- | --- | --- |
| `SubstrateLayerState.kind` | `crates/tank_core/src/types/substrate.rs:13` | enum | Coarse substrate class used by habitat and detritus heuristics. | Substrate | Four hardcoded kinds only; no mixed mineralogy beyond layer ordering. |
| `depth_cm` | `crates/tank_core/src/types/substrate.rs:14` | `cm` | Layer thickness, used for weighted substrate indices and root habitat. | Substrate | Depth is scalar only; no explicit oxic/suboxic split or porewater volume. |
| `nutrient_store_mg_n_total` | `crates/tank_core/src/types/substrate.rs:15` | `mg N total` | Root-accessible substrate nitrogen stock. | Substrate | Stored as one bulk elemental-N reserve, not concentration or per-layer speciation. |
| `nutrient_store_mg_p_total` | `crates/tank_core/src/types/substrate.rs:16` | `mg P total` | Root-accessible substrate phosphorus stock. | Substrate | Bulk elemental-P reserve; no sorption/desorption model. |
| `cation_exchange_capacity_index` | `crates/tank_core/src/types/substrate.rs:17` | `0..1 index` | Relative substrate nutrient-holding/reactivity proxy. | Substrate | Index, not physical CEC units. |
| `detritus_trapping_index` | `crates/tank_core/src/types/substrate.rs:18` | `0..1 index` | Relative tendency to retain particulate organics and slow release. | Substrate | Heuristic trap factor; no explicit pore-space or flow model. |
| `colonizable_area_cm2` | `crates/tank_core/src/types/substrate.rs:19`, built in `tank_scenarios/src/lib.rs:630-660` | `cm^2` | Surface area assigned to the layer for periphyton/biofilm carrying-capacity heuristics. | Substrate | Computed as `footprint * colonizable_area_factor`; no direct tie to grain size, rugosity, or filter media. |
| `low_oxygen_tendency_index` | `crates/tank_core/src/types/substrate.rs:20` | `0..1 index` | Relative tendency toward low-oxygen zones. | Substrate | Currently affects warnings only; does not drive denitrification or separate chemistry. |
| `grazing_surface_index` | `crates/tank_core/src/types/substrate.rs:21` | `0..1 index` | Relative shrimp/periphyton grazing accessibility. | Substrate | Heuristic accessibility scalar, not explicit habitat geometry. |
| `particulate_organics_g_total` | `crates/tank_core/src/types/biology.rs:115` | `g total` | Coarse feed/organic particles waiting to leach into fine detritus. | Detritus | Bulk dry-mass proxy; elemental composition is inferred later from `feed_n_to_c_ratio` and `FEED_P_TO_N_MASS_RATIO`. |
| `fine_detritus_g_total` | `crates/tank_core/src/types/biology.rs:116` | `g total` | Fine organic particles available for dissolution, grazing, and filter fouling. | Detritus | Bulk mixed pool; shrimp now route consumed mass back through feces, DOC/TAN excretion, respiration, and reserve, while microfauna still use a simpler approximation. |
| `dissolved_feed_residue_g_total` | `crates/tank_core/src/types/biology.rs:117` | `g total (feed-equivalent bookkeeping)` | Bookkeeping mirror for dissolved feed residue after fine-detritus dissolution. | Detritus / bookkeeping | Mixed with elemental DOC/DON/P pools; units are feed-equivalent grams, not elemental mass. |

### 1.3 Biology, filter, and bookkeeping state

| Field name | Location | Unit | Meaning | Compartment | Known shortcuts |
| --- | --- | --- | --- | --- | --- |
| `plant_guilds[].guild` | `crates/tank_core/src/types/biology.rs:22` | enum | Plant guild identity (`FastStem` or `RootFeedingRosette`). | Biology | Only two guilds; no per-species physiological differentiation. |
| `plant_guilds[].biomass_g` | `crates/tank_core/src/types/biology.rs:23` | `g biomass` | Standing plant biomass for each guild instance. | Biology | All scenario materialization starts each guild at `5.0 g` regardless of tank size. |
| `plant_guilds[].health_index`, `crowding_index`, `habitat_index` | `crates/tank_core/src/types/biology.rs:24-26` | `0..1 index` | Plant condition, density stress, and habitat suitability proxies. | Biology | Derived heuristics, not conserved pools; `habitat_index` is partly hardcoded (`FastStem` gets `0.95`). |
| `plant_guilds[].water_column_uptake_bias`, `substrate_uptake_bias` | `crates/tank_core/src/types/biology.rs:27-32` | relative weight | Biases that route nutrient demand between water and substrate. | Biology / routing | Biases can sum above `1.0`; code renormalizes them each step. |
| `suspended_biomass_g`, `periphyton_biomass_g` | `crates/tank_core/src/types/biology.rs:37-38` | `g biomass` | Free-water algae biomass and attached periphyton biomass. | Biology | No species split; suspended seed floor scales with volume (`0.02 * volume / 10`). |
| `nuisance_index` | `crates/tank_core/src/types/biology.rs:39` | `0..1 index` | Snapshot-friendly algae pressure summary from suspended + attached loads. | Biology / derived | Derived from bloom threshold and periphyton occupancy; not a material pool. |
| `decomposer_biomass_g`, `ammonia_oxidizer_biomass_g`, `nitrite_oxidizer_biomass_g`, `comammox_biomass_g` | `crates/tank_core/src/types/biology.rs:44-47` | `g biomass` | Microbial guild biomass pools driving mineralization and nitrification. | Biology / biofilm | **Upgraded**: carrying capacity now scales with a nine-zone habitat registry (`crates/tank_core/src/types/habitat.rs`), which keeps each pane and the hardscape apart and computes colonizable area from geometry, hardware, and plant biomass. |
| `microbe.maturity_index` | `crates/tank_core/src/types/biology.rs:48` | `0..1 index` | Stored generic microbial maturity index. | Biology / bookkeeping | Currently clamped but not consumed by runtime logic; `filter_state.biofilter_maturity_index` is the active maturity signal. |
| `microfauna.population_index`, `grazing_pressure_index` | `crates/tank_core/src/types/biology.rs:53-54` | `0..1 index` | Bulk microfauna abundance and current grazing pressure. | Biology | No explicit counts or biomass; population is smoothed from resource availability and shrimp pressure. |
| `animal.adult`, `animal.sub_adult`, `animal.juvenile` (each with `.count`, `.reserve_g`, `.condition_index`, `.ages[]`) | `crates/tank_core/src/types/biology.rs` | `count`, `g`, `0..1`, broods | Stage-structured shrimp population: three life stages with per-stage reserves, condition, and broods with their days and stores. | Biology | **Upgraded from phase-1 flat model**: now implements the [shrimp_state_contract.md](shrimp_state_contract.md) with juvenile / sub-adult / adult stages. Adults are implicitly half female in spawning logic; no explicit individual sex assignment. |
| `condition_index`, `molt_stress_index`, `reproductive_readiness_index` | `crates/tank_core/src/types/biology.rs` | `0..1 index` | Shrimp condition, molt stress, and readiness summaries. | Biology | **Upgraded**: now derived from per-stage condition indices. Molt cycle includes explicit `molt_readiness`, `inter_molt_timer_days`, and `failed_molt_accum`. Reproduction uses condition-dependent clutch size. |
| `egg_progress_days`, `egg_cohorts[].count`, `egg_cohorts[].progress_days`, `egg_cohorts[].eggs` | `crates/tank_core/src/types/biology.rs:65-68` | `days`, `count` | `egg_cohorts` are canonical clutch tracking; `egg_progress_days` is a display mirror of the most advanced cohort. | Biology / bookkeeping | `egg_progress_days` is derived. Save loads require the cohort count to match the number of berried females. Egg/reproduction state is preserved in the stage-structured contract; see [shrimp_state_contract.md](shrimp_state_contract.md). |
| `hourly_nh3_stress_accum`, `hourly_nitrite_stress_accum`, `hourly_low_do_stress_accum`, `hourly_heat_stress_accum`, `hourly_instability_stress_accum` | `crates/tank_core/src/types/biology.rs:69-80` | stress score | Hidden hourly shrimp stress accumulators reset after each daily shrimp update. | Biology / bookkeeping | Not exposed in snapshot/API; save-serialized developer state. Unchanged in the stage-structured contract. |
| `daily_food_consumed_g`, `fed`, per-stage `ages[]` (`count`, `days`, `stored_g`) | `crates/tank_core/src/types/biology.rs`, `growing.rs` | `g/day`, `0..1`, days and `g` per head | Food since the last midnight, the shares of the appetite met in the last days, and the broods of each young stage. | Biology / bookkeeping | **Upgraded**: maturation is now per-stage (juvenile→sub-adult, sub-adult→adult) as specified in [shrimp_state_contract.md](shrimp_state_contract.md). |
| `animal.digesting`, `microfauna.digesting` | `crates/tank_core/src/types/biology.rs` | `mg N`, `mg C`, `mg P` | The assimilable part of the meals since the last midnight, its own included, that is not yet digested. | Biology | Counted in every budget. One pool for all shrimp stages; each hour takes an equal part of what is left until midnight, see [MASS_FLOW.md](MASS_FLOW.md#6-consumers-partition-ingested-food). |
| `biofilter_maturity_index`, `clogging_index`, `seeded_biomass_index` | `crates/tank_core/src/types/hardware.rs:46-48` | `0..1 index` | Filter summary state: maturity, clogging, and an extra seeding placeholder. | Biofilter / bookkeeping | `seeded_biomass_index` is stored and clamped but currently unused by simulation logic. |
| `prev_temp_c`, `prev_ph`, `prev_gh_d`, `prev_do_mg_l`, `instability_index` | `crates/tank_core/src/types/biology.rs:106-110` | mixed | Stability tracker baselines and current chemistry-instability score. | Bookkeeping | Keeps previous-day values only; instability is heuristic, not a conserved variable. |
| `event_log`, `last_event_day` | `crates/tank_core/src/types/state.rs:35-37` | event list / map | Persistent event history plus once-per-day dedupe state. | Bookkeeping | `event_log` is capped to the newest 200 entries by `invariants.rs`; snapshot/API expose only the newest 20. |

### 1.4 Hardware, environment, geometry, and save-adjacent state

| Field name | Location | Unit | Meaning | Compartment | Known shortcuts |
| --- | --- | --- | --- | --- | --- |
| `light.enabled`, `light.photoperiod_hours`, `light.intensity_index` | `crates/tank_core/src/types/hardware.rs:4-8` | bool, hours, `0..1` | Lighting schedule and relative intensity. | Hardware | Light has no spectral content or depth attenuation; plants normalize photoperiod to `10 h`, algae to `9 h`. |
| `heater.enabled`, `heater.setpoint_c`, `heater.deadband_c`, `heater.max_watts`, `heater.efficiency`, `heater.last_output_w` | `crates/tank_core/src/types/hardware.rs:11-19` | bool, `deg C`, `deg C`, `W`, fraction, `W` | Heater control state and last realized heater output. | Hardware | Heater power is not scaled by geometry during scenario startup; thermostat can heat but never cool. |
| `filter.enabled`, `filter.flow_lph`, `filter.cleanliness_index` | `crates/tank_core/src/types/hardware.rs:23-28` | bool, `L/h`, `0..1` | Mechanical/filter-flow state and cleanliness. | Hardware | Startup overrides leave enabled filters at `200 L/h` unless explicitly set; flow acts as a simple ratio to volume. |
| `aeration.enabled`, `aeration.intensity` | `crates/tank_core/src/types/hardware.rs:31-34` | bool, `0..1` | Aeration toggle and relative intensity. | Hardware | Scenario startup sets enabled aeration to a fixed `0.35`; aeration changes DO only, not CO2 stripping. |
| `environment.ambient_temp_c`, `hour_of_day`, `day` | `crates/tank_core/src/types/environment.rs:5-7` | `deg C`, hour, day | Room temperature and simulation clock. | Environment | Single ambient temperature only; no seasonal/light-cycle variation beyond fixed photoperiod. |
| `geometry.length_cm`, `width_cm`, `height_cm`, `fill_height_cm` | `crates/tank_core/src/types/geometry.rs:7-10` | `cm` | Tank dimensions that determine water volume, footprint, wall area, and exchange ratios. | Geometry | Rectangular prism only; substrate displacement, hardscape displacement, and curved tanks are ignored. |
| `geometry.glass_thickness_mm`, `open_top`, `lid_exchange_factor` | `crates/tank_core/src/types/geometry.rs:11-14` | `mm`, bool, fraction | Additional physical setup knobs. | Geometry | `glass_thickness_mm` is stored but not used in heat-transfer equations; startup materialization hardcodes `open_top=true` and `glass_thickness_mm=5.0`. |
| `source_water_catalog` | `crates/tank_core/src/types/state.rs:39-40`, `crates/tank_core/src/types/source_water.rs` | map of per-liter profiles | Runtime catalog of water-change source profiles. | Bookkeeping / input state | Saved for determinism; not a live in-tank pool. |
| `process_params`, `shrimp_params` | `crates/tank_core/src/types/state.rs:41-48` | structured coefficients | Runtime coefficient packs used by system steps. | Bookkeeping / parameter state | Saved verbatim; `ProcessParams::default()` is not identical to the shipped process preset because DIC rates stay `0.0` until materialized from TOML. |

### 1.5 Exported observables and snapshot/API surface

*Updated tanksim-6e5.7.5: snapshot field names now use basis-explicit naming per [UNITS.md](UNITS.md). Legacy aliases (e.g., `tan_mg_l` → `tan_mg_n_per_l`) are maintained for backward compatibility via `LEGACY_SNAPSHOT_CHEMISTRY_FIELD_ALIASES`.*

| Field name | Location | Unit | Meaning | Compartment | Known shortcuts |
| --- | --- | --- | --- | --- | --- |
| `tan_mg_n_per_l`, `nh3_mg_n_per_l`, `nitrite_mg_n_per_l`, `nitrate_mg_n_per_l`, `phosphate_mg_p_per_l`, `dissolved_inorganic_carbon_mg_c_per_l`, `co2_aq_mmol_per_l`, `do_mg_l`, `do_sat_mg_l`, `ph` | `crates/tank_core/src/types/snapshot.rs`, forwarded by `crates/tank_api/src/handlers/snapshot.rs` | per-liter chemistry plus pH | Per-liter chemistry projection of `WaterState` totals plus pH, saturation DO, and carbonate speciation. | Snapshot / API | Names now carry the element basis (`mg N/L`, `mg P/L`, `mg C/L`). `co2_aq_mmol_per_l` is a derived carbonate-solver output. |
| `gh_d`, `kh_d`, `estimated_tds_7_ion_mg_per_l`, `estimated_conductivity_us_cm` | `crates/tank_core/src/types/snapshot.rs` | degrees hardness, `mg/L`, `uS/cm` | Derived hardness and ionic-strength proxy outputs. | Snapshot / API | GH/KH are conversion heuristics labeled as derived; TDS and conductivity are explicitly labeled as estimates from 7 tracked ions. |
| `chloride_mg_per_l`, `effective_nitrite_hazard_mg_per_l` | `crates/tank_core/src/types/snapshot.rs` | `mg/L` | Chloride concentration and chloride-modulated nitrite hazard. | Snapshot / API | Nitrite hazard accounts for chloride protection factor. |
| `total_shrimp_count`, `adult_shrimp_count`, `sub_adult_count`, `juveniles_count`, `berried_females_count`, `shrimp_condition_index`, `shrimp_molt_stress_index`, `shrimp_reproductive_readiness`, `repro_dominant_suppression` | `crates/tank_core/src/types/snapshot.rs` | counts, indices, label | Stage-structured shrimp population summary. | Snapshot / API | Three life stages exposed (juvenile, sub-adult, adult). Dominant reproduction suppression factor shown as a label. |
| `microfauna_population_index`, `microfauna_grazing_pressure_index` | `crates/tank_core/src/types/snapshot.rs` | `0..1` | Microfauna summary. | Snapshot / API | Bulk indices, not explicit counts or biomass. |
| `total_plant_biomass_g`, `fast_stem_biomass_g`, `fast_stem_health_index`, `root_feeding_rosette_biomass_g`, `root_feeding_rosette_health_index`, `suspended_algae_biomass_g`, `periphyton_biomass_g`, `algae_nuisance_index` | `crates/tank_core/src/types/snapshot.rs` | `g`, `0..1` | Aggregated plant/algae outputs. | Snapshot / API | Guild biomasses are sums; health values are averages across matching guild entries, not direct stored fields. |
| `detritus_particulate_g_total`, `detritus_fine_g_total`, `substrate_nutrient_remaining_mg_n_total`, `substrate_nutrient_remaining_mg_p_total` | `crates/tank_core/src/types/snapshot.rs` | `g total`, `mg total` | Exported long-horizon maintenance and substrate-depletion observables. | Snapshot / API | Substrate outputs are total sums across all layers, hiding layer-level differences. |
| `biofilter_maturity_index`, `ammonia_oxidizer_biomass_g`, `nitrite_oxidizer_biomass_g`, `comammox_biomass_g`, `decomposer_biomass_g` | `crates/tank_core/src/types/snapshot.rs`, `tank_api` biofilter endpoint | `0..1`, `g` | Exported biofilter and microbial summary. | Snapshot / API | No habitat-level split between filter media, walls, or substrate biofilms in the snapshot (though the registry is computed internally). |
| `last_heater_output_w`, `recent_events` | `crates/tank_core/src/types/snapshot.rs` | `W`, list | Latest heater output and newest 20 events. | Snapshot / API | `recent_events` is a truncated view of `event_log`; save data can contain up to 200 events. |

### 1.6 Storage-vs-display semantics that are easy to misread

*Updated tanksim-6e5.7.5: field names now carry the element basis, reducing misread risk. TDS and conductivity are explicitly labeled as estimates.*

| Internal storage | Snapshot/API/exported name | What is actually stored or shown today | Misread risk |
| --- | --- | --- | --- |
| `WaterState` dissolved fields in saves | `SaveFile.state.water.*` | Save JSON stores whole-tank totals exactly as fields are named in `WaterState`, not per-liter concentrations. | Any consumer reading save JSON without dividing by the canonical net-water volume will over-read concentrations. |
| `ammonia_total_mg_n_total` | `tan_mg_n_per_l` | `mg N/L` after dividing whole-tank TAN by volume. | Low: field name now explicitly says `mg_n_per_l`. |
| `ammonia_total_mg_n_total` + pH/temp | `nh3_mg_n_per_l` | Free-ammonia fraction of TAN on a nitrogen basis, `mg NH3-N/L`. | Low: field name says `mg_n_per_l`; TUI label says "mg NH3-N/L". |
| `nitrite_mg_n_total` | `nitrite_mg_n_per_l` | `mg N/L`. | Low: field name now explicit. |
| `nitrate_mg_n_total` | `nitrate_mg_n_per_l` | `mg N/L`. | Low: field name now explicit. |
| `phosphate_mg_p_total` | `phosphate_mg_p_per_l` | `mg P/L`. | Low: field name now explicit. |
| `dissolved_inorganic_carbon_mg_c_total` | `dissolved_inorganic_carbon_mg_c_per_l` | `mg C/L` in one lumped DIC pool. | Low: field name now explicit. |
| `dissolved_oxygen_mg_total` | `do_mg_l`, `do_sat_mg_l` | Actual dissolved O2 per liter plus a temperature-table saturation estimate. | `do_sat_mg_l` is a lookup/interpolation, not a full gas-exchange equilibrium output. |
| `alkalinity_meq_total`, `calcium_mg_total`, `magnesium_mg_total` | `kh_d`, `gh_d` | KH and GH are derived from alkalinity and Ca/Mg using fixed conversion factors. | TUI labels now say "GH (Ca+Mg)" and "KH (alkalinity)" to acknowledge derivation. |
| `calcium + magnesium + sodium + potassium + bicarbonate + chloride + sulfate` | `estimated_tds_7_ion_mg_per_l`, `estimated_conductivity_us_cm` | Tracked-major-ion TDS proxy and conductivity estimate. | Low: field names now say "estimated" and "7_ion"; API includes scope object listing tracked and omitted ions. |
| `plant_guilds`, `event_log` | `*_biomass_g`, `*_health_index`, `recent_events` | Snapshot sums or averages guild state and truncates events to the last 20 items. | Consumers can mistake snapshot fields for canonical storage rather than projections. |

### 1.7 Routing convention cross-reference

The inventory above records current storage. The prescriptive answer to "where should this mass go next?" now lives in [MASS_FLOW.md](MASS_FLOW.md).

| Pool or action surface | Routing contract |
| --- | --- |
| `particulate_organics_g_total` | Feed enters here first, then follows the coarse-to-fine-to-dissolved path in [MASS_FLOW.md](MASS_FLOW.md#husbandry-actions). |
| `fine_detritus_g_total` | The [original routing proposal](https://github.com/douglaz/tank-simulation/blob/eff26586855d0f61ba9c47fd9f8eed6fb6dd815b/docs/ROUTING.md#death-senescence-and-failed-reproduction-routing) listed failed eggs alongside feces, plant cuttings left in the tank, carcasses, and general fine organics. See the [current hatch routing](MASS_FLOW.md#9-mortality-hatch-and-stage-transitions) for how the simulator accounts for clutches today. |
| `dissolved_organic_carbon_mg_c_total` / `dissolved_organic_nitrogen_mg_n_total` | Remain the dissolved-organic destination for detritus breakdown; `dissolved_organic_carbon_mg_c_total` also receives the carbon side of consumer dissolved excretion in phase 1, while DON stays detritus-derived. |
| `ammonia_total_mg_n_total` | Consumer dissolved N waste and mineralized DON route here per [MASS_FLOW.md](MASS_FLOW.md#6-consumers-partition-ingested-food). |
| `dissolved_inorganic_carbon_mg_c_total` / `dissolved_oxygen_mg_total` | Consumer respiration couples to these pools per [MASS_FLOW.md](MASS_FLOW.md#6-consumers-partition-ingested-food). |
| `TrimPlants`, `SiphonDetritus`, `CleanFilter`, `CleanGlass`, `WaterChangePercent`, `RemoveShrimp` | Maintenance/export semantics are defined in [MASS_FLOW.md](MASS_FLOW.md#husbandry-actions). |

## 2. Rate / Parameter Catalog

Two important runtime facts before the catalog:

- The effective shipped runtime coefficient pack is `crates/tank_data/data/process/default.toml`, materialized through `tank_scenarios::process_preset_to_params`.
- `ProcessParams::default()` mirrors most TOML defaults, but it leaves `respiration_dic_rate_mg_c_per_g_per_hour` and `photosynthesis_dic_rate_mg_c_per_g_per_hour` at `0.0`. Scenario materialization overwrites them with `0.08` and `0.12` from TOML.

The TOML files already carry file-level `[provenance]` blocks, but not per-parameter provenance/unit metadata. That gap is what `G1 / tanksim-6e5.7.1` is meant to close.
File-level `provenance.confidence` intentionally stays coarse and free-form (`"high"`, `"medium"`, etc.) because it summarizes a preset pack as a whole; per-parameter `param_meta.*.confidence` is the validated scientific enum.

### 2.1 Data-backed runtime coefficients

| Parameter name | Location | Unit | Implicit assumptions | Volume- or area-dependent? | Downstream beads affected |
| --- | --- | --- | --- | --- | --- |
| `mineralization_rate_per_day`, `nitrification_vmax` | `crates/tank_core/src/types/process.rs:11-14`, `crates/tank_data/data/process/default.toml:3-4` | per day | Reserved placeholders only; current systems ignore them in favor of guild-specific coefficients. | No | `G1` (document or remove), `A2` (migration if removed) |
| `reaeration_kla_base`, `aeration_kla_boost` | `process.rs:15-16`, TOML `5-6`, used in `dissolved_oxygen.rs:27-33` | effective `1/h` transfer factor | Treated as hourly Euler-step coefficients; top exchange multiplies by `geometry.top_exchange_factor()`, filter flow adds a separate fixed boost. | Yes: depends on top-exchange factor and optional aeration intensity, not directly on measured gas-transfer area | `B2`, `D2`, `E1`, `G1` |
| `background_bod_mg_o2_per_g_biomass_per_hour`, `plant_photosynthesis_o2_mg_per_g_per_hour` | `process.rs:17-18`, TOML `7-8`, used in `dissolved_oxygen.rs:35-50` | `mg O2 / g biomass / h` | All respiring biomass shares one background O2 demand; all photosynthetic biomass shares one O2 production rate scaled only by light intensity. | Indirectly: totals scale with biomass, not water volume | `C1`, `D2`, `G1` |
| `respiration_dic_rate_mg_c_per_g_per_hour`, `photosynthesis_dic_rate_mg_c_per_g_per_hour` | `process.rs:19-20, 135-136`, TOML `9-10`, used in `chemistry.rs:34-55` | `mg C / g biomass / h` | Struct defaults are `0.0`, but shipped TOML overrides to nonzero values; photosynthesis scales with light intensity only. | Indirectly: totals scale with biomass, not water volume | `D1`, `D2`, `G1` |
| `k_surface_w_per_m2_k`, `k_wall_w_per_m2_k` | `process.rs:22-24`, TOML `11-12`, used in `temperature.rs:51-59` | `W / (m^2 * K)` | Single bulk-water heat-transfer model; wall term ignores `glass_thickness_mm` and material. | Yes: multiplied by surface/wall area from geometry | `E1`, `G1` |
| `feed_leach_rate_per_hour`, `fine_detritus_dissolution_rate_per_hour`, `feed_n_to_c_ratio` | `process.rs:28-32`, TOML `15-17`, used in `nitrogen_cycle.rs:47-73` | `1/h`, `1/h`, `mg N / mg C` | Feed organic chemistry is one generic composition; phosphorus enters via a hardcoded `P:N` ratio, not a separate data-backed feed profile. | No direct volume dependency | `C1`, `G1` |
| `decomposer_vmax_per_hour`, `decomposer_k_doc_mg`, `decomposer_growth_yield`, `decomposer_decay_rate_per_hour` | `process.rs:36-42`, TOML `20-23`, used in `nitrogen_cycle.rs:74-119` | per hour, legacy field name normalized to `mg C/L` against a 20 L reference tank, `g/g`, `1/h` | The runtime now reads DOC and DO via canonical concentration helpers, but the preset/save field name still carries the old `_mg` suffix. | No direct volume dependency in the Monod term after helper normalization | `B2`, `C1`, `G1` |
| `aob_vmax_mg_n_per_g_per_hour`, `nob_vmax_mg_n_per_g_per_hour`, `comammox_vmax_fraction` | `process.rs:46-75`, TOML `26-44`, used in `nitrogen_cycle.rs:137-220` | `mg N / g biomass / h`, fraction | One shared set of biomass-normalized nitrifier kinetics; comammox is derived as a fixed fraction of AOB vmax. | Indirectly: rate multiplies biomass, but the saturation terms below now use concentrations | `B2`, `E1`, `G1` |
| `aob_k_tan_mg`, `aob_k_do_mg`, `nob_k_nitrite_mg`, `nob_k_do_mg`, `comammox_k_tan_mg`, `comammox_k_do_mg` | `process.rs:47-72`, TOML `27-42`, used in `nitrogen_cycle.rs:139-179, 212-219` | legacy field names normalized to concentration constants against a 20 L reference tank | The legacy names survive for compatibility, but the Monod terms now consume TAN, nitrite, and DO concentrations instead of whole-tank totals. | No direct volume dependency in the Monod term after helper normalization | `B1`, `B2`, `D2`, `E1`, `G1` |
| `aob_growth_yield`, `aob_decay_rate_per_hour`, `nob_growth_yield`, `nob_decay_rate_per_hour`, `comammox_growth_yield`, `comammox_decay_rate_per_hour` | `process.rs:51-76`, TOML `29-44`, used in `nitrogen_cycle.rs:252-271` | `g biomass / mg N`, `1/h` | Growth is later suppressed by a hardcoded global carrying capacity rather than habitat area. | No direct volume dependency | `C1`, `E1`, `G1` |
| `o2_per_mg_n_nitrified`, `alkalinity_meq_per_mg_n_nitrified` | `process.rs:79-82`, TOML `47-48`, used in `nitrogen_cycle.rs:128-136, 273-283` | `mg O2 / mg N`, `meq / mg N` | Only comammox O2 cost is data-backed; AOB/NOB O2 costs are hardcoded nearby. | No | `C1`, `D2`, `G1` |
| `plant_max_growth_rate_fast_stem_per_day`, `plant_max_growth_rate_root_rosette_per_day` | `process.rs:85-86`, TOML `51-52`, used in `plant_growth.rs:58-72` | `1/day` | Two guild-level maxima only; plant preset `growth_rate_index` is not currently applied. | No direct volume dependency | `E1`, `G1` |
| `plant_respiration_fraction_per_day`, `plant_senescence_fraction_per_day`, `plant_health_response_per_day` | `ProcessParams`, `data/process/default.toml`, `plant_growth.rs` | per day | Both guilds use one set of tissue turnover coefficients. Realized growth relative to turnover sets the hourly health target, with one response rate for increases and decreases. | No | `C1`, `E1`, `G1` |
| `plant_half_saturation_n_mg_total`, `plant_half_saturation_p_mg_total`, `plant_half_saturation_c_mg_total` | `process.rs:91-93`, TOML `57-59`, used in `plant_growth.rs:22-25, 47-57` | legacy field names normalized to concentration constants against a 20 L reference tank for water-column terms | Water-column N, P, and DIC limitation now read canonical concentrations; substrate access is still blended as a separate compartment factor. | Water-column limitation no longer changes with tank volume alone; substrate exposure still needs future habitat normalization | `B1`, `B2`, `E1`, `G1` |
| `plant_light_half_saturation`, `plant_temp_optimum_c`, `plant_temp_sigma_c`, `plant_crowding_biomass_g_per_m2` | `process.rs:94-97`, TOML `60-63`, used in `plant_growth.rs:7-21, 141-150` | dimensionless, `deg C`, `deg C`, `g/m^2` | Light factor multiplies intensity by `photoperiod / 10`; crowding is area-normalized but all starting biomasses are fixed at `5 g/guild`. | Yes: crowding uses surface area; light normalization is not depth-aware | `B2`, `E1`, `G1` |
| `algae_max_growth_rate_per_day`, `periphyton_max_growth_rate_per_day`, `algae_respiration_fraction_per_day` | `process.rs:100-102`, TOML `66-68`, used in `algae_growth.rs:43-52, 114-123` | `1/day`, `1/day`, fraction/day | Suspended and attached algae share one nutrient/temperature formulation with different capacities and seeds. | No direct volume dependency | `E1`, `G1` |
| `algae_half_saturation_n_mg_total`, `algae_half_saturation_p_mg_total` | `process.rs:103-104`, TOML `69-70`, used in `algae_growth.rs:31-38` | legacy field names normalized to concentration constants against a 20 L reference tank | Algae nutrient limitation now reads canonical TAN+nitrate and phosphate concentrations; only the field names still need cleanup. | No direct volume dependency in the nutrient Monod term after helper normalization | `B1`, `B2`, `G1` |
| `algae_light_half_saturation`, `algae_temp_optimum_c`, `algae_temp_sigma_c`, `periphyton_capacity_g_per_m2`, `algae_bloom_threshold_g_per_l`, `algae_nuisance_biomass_g_per_m2` | `process.rs:105-110`, TOML `71-76`, used in `algae_growth.rs:100-183` | mixed | Periphyton uses colonizable area but suspended algae use water volume; bloom and nuisance outputs are proxy thresholds, not validated ecological carrying capacities. | Mixed: area-dependent for periphyton capacity and nuisance, volume-dependent for bloom threshold | `B2`, `E1`, `E4`, `G1` |
| `shrimp_base_mortality_per_day`, `shrimp_stress_mortality_scale`, `shrimp_juvenile_maturation_days`, `shrimp_periphyton_grazing_g_per_shrimp_per_day`, `shrimp_condition_smoothing` | `process.rs:113-118`, defaults `196-200`, used in `shrimp.rs` | mixed | Shared generic husbandry coefficients for all shrimp species; feeding uses attached algae/fine detritus only. | No direct volume dependency, but stress terms read concentrations after manual division by volume | `C1`, `F-phase`, `G1` |
| `microfauna_mineralization_boost`, `microfauna_periphyton_consumption`, `microfauna_population_smoothing`, `microfauna_shrimp_pressure_threshold` | `process.rs:120-123`, defaults `202-205`, used in `nitrogen_cycle.rs:85-88` and `microfauna.rs` | mixed | Microfauna are modeled as a smoothed index with one shared grazing profile; no explicit biomass. | Threshold uses shrimp per liter; other terms use normalized indices | `C1`, `E1`, `G1` |
| `ShrimpRuntimeParams` from `neocaridina_davidi.toml` | `crates/tank_core/src/types/biology.rs:90-101`, `crates/tank_data/data/shrimp/neocaridina_davidi.toml:4-13` | mixed | Species pack covers temperature window, GH window, spawn rate, egg duration, hatch success, juvenile sensitivity, and high-temp penalty thresholds only. | No | `F-phase`, `G1` |

### 2.2 Hardcoded scientific constants and heuristics

| Parameter name | Location | Unit | Implicit assumptions | Volume- or area-dependent? | Downstream beads affected |
| --- | --- | --- | --- | --- | --- |
| `FEED_P_TO_N_MASS_RATIO = 0.10` | `crates/tank_core/src/systems/nitrogen_cycle.rs:3, 66` | `mg P / mg N` | Every dissolved feed-derived organic pulse shares one fixed P:N ratio. | No | `C1`, `G1` |
| `PLANT_N_MG_PER_G_GROWTH = 28`, `PLANT_P_MG_PER_G_GROWTH = 4`, `ALGAE_N_MG_PER_G_GROWTH = 35`, `ALGAE_P_MG_PER_G_GROWTH = 5` | `plant_growth.rs:3-4`, `algae_growth.rs:6-7` | `mg element / g biomass growth` | Fixed stoichiometry across all plant and algae guilds. | No | `C1`, `E1`, `G1` |
| `o2_for_aob = 3.43`, `o2_for_nob = 1.14` | `crates/tank_core/src/systems/nitrogen_cycle.rs:132-135` | `mg O2 / mg N step` | Only the AOB and NOB step costs are hardcoded; comammox uses TOML. | No | `C1`, `D2`, `G1` |
| `temperature_factor opt=28 sigma=10`, `ph_factor opt=7.5 sigma=1.5`, decomposer DO half-sat `2.0` | `nitrogen_cycle.rs:81-90, 293-308` | `deg C`, `pH`, legacy field name normalized to a concentration constant against a 20 L reference tank | Shared Gaussian response curves for all nitrifier guilds plus one decomposer DO curve; the DO half-saturation now reads concentration helpers even though the field name is still legacy. | No direct volume dependency in the DO Monod term after helper normalization | `B2`, `D2`, `G1` |
| Nitrifier carrying capacity `capacity_g = 0.5` | `nitrogen_cycle.rs:246, 359-364` | `g biomass` | Global biofilter ceiling independent of media area, substrate, or flow history. | No explicit geometry dependency | `E1`, `G1` |
| Plant habitat coefficients (`FastStem -> 0.95`; rosette `0.2 + 0.35*depth + 0.3*CEC + 0.15 if active`) | `crates/tank_core/src/systems/plant_growth.rs:153-185` | dimensionless | Habitat quality is a simple weighted formula over depth, CEC, and active-substrate presence. | Yes: depth and substrate layer setup matter; no explicit root-zone area | `E1`, `G1` |
| Plant photoperiod normalization `/10.0`; algae photoperiod normalization `/9.0`; plant shading multiplier `0.7` with clamp `0.2..=1.0` | `plant_growth.rs:146`, `algae_growth.rs:22-30, 191-195` | hours normalization / fraction | Different reference photoperiods are used without a scientific contract; shading is driven by plant crowding only. | Area/crowding dependent only through plant biomass and surface area | `B2`, `E1`, `G1` |
| Suspended-algae seed floor `0.02 * volume / 10`, periphyton grazing fractions `0.03` and `0.06` | `algae_growth.rs:43, 52, 123` | `g`, fraction/day | Algae cannot fully disappear from the suspended pool because the seed scales with tank volume; microfauna grazing rates are hardcoded. | Yes for the suspended seed floor | `B2`, `E1`, `G1` |
| Shrimp biomass constants `0.12 g adult`, `0.05 g juvenile`; `juveniles_per_clutch = 25`; max daily grazing fractions `50%` periphyton, `20%` fine detritus | `nitrogen_cycle.rs:4-5`, `chemistry.rs:3-4`, `shrimp.rs:119-147, 374-377` | mixed | Fixed body sizes and clutch size for all runs; food handling is by removal only, not mass-routed outputs. | No | `C1`, `F-phase`, `G1` |
| Stability and event thresholds: NH3 `0.02`, nitrite `0.5`, low DO `4.0`/`5.0`, instability normalization `temp/3 + pH/1 + GH/3 + DO/3` | `events.rs:17-43`, `shrimp.rs:27-50, 99-115` | mixed | Warning thresholds and instability scoring are built into systems rather than data files. | Concentration-based after manual volume division | `B2`, `F-phase`, `G1` |
| pH shortcut constants `6.3`, alkalinity floor `0.05 meq/L`, DIC floor `0.02 mmol/L`, clamp `5.5..=8.5` | `crates/tank_core/src/systems/chemistry.rs:6-20` | mixed | One log-linear carbonate shortcut for every source water and every runtime state. The replacement contract is documented in [carbonate_state_contract.md](carbonate_state_contract.md), but the code still uses this shortcut today. | Yes: depends on total-to-volume conversion | `D1`, `D2`, `G1` |
| DO saturation lookup table `(0,14.6) (10,11.3) (20,9.1) (30,7.6) (40,6.4)` | `crates/tank_core/src/systems/temperature.rs:3-31` | `mg/L` | Linear interpolation over a small fixed table. | Temperature-dependent only | `D2`, `G1` |
| GH/KH/TDS/conductivity conversion constants `2.497`, `4.118`, `17.848`, `50.0`, `0.65` | `crates/tank_core/src/types/snapshot.rs:73-80`, `shrimp.rs:87-90`, `biology.rs:223-226` | conversion factors | GH and KH are back-computed from stored totals; conductivity is a fixed multiple of TDS. | Yes: depend on total-to-volume conversion | `B1`, `B7`, `G1` |

### 2.3 Startup, materialization, and dormant inputs that affect semantics

| Parameter name | Location | Unit | Implicit assumptions | Volume- or area-dependent? | Downstream beads affected |
| --- | --- | --- | --- | --- | --- |
| `growth_rate_index` in plant presets | `crates/tank_data/data/plants/*.toml`, `crates/tank_data/src/presets.rs:90-98` | index | Data file carries a plant growth-rate hint, but materialization and runtime growth ignore it today. | No | `G1`, `E1` |
| `colonizable_area_factor`, `nutrient_charge_mg_*_total` in substrate presets | `crates/tank_data/data/substrate/*.toml`, materialized in `tank_scenarios/src/lib.rs:630-660` | factor, `mg total` | Colonizable area scales with footprint; nutrient charge is absolute at base size and later rescaled only by footprint overrides. | Yes: colonizable area and override scaling depend on footprint | `E1`, `E4`, `G1` |
| Scenario materialization defaults: `5.0 g` per plant guild, `200 L/h` enabled filter flow, `0.35` aeration intensity, `5 mm` glass, `open_top = true` | `tank_scenarios/src/lib.rs:581-614, 668-705, 455-463` | mixed | Tank-size scaling is incomplete: startup hardware and plant biomass are fixed templates rather than geometry-normalized values. | Mixed: geometry changes do not automatically rescale these defaults | `E1`, `A2`, `G1` |
| `microbe.maturity_index`, `filter_state.seeded_biomass_index`, `glass_thickness_mm` | `types/biology.rs:48`, `types/hardware.rs:48`, `types/geometry.rs:11`, usage search as of 2026-03-27 | mixed | Stored state exists, but runtime systems do not currently consume these values meaningfully. | No | `A2`, `E1`, `G1` |

## 3. Invariant Catalog

### 3.1 What `crates/tank_core/src/invariants.rs` enforces today

| Invariant | Current enforcement | Location | Notes |
| --- | --- | --- | --- |
| Non-negative dissolved water totals | Hard error for TAN, nitrite, nitrate, phosphate, DO, DIC, DOC, DON, alkalinity, major ions | `crates/tank_core/src/invariants.rs:4-37` | DO is first floored to `>= 0` if finite, then checked again. |
| Non-negative detritus and biomass/storage pools | Hard error for detritus pools, microbial biomasses, plant biomass, algae biomass, substrate depth/nutrient stores/colonizable area | `invariants.rs:38-79` | Covers the major stateful masses but not explicit total-N/total-C sums. |
| Positive temperature and bounded pH | Temperature must be finite and above 0 °C. Engine boundaries clamp finite pH to `5.5..=9.0`. Save admission rejects pH outside that interval before rebuilding the carbonate cache. | `invariants.rs`, `save.rs`, `systems/chemistry.rs` | See the [current carbonate state contract](carbonate_state_contract.md). |
| Geometry sanity | `length_cm`, `width_cm`, `height_cm`, and `fill_height_cm` must be positive; `fill_height_cm <= height_cm` | `invariants.rs:95-105` | No check on unrealistic aspect ratios or substrate displacement. |
| Index clamping | `lid_exchange_factor`, light intensity, filter cleanliness, aeration intensity, filter-state indices, algae nuisance, microbial maturity, microfauna indices, shrimp condition/molt/repro indices, plant health/crowding/habitat, substrate CEC/detritus/low-O2/grazing indices are clamped to `0..1` | `invariants.rs:107-145` | Many heuristics are silently clamped rather than rejected. |
| Shrimp population bookkeeping | `daily_food_consumed_g >= 0`, `berried_females_count <= adults_count`, `egg_progress_days >= 0`, empty egg cohorts removed | `invariants.rs:126-133` plus `AnimalState::take_carriers` | Keeps display/cohort state internally consistent enough to continue sim steps. |
| Selected process parameters must be non-negative | `reaeration_kla_base`, `aeration_kla_boost`, `k_surface_w_per_m2_k`, `k_wall_w_per_m2_k`, background BOD, decomposer vmax, AOB/NOB vmax, DIC rates, plant photosynthesis O2 rate | `invariants.rs:147-181` | This is only a subset of `ProcessParams`; many other coefficients have no runtime-range checks beyond data-load validation. |
| Event-log retention | Keep only the newest 200 events | `invariants.rs:183-186` | Snapshot/API further truncate to the newest 20 events. |

### 3.2 Missing invariants the roadmap needs

| Missing invariant | Why it matters | Expected owner |
| --- | --- | --- |
| Explicit total-N, total-P, total-C, and explicit-import/export budget checks across water, substrate, detritus, plants, algae, microbes, and shrimp | Later routing work cannot safely refactor consumers, trimming, denitrification, or save migrations without knowing whether matter is created or destroyed. | `A2 / tanksim-6e5.1.2`, `C1 / tanksim-6e5.3.1` |
| Canonical concentration / compartment invariants (`mg/L`, `mg/cm^2`) derived from totals in one place | The helper layer now exists for the water column; follow-on work still needs equivalent invariants for substrate/root-zone and habitat-area exposure. | `B1 / tanksim-6e5.2.1`, `B2 / tanksim-6e5.2.2` |
| Storage/display consistency for nitrogen, phosphate, DIC, TDS, conductivity, and free-ammonia outputs | Snapshot/API users need machine-checkable semantics, not just best-effort names. | `B7 / tanksim-6e5.2.7` |
| Carbonate consistency between DIC, alkalinity, bicarbonate, pH, and gas exchange | Current pH is just a bounded shortcut. The approved state/solver contract now lives in [carbonate_state_contract.md](carbonate_state_contract.md); future chemistry still needs invariants that reflect equilibrium and degassing/uptake. | `D1 / tanksim-6e5.4.1`, `D2 / tanksim-6e5.4.2` |
| Habitat-based carrying capacity and colonizable-area invariants for nitrifiers, periphyton, and substrate surfaces | Current `0.5 g` biofilter cap and generic colonizable area hide where microbes actually live. | `E1 / tanksim-6e5.5.1` |
| Oxic/suboxic substrate and denitrification invariants | `low_oxygen_tendency_index` is currently descriptive only. A redox-aware substrate model needs its own state and sanity checks. | `E4 / tanksim-6e5.5.4` |
| Cross-field synchronization for placeholder/derived state (`microbe.maturity_index` vs `filter_state.biofilter_maturity_index`, `seeded_biomass_index`, `egg_progress_days`) | Several serialized fields are informational or derived today. Later save/schema work needs an explicit contract for which fields are canonical. | `A2`, `A2c / tanksim-6e5.1.2.3`, `E1` |
| Scenario/startup scaling invariants | Geometry overrides currently rescale substrate nutrient charge by footprint, but not plant biomass, filter flow, heater power, or aeration defaults. | `E1`, `A2` |

## 4. Known Nonphysical Behaviors / Shortcuts

For the `C1 / tanksim-6e5.3.1` mass-routing cluster, [MASS_FLOW.md](MASS_FLOW.md) now defines the intended future behavior. The rows below still describe the current runtime shortcuts and gaps.

| Behavior / shortcut | Severity | Evidence | Expected owner |
| --- | --- | --- | --- |
| Legacy Monod/half-saturation field names still look total-based even though the runtime now uses concentration helpers | Design debt | `plant_growth.rs`, `algae_growth.rs`, and `nitrogen_cycle.rs` now consume concentration helpers, but preset/save field ids such as `aob_k_tan_mg` and `plant_half_saturation_n_mg_total` still need renames. | `B2 / tanksim-6e5.2.2` |
| Shrimp grazing removes periphyton and fine detritus without routing consumed mass to feces, excretion, respiration, or shrimp biomass | Scientifically wrong | `crates/tank_core/src/systems/shrimp.rs:119-147` | `C1 / tanksim-6e5.3.1` |
| Microfauna grazing likewise removes periphyton and fine detritus without a closed mass loop | Scientifically wrong | `crates/tank_core/src/systems/microfauna.rs:45-55` | `C1 / tanksim-6e5.3.1` |
| `TrimPlants` always leaves cut biomass in-tank as fine detritus | Design debt | `crates/tank_core/src/engine.rs:189-197` | `C1 / tanksim-6e5.3.1` |
| pH is computed from a log-linear shortcut rather than carbonate equilibrium | Scientifically wrong | `crates/tank_core/src/systems/chemistry.rs:6-20`; the approved replacement contract now lives in [carbonate_state_contract.md](carbonate_state_contract.md). | `D2 / tanksim-6e5.4.2` |
| Aeration changes DO but not CO2 stripping or pH | Scientifically wrong | `dissolved_oxygen.rs` updates only O2; `chemistry.rs` has no gas exchange term for DIC/CO2 | `D2 / tanksim-6e5.4.2` |
| Bicarbonate mass and alkalinity are both stored explicitly but are only loosely coupled | Design debt | `WaterState` stores both, but only nitrification and water changes update them together. The approved follow-on contract is DIC + alkalinity as canonical state with bicarbonate derived from equilibrium. | `D1 / tanksim-6e5.4.1`, `D2 / tanksim-6e5.4.2` |
| Snapshot/API names hide element-basis chemistry (`nitrite_mg_l`, `nitrate_mg_l`, `phosphate_mg_l`, `nh3_mg_l`) | Design debt | `crates/tank_core/src/types/snapshot.rs`, `crates/tank_api/src/handlers/snapshot.rs` | `B7 / tanksim-6e5.2.7` |
| TDS and conductivity are heuristics over 7 tracked ions with a fixed divisor | Design debt | `snapshot.rs:76-80`, `water.rs:96-104` | `B7 / tanksim-6e5.2.7` |
| Nitrifier carrying capacity is hardcoded to `0.5 g` total biomass | Design debt | `nitrogen_cycle.rs:246, 359-364` | `E1 / tanksim-6e5.5.1` |
| Tank-size scaling is incomplete: geometry overrides rescale substrate nutrients but not plant biomass, filter flow, heater power, or aeration defaults | Design debt | `tank_scenarios/src/lib.rs:241-260, 581-614, 668-705` | `E1 / tanksim-6e5.5.1` |
| No denitrification or explicit suboxic substrate chemistry despite `low_oxygen_tendency_index` | Design debt | Substrate state carries `low_oxygen_tendency_index`, but runtime usage is limited to warnings/heuristics. | `E4 / tanksim-6e5.5.4` |
| Nitrite stress ignores chloride protection even though chloride is tracked in water state | Design debt | `shrimp.rs` reads nitrite directly; no chloride modifier exists. | Future shrimp/toxicology phase |
| No depth-based light attenuation | Cosmetic | Light response uses intensity, photoperiod, and plant crowding only; depth is ignored after geometry-derived area terms. | `E-phase` follow-on |
| Dormant or unused scientific fields remain serialized (`growth_rate_index`, `microbe.maturity_index`, `seeded_biomass_index`, `glass_thickness_mm`) | Design debt | Search usage as of 2026-03-27 shows they are loaded/stored but not meaningful in core runtime equations. | `G1 / tanksim-6e5.7.1`, `E1 / tanksim-6e5.5.1` |
| `ProcessParams::default()` chemistry behavior differs from the shipped TOML pack because DIC rates stay `0.0` until scenario materialization loads TOML | Cosmetic | `types/process.rs:135-136` vs `data/process/default.toml:9-10` | `D1 / tanksim-6e5.4.1`, `G1 / tanksim-6e5.7.1` |
| `dissolved_feed_residue_g_total` mixes feed-equivalent grams with elemental DOC/DON/P pools | Design debt | `nitrogen_cycle.rs:61-73, 110-113` | `C1 / tanksim-6e5.3.1` |

## 5. Test Dependency Map

As of 2026-03-27 the suite contains 21 test files: 19 in `crates/tank_core/tests/` and 2 in `crates/tank_scenarios/tests/`.

Legend:

- `deterministic lock`: expects exact equality for serialized state/snapshot or exact error types.
- `numeric threshold`: expects a specific ratio, tolerance, or minimum gap.
- `qualitative / envelope`: checks direction, relative ordering, viability, or story outcome.

| Test file | What it currently locks | Lock type | Likely breakage surface | Future stance |
| --- | --- | --- | --- | --- |
| `crates/tank_core/tests/ambient_temperature_action.rs` | Temperature warms gradually toward ambient, DO saturation falls with warming, heater output is zero above setpoint and positive below it | Qualitative / threshold | Thermal model tuning, heater control changes, area/exchange changes | Keep qualitative; use envelopes rather than exact trajectories |
| `crates/tank_core/tests/chemistry.rs` | Exact NH3 formula match, pH clamp bounds, alkalinity unchanged by DIC-only photosynthesis/respiration, nitrification lowers alkalinity/pH | Mixed exact + qualitative | Carbonate-state rewrite, naming/unit changes, DIC coupling changes | Keep pure-formula checks exact; convert dynamic pH behavior to chemistry envelopes |
| `crates/tank_core/tests/cycling.rs` | Earlier stabilization for seeded tank, non-negative pools under limiters, filter-cleaning setback, low-DO/low-alkalinity caps, dirty-filter slowdown | Mixed threshold + invariant | Unit normalization, conservation fixes, habitat-aware filter rewrite | Keep limiter/non-negative guards strict; make time-to-stable and peak comparisons envelope-based |
| `crates/tank_core/tests/determinism.rs` | Full snapshot JSON and full state equality after a 720-hour scripted journey | Deterministic lock | Any arithmetic change, field rename, event ordering change, or coefficient change | Move to harness-level determinism (`A2`) rather than using it as a scientific-behavior lock |
| `crates/tank_core/tests/dissolved_oxygen.rs` | Night DO lower than lit DO, aeration recovers faster, DO reaches within `0.25 mg/L` of saturation after 24h | Numeric threshold / envelope | DO/gas-exchange retuning, biomass-coupling changes | Keep as envelope tests; retain the saturation sanity bound |
| `crates/tank_core/tests/end_to_end.rs` | Happy/sad scenario stories stay finite and directionally sensible; one mini-journey checks exact deterministic snapshot fields | Mostly qualitative / envelope with one deterministic subtest | Any user-visible scenario tuning, snapshot field renames, changed defaults | Keep story checks qualitative; move the exact mini-determinism case into shared harness work |
| `crates/tank_core/tests/events.rs` | Specific warning/info event kinds appear, dedupe is once-per-day, cause-code lists are non-empty | Event contract | Event threshold retuning or event taxonomy changes | Keep mostly exact on dedupe and cause-code presence; scenario-trigger expectations can stay qualitative |
| `crates/tank_core/tests/filter_cleanliness_decay.rs` | 30 days of feeding lowers cleanliness below `0.99`, more than unfed, and raises clogging above `0` | Numeric threshold | Filter fouling formula changes, maintenance-flow changes | Keep as broad envelope, not as a calibration anchor |
| `crates/tank_core/tests/overfeeding_effects.rs` | Overfeeding yields more detritus, lower nightly DO minimum, and higher algae nuisance than control | Qualitative / envelope | Conservation routing, DO tuning, algae retuning | Keep qualitative |
| `crates/tank_core/tests/plant_algae_integration.rs` | Good conditions produce materially more plant growth, guild uptake direction matches biases, bloom events trigger, trim turns `10 g -> 7.5 g` plant and `2.5 g` detritus | Mixed threshold + exact mass routing | Unit normalization, habitat model, trim/export redesign | Keep trim-routing exact until `C1` splits export vs in-tank trim; make growth/algae outcomes envelope-based |
| `crates/tank_core/tests/rooted_substrate_advantage.rs` | Active substrate gives at least `15%` more rosette biomass and depletes substrate N below `90` | Numeric threshold | Habitat registry, substrate chemistry rewrite, unit normalization | Convert to qualitative substrate-envelope checks after `E1`/`E4` |
| `crates/tank_core/tests/save_load.rs` | Save roundtrip, queued-action roundtrip, and resumed-vs-uninterrupted runs are exactly equal | Deterministic contract | Changes to serialized state | Keep same-schema replay and re-save exact |
| `crates/tank_core/tests/shrimp_population.rs` | Good conditions produce berried events and growth, stress causes egg failure/mortality, removal validation errors are exact, population indices stay in range | Mixed qualitative + exact contract | Shrimp life-history rewrite, closed-loop feeding, new toxicity model | Keep validation and failure-resolution exact; long-horizon reproduction/mortality should stay envelope-based |
| `crates/tank_core/tests/substrate_filter_integration.rs` | Substrate type changes particulate retention and TAN exposure, grazing surface improves shrimp condition, enabled filter lowers TAN/nitrite, higher flow lowers exposure and keeps TAN under `20 mg/L` | Numeric threshold / envelope | Habitat registry, area scaling, nitrifier carrying-capacity rewrite | Convert numeric percentages to broader envelopes after `E1` |
| `crates/tank_core/tests/tank_size_thermal_response.rs` | Geometry volumes are exact to `0.1 L`, small tanks reach half-temperature change in less than half the ticks, open tops warm faster, `10 L` peak TAN is at least `5x` `100 L` | Mixed exact geometry + numeric threshold | Unit normalization and tank-size scaling changes | Keep geometry/materialization exact; convert thermal and TAN scaling assertions to envelopes after `B2`/`E1` |
| `crates/tank_core/tests/thermal_reproduction_penalty.rs` | `30 C` tank ends with at least `20%` lower readiness and fewer juveniles than `25 C` tank | Numeric threshold / envelope | Shrimp thermal curve retuning, improved life-history model | Keep as envelope, not a hard calibration point |
| `crates/tank_core/tests/validation.rs` | Exact action-validation errors and queue behavior for water-change profile validation | Deterministic contract | API/action contract changes | Keep exact |
| `crates/tank_core/tests/water_change_do_mixing.rs` | 50% water change mixes DO totals within `1%` of the expected weighted total | Exact numeric contract | Water-change routing or DO bookkeeping changes | Keep exact |
| `crates/tank_core/tests/water_change_mass_balance.rs` | 50% `ro_like` water change halves dissolved totals within `0.5%`, `0%` is a no-op, temperature mixing stays in bounds, invalid profiles leave state unchanged exactly | Exact numeric contract | Water-change semantics, source-water validation, save/action ordering changes | Keep exact |
| `crates/tank_scenarios/tests/materialization.rs` | Scenario geometry, volume, preset loading, deterministic materialization, geometry overrides, and cycling fixtures are exact | Deterministic contract | Scenario data edits, materialization mapping changes, startup defaults | Keep exact for scenario assembly semantics |
| `crates/tank_scenarios/tests/startup_overrides.rs` | Startup overrides set exact heater/shrimp values and replace source-water totals exactly | Deterministic contract | Startup-override API changes, source-water materialization changes | Keep exact |

Tests most likely to become qualitative envelope checks once the scientific core changes are underway:

- `determinism.rs`
- Dynamic portions of `chemistry.rs`
- Time-to-stable and peak-comparison portions of `cycling.rs`
- Growth/ecology thresholds in `plant_algae_integration.rs`, `rooted_substrate_advantage.rs`, `substrate_filter_integration.rs`, `tank_size_thermal_response.rs`, and `thermal_reproduction_penalty.rs`
- User-journey assertions in `end_to_end.rs`

Tests that should remain exact contracts even after major refactors:

- `save_load.rs`
- `validation.rs`
- `water_change_mass_balance.rs`
- `water_change_do_mixing.rs`
- `materialization.rs`
- `startup_overrides.rs`

## 6. Downstream Bead Handoff

| Bead | Most relevant sections |
| --- | --- |
| `A2 / tanksim-6e5.1.2` and `A2c / tanksim-6e5.1.2.3` | Section 1.3-1.6 for derived-vs-canonical save state, Section 3 for missing invariants, Section 5 for exact save/determinism/materialization locks |
| `B1 / tanksim-6e5.2.1` | Section 1.1 and 1.6 for totals-vs-display semantics, Section 2.1 and 2.2 for unit-bearing parameters, Section 4 rows on concentration misuse and snapshot naming |
| `B2 / tanksim-6e5.2.2` | Section 1.1-1.2 for which pools need canonical concentration helpers, Section 2.1-2.2 for volume-smuggling coefficients, Section 3 missing concentration invariants, Section 4 row on Monod/half-saturation misuse |
| `B7 / tanksim-6e5.2.7` | Section 1.5-1.6 for snapshot/API semantics, Section 4 rows on ambiguous chemistry labels and TDS/conductivity honesty, Section 5 snapshot/materialization contract tests |
| `C1 / tanksim-6e5.3.1` | Section 1.2-1.3 for current matter-bearing pools, Section 2.1-2.2 for stoichiometric constants, Section 3 missing conservation invariants, Section 4 rows on grazing/trim shortcuts |
| `D1 / tanksim-6e5.4.1` and `D2 / tanksim-6e5.4.2` | Section 1.1 and 1.6 for DIC/alkalinity/bicarbonate semantics, Section 2.1-2.2 for chemistry and gas-exchange coefficients, Section 3 carbonate gaps, Section 4 rows on pH shortcut and no CO2 stripping |
| `E1 / tanksim-6e5.5.1` | Section 1.2-1.4 for substrate/filter/hardware geometry state, Section 2.2-2.3 for carrying-capacity and startup-scaling shortcuts, Section 3 habitat gaps, Section 4 rows on hardcoded biofilter capacity and incomplete scaling |
| `E4 / tanksim-6e5.5.4` | Section 1.2 for current substrate fields, Section 2.2 for low-O2 and habitat heuristics, Section 3 missing redox invariants, Section 4 row on missing denitrification |
| `F1 / tanksim-6e5.6.1` and `F2 / tanksim-6e5.6.2` | Section 1.3 for current shrimp state fields (annotated with forward references to the stage-structured replacement), Section 2.1 row 158-160 for shrimp coefficients, Section 4 row 224 for grazing mass sink, Section 5 rows for `shrimp_population.rs` and `thermal_reproduction_penalty.rs`. The prescriptive state contract lives in [shrimp_state_contract.md](shrimp_state_contract.md). |
| `G1 / tanksim-6e5.7.1` | Section 2 in full, plus Section 4 rows on dormant fields and file-level-only provenance; this is the map of what still needs per-parameter provenance and unit metadata |
