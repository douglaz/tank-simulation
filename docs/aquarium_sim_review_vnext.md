# Aquarium Simulation Review and vNext Plan

> Historical record. See the [architecture guide](ARCHITECTURE.md) for current references.

## Overall assessment

The codebase is architecturally solid for a v0.1 ecosystem simulator:
- clean workspace split (`tank_core`, `tank_data`, `tank_scenarios`, `tank_tui`, `tank_api`)
- deterministic seed/save-load support
- first-class geometry, source-water profiles, and ambient temperature actions
- useful regression tests already covering cycling, oxygen, shrimp reproduction, tank-size thermal response, water changes, and substrate effects

The main weaknesses are not in the crate structure but in the scientific core:
1. several kinetics are based on **total mass** rather than **concentration**
2. multiple food/grazing pathways delete biomass without returning excretion/waste
3. pH / carbonate chemistry is oversimplified enough that different source waters collapse to nearly the same pH
4. several important aquarium interactions are still missing (CO2 gas exchange, habitat-specific biofilms, denitrification, chloride protection against nitrite, explicit animal excretion)

## High-priority issues

### 1) Total-mass kinetics instead of concentration kinetics — RESOLVED

*Implemented in tanksim-6e5.2.3 through 6e5.2.5. All half-saturation parameters renamed to concentration-based (`_mg_n_per_l`, `_mg_per_l`, etc.). See [UNITS.md](UNITS.md) parameter rename table for the complete migration.*

Files:
- `crates/tank_core/src/systems/nitrogen_cycle.rs`
- `crates/tank_core/src/systems/plant_growth.rs`
- `crates/tank_core/src/systems/algae_growth.rs`
- `crates/tank_core/src/types/process.rs`

Examples:
- ~~`decomposer_k_doc_mg`, `aob_k_tan_mg`, `aob_k_do_mg`, `nob_k_nitrite_mg`, `plant_half_saturation_n_mg_total`, `algae_half_saturation_n_mg_total`~~ are all now concentration-based with basis-explicit names.
- This makes a larger tank with the same concentration appear less nutrient-limited than a smaller tank.

### 2) Matter sinks in shrimp and microfauna feeding — PARTIALLY RESOLVED

*Shrimp mass routing implemented in tanksim-6e5.6.x: consumed mass now returns through feces, DOC/TAN excretion, respiration, and reserve. Microfauna still use a simpler approximation. See [MASS_FLOW.md](MASS_FLOW.md) for the canonical routing contract.*

Files:
- `crates/tank_core/src/systems/shrimp.rs`
- `crates/tank_core/src/systems/microfauna.rs`

Original behavior:
- shrimp now route consumed periphyton and fine detritus back through feces, dissolved waste, respiration, and body reserve
- microfauna consume periphyton and detritus with a simpler but improved approximation

Result:
- shrimp nutrient loops are now closed; microfauna routing remains approximate

### 3) Source-water pH profiles are not really differentiated — RESOLVED

*Implemented in tanksim-6e5.4.x: the log-linear pH shortcut has been replaced by a closed-form quadratic carbonate equilibrium solver with temperature-corrected pKa1 (Harned & Davis 1943). Source waters now produce meaningfully different pH values. See [carbonate_state_contract.md](carbonate_state_contract.md).*

Files:
- `crates/tank_core/src/systems/chemistry.rs`
- `crates/tank_core/src/types/water.rs`
- `crates/tank_data/data/source_water/*.toml`

Current pH solver:
- `pH = 6.3 + log10(alkalinity_meq_l) - log10(dic_mmol_l)` (clamped)

With shipped presets this collapses to roughly:
- `hard_shrimp`: ~6.31
- `moderate`: ~6.30
- `soft_acidic`: ~6.33
- `ro_like`: ~6.70

So the named water chemistries differ in GH/KH/TDS, but not meaningfully in pH.

### 4) Snapshot/UI unit ambiguity — RESOLVED

*Implemented in tanksim-6e5.2.7: all snapshot/API chemistry fields renamed to basis-explicit names (e.g., `tan_mg_n_per_l`, `nitrite_mg_n_per_l`). Legacy aliases maintained for backward compatibility. TUI labels carry the correct basis. See [UNITS.md](UNITS.md) snapshot field table.*

