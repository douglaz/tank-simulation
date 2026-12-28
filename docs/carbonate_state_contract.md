# Carbonate State Contract

The freshwater solver derives pH and carbonate species from tracked DIC, alkalinity and temperature.

## Scope

- Target envelope: well-mixed freshwater aquaria, roughly 15–35 °C, with pH stored in 5.5–9.0 and carbonate-dominated buffering.

## Chosen State Contract

### Canonical explicit state

| Quantity | Current field | Why it stays explicit |
| --- | --- | --- |
| Total dissolved inorganic carbon | `WaterState.dissolved_inorganic_carbon_mg_c_total` | Respiration, photosynthesis, water changes, and gas exchange all naturally add or remove total carbon. |
| Alkalinity | `WaterState.alkalinity_meq_total` | Nitrification and source-water mixing already mutate alkalinity directly, and it is the correct carbonate charge-balance input. |
| Temperature | `WaterState.temperature_c` | The solver needs it to choose equilibrium constants. |

### Derived per chemistry resolve

| Quantity | Intended representation | Ownership |
| --- | --- | --- |
| Dissolved `CO2(aq)` | `co2_aq_mmol_per_l` | Returned by the carbonate solver; not an independent saved pool in the first pass. |
| `HCO3-` | `hco3_mmol_per_l` | Returned by the carbonate solver; authoritative source for any bicarbonate projection. |
| `CO3--` | `co3_mmol_per_l` | Returned by the carbonate solver; small in the target envelope but still derived for completeness. |
| pH | `ph` plus solver return value | Derived from the same equilibrium solve each time DIC/alkalinity are resolved. |

### Cached compatibility fields

- `WaterState.ph` remains a stored derived value so existing NH3, event, and snapshot readers can keep their current access pattern.
- `WaterState.bicarbonate_mg_total` becomes a cached projection, not an authoritative chemistry store. The chemistry step overwrites it from solved `HCO3-` after every resolve.
- `SourceWaterProfile.bicarbonate_mg_per_l` remains an input-data compatibility field for now, but `dic_mg_c_per_l` and `alkalinity_meq_per_l` stay authoritative for chemistry. After a water change or startup materialization, runtime bicarbonate is re-derived from the equilibrium solve.

### Rejected alternative

The contract does not promote `CO2(aq)` to canonical state. Doing so would force a migration away from the already-shipped DIC budget, complicate water-change/source-water materialization, and provide little first-pass benefit because most current producers and consumers already operate in total-carbon terms.

## Solver Contract

### Units inside the solver

Convert the stored totals into molar units before solving:

- `dic_mol_per_l = dissolved_inorganic_carbon_mg_c_total / 12_000.0 / volume_l`
- `alk_eq_per_l = alkalinity_meq_total / 1_000.0 / volume_l`

Derived concentrations returned to the rest of the engine should use `mmol/L` names:

- `co2_aq_mmol_per_l`
- `hco3_mmol_per_l`
- `co3_mmol_per_l`

### Equilibrium assumptions

Use the freshwater carbonate system only:

- `CO2(aq) + H2O <-> H+ + HCO3-`
- `HCO3- <-> H+ + CO3--`
- `DIC = [CO2(aq)] + [HCO3-] + [CO3--]`

Carbonate-only alkalinity equation:

- `Alk = [HCO3-] + 2[CO3--]`

Deliberately omitted from the first-pass charge balance:

- `OH- - H+`
- borate, phosphate, humic, and other weak-acid systems
- ionic-strength and activity corrections

That approximation is acceptable for the aquarium envelope this simulator currently targets, where bicarbonate dominates most buffered freshwater tanks.

### Equilibrium constants

Use temperature-corrected `pKa1` (Harned & Davis, 1943) and fixed first-pass `pKa2`:

- `pKa1(T) = 3404.71 / (temperature_c + 273.15) + 0.032786 * (temperature_c + 273.15) - 14.8435`
- `pKa2 = 10.33`
- `Ka1 = 10^-pKa1`
- `Ka2 = 10^-pKa2`

The solver uses the full Harned & Davis expression. The original design also
considered the approximation `pKa1(T) ≈ 6.352 - 0.0055 * (temperature_c - 25.0)`
for the 15–35 °C range.

At the pH 9.0 ceiling, fixed `pKa2` gives a molar carbonate/bicarbonate
ratio of 0.04677. The zero-salinity temperature expression of Plummer &
Busenberg (1982) gives the following values.

| Temperature | Reference pKa2 | Model minus reference pKa2 | Reference CO₃/HCO₃ at pH 9.0 | Relative ratio error |
|---:|---:|---:|---:|---:|
| 15 °C | 10.4284 | −0.0984 | 0.03729 | +25.4% |
| 25 °C | 10.3289 | +0.0011 | 0.04690 | −0.3% |
| 35 °C | 10.2523 | +0.0777 | 0.05594 | −16.4% |

