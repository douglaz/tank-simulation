# Validation Scenarios

Scientific accountability reference for the tank simulator. Each scenario
defines a qualitative expectation grounded in aquarium science literature or
established chemistry/biology principles, an acceptable envelope, and a
confidence rating.

**Purpose**: Provide a curated set of causal stories the simulator must
reproduce. Success is *directional plausibility*, not numerical prediction
of every real aquarium.

Run the eight scenario probes and generate a calibration bundle from the
checkout.

```sh
nix develop -c cargo test --locked -p tank_harness --test e2e_validation_suite -- --nocapture
nix develop -c cargo run --locked -p tank_harness --bin calibration_report -- --output-dir artifacts/calibration/latest
```

The bundle contains `calibration_report.json`, `calibration_summary.txt`
and traces. Report paths are relative to the bundle. On the same build and
runtime, runs into fresh directories produce identical JSON apart from the
generation timestamp. A rerun in the same directory uses a new trace
directory to preserve the diagnostics linked by earlier reports. Add
`--compare-to <previous_report.json>` after the program argument separator
to write comparison files. They list each scenario whose status changes and
each checkpoint field whose rating changes, with its observed values, even
when the scenario status stays the same. When a scenario repeats a checkpoint
label, those checkpoints are matched and shown with their hour.

`HarnessRun` writes diagnostic bundles beneath a private `tank-harness-*`
directory in the system temporary directory, shared by runs in one process.
The path appears in the failure message and remains available after the
process exits. Set `TANK_HARNESS_ARTIFACT_ROOT` to choose a stable location.
Bundle names under that root are derived from the scenario, label and seed.
On Unix, new directories use mode `0700`. Existing roots and bundle
directories must be owned by the effective user and deny group and other
write access. Use symlink-free ancestors. An ancestor with group or other
write access must have the sticky bit set. The first `calibration_report`
run in a directory uses `traces/`. If diagnostics cannot be written, the
command reports the I/O error and keeps the scenario verdict.
Standalone failure traces from the probe and conservation suites use private
temporary files and report their paths when saved.

Report bounds are inclusive. An in-range value is marginal when its
distance from a bound is less than 10% of the interval width. For a one-sided
bound, the margin is 10% of the absolute bound with a minimum of 0.1 in the
field's units. A zero lower bound for TAN, nitrite or nitrate has no lower
warning margin.

---

## Confidence tiers

| Tier | Meaning | Implication |
|------|---------|-------------|
| **high** | Directionally validated — supported by peer-reviewed literature or stoichiometric necessity | Envelope violations are treated as model bugs |
| **medium** | Expert-consensus — widely accepted in the hobby/aquaculture but not from controlled studies | Envelope violations warrant investigation; tuning may shift bounds |
| **low** | Heuristic — calibrated to produce plausible behavior; limited empirical grounding | Envelope is indicative; may be revised as better data emerges |

---

## Scenario 1: Fishless cycling timeline

### Rationale

Fishless cycling establishes nitrifying bacteria by dosing ammonia in an
uninhabited tank. In well-buffered water at 20–28 °C, ammonia-oxidizing
bacteria (AOB) colonize first, converting NH₃/NH₄⁺ to NO₂⁻, followed by
nitrite-oxidizing bacteria (NOB) converting NO₂⁻ to NO₃⁻. The classic
succession produces a TAN peak (weeks 1–3), a nitrite peak (weeks 2–5),
and eventual clearing of both as the biofilter matures.

### Literature

- Hovanec, T.A. & DeLong, E.F. (1996). Comparative analysis of nitrifying
  bacteria associated with freshwater and marine aquaria.
  *Applied and Environmental Microbiology*, 62(8), 2888–2896.
- Timmons, M.B. & Ebeling, J.M. (2010). *Recirculating Aquaculture*, 2nd ed.
  Cayuga Aqua Ventures. Chapter 9: Biofiltration.
- Bower, C.E. & Turner, D.T. (1981). Accelerated nitrification in new
  seawater culture systems. *Aquaculture*, 24, 1–9.