Files:
- `crates/tank_core/src/types/water.rs`
- `crates/tank_core/src/types/snapshot.rs`

Internally many nitrogen pools are stored as `mg N`, but snapshot fields are named `nitrite_mg_l` / `nitrate_mg_l` and will read like full-ion ppm to users.

### 5) TDS/conductivity are undercounted — RESOLVED (labeling)

*Implemented in tanksim-6e5.2.7: TDS and conductivity are now explicitly labeled as estimates everywhere — TUI shows "Est. TDS (7-ion)" and "Est. conductivity", API fields are `estimated_tds_7_ion_mg_per_l` and `estimated_conductivity_us_cm`, and the API response includes `estimated_tds_scope` documenting which ions are tracked and what is omitted.*

Files:
- `crates/tank_core/src/types/water.rs`
- `crates/tank_core/src/types/snapshot.rs`

Current TDS only sums Ca, Mg, Na, K, HCO3, Cl, sulfate.
Missing from displayed TDS include nitrate, ammonium/ammonia, phosphate, DOC contribution, and any future fertilizers.

### 6) Biofilter carrying capacity does not scale with habitat — RESOLVED

*Implemented in tanksim-6e5.5.x: a five-zone habitat registry now computes colonizable area and exposure modifiers (flow, oxygen, light) from geometry, hardware, and plant biomass. See `crates/tank_core/src/types/habitat.rs`.*

Files:
- `crates/tank_core/src/systems/nitrogen_cycle.rs`

Current implementation uses a fixed nitrifier capacity of `0.5 g`, regardless of tank size, media volume, colonizable surface, or flow.

### 7) Equipment and biomass are not consistently scaled when geometry scales
Files:
- `crates/tank_scenarios/src/lib.rs`

Geometry scaling correctly changes dimensions and substrate nutrient stores, but filter flow, heater power, initial plant mass, and initial stock do not automatically scale with tank size.

### 8) Trimming adds all cut biomass back into detritus — RESOLVED

*Implemented: the action model now distinguishes `TrimPlantsAndRemove` (exports biomass from the system) from `TrimPlantsAndLeaveCuttings` (adds to fine detritus). The TUI exposes both as "Trim & remove" and "Trim & leave".*

Files:
- `crates/tank_core/src/engine.rs`

Current `TrimPlants` turns all trimmed biomass into fine detritus.
In real maintenance, trimming usually exports most biomass from the system.

## Medium-priority scientific gaps

- ~~no explicit animal excretion model~~ — **RESOLVED**: shrimp excretion routes TAN, DOC, feces, and respiration
- ~~no explicit CO2(aq) / HCO3- / CO3-- state model~~ — **RESOLVED**: carbonate equilibrium solver derives speciation each step
- ~~aeration changes DO but not CO2 stripping or pH~~ — **RESOLVED**: aeration now affects both O2 and CO2/pH through the carbonate solver
- ~~no denitrification in low-oxygen substrate zones~~ — **RESOLVED**: denitrification implemented with suboxic substrate zone support
- ~~no chloride mitigation of nitrite toxicity~~ — **RESOLVED**: chloride protection factor modulates effective nitrite hazard
- ~~no light attenuation by depth/turbidity despite geometry carrying depth~~ — **RESOLVED**: Beer-Lambert light attenuation implemented with extinction coefficient
- rooted plants do not have per-layer root-zone oxygen/redox effects — *still planned*
- periphyton is a single undifferentiated biomass pool — *still planned*
- ~~no explicit surface habitats (glass, substrate, plant leaves, filter media)~~ — **RESOLVED**: five-zone habitat registry implemented

## Recommended vNext milestones — implementation status

### v0.2 — Conservation + concentration normalization — DONE (tanksim-6e5.2.x)
- convert Monod/half-saturation constants to concentration units
- add helper APIs for compartment concentrations
- add shrimp excretion, feces, and assimilation fractions
- add microfauna assimilation/excretion
- rename snapshot outputs to `*_mg_n_l` where applicable, or convert to ion units for display
- include more dissolved species in TDS/conductivity accounting
- split `TrimPlants` into `TrimAndRemove` vs `TrimAndLeaveCuttings`

### v0.3 — Carbonate / CO2 realism — DONE (tanksim-6e5.4.x)
- explicit pools for CO2(aq), HCO3-, CO3--, alkalinity
- gas exchange for both O2 and CO2
- source water should include either pH or pCO2 / equilibrium target
- optional CO2 injection hardware
- pH recalculation from carbonate equilibrium instead of the current shortcut

