# Scientific scope and current contracts

The simulator represents a well-mixed, freshwater planted aquarium with
habitat-specific biomass and a seeded hourly simulation clock. Source-water
profiles include `soft_acidic`, `moderate`, `ro_like` and `hard_shrimp`. Packaged
plant guilds are `fast_stem` and `root_rosette`; moss has its values in code. Substrate choices include
`inert_sand`, `inert_gravel`, `active_planted` and `coarse_porous`.

## Material and oxygen accounting

Nitrogen and carbon are budgeted over both inorganic and organic stores.
Phosphate is measured as elemental phosphorus, and phosphorus also enters
the modeled feed, producer tissue, microbes and wet shrimp biomass. It
travels with detritus and reserves, mineralizes as phosphate, and leaves
through documented exports. Potassium is tracked as a water and source-water
ion and contributes to the major-ion estimates. The guard accounts for N,
C and P independently after known boundary flows. Dissolved O₂ reconciles
gross gas exchange, photosynthesis and consumption. These are bookkeeping
guarantees within the tracked model.

Plant biomass uses dry composition of about 432 mg C and up to 28 mg N and 4 mg P
per gram, down to [10 and 0.8](REALISM_M33.md#the-term) where they are scarce. The 18:1 molar C:N of full tissue converts to 0.06479 mg N per mg C. Algae,
microbes and shrimp have their own tissue coefficients, and feed P is set
per modeled feed gram. Oxygen availability limits the fraction of a meal
that can be assimilated. The remaining material routes to detritus.
Microfauna population remains an index with an explicit organic reserve.
See the [mass-flow contract](MASS_FLOW.md) and
[parameter provenance](PROVENANCE_STATUS.md).

## Carbonate chemistry and reproduction

The hourly respiration and photosynthesis DIC rates are live in the default
process preset, at 0.01875 and 0.075 mg C per biomass gram per hour. The
hourly chemistry budget records the resulting carbon terms along with
atmospheric CO₂ exchange. A quadratic solve uses DIC and carbonate
alkalinity with temperature-corrected pKa1 and fixed pKa2. The upper pH 9.0
boundary projects species from alkalinity and reports the signed implied
DIC difference without rewriting either total. The contract gives the
approximation's temperature and pH limitations.
[Carbonate state contract](carbonate_state_contract.md).

Females lay on the night of a molt ([M39](REALISM_M39.md)). Adult condition contributes to spawning readiness. Both readiness and hatch
use the smallest normalized factor from their applicable inputs. Existing
eggs depend on direct incubation conditions and each successful hatch needs
adult reserve N/C/P to fund the clutch. The comparison with a
geometric mean and the observed effects on the cool and warm calibration
arms are recorded in the [W5 evidence](traces/v0.7_phase_b/W5/changes.md).

## Verification and limitations

The default calibration suite checks eight directional scenarios. The
reports preserve seeds, measurement bounds and changes that exceed the
Phase A comparison rule. These tests exercise plausibility and numerical
behavior. Field data would be needed for predictive rates or
species-specific treatment of nutrient, oxygen and temperature limits.
The model omits activity corrections, noncarbonate buffers, explicit
dissolved organic phosphorus kinetics, microfauna maintenance metabolism,
and potassium and iron colimitation. GH and KH are derived proxies. The
seven-ion sum excludes trace species, organics and nitrogen
and phosphorus compounds. Free ammonia is inferred from total ammonia
nitrogen, pH and temperature. See the [unit policy](UNITS.md).
[Validation scenarios](validation_scenarios.md).
The [Phase B reports](traces/v0.7_phase_b/) preserve historical comparisons.