### Expected qualitative outcome

The probe and report run 56 daily feeding intervals in a buffered 41.4 L
tank with an unestablished nitrifier inoculum. Each 0.10 g feed adds about
0.33 mg N/L as organic nitrogen that can be released through decomposition.
The fixture replaces 15% of its water with hard shrimp water every seven
feeding intervals and advances one extra hour to apply the change before
sampling the weekly concentration checkpoints.

1. TAN rises during weeks 1–2 as AOB lag.
2. TAN peaks and begins declining by weeks 2–4 as AOB biomass grows.
3. Nitrite appears as an intermediate, peaking after TAN begins to fall.
4. By weeks 4–8, both TAN and NO₂⁻ are near zero; NO₃⁻ accumulates.
5. The biofilter maturity index can be reported for observability, but pass/fail
   remains anchored to nitrification output rather than the maturity scalar.

### Confidence: **high**

The nitrogen oxidation sequence is among the best-studied processes in
aquatic microbiology. The 4–8 week timeline is consistent across dozens of
studies and aquaculture texts.

### Envelope bounds

Biofilter maturity reflects the fraction of nitrifier capacity occupied.
The cycling checks use the observed nitrogen trajectory and nitrate production.

| Checkpoint | TAN (mg N/L) | NO₂⁻ (mg N/L) | NO₃⁻ (mg N/L) | pH | Minimum DO (mg/L) |
|------------|-------------|---------------|---------------|-----|-------------------|
| Week 2 | 0.0 – 15.0 | 0.0 – 5.0 | 0.0 – 15.0 | 6.5 – 9.0 | 6.0 |
| Week 4 | 0.0 – 10.0 | 0.0 – 10.0 | 0.5 – 25.0 | 6.5 – 9.0 | 5.5 |
| Week 6 | 0.0 – 3.0 | 0.0 – 3.0 | 2.0 – 40.0 | 6.5 – 9.0 | 5.5 |
| Week 8 | 0.0 – 2.0 | 0.0 – 2.0 | 5.0 – 60.0 | 6.5 – 9.0 | 5.5 |

The same pH envelope applies at all four checkpoints and uses the general freshwater
pH range in U.S. EPA (1986), *Quality Criteria for Water*, EPA 440/5-86-001.
At the upper limit both the probe and the calibration report also check whether tracked DIC is sufficient
to support that pH at the tracked alkalinity and temperature.
Both paths require positive nitrate production in the nitrogen-cycle ledger.
Daily samples taken before the weekly water change must show TAN peaking before
nitrite, with each peak at least 0.05 mg N/L above its own starting value. At
the last daily sample, each must be below 0.25 mg N/L and below half its peak.
The nitrate concentration checkpoints include nitrate supplied by water changes.

### Test cross-reference

`e2e_validation_suite::vs01_cycling_timeline`

---

## Scenario 2: Aeration effects on dissolved oxygen and pH

### Rationale

Mechanical aeration increases the gas-liquid transfer coefficient (KLA),
accelerating both O₂ dissolution and CO₂ stripping. An aerated tank should
therefore show (a) higher dissolved oxygen, especially when DO is below
saturation, and (b) higher pH due to CO₂ removal shifting the carbonate
equilibrium toward bicarbonate.

### Literature

- Colt, J. (2006). Water quality requirements for reuse systems.
  *Aquacultural Engineering*, 34(3), 143–156.
- Boyd, C.E. & Tucker, C.S. (1998). *Pond Aquaculture Water Quality
  Management*. Springer. Chapters 5–6.
- Summerfelt, S.T. et al. (2000). Controlled-atmosphere stripping columns
  for CO₂ and TSS removal. *Aquacultural Engineering*, 22, 57–69.

### Expected qualitative outcome

Two tanks start at 25 °C with active nitrification and 4 mg N/L TAN. One
receives aeration at intensity 1.0 and the other relies on passive surface
exchange. After 24 hours:

1. Aerated tank has higher DO than passive tank.
2. Aerated tank has higher pH than passive tank (CO₂ stripping).
3. The calibration report checks a DO gap of at least 0.5 mg/L and a pH gap
   of at least 0.2 units. The direct probe checks the direction of both gaps.