### v0.4 — Habitatized biofilm and substrate ecology — DONE (tanksim-6e5.5.x)
- separate habitats: filter media, glass, hardscape, plant surfaces, substrate top, substrate deep
- habitat-specific colonizable area and flow / oxygen multipliers
- oxic vs suboxic substrate layers
- denitrification in low-oxygen zones
- periphyton and decomposer pools per habitat

### v0.5 — Better shrimp ecology — DONE (tanksim-6e5.6.x)

The prescriptive state-model contract for the stage-structured shrimp redesign now lives in [shrimp_state_contract.md](shrimp_state_contract.md).

- explicit ingestion -> assimilation -> excretion -> feces
- age/stage and size structure (juvenile / sub-adult / adult per the state contract)
- mineral budget for molt success (extension point defined in the state contract)
- egg success affected by temperature, instability, condition, and maybe osmotic stress
- stocking density and sex-ratio effects

### v0.6 — Validation harness — DONE (tanksim-6e5.7.x)
- ~~regression scenarios tied to literature and expected qualitative behaviors~~ — 8 validation scenarios shipped in [validation_scenarios.md](validation_scenarios.md)
- ~~parameter provenance fields on major biological/chemical parameters~~ — `ParamMeta` infrastructure with 4-tier confidence, documented in [PROVENANCE_STATUS.md](PROVENANCE_STATUS.md)
- ~~calibration reports that compare simulated outcomes to target envelopes~~ — calibration-report workflow implemented in `tank_harness`

## Suggested backlog order

1. **Fix concentration-vs-total kinetics**
2. **Fix mass conservation for grazing and feeding**
3. **Fix output units and TDS display**
4. **Replace pH shortcut with carbonate/CO2 model**
5. **Scale biofilter carrying capacity and equipment with geometry**
6. **Add habitat-specific biofilm / denitrification**
7. **Deepen shrimp life-history realism**

## Concrete first sprint for vNext

### Ticket 1: unit cleanup
- introduce newtypes for `MassMgN`, `MassMgIon`, `ConcentrationMgL`, `VolumeL`
- rename fields and snapshot labels

### Ticket 2: concentration helpers
- add helper methods:
  - `tank.conc_tan_mg_n_l()`
  - `tank.conc_no3_mg_n_l()`
  - `tank.conc_no3_mg_l_as_ion()`
  - `compartment.conc_do_mg_l()`

### Ticket 3: mass-conserving animal loop
- shrimp grazing returns:
  - assimilated fraction -> condition/biomass reserve
  - excreted dissolved N -> TAN
  - feces -> fine detritus
  - respiration -> O2 demand / DIC

### Ticket 4: carbonate system
- add `co2_aq_mg_c_total`, `hco3_mg_total`, `co3_mg_total`
- compute pH from carbonate equilibrium each hour
- link aeration to CO2 stripping

### Ticket 5: habitat model
- create `HabitatId` and separate areas/oxygenation for:
  - filter_media
  - glass
  - plant_surfaces
  - substrate_surface
  - substrate_deep

### Ticket 6: validation suite
- add tests for:
  - same concentration in different tank sizes => same Monod factor
  - grazing conserves N/C mass
  - high-aeration strips CO2 and raises pH when CO2 is high
  - chloride reduces nitrite hazard at equal nitrite concentration
  - deeper tanks receive lower average plant light than shallow tanks under same lamp setting

## Additional v0.1 observations and recommendations

### Strengths

The direction on nitrogen is better than most hobby sims. Internally you store TAN and compute free NH3 from pH and temperature, and you model AOB/NOB/comammox separately instead of doing instant “ammonia disappears” logic. That is scientifically the right shape: ammonia risk depends strongly on speciation, and recent home-aquarium work supports variable cycling plus AOA/comammox involvement in real aquarium biofilters. ([US EPA][1])

The shrimp reproduction temperature curve is also directionally good. The current code pushes reproduction into a broad mid-20s sweet spot and strongly penalizes high temperatures. That matches the literature fairly well: *Neocaridina davidi* spawned at 28 °C but not 33 °C in one study, and another found the highest proportion of ovigerous females at 28 °C while females that matured and mated at 32 °C lost their eggs. ([PubMed][2])

