# Architecture Overview

This document gives a new contributor a conceptual map of the simulator and a reading guide to the existing documentation.

## What the simulator models

`tank-simulation` is a deterministic, mechanistic freshwater aquarium simulator. It models a planted tank of *Neocaridina davidi* or a *Caridina* species as an ecosystem: chemistry, biology, and hardware interact each hour through mass-balance rules and guild-based ecology.

The engine tracks whole-tank amounts and derives concentrations for kinetics and display. Nitrifiers, decomposers, plants, algae and microfauna are functional groups. Shrimp are grouped by life stage. See the [scientific scope](scientific_specs.md) for assumptions and limitations.

## Key abstractions

### Units system

All conserved chemistry is stored as whole-tank element-basis totals (e.g., `ammonia_total_mg_n_total`, `dissolved_inorganic_carbon_mg_c_total`). Source-water inputs are per-liter. Snapshot/API display projects totals to scientific concentrations (mg N/L, mg P/L, mg C/L). The unit contract describes how an alternate ion-style display would convert these values. See [UNITS.md](UNITS.md) for the full policy.

### Carbonate equilibrium

Canonical state is DIC (mg C total) + alkalinity (meq total) + temperature. A closed-form quadratic solver derives CO2(aq), HCO3-, CO3--, and pH each chemistry step using temperature-corrected pKa1 (Harned & Davis 1943) and fixed pKa2. See [carbonate_state_contract.md](carbonate_state_contract.md) for the solver contract.

### Habitat registry

Nine ecological zones, each with colonizable area and normalized exposure modifiers (flow, oxygen, light):

| Zone | Description |
|------|-------------|
| FilterMedia | Biological filter media inside the filter housing |
| FrontGlass, BackGlass, LeftGlass, RightGlass | One pane each |
| Hardscape | Rocks and driftwood |
| PlantSurfaces | Living plant leaf and stem surfaces |
| SubstrateSurface | Top surface of the substrate bed (oxic zone) |
| SubstrateDeep | Internal grain surfaces within the substrate column (suboxic) |