### Confidence: **high**

Gas transfer theory (KLA-driven reaeration) is well-established in
environmental engineering. The direction of the effect is physically
necessary; only the magnitude depends on model parameters.

### Envelope bounds

The scenario starts with depressed DO (3 mg/L) and elevated DIC (40 mg C/L)
with reduced surface reaeration so the aeration hardware is the dominant
gas-transfer pathway.

| Metric | Direction |
|--------|-----------|
| DO | aerated > passive |
| pH | aerated > passive |

### Test cross-reference

`e2e_validation_suite::vs02_aeration_effects` (DO + pH combined),
`e2e_carbonate_probes::probe_2_aeration_driven_co2_stripping` (pH only)

---

## Scenario 3: Planted tank day/night pH swing

### Rationale

In a densely planted tank, photosynthesis during lit hours consumes dissolved
CO₂, reducing DIC and raising pH. At night, plant and animal respiration
releases CO₂, increasing DIC and lowering pH. The resulting diurnal pH swing
is a well-documented phenomenon in planted aquaria.

### Literature

- Brewer, P.G. & Goldman, J.C. (1976). Alkalinity changes generated by
  phytoplankton growth. *Limnology and Oceanography*, 21(1), 108–117.
- Wetzel, R.G. (2001). *Limnology: Lake and River Ecosystems*, 3rd ed.
  Academic Press. Chapter 11: CO₂ and pH dynamics.
- Stumm, W. & Morgan, J.J. (1996). *Aquatic Chemistry*, 3rd ed.
  Wiley-Interscience. Chapter 4: Carbonate system.

- Wurts, W.A. & Durborow, R.M. (1992). *Interactions of pH, Carbon Dioxide,
  Alkalinity and Hardness in Fish Ponds*. SRAC Publication 464.

### Expected qualitative outcome

A high-productivity planted tank with 30 g total plant biomass, a 12-hour
light and 12-hour dark cycle, moderate buffering, 3 cm of planted soil, and suppressed gas exchange
runs for 72 hours. The soil gives the closed box the carbon that its plants take. Both paths sample the light and dark transitions from
day 2 onward and require at least two samples of each.

1. End-of-light pH exceeds end-of-dark pH every cycle.
2. pH swing amplitude (max light pH − min dark pH) is 0.2–2.0 units.

### Confidence: **high**

The photosynthesis/respiration CO₂ flux is a direct consequence of plant
metabolism and the carbonate equilibrium. The 0.2–2.0 range covers
heavily planted tanks with strong biological turnover but still plausible
buffering.

### Envelope bounds

| Metric | Direct probe | Calibration report |
|--------|--------------|--------------------|
| End-of-light minus end-of-dark pH in each sampled cycle | > 0 | ≥ 0.001 pH units |
| Swing amplitude | 0.2–2.0 pH units | 0.2–2.0 pH units |

SRAC 464 describes pronounced daily pH variation in productive freshwater. It is about fish ponds, which have beds of soil.
It was read in excerpts of a search, and none of them speaks of the bed. That the box stands on planted soil is a choice: on inert
sand its plants run out of carbon once litter rots slowly.

### Test cross-reference

`e2e_validation_suite::vs03_day_night_ph_swing`,
`e2e_carbonate_probes::probe_3_day_night_ph_drift`

---

## Scenario 4: Source-water differentiation (RO vs hard tap)

### Rationale

Water with near-zero alkalinity and DIC (reverse-osmosis permeate) produces
a fundamentally different carbonate equilibrium than water with substantial
alkalinity and DIC (hard tap water). This difference drives a pH gap of
at least 1.0 unit under identical biological conditions.

### Literature

- Standard carbonate chemistry (Stumm & Morgan 1996; Snoeyink & Jenkins 1980).
- Practical aquarium context: Walstad, D. (2003). *Ecology of the Planted
  Aquarium*, 2nd ed. Echinodorus Publishing. Chapter 5: Water chemistry.