The project also correctly treats geometry and ambient temperature as real simulation inputs instead of flavor. `TankGeometry` is first-class, thermal inertia depends on volume and exposed area, and `ChangeAmbientTemperature` already exists in the action model.

The main issues I found

1. **Legacy kinetics field names still look total-based even after the concentration refactor.**

This is the biggest scientific problem right now.

`crates/tank_core/src/systems/plant_growth.rs`, `algae_growth.rs`, and `nitrogen_cycle.rs` now read canonical concentration helpers for water-column Monod and half-saturation math, so same concentration no longer gets a different limitation factor purely because the tank is larger. To preserve existing tuning near the historical default tank, those legacy preset values are normalized against a 20 L reference water volume. The remaining issue is naming: parameters such as `plant_half_saturation_n_mg_total`, `algae_half_saturation_n_mg_total`, `decomposer_k_doc_mg`, `aob_k_tan_mg`, and `aob_k_do_mg` still carry legacy suffixes that read like totals even though the runtime treats them as reference-volume-normalized concentration-scale values.

That specific tank-size artifact is now resolved for the water column, but the rename debt is still important because the current field ids invite future contributors to wire totals back in by mistake.

This should be fixed before adding more species or more features.

2. **Mass conservation breaks in grazing and detritus processing.**

In `crates/tank_core/src/systems/shrimp.rs:119-148`, shrimp remove periphyton and fine detritus, but that consumed mass does not come back as feces, dissolved waste, respiration, or shrimp biomass reserve. It mostly vanishes. `microfauna.rs:45-55` does the same thing on a smaller scale.

That means your food web is not closed. Grazing makes the tank look cleaner, but it underestimates ongoing bioload and nutrient recycling. In a more realistic shrimp tank, grazed biofilm should become some combination of:

* assimilated energy / body reserve,
* feces -> fine detritus,
* excreted nitrogen -> TAN,
* respiration -> O2 demand + DIC.

Without that loop, you cannot get stable long-term nutrient turnover.

3. **The pH / carbonate model is much too compressed.**

The current solver in `crates/tank_core/src/systems/chemistry.rs:6-20` is:

`6.3 + log10(alkalinity) - log10(DIC)`, clamped to 5.5–8.5.

That is useful as a placeholder, but not accurate enough for the kind of simulation you want. Carbonate chemistry and pH are nonlinear and depend on equilibrium among CO2(aq), carbonic acid species, alkalinity, and gas exchange. In real waters, CO2 degassing can materially shift both DIC and pH, which is exactly why a mechanistic carbonate model is preferred when those variables matter. ([USGS][3])

There is also a practical implementation consequence: your default `respiration_dic_rate_mg_c_per_g_per_hour` and `photosynthesis_dic_rate_mg_c_per_g_per_hour` are both `0.0` in `types/process.rs:135-136`, so the hourly chemistry step often does almost nothing to DIC except during water changes and alkalinity loss. That means realistic day/night CO2-pH behavior cannot emerge.

The shipped source-water presets were also checked against the old formula. They collapse to almost the same pH:

* `hard_shrimp` ≈ **6.31**
* `moderate` ≈ **6.30**
* `soft_acidic` ≈ **6.33**
* `ro_like` ≈ **6.70**

So the named waters differ in hardness and ions, but not in a way the current pH model expresses convincingly.

4. **Internal units are mostly fine, but the outputs are mislabeled.**

`WaterState` stores nitrogen species as `mg N total` (`ammonia_total_mg_n_total`, `nitrite_mg_n_total`, `nitrate_mg_n_total`), which is scientifically defensible because EPA ammonia criteria and recent aquarium-biofilter work both use TAN / nitrogen-based reporting. The issue is the snapshot/UI naming in `crates/tank_core/src/types/snapshot.rs:13-17, 66-82`: fields like `nitrite_mg_l` and `nitrate_mg_l` look like full-ion concentrations, not N-as-nitrogen values. ([US EPA][1])

So you need to choose one of two paths:

* keep internal storage as **mg N/L** and label it that way, or
* convert for display to hobby-style ion ppm:

  * NO3 as ion = N × 62/14
  * NO2 as ion = N × 46/14

Right now the simulation and the UI are speaking slightly different chemical languages.