The panes and the hardscape share one environment and one set of rules, and nothing that happens on them depends on
how their area is divided: a tank in which nobody cleans a pane runs as if they were one surface. A geometry without
hardscape counts 0.01 cm² of the back pane as such, which keeps what the drawn stones carry when the glass is cleaned.
A pane that was cleaned in part also has [patches](REALISM_M25.md#the-state) that say how its stock lies. They live in
`crates/tank_core/src/types/glass.rs` and go once the pane is even again.

Areas are derived from geometry, hardware, and plant biomass. Exposure modifiers respond to filter flow, aeration, clogging, light intensity, and substrate properties. Implemented in `crates/tank_core/src/types/habitat.rs`.

### Stage-structured shrimp

Each stage carries its own count, reserve and condition, and broods with their ages, stores and molts. Population-wide state includes reproductive readiness, egg cohorts and stress accumulators. Development depends on food, temperature and condition. See the [shrimp state contract](shrimp_state_contract.md).

### Parameter provenance

Every tunable parameter can carry `ParamMeta` with confidence tier (`literature`, `expert`, `heuristic`, `placeholder`), source citation, valid range, and notes. Provenance lives in TOML preset files alongside the values. See [PROVENANCE_STATUS.md](PROVENANCE_STATUS.md) for current coverage.

## State admission and advancement

Scenario materialization and save loading check the same physical bounds the
engine checks at each hourly commit. Action admission projects pending stock
and particulate feed in queue order. A failed advance rolls back its water,
biology, clock, queue, budget ledger and tick traces. The HTTP API also
checks the compact save size before committing the advance.

The [API reference](API.md#save-compatibility) describes schema 33 (with
automatic migration from schemas 19 to 32), and how to recover from a blocked advance.

## Workspace layout

| Crate | Role |
|-------|------|
| `tank_core` | Simulation engine: types, systems, save/load, events, invariants |
| `tank_data` | Packaged TOML presets (scenarios, source water, plants, substrate, shrimp, process) |
| `tank_scenarios` | Scenario materialization and startup overrides |
| `tank_api` | Axum HTTP server: snapshots, actions, stepping, save/load |
| `tank_tui` | Terminal UI client connecting to `tank_api` |
| `tank_harness` | Calibration harness and validation suite |

## Reading guide

Recommended reading order depends on your goal:

### Understanding the model (start here)

1. This file (ARCHITECTURE.md) — conceptual overview
2. [UNITS.md](UNITS.md) — unit policy and display conventions
3. [PROVENANCE_STATUS.md](PROVENANCE_STATUS.md) — parameter confidence tiers
4. [validation_scenarios.md](validation_scenarios.md) — what the model can reproduce

### Understanding chemistry

1. [carbonate_state_contract.md](carbonate_state_contract.md) — DIC/alkalinity solver
2. [MASS_FLOW.md](MASS_FLOW.md) — nitrogen, carbon, phosphorus and oxygen budgets

### Understanding ecology

1. [shrimp_state_contract.md](shrimp_state_contract.md) — stage-structured population model
2. `crates/tank_core/src/types/habitat.rs` — habitat registry implementation
3. `crates/tank_core/src/systems/shrimp.rs` — shrimp system logic

### Extending the model

1. [UNITS.md](UNITS.md) — naming rules for new parameters and fields
2. [Mass flow](MASS_FLOW.md) — material routing for consumers and maintenance
3. [PROVENANCE_STATUS.md](PROVENANCE_STATUS.md) — how to annotate new parameters

### Historical context

The archive preserves original designs, proposed tests and recorded
observations from earlier versions.

| Record | Contents |
|---|---|
| [Original v0.1 specification](../spec.md) | Initial scope and implementation plan |
| [Scientific inventory](scientific_inventory.md) | Survey of the v0.1 runtime and unit conventions |
| [vNext review](aquarium_sim_review_vnext.md) | Original gap analysis and follow-up review notes |
| [v0.6 release narrative](RELEASE_NARRATIVE_v0.6.md) | Scientific-core changes through v0.6 |
| [Shrimp cohort design](history/shrimp_cohort_design.md) | Original state-model proposal and migration sketch |
| [v0.7 design](spec_v0.7_scientific_integrity.md) and [implementation plan](impl_spec_v0.7.md) | Scientific-integrity proposals |
| [Calibration records](traces/) and [original report template](history/validation-report-template.md) | Recorded observations, comparisons and historical fixtures |

## Extension points

### Adding a new organism guild

1. Define the guild's state struct in `crates/tank_core/src/types/biology.rs`
2. Add a system update function in `crates/tank_core/src/systems/`
3. Close the mass loop per the [mass-flow contract](MASS_FLOW.md#6-consumers-partition-ingested-food)
4. Add snapshot fields and TUI/API display
5. Add provenance annotations for all new parameters

### Adding a new habitat kind

1. Add a variant to `HabitatKind` in `crates/tank_core/src/types/habitat.rs`
2. Add a compute helper and wire it into `compute_habitat_registry()`
3. Update tests in `crates/tank_core/tests/` and `crates/tank_harness/`

### Adding a new chemical species

1. Add a `_mg_X_total` field to `WaterState` in `crates/tank_core/src/types/water.rs`
2. Add concentration helpers following the naming policy in [UNITS.md](UNITS.md)
3. Wire into relevant systems (nitrogen_cycle, chemistry, etc.)
4. Add snapshot field, API semantics entry, and TUI label with correct basis

### Adding a new process parameter

1. Add the field to the appropriate params struct with a basis-explicit name
2. Add a `[param_meta.<name>]` entry in the TOML preset file
3. Set confidence level, source, valid_range, and unit
4. Update [PROVENANCE_STATUS.md](PROVENANCE_STATUS.md)