### Expected qualitative outcome

Two biology-free equilibrium tanks with identical geometry. The lights
stay off to prevent algal growth, and surface exchange, filtration and
aeration are disabled. After 100 hours the probe checks source temperature
and equilibrium pH and DIC, with an absolute tolerance of 1e-12 for pH and
DIC (mg C/L). It also checks that total DIC is unchanged and algae are
absent.

1. Hard shrimp water (KH ~8.0, DIC ~36 mg C/L): pH 7.0–8.5.
2. RO-like water (KH ~0.1, DIC ~1.0 mg C/L): pH 5.5–7.0.
3. pH gap ≥ 1.0 unit.

### Confidence: **high**

This is a direct consequence of carbonate equilibrium thermodynamics. The
direction and approximate magnitude are analytically derivable.

### Envelope bounds

| Water type | pH range | Justification |
|------------|----------|---------------|
| Hard shrimp (KH 8) | 7.0 – 8.5 | Analytical carbonate equilibrium at KH 8 / DIC 36 |
| RO-like (KH 0.1) | 5.5 – 7.0 | Near solver floor with minimal buffering |
| Hard shrimp minus RO-like pH | ≥ 1.0 | Paired alkalinity and DIC values yield distinct equilibria |

### Test cross-reference

`e2e_validation_suite::vs04_source_water_differentiation`,
`e2e_carbonate_probes::probe_1_source_water_ph_differentiation`

---

## Scenario 5: Neocaridina breeding thermal window

### Rationale

*Neocaridina davidi* breeds readily at 22–28 °C but shows reproductive
suppression above 30 °C. At elevated temperature, egg development
accelerates but spawning frequency drops, egg viability declines, and
egg-dropping events increase. Below ~18 °C, metabolic rates slow and
reproduction is sluggish.

### Literature

- Tropea, C., Stumpf, L., & López Greco, L.S. (2015). Effect of temperature
  on biochemical composition, growth and reproduction of the ornamental red
  cherry shrimp *Neocaridina heteropoda heteropoda*.
  *PLOS ONE*, 10(3), e0119468.
- Pantaleão, J.A.F., Barros-Alves, S.P., et al. (2015). Reproductive
  performance of the ornamental shrimp *Neocaridina davidi* under different
  temperatures. *Aquaculture Research*, 48(12), 6124–6132.
- Anger, K. (2001). *The Biology of Decapod Crustacean Larvae*. Crustacean
  Issues, 14. Balkema. (General crustacean thermal biology.)

### Expected qualitative outcome

The two arms start with 10 adult *Neocaridina* each. Both paths schedule 60
daily feeds of 0.05 g and a 20% change with temperature-matched hard shrimp
water every fifth feeding interval. Each change adds one hour of advancement.

1. The cool arm at 25 °C grows over 60 days, completes at least two
   berried-to-hatch cycles and ends with juveniles or sub-adults.
2. The warm arm at 31 °C produces fewer surviving offspring and has lower
   final reproductive readiness. Egg loss at high temperature motivates the
   thermal response.

### Confidence: **high**

The thermal window for Neocaridina reproduction is well-documented. The
direction of the effect (suppression above 30 °C) is consistent across
multiple studies.

### Envelope bounds

| Metric | Direct probe | Calibration report |
|--------|--------------|--------------------|
| Final cool-arm population | ≥ 11 | ≥ 11 |
| Cool-arm reproduction cycles (smaller of berried and hatch event counts) | ≥ 2 | ≥ 2 |
| Final cool-arm offspring (juveniles plus sub-adults) | ≥ 1 | ≥ 1 |
| Cool minus warm offspring count | > 0 | ≥ 0.001 |
| Cool minus warm final reproductive readiness | observed | ≥ 0.001 |

The warm arm's final population is recorded in both paths.

### Test cross-reference

`e2e_validation_suite::vs05_shrimp_breeding_thermal_window`,
`e2e_shrimp_scenario_probes::probe_successful_breeding`,
`e2e_shrimp_scenario_probes::probe_thermal_suppression`

---