5. **TDS and conductivity are too approximate for a “scientific” mode.**

`WaterState::total_tracked_ions_mg()` only sums Ca, Mg, Na, K, bicarbonate, chloride, and sulfate. Snapshot TDS is then `tracked_ions / volume`, and conductivity is estimated as `tds / 0.65`.

For a casual display, that is okay. For a more serious simulator, it is too rough. Specific conductance depends on the collective concentration of ions and on temperature, and the relation between SC and “TDS” varies with water type; USGS explicitly notes that TDS and salinity are not equivalent for most waters and that major-ion composition matters for SC-based estimation. ([U.S. Geological Survey Publications][4])

So I would either:

* rename the current metric to something like **tracked major ions**, or
* move toward a proper ion-sum / conductivity model.

6. **Biofilter carrying capacity is fixed and not habitat-based.**

In `nitrogen_cycle.rs:246` and again in `:359-364`, nitrifier carrying capacity is hard-coded to `0.5 g`. That means a tiny sponge filter in a nano tank and a large porous canister on a 100 L tank effectively share the same maturity ceiling unless kinetics happen to hide it.

That should scale with at least:

* colonizable biomedia area,
* flow-through,
* oxygen availability,
* perhaps clogging and maintenance history.

Right now the code knows tank geometry, but not enough about **where microbes live**.

7. **Tank-size scaling is only half-finished.**

`crates/tank_scenarios/src/lib.rs:241-259` scales geometry and substrate nutrient charge with footprint. Good. But startup hardware and biomass do not consistently scale with the new geometry. `apply_startup_overrides()` leaves filter flow at a generic 200 lph if enabled (`:581-589`), plant biomass stays fixed at 5 g per guild in `build_plant_guilds()` (`:687-699`), and heater power is not geometry-aware.

So a bigger tank currently gets different thermal and biological behavior from both good reasons and accidental reasons. Those need to be separated.

8. **Plant trimming should distinguish export vs in-tank decay.**

In `engine.rs:189-197`, `TrimPlants` removes biomass from plants and adds all of it to `fine_detritus_g_total`.

That is only realistic for “trim and leave clippings in the tank.” In actual maintenance, most trimming is biomass export. This should be two different actions:

* `TrimPlantsAndRemove`
* `TrimPlantsAndLeaveCuttings`

Scientific accuracy: where it stands now

I would call the current implementation **directionally credible but not yet predictive**.

It is already good enough for:

* comparative gameplay,
* qualitative failure modes,
* demonstrating why small tanks are touchier,
* showing cycling, algae pressure, husbandry tradeoffs.

It is not yet good enough to claim “this can realistically reproduce real chemistry outcomes” because the three biggest requirements for that are still missing:

* concentration-normalized kinetics,
* closed mass loops,
* carbonate / CO2 / pH realism.

There are also a few medium-priority scientific gaps I would address in the next major version. The most important are:

* aeration changes DO but not CO2 stripping or pH,
* no denitrification in low-oxygen substrate zones,
* nitrite stress ignores chloride protection even though chloride is one of the main modifiers of nitrite toxicity in freshwater systems and that effect is documented in crustaceans too, including crayfish, where added chloride reduces nitrite accumulation and stress. ([ResearchGate][5])
* no depth-based light attenuation despite geometry including depth,
* no habitat-specific biofilm pools for glass, plant surfaces, filter media, and substrate.

How I would plan the next version

I would make the next release a **scientific core release**, not a feature release.

### v0.2 — scientific invariants

Focus on getting the math model right before expanding content.

Build goals:

* finish renaming the remaining legacy Monod / half-saturation field ids so their names match the now-concentration-based runtime
* add helper methods for concentration and areal density
* introduce unit-safe newtypes or at least stricter field naming
* add explicit shrimp ingestion -> assimilation -> excretion -> feces
* make microfauna consumption mass-conserving
* split trim actions into export vs leave-in-tank
* fix snapshot unit naming

This is the release that makes “same concentration, different tank size” behave correctly.

### v0.3 — carbonate / gas exchange

After conservation is fixed, do chemistry.

Build goals:

* keep `dissolved_inorganic_carbon_mg_c_total` and `alkalinity_meq_total` as canonical state, and derive `CO2(aq)`, `HCO3-`, `CO3--`, and `pH` each chemistry resolve as defined in [carbonate_state_contract.md](carbonate_state_contract.md)
* replace the current log-linear pH shortcut with the approved first-pass analytical solve: temperature-corrected `pKa1`, fixed first-pass `pKa2`, no Newton iteration in the freshwater target envelope
* link aeration and surface exchange to **both** O2 and DIC/CO2 as a follow-on that feeds the same carbonate resolve step
* treat source-water `pH` or atmospheric `pCO2` targets as later extensions rather than a second authoritative pH state
* optionally add CO2 injection hardware later

That will let you get real day/night pH drift, aeration-driven CO2 stripping, and more believable plant/algae dynamics. ([USGS][3])

### v0.4 — habitatized ecology

Then make the ecosystem spatial in the ecological sense, not in the CFD sense.

Split habitats into:

* filter media
* glass / hardscape
* plant surfaces
* substrate surface
* deeper substrate zone

Each habitat gets:

* colonizable area,
* oxygen exposure,
* flow exposure,
* biofilm load,
* nitrifier/decomposer/periphyton preference.

That is also where denitrification belongs: not “everywhere nitrate sometimes vanishes,” but “suboxic substrate microzones can remove some nitrate.”

### v0.5 — shrimp realism

Only after the chemistry and ecology core is stable. The prescriptive state-model contract for the stage-structured shrimp redesign now lives in [shrimp_state_contract.md](shrimp_state_contract.md).

Build goals:

* stage / size structure (juvenile, sub-adult, adult with per-stage reserve and condition — see [shrimp_state_contract.md](shrimp_state_contract.md)),
* mineral budget for molt success (extension point defined in the state contract),
* density and sex-ratio effects,
* osmotic stress hooks,
* chloride-modulated nitrite hazard,
* more explicit juvenile survival logic.

The first five tickets I would actually implement next

1. **Unit cleanup**
   Rename outputs and parameters so it is impossible to confuse `mg N/L` with `mg/L as ion`.

2. **Concentration helper layer**
   Add methods like `tan_mg_n_l()`, `no3_mg_n_l()`, `no3_mg_l_as_ion()`, `doc_mg_c_l()`, and habitat areal densities.

3. **Normalize all kinetics**
   Rewrite plant, algae, decomposer, and nitrifier saturation terms to use concentration or area-based exposure.

4. **Add animal waste loop**
   Shrimp grazing must return mass into the system as feces, TAN, and respiration.

5. **Replace the pH shortcut**
   Implement `tanksim-6e5.4.2` against [carbonate_state_contract.md](carbonate_state_contract.md), then layer CO2 exchange onto that same contract before tuning chemistry further.

My overall recommendation

Do not jump to fish, diseases, or fancy graphics yet.

The best next version is one that makes the simulation **chemically and ecologically self-consistent**. Once concentration scaling, conservation, and carbonate chemistry are fixed, everything else — algae blooms, stabilization, breeding success, mineral stress, substrate effects — will become much more believable with less ad hoc tuning.

The next step should be to turn this into a **v0.2 implementation backlog** with concrete tickets against the existing crates.

[1]: https://www.epa.gov/sites/default/files/2015-08/documents/aquatic-life-ambient-water-quality-criteria-for-ammonia-freshwater-2013.pdf "https://www.epa.gov/sites/default/files/2015-08/documents/aquatic-life-ambient-water-quality-criteria-for-ammonia-freshwater-2013.pdf"
[2]: https://pubmed.ncbi.nlm.nih.gov/29949439/ "https://pubmed.ncbi.nlm.nih.gov/29949439/"
[3]: https://www.usgs.gov/publications/modeling-co2-degassing-and-ph-a-stream-aquifer-system "https://www.usgs.gov/publications/modeling-co2-degassing-and-ph-a-stream-aquifer-system"
[4]: https://pubs.usgs.gov/tm/09/a6.3/tm9-a6_3.pdf "https://pubs.usgs.gov/tm/09/a6.3/tm9-a6_3.pdf"
[5]: https://www.researchgate.net/publication/226844778_Chloride_uptake_in_freshwater_teleosts_and_its_relationship_to_nitrite_uptake_and_toxicity "https://www.researchgate.net/publication/226844778_Chloride_uptake_in_freshwater_teleosts_and_its_relationship_to_nitrite_uptake_and_toxicity"