Carbonate remains roughly 3.6–5.3% of the combined bicarbonate and carbonate
concentration at the ceiling over this temperature range. The upper limit
admits freshwater daytime excursions while the simplifications remain
manageable. pH 9.0 also matches the upper end of the U.S. EPA's general
freshwater aquatic-life pH range. This is a solver boundary. In very weakly
buffered water, omitted hydroxide can matter even there, since it contributes
about 0.01 meq/L at 25 °C and pH 9.0. Activity and other weak-acid effects are
outside the model.
[Plummer and Busenberg (1982)](https://doi.org/10.1016/0016-7037(82)90056-4).
[U.S. EPA, Quality Criteria for Water (1986), EPA 440/5-86-001](https://www.epa.gov/sites/default/files/2018-10/documents/quality-criteria-water-1986.pdf).

### Closed-form solve

Let `H = [H+]` and define:

- `denom = H^2 + Ka1 * H + Ka1 * Ka2`
- `[CO2(aq)] = DIC * H^2 / denom`
- `[HCO3-] = DIC * Ka1 * H / denom`
- `[CO3--] = DIC * Ka1 * Ka2 / denom`

Substituting the first-pass alkalinity approximation yields a quadratic in `H`:

`Alk * H^2 + Ka1 * (Alk - DIC) * H + Ka1 * Ka2 * (Alk - 2 * DIC) = 0`

Implementation requirements:

1. Solve that quadratic analytically, not with Newton iteration.
2. Accept the sole positive real root when there is one. When both roots are
   positive, prefer the one inside the diagnostic band `4.0 <= pH <= 10.0`
   if exactly one is in range. Otherwise choose the larger `H`.
3. Convert the chosen root to pH and clamp it to the solver range of 5.5–9.0.
4. Compute the species at the resulting pH, using the boundary projections
   below where applicable. Return concentrations in `mmol/L` and convert to
   cached totals where needed.

### Edge-case handling

- A negligible volume returns pH 7.0 with zero species. Negligible DIC and alkalinity also return that neutral solution.
- Negligible DIC with positive buffer holds the alkaline ceiling. An invalid carbonate root routes to the high-buffer fallback when alkalinity is at least DIC, or the acid fallback otherwise.
- Negligible alkalinity uses the carbonic-acid fallback and bounds its pH. The historical lower boundary at pH 5.5 reprojects species from tracked DIC and retains the signed alkalinity residual.

### Alkaline boundary

The analytical solution and projection are unchanged at interior pH, including
the previously valid interval below 8.5. When the unbounded pH reaches 9.0,
or a buffered fallback forces the upper limit, compute species at that pH
and the tracked alkalinity. With `H = 10^-9`:

```text
r = Ka2 / H
[HCO3-] = Alk / (1 + 2r)
[CO3--] = [HCO3-] * r
[CO2(aq)] = [HCO3-] * H / Ka1
```

Both tracked totals remain authoritative. The two constraints generally
require different species totals at a forced pH. At the upper boundary,
the caches preserve carbonate alkalinity, so the species may imply more DIC
than is tracked. This also applies to source water with zero DIC and positive
alkalinity. Carbon budgets use tracked DIC. Hourly gas exchange and
producer growth both use the molecular CO₂ fraction of tracked DIC at the
resolved pH.

The hourly chemistry stage emits `carbonate:boundary_dic_residual_mg_c`
and `carbonate:boundary_alk_residual_meq` at either boundary. Both residuals
are species-implied total minus tracked total and belong to diagnostics.
The same record includes the pH and tracked DIC and alkalinity. Other
resolve calls update caches without emitting this boundary budget record.
A source-water profile that hits a clamp fails validation except for the
buffered zero-DIC compatibility case.

### Cached field projection

After each solve:

- `WaterState.ph = solved_ph`
- `WaterState.bicarbonate_mg_total = hco3_mmol_per_l * 61.0 * volume_l`

`bicarbonate_mg_total` should never again be incremented independently by chemistry logic during chemistry updates. It is a projection of solved `HCO3-`.

## Update Order And Ownership

1. Water changes and scenario materialization write canonical totals (`DIC`, `alkalinity`, temperature, major ions) and then call the shared carbonate resolve helper instead of hand-setting pH or bicarbonate.
2. Active soil exchanges waterborne base cations for acid before nitrification.
   It reduces alkalinity by one equivalent per equivalent of cations retained,
   returns both when the water is below the soil's resting pH, and leaves DIC untouched by the transfer. The carbonate cache is resolved
   after exchange. See [M18 soil acidity](REALISM_M18.md#active-soil-acidity).
3. The nitrogen-cycle step consumes two alkalinity equivalents per mole of
ammonia-N oxidized. It adds one equivalent per mole of DON mineralized to
TAN, matching the proton uptake in consumer excretion. Denitrification
continues to return one equivalent per mole of nitrate-N reduced.
4. Plants and algae incorporate inorganic carbon into biomass in lit hours.
The engine apportions the daily growth rate by actual light exposure and
sets one allowance for all producer guilds and habitats before any grow:
the molecular CO₂ and the bicarbonate of tracked DIC at the resolved pH, and
the [headroom](#where-uptake-ends) until uptake ends.
The alkalinity-based species projection at pH 9 serves the derived caches.
The separate
hourly chemistry step budgets the respiration and light-driven exchange
proxies. Daily biomass turnover still routes to detritus.
5. After all same-hour DIC/alkalinity mutations are applied, one shared carbonate resolve helper computes speciation and overwrites the derived caches (`ph`, `bicarbonate_mg_total`).
6. NH3 speciation, shrimp stress, events, snapshots, and display helpers read the derived outputs but do not mutate them directly.
7. Atmospheric CO₂ exchange and hourly light/respiration terms adjust DIC before the hourly resolve.

Ownership boundary:

- Authoritative mutators: water changes, startup materialization, active-soil exchange, nitrification, respiration/photosynthesis, and gas exchange.
- Derived-only readers: NH3 logic, warnings/events, UI snapshots, TDS/conductivity estimates, and debugging tools.

### Where uptake ends

Uptake of carbon raises pH, and the bicarbonate taper ends at pH 8.75. At a given pH and temperature a
milliequivalent of alkalinity holds a fixed amount of DIC:

```text
r = 12 × (h² + K1·h + K1·K2) / (K1·h + 2·K1·K2)      mg C per meq, h = 10^-8.75
headroom = DIC − r × alkalinity
```

The growth of all plants and algae of an hour together takes no more than this headroom, molecular CO₂ included. The
nitrogen that comes with the carbon moves the end too: a growth that takes `c` mg C and adds `a` meq uses
`c + r × a` of the headroom.

An hour of light is one equation for DIC, at a given alkalinity:

```text
d(DIC)/dt = steady + k × (CO₂ of air − CO₂) − Σ full_i × min(nutrients_i, C_i / (C_i + K_i))      C_i = CO₂ + b_i × taper × HCO₃⁻
```

The sum goes over each guild of plants, attached and drifting algae, and all read the same water. `systems/shared_carbon.rs`
follows it in steps that are exact for a rate linear in DIC. Each step solves for its own mean DIC, and all rates are read there, so none carries the gas past its
balance with the air. A step is shortened where CO₂ changes by more than half, and cut where DIC falls to the end or rises above it. Below the end nothing grows. The result is what each
takes, what the air gives and how much of the fixed photosynthesis there was carbon for. That part goes on below the end, and takes nothing from what grew before. Algae then draw nitrogen and phosphorus with their growth, in order, and what they cannot pair with them stays in the
water. Plants fill [their tissue](MASS_FLOW.md#7-plant-uptake-gas-exchange-and-oxygen) with what they find, also in an hour without growth, and its charge uses headroom too. Their `nutrients` follows the tissue. Nitrification and mineralization of the hour may still move pH either way. [Measures](REALISM_M28.md).

A tank already above pH 8.75 has no headroom, and its plants and algae do not grow until air or breath brings CO₂ back.

For water-column nitrogen transfers, net ammonium assimilation debits one
equivalent per mole and nitrite or nitrate assimilation credits one.
Ammonification, oxidation and denitrification use their respective
stoichiometric charges. The quantity
`alkalinity + (nitrite-N + nitrate-N − TAN-N) / 14.007` is conserved by these
transfers, with alkalinity in meq and each N pool in mg. Producer accounting
uses net uptake after nutrient refunds. Nitrifiers limit oxidation and associated
ammonium assimilation together to the available charge. Producers limit
water-column ammonium uptake to the buffer available before that uptake.
These limits keep alkalinity nonnegative. The nitrogen trace records the
applied debit and credit.
The nitrogen charge terms follow the nutrient proton-compensation
relationship described by [Wolf-Gladrow et al. (2007)](https://www.soest.hawaii.edu/oceanography/faculty/zeebe_files/Publications/WolfGladrowMarChem07.pdf).

## Stability And Precision Expectations

- Deterministic `O(1)` work per resolve. No iterative convergence tuning.
- The design target is agreement within about 0.05 pH units against a
  reference carbonate calculation across the intended freshwater envelope.
  - `DIC 2..=40 mg C/L`
  - `alkalinity 0.25..=3.0 meq/L`
  - `temperature 15..=35 C`
- Under ordinary buffered conditions the guard clamp should not fire. If it does, the implementation should emit structured tracing so the bad input regime is inspectable.
- Tests should cover:
  - deterministic unit checks for the closed-form species fractions
  - integration checks that nitrification lowers alkalinity and pH
  - integration checks that photosynthesis lowers `CO2(aq)` and raises pH without directly changing alkalinity

## Intentionally Excluded In The First Pass

- CO2 injection hardware
- borate, phosphate, humic, or other non-carbonate buffers
- precipitation/dissolution of carbonate minerals
- ionic-strength/activity corrections
- spatial layering or substrate porewater carbonate chemistry
- source-water `pH` as an independent canonical state variable