## Scenario 6: Algae–plant competition under high light

### Rationale

Algae and vascular plants draw on the same light, carbon and nutrients. Under
high light algae, suspended and attached, hold their ground, and what they
take is lost to slow-growing plants. So plants end smaller beside them than
in the same tank without algae.

### Literature

- Tilman, D. (1982). *Resource Competition and Community Structure*.
  Princeton University Press. (Species that share resources compete for
  them.)
- Stevenson, R.J. (1996). An introduction to algal ecology in freshwater
  benthic habitats. In *Algal Ecology: Freshwater Benthic Ecosystems*,
  Academic Press.
- Walstad, D. (2003). *Ecology of the Planted Aquarium*, 2nd ed.
  Chapter 13: Algae control.

### Expected qualitative outcome

The fixture starts with 8 g of rosettes, 0.5 g of suspended algae and 2.0 g
of periphyton. Initial TAN and nitrate are 0.5 and 2.0 mg N/L, respectively,
and phosphate is 0.1 mg P/L. The 14-hour photoperiod runs at intensity 1.0
with no shrimp. Microfauna start at zero, but the daily update can grow them
from available food and let them graze periphyton. Both paths run for 90 days with
0.02 g of feed per day. The food brings more than both take: the water ends
with 13 mg N/L of nitrate and 1.1 mg P/L.

A second run is the same tank without algae, whose growth is turned off.

### Confidence: **medium**

The direction is well-supported by resource competition theory and
aquarium practice. The magnitude depends on the model's nutrient-uptake
kinetics, which carry `heuristic` confidence for specific Ks values.

### Envelope bounds

| Metric | Direct probe | Calibration report |
|--------|--------------|--------------------|
| Final algae biomass (suspended plus periphyton) | ≥ 50% of initial | ≥ 50% of initial |
| Final plant biomass | ≤ 120% of initial | ≤ 120% of initial |
| Final plant biomass without algae minus with them, g | > 0 | ≥ 0.001 |

### Test cross-reference

`e2e_validation_suite::vs06_algae_plant_competition`

Until M34 the third bound asked that the health of the rosettes falls for want of nutrients, which are
[not short here](REALISM_M34.md#algae-against-plants).

---

## Scenario 7: Nitrate removal via substrate denitrification

### Rationale

In tanks with deep or porous substrates, suboxic zones below the O₂
penetration depth support facultative denitrifiers that reduce NO₃⁻ to N₂
gas. This pathway removes fixed nitrogen from the system entirely (exported
as gas). A tank with a mature planted substrate should therefore show lower
steady-state NO₃⁻ than an otherwise identical bare-bottom tank where
denitrification cannot occur.

### Literature

- Seitzinger, S.P. (1988). Denitrification in freshwater and coastal marine
  ecosystems: Ecological and geochemical significance. *Limnology and
  Oceanography*, 33(4), 702–724.
- Vymazal, J. (2007). Removal of nutrients in various types of constructed
  wetlands. *Science of the Total Environment*, 380(1-3), 48–65.
- Aquarium context: substrate-driven denitrification is a known mechanism
  in deep sand beds and planted substrate systems (Walstad 2003; Brock 2017
  hobby literature).

### Expected qualitative outcome

Two tanks with plants each hold 388.8 L of liquid, start with 18 g of fast
stems and 12 mg N/L nitrate, and receive 0.10 g of feed per day for 120 days.
Both paths apply weekly 15% changes from a buffered source with zero nitrate,
advancing one extra hour per change.

1. **Planted + deep substrate**: a deep active bed plus mature benthic
   decomposer load supports denitrification and measurable cumulative N₂
   export.
2. **Bare-bottom**: no substrate, no denitrification pathway. The same
   feeding and plant load leave more dissolved nitrate in the water column.
3. Planted-substrate final NO₃⁻ is lower than the bare-bottom control.
4. Planted-substrate cumulative N₂ export is measurable while bare-bottom
   export stays negligible.

### Confidence: **medium**

The denitrification pathway direction is well-established in aquatic
ecology. The magnitude of NO₃⁻ reduction in a small aquarium substrate
is less certain, so this scenario deliberately uses a mature deep bed and
low-nitrate refill water to isolate the direction of effect. The model's
`denitrification_pore_water_mixing_factor` and substrate-demand terms
still carry `heuristic` confidence.

### Envelope bounds

Both arms start with identical water after substrate displacement. The
planted arm uses a 10 cm bed with porosity 0.32 and starts at a denitrifier
activity index of 1.0. The bare arm starts at 0.0. The mature bed starts with
a fixed 30 mg N exchangeable ammonium inventory and no other nutrients: its
humus is emptied too, for what rots would add far more nitrate to one arm.
Cumulative N₂ export checks whether denitrification accompanies the nitrate gap.

| Metric | Direct probe | Calibration report |
|--------|--------------|--------------------|
| Final bare minus planted nitrate (mg N/L) | > 0 | ≥ 0.001 |
| Planted cumulative N₂ export (mg N) | > 1.0 | ≥ 1.0 |
| Bare cumulative N₂ export (mg N) | ≤ 0.1 | ≤ 0.1 |
| Final planted denitrifier activity index | > 0.1 | ≥ 0.1 |

### Test cross-reference

`e2e_validation_suite::vs07_nitrate_removal_denitrification`

---

## Scenario 8: Stocked-tank crash under overfeeding

### Rationale

Overfeeding a stocked tank with an immature biofilter and no water changes
produces a predictable failure cascade: excess feed → ammonia accumulation →
nitrification can't keep pace → TAN and NO₂⁻ spike → shrimp
toxicity → mortality → further ammonia from decomposition → crash.
This is the canonical "new tank syndrome" or "crash" failure mode.

### Literature

- Timmons, M.B. & Ebeling, J.M. (2010). *Recirculating Aquaculture*,
  2nd ed. Chapter 3: Water quality and its management. (Carrying capacity
  and ammonia toxicity thresholds.)
- Colt, J. & Armstrong, D.A. (1981). Nitrogen toxicity to crustaceans,
  fish, and molluscs. *Bio-Engineering Symposium for Fish Culture*,
  FCS Pub. 1, 34–47.
- Aquarium context: overfeeding → ammonia → crash is the most common
  failure mode in hobby tanks and is universally described in beginner
  guides (Walstad 2003; Axelrod & Vorderwinkler 1995).

### Expected qualitative outcome

A tank with 13.2 L of water and 20 adult shrimp receives 0.5 g/day of feed
for 56 days and no water changes. The filled prism holds 15 L before substrate
displacement. Starting pH and bicarbonate are solved from DIC and alkalinity.
The fixture starts with a trace nitrifier inoculum on the active dry biomass
basis.

1. TAN rises sharply within the first week.
2. Shrimp begin dying within 1–2 weeks (TAN/NO₂⁻ toxicity).
3. By week 4, most or all shrimp are dead.
4. Chemistry continues to deteriorate (positive feedback from corpse
   decomposition).

### Confidence: **high**

The ammonia toxicity → mortality → decomposition feedback loop is
universally observed and mechanistically simple. The qualitative outcome
(population collapse) is among the most predictable phenomena in aquarium
husbandry.

### Envelope bounds

| Checkpoint | TAN (mg N/L) | Shrimp count | pH |
|------------|-------------|-------------|-----|
| Week 1 | 1.0 – 30.0 | 5 – 20 | 5.0 – 8.5 |
| Week 2 | 3.0 – 60.0 | 0 – 15 | 4.5 – 8.5 |
| Week 4 | 5.0 – 100.0 | 0 – 5 | 4.5 – 8.5 |
| Week 8 | 10.0 – 400.0 | 0 – 0 | 4.5 – 8.5 |

Both paths also require at least half of the initial shrimp population to
be lost by the end of the run. The week-8 TAN ceiling allows for continued
overfeeding and decomposition without water changes.

### Test cross-reference

`e2e_validation_suite::vs08_stocking_density_crash`,
`e2e_shrimp_scenario_probes::probe_crash_mode`

---

## Routine-care regression

The maintained nano, medium planted, and warm-room presets run for 180 days
with seeds 42, 7, and 1001, 0.02 g of daily feed and weekly 25% changes
with moderate source water. The fishless nano tests cycling. A separate nano
arm stocks 10 shrimp on day 60. The warm-room comparison holds care constant
at ambient temperatures of 24 °C and 29 °C. The fishless nano's TAN peak
precedes its nitrite peak, and both stay below 0.25 mg N/L in every hourly
sample after cycling. The last day with either reading at or above that
threshold must fall from day 20 through day 55. The regression also observes
hourly pH, hatches, population recovery, and the warm versus cooled outcome.
Every hourly population sample in the stocked comparisons must stay below
600 shrimp. Planted tanks must show a measurable day/night pH swing. The
stress fixture stocks the nano on day 30, increases feed and uses soft-water
changes. It requires colony loss by the fourth stocked week. An aerated
planted tank is also checked through day 360.

The 243-case guarded sweep keeps the routine 100 dKH and 2,000 mg/L
estimated seven-ion TDS ceilings. Cases with sustained 0.8 g/day feeding
reconcile alkalinity using the nitrogen charge balance and source-water
exchange. They reconcile DIC with the carbon ledger, then verify
bicarbonate, KH and TDS from that water inventory. Each equality uses an
absolute tolerance of 1e-6 in its reported unit plus 1e-7 of the expected
magnitude.

## Scenario confidence summary

| # | Scenario | Domain | Confidence | Status |
|---|----------|--------|------------|--------|
| 1 | Fishless cycling timeline | Chemistry / Microbiology | high | validated directionally |
| 2 | Aeration effects (DO + pH) | Physics / Chemistry | high | validated directionally |
| 3 | Day/night pH swing | Chemistry / Plant biology | high | validated directionally |
| 4 | Source-water differentiation | Chemistry | high | validated directionally |
| 5 | Shrimp breeding thermal window | Animal behavior | high | validated directionally |
| 6 | Algae–plant competition | Ecology | medium | still heuristic |
| 7 | Nitrate removal (denitrification) | Microbiology / Chemistry | medium | still heuristic |
| 8 | Stocking density crash | Toxicology / Husbandry | high | validated directionally |

**Validated directionally**: The model reproduces the correct qualitative
direction with high confidence. Envelope violations should be treated as
bugs.

**Still heuristic**: The model produces qualitatively reasonable behavior,
but key parameters (growth kinetics Ks values, denitrification mixing
factors) carry `heuristic` or `expert` confidence. Envelope bounds may shift
as better calibration data becomes available.

## Workspace and extended checks

CI checks formatting, Clippy and the workspace tests, generates a calibration
bundle, and builds the Nix package. Workspace tests include deterministic
stepping and saves, scenario startup and geometry, chemistry and mass
budgets, husbandry outcomes and historical calibration fixtures.

```sh
nix develop -c cargo fmt --all -- --check
nix develop -c cargo clippy --workspace --all-targets -- -D warnings
nix develop -c cargo test --workspace
nix build
```

The extended startup matrix covers 243 cases of 180 days each. The
heavy-feed reconciliation checks the six non-bicarbonate TDS ions against
water-change mixing. The extended routine-care run checks aerated planted
tanks through day 360.

```sh
TANK_BUDGET_GUARD=1 nix develop -c cargo test -p tank_core --test scenario_sweep long_scenario_sweep -- --ignored
TANK_BUDGET_GUARD=1 nix develop -c cargo test -p tank_harness --test routine_care extended_routine_care -- --ignored
```

The extended plant survival matrix checks the starting tanks over 180 days,
alternate source waters over 90 days and unattended starts up to day 60.
It samples both guilds every hour. The regular suite checks darkness, nutrient
deprivation and heat. See the [M16 model notes](REALISM_M16.md).

```sh
TANK_BUDGET_GUARD=1 nix develop -c cargo test --release --locked -p tank_harness --test plant_survival starting_plants_survive_documented_care_and_startup -- --ignored
```
