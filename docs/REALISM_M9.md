# Realism in M9: Deferred Biological Mechanisms

Stage M9 implements the three highest-value biological mechanisms deferred in
[M5](REALISM_M5.md) — guild-differentiated macrophyte inorganic carbon use
(Rank #4), shrimp acute osmotic shock and ionic acclimation (Rank #8), and
reversible active-substrate cation-exchange ammonium buffering with finite
initial aquasoil leaching (Rank #7) — while preserving the 10⁻⁶ mg floor of the per-element
mass-balance guard, closed-system alkalinity charge invariance, formal proof correspondence,
calibration status, and schema-19 save compatibility.

## 1. Guild-differentiated free CO₂ vs bicarbonate plant carbon use (M5 Rank #4)

### Mechanism

Previously both plant guilds consumed bulk dissolved inorganic carbon (DIC)
with identical affinity, limited only by the shared molecular CO₂(aq) pool on
hourly steps. In freshwater ecosystems, submerged macrophyte guilds diverge
sharply in bicarbonate (HCO₃⁻) use: caulescent stem plants frequently operate
bicarbonate carbon-concentrating mechanisms (CCMs) in hard, alkaline water,
whereas basal isoetid/rosette macrophytes depend predominantly on free CO₂(aq)
[1–4].

The carbonate solver (`systems/chemistry.rs`) now exposes both molecular
`CO₂(aq)` and `HCO₃⁻` (mg C) to `systems/plant_growth.rs`. Each guild computes
effective inorganic carbon availability as:

```text
[C_eff] = [CO₂(aq)] + eff_guild × taper(pH) × [HCO₃⁻]
```

where:
- `plant_bicarbonate_efficiency_fast_stem = 0.25` (heuristic, bounds `[0, 1]`)
- `plant_bicarbonate_efficiency_root_rosette = 0.04` (heuristic, bounds `[0, 1]`)
- `taper(pH)` smoothly ramps bicarbonate utilization from `1.0` at `pH ≤ 8.30`
  to `0.0` at `pH ≥ 8.75`, reflecting high-pH carbonate-shift and carbon
  compensation limits observed during pH-drift assays [2].
- Hourly plant growth draws first from molecular CO₂(aq) and then from the
  guild's accessible HCO₃⁻ share, debiting total tracked DIC without altering
  alkalinity (`ΔAlk = 0` for photosynthetic carbon fixation at constant
  charge [5]). Drifting algae remain restricted to molecular CO₂(aq) on hourly
  steps. Attached algae have used bicarbonate too [since M24](REALISM_M24.md#carbon).
- Since [M26](REALISM_M26.md#carbon) the producers of an hour together also stop where their uptake brings
  the water to pH 8.75, instead of taking carbon by the pH at the start of the hour.

### Experiment and sensitivity (`plant-carbon-guilds`)

Manifest: [`experiments/plant-carbon-guilds.toml`](../experiments/plant-carbon-guilds.toml).
Report: [`docs/experiments/plant-carbon-guilds.md`](experiments/plant-carbon-guilds.md)
(51 runs, 0 failed expectations, worst budget residual `4.44e-12 mg`).
The figures below use the [M16 plant balance](REALISM_M16.md) and the [M24 algae](REALISM_M24.md).

| Configuration | Water | Guild | Final plants (g) | Final algae (g) | pH range |
|---:|---|---|---:|---:|---:|
| 0 | `ro_like` | `fast_stem_only` | 4.86 | 0.914 | 1.51 |
| 3 | `hard_shrimp` | `fast_stem_only` | 8.63 | 1.467 | 1.15 |
| 4 | `ro_like` | `root_feeding_rosette_only` | 6.06 | 0.843 | 1.36 |
| 7 | `hard_shrimp` | `root_feeding_rosette_only` | 8.02 | 2.523 | 1.12 |

From RO-like to hard water, final stem mass rises 78% and final rosette mass
rises 32%. This contrast persists with the same bicarbonate efficiencies.
In hard water fewer algae grow beside stems than beside rosettes. In RO-like water the two are close.

## 2. Shrimp acute osmotic shock and ionic acclimation (M5 Rank #8)

### Mechanism

Freshwater caridean shrimp are strong hyper-osmoregulators that tolerate a
broad steady-state salinity/hardness envelope [6], yet experience acute
energetic stress and molt disruption when ambient ionic composition shifts
faster than gill ion-transport and hemolymph osmolality can remodel over
multi-day acclimation timescales [7, 8].

`AnimalState` now tracks explicit internal acclimation baselines
(`acclimated_gh_d`, `acclimated_kh_d`, `acclimated_tds_mg_per_l`), an hourly
stress accumulator (`hourly_osmotic_stress_accum`), and the instantaneous
`osmotic_stress_index` (exposed on `TankSnapshot` and `GET /snapshot` as
`shrimp_osmotic_stress_index`). Each hour:

1. Conservative ionic TDS is computed from the six non-carbonate major ions
   plus alkalinity-equivalent bicarbonate (`alkalinity_meq_total × 61.0`) so
   diurnal photosynthetic `HCO₃⁻ ⇌ CO₃²⁻` speciation shifts at constant
   alkalinity do not create spurious salinity swings.
2. Normalized ionic mismatch compares current `(GH, KH, TDS)` against the
   acclimated state with hybrid denominators
   `max(scale, 0.40 × acclimated)` so small absolute shifts do not blow up in
   very soft water while percentage dilution governs in very hard water:
   - `osmotic_shock_gh_scale_d = 2.5 °dGH` (heuristic, `[0.01, 100.0]`)
   - `osmotic_shock_kh_scale_d = 2.0 °dKH` (heuristic, `[0.01, 100.0]`)
   - `osmotic_shock_tds_scale_mg_per_l = 120.0 mg/L` (heuristic, `[1.0, 10000.0]`)
   - `osmotic_shock_deadband = 0.15` (heuristic, `[0.0, 0.95]`)
3. Excess mismatch above the deadband drives `osmotic_stress_index ∈ [0, 1]`,
   accumulates hourly stress via `osmotic_stress_response_scale = 0.8`
   (heuristic, `[0.0, 10.0]`), feeds into daily condition decline, increases
   daily molt stress and failed-molt risk via `osmotic_molt_risk_weight = 0.6`
   (heuristic, `[0.0, 1.0]`), and contributes to stress mortality.
4. Acclimation baselines relax exponentially toward current water using the
   exact hourly factor `1 − exp(−1 / (24 × tau_days))` with
   `osmotic_acclimation_tau_days = 4.0 days` (heuristic, `[0.1, 365.0]`).

This pathway is distinct from both steady-state GH/KH suitability (an abrupt
50% remineralization from `soft_acidic` into the optimal GH 5–10 band still
induces acute osmotic shock) and the coarse daily `stability_tracker`.

### Experiment and sensitivity (`osmotic-acclimation`)

Manifest: [`experiments/osmotic-acclimation.toml`](../experiments/osmotic-acclimation.toml).
Report: [`docs/experiments/osmotic-acclimation.md`](experiments/osmotic-acclimation.md)
(54 runs, 0 failed expectations, worst budget residual `5.30e-12 mg`).
The figures below use the current engine, with the [M24 algae](REALISM_M24.md).

| Water change source (into `hard_shrimp`) | Weekly % | Peak osmotic stress | Peak molt stress | Survival fraction | Final adults |
|---|---:|---:|---:|---:|---:|
| `hard_shrimp` (matched) | 10 / 25 / 50 | 0.000 | 0.100 | 0.957 | 13.3 |
| `ro_like` (small) | 10 | 0.201 | 0.100 | 0.883 | 11.7 |
| `moderate` (large) | 50 | 0.563 | 0.238 | 0.925 | 12.7 |
| `ro_like` | 25 | 0.688 | 0.314 | 0.730 | 8.3 |
| `ro_like` | 50 | 1.000 | 0.604 | 0.677 | 4.0 |

A separate paired comparison starts with `hard_shrimp` water and uses
`ro_like` for both arms. The sudden arm replaces 50% at hour 168. The staged
arm applies five doses of `100 × (1 − 0.5^(1/5))%` (~12.94494%), four days
apart from the same starting hour. Both replace half the original water.
Across all three paired seeds, staging lowers peak osmotic stress (mean
`1.000 → 0.431`) and peak molt stress (mean `0.494 → 0.223`). Mean survival
over 45 days was `0.889` for the sudden arm and `0.841` for the staged arm.

Halving `osmotic_acclimation_tau_days` (`2.0 d`) raises survival under 35%
weekly `ro_like` changes from `0.674` to `0.896`. Lengthening it to
`6.0 d` drops survival to `0.419` and raises peak molt stress to
`0.601`.

## 3. Active substrate CEC ammonium exchange and finite aquasoil leaching (M5 Rank #7)

### Mechanism

Volcanic-ash aquasoils (andosols) carry negatively charged variable- and
permanent-charge sites that hold exchangeable NH₄⁺ [9] and exhibit reversible
linear sorption-desorption equilibria with overlying pore/column water [10].

`SubstrateLayerState` now carries a finite, conserved nitrogen pool
`exchangeable_ammonia_mg_n_total` (included in `nitrogen_budget_components`,
bringing the nitrogen ledger to 21 components). The shipped `active_planted`
preset initializes `exchangeable_ammonia_mg_n_total` to `30.0 mg N` at
`size_scale = 1` (heuristic preset bounds `[0, 120]`). Startup scales that
charge by the substrate footprint (`size_scale²`). Fresh `inert_sand`,
`inert_gravel`, and `coarse_porous` start at `0.0 mg N`.

Each hour (`systems/substrate.rs::step_substrate_cec_exchange`, executed prior
to `step_nitrogen_cycle_with_substeps` so the formally proved nitrogen substep
remains untouched), reactive substrates (`ActivePlanted`, `CoarsePorous`)
relax monotonically toward a two-pool linear sorption equilibrium
`Q* = min((R / (1 + R)) × (W + Q), Q_max)` where
`R = K_cec × cec × V_layer / V_water`:

- `substrate_cec_exchange_rate_per_hour = 0.004 h⁻¹` (heuristic, `[0.0, 0.5]`,
  ~10.4-day e-folding timescale)
- `substrate_cec_nh4_partition_l_per_l = 2.5 L/L` (heuristic anchored to
  Rosenfeld [10] organic sediment `K ~ 1–3`, `[0.0, 50.0]`)
- `substrate_cec_max_mg_n_per_l = 200.0 mg N/L` (heuristic, `[0.0, 5000.0]`)
- Inert mineral beds (`InertSand`, `InertGravel`) skip CEC exchange and
  require a zero exchangeable ammonium reservoir in saves and live state.
- Net exchange updates carbonate equilibrium before same-hour nitrification
  uses pH.

**Conservation and alkalinity stoichiometry**: Desorption (`Q > Q*`) releases
`ΔN` mg N from `exchangeable_ammonia_mg_n_total` into water TAN with
`+ΔN / 14.007` meq alkalinity; adsorption (`Q < Q*`) moves `ΔN` from water TAN
onto CEC sites with `−ΔN / 14.007` meq alkalinity (proton release, capped by
available alkalinity). Both directions conserve total nitrogen and the closed-system
charge balance `Alk + (NO₃⁻ + NO₂⁻ − TAN) / 14.007` within floating-point
rounding. The nitrogen residual of `~10⁻¹⁵ mg` observed in the integration
scenarios depends on pool size. Near the `10¹⁵ mg` storage ceiling, adjacent
representable masses are `0.125 mg` apart. When leached NH₄⁺ (`+1 meq/mmol`) is
subsequently nitrified to NO₃⁻ (`−2 meq/mmol`), the net effect is `−1 meq/mmol`
alkalinity consumption — naturally acidifying soft water during startup.

### Experiment and sensitivity (`aquasoil-leaching`)

Manifest: [`experiments/aquasoil-leaching.toml`](../experiments/aquasoil-leaching.toml).
Report: [`docs/experiments/aquasoil-leaching.md`](experiments/aquasoil-leaching.md)
(39 runs, 0 failed expectations, worst budget residual `9.58e-13 mg`).
The figures below use the current engine, with the [M24 algae](REALISM_M24.md).

| Water | Substrate preset | Peak TAN (mg N/L) | Peak NO₂⁻ (mg N/L) | Final NO₃⁻ (mg N/L) | Final Alk (meq/L) |
|---|---|---:|---:|---:|---:|
| `soft_acidic` | `inert_sand` | 0.089 | 0.273 | 0.21 | 0.875 |
| `soft_acidic` | `inert_gravel` | 0.090 | 0.276 | 0.21 | 0.875 |
| `soft_acidic` | `active_planted` | 0.255 | 1.033 | 3.27 | 0.658 |
| `hard_shrimp` | `inert_sand` | 0.064 | 0.163 | 7.35 | 2.895 |
| `hard_shrimp` | `active_planted` | 0.301 | 1.284 | 11.21 | 2.626 |

Because Pick 3 preserved all calibration statuses, closed all elemental and
charge ledgers within `10⁻¹² mg`, and required no stop-rule fallback, all three
M9 picks ship together.

## 4. Calibration comparison vs `origin/master`

Baseline built from `origin/master` (`35f99b3`): **8 total, 6 pass, 2 marginal
(VS07, VS08), 0 fail**.
After M9 (Picks 1 + 2 + 3): **8 total, 6 pass, 2 marginal (VS07, VS08), 0 fail**
— **zero status changes**, 0 new fails, and 0 pass turned marginal.

VS02 (aeration), VS03 (day/night pH swing), VS04 (source-water differentiation),
and VS08 (stocking density crash) are **bit-for-bit unchanged**. Every shifted
calibration field is listed below:

| Scenario / Checkpoint / Field | Baseline (`35f99b3`) | After M9 | Status | Mechanism driving change |
|---|---:|---:|---|---|
| VS01 / week_2 / `ph` | 8.183 | 8.176 | pass → pass | Pick 3 leached NH₄⁺ nitrification (`−1 meq/mmol` net) + Pick 1 HCO₃⁻ uptake |
| VS01 / week_2 / `tan_mg_n_per_l` | 0.226 | 0.187 | pass → pass | Pick 3 CEC buffering + faster early AOB ramp on leached NH₄⁺ |
| VS01 / week_2 / `nitrite_mg_n_per_l` | 1.844 | 2.177 | pass → pass | Pick 3 initial 30 mg N aquasoil charge entering nitrification cascade |
| VS01 / week_2 / `nitrate_mg_n_per_l` | 8.154 | 8.189 | pass → pass | Pick 3 leached NH₄⁺ oxidized through NO₂⁻ to NO₃⁻ |
| VS01 / week_2 / `do_mg_l` | 8.282 | 8.281 | pass → pass | Slight additional O₂ demand from oxidizing leached NH₄⁺ |
| VS01 / week_4 / `ph` | 8.126 | 8.122 | pass → pass | Net acidification from Pick 3 leached NH₄⁺ nitrification |
| VS01 / week_4 / `tan_mg_n_per_l` | 0.067 | 0.063 | pass → pass | Faster AOB establishment + Pick 1 stem uptake in hard water |
| VS01 / week_4 / `nitrite_mg_n_per_l` | 4.370 | 4.518 | pass → pass | Additional N flux from Pick 3 aquasoil charge (peak day remains day 28) |
| VS01 / week_4 / `nitrate_mg_n_per_l` | 9.497 | 9.813 | pass → pass | Nitrified Pick 3 aquasoil N charge |
| VS01 / week_4 / `do_mg_l` | 8.262 | 8.256 | pass → pass | Additional nitrification O₂ demand |
| VS01 / week_6 / `ph` | 8.098 | 8.094 | pass → pass | Net acidification from Pick 3 leached NH₄⁺ nitrification |
| VS01 / week_6 / `tan_mg_n_per_l` | 0.046 | 0.043 | pass → pass | Established AOB + Pick 1 stem uptake |
| VS01 / week_6 / `nitrite_mg_n_per_l` | 0.138 | 0.120 | pass → pass | Slightly earlier NOB establishment from higher week-2–4 NO₂⁻ |
| VS01 / week_6 / `nitrate_mg_n_per_l` | 15.811 | 16.261 | pass → pass | Cumulative nitrified Pick 3 aquasoil charge (~+0.45 mg N/L) |
| VS01 / week_6 / `do_mg_l` | 8.253 | 8.255 | pass → pass | Lower week-6 nitrite oxidation demand |
| VS01 / week_8 / `ph` | 8.198 | 8.192 | pass → pass | Cumulative alkalinity drawdown from nitrifying leached NH₄⁺ |
| VS01 / week_8 / `tan_mg_n_per_l` | 0.019 | 0.018 | pass → pass | Established AOB + Pick 1 stem uptake |
| VS01 / week_8 / `nitrite_mg_n_per_l` | 0.097 | 0.093 | pass → pass | Established NOB clearance |
| VS01 / week_8 / `nitrate_mg_n_per_l` | 17.246 | 17.573 | pass → pass | Finite 30 mg N Pick 3 aquasoil charge oxidized in 54 L tank |
| VS01 / week_8 / `do_mg_l` | 8.322 | 8.320 | pass → pass | Minor steady-state DO shift |
| VS05 / day_60 / `cool_minus_warm_readiness` | 0.705 | 0.652 | pass → pass | Pick 2 mild osmotic stress from 20% `hard_shrimp` (KH 8) changes into the fixture's 33.6 °dKH initial water; populations (`260` vs `60`) and cycles (`10`) are unchanged |
| VS06 / day_90 / `algae_fraction_of_initial` | 2.21251 | 2.21254 | pass → pass | Minor Pick 1 guild carbon-partition shift |
| VS06 / day_90 / `plant_biomass_multiplier` | 0.21408 | 0.21406 | pass → pass | Minor Pick 1 guild carbon-partition shift |
| VS07 / day_120 / `bare_minus_planted_no3_mg_n_per_l` | 0.0133 | 0.0073 | marginal → marginal | Residual ~0.006 mg N/L from Pick 3's finite 30 mg N `ActivePlanted` charge in the ~300 L planted bed (97%+ flushed/denitrified by day 120; remains well above `>= 0.001`) |
| VS07 / day_120 / `planted_n2_export_mg_n` | 102.718 | 102.751 | pass → pass | Tiny extra NO₃⁻ substrate available for suboxic denitrification |

## 5. Budget residuals and regenerated shipped experiment reports

Hourly elemental conservation guards (N, C, P, O₂) remain well below the
`1e-6 mg` limit across every validation scenario and experiment manifest:

| Suite / Experiment | Worst `max_budget_residual_mg` | Guard limit |
|---|---:|---:|
| `plant-carbon-guilds` (51 runs) | `4.44e-12 mg` | `1.0e-6 mg` |
| `osmotic-acclimation` (54 runs) | `5.30e-12 mg` | `1.0e-6 mg` |
| `aquasoil-leaching` (39 runs) | `9.58e-13 mg` | `1.0e-6 mg` |
| `biofilter-cycling` (48 runs) | `5.13e-12 mg` | `1.0e-6 mg` |
| `reproducibility` (1 run, save/load replay) | `4.45e-12 mg` | `1.0e-6 mg` |

The following comparisons record the original M9 report regeneration.
The linked experiment reports use the current engine.

- **`reaeration.md`**: byte-identical (unchanged; gas transfer only).
- **`biofilter-cycling.md`** (48/48 pass): slight `-0.015 mg N/L` drop in
  `peak_tan_mg_n_per_l` (`0.490 → 0.475` in config 0) because `nano_cycle`'s
  `FastStem` guild now utilizes HCO₃⁻ in `hard_shrimp` water (Pick 1);
  `nitrite_clearance_day` stays `56.04` (config 0) and `49.71` (config 2).
- **`husbandry.md`** (30/30 pass): `medium_planted` uses `ActivePlanted` and
  both plant guilds; Pick 1's bicarbonate pH taper narrows `ph_range`
  (`1.70 → 1.64`) and Pick 3's initial 30 mg N charge raises early
  nitrite/nitrate exposure slightly, while matched weekly water changes incur
  zero osmotic shock.
- **`realism-proxies.md`** (30/30 pass): `final_plant_biomass_g` increases
  (`8.42 → 9.03 g`) from Pick 1 fast-stem bicarbonate access, `ph_range` narrows
  (`1.70 → 1.64`), and `peak_nitrite_mg_n_per_l` increases slightly
  (`0.116 → 0.128`) from Pick 3 aquasoil leaching; survival stays `0.943`.
- **`reproducibility.md`** (1/1 pass): exact byte-for-byte save/load replay at
  all checkpoints; `peak_nitrite_mg_n_per_l` shifts `0.114 → 0.128` (Pick 3)
  with `shrimp_survival_fraction = 1.000`.
- **`sensitivity.md`** (105/105 pass): baseline `peak_nitrite_mg_n_per_l` shifts
  `0.115 → 0.128` (Pick 3) while survival rankings and matched-change survival
  (`0.882`) remain intact.

## 6. Save schema 19 → 20 compatibility

`SCHEMA_VERSION` advances from `19` to `20` with `MIN_SUPPORTED_SCHEMA_VERSION
= 19`. Loading a schema 19 save runs `migrate_schema_19_to_20`:
- populates the new `process_params` and `shrimp_params` defaults;
- sets `exchangeable_ammonia_mg_n_total = 0.0` on existing substrate layers so
  established tanks do not suffer an artificial fresh-aquasoil ammonia spike;
- initializes `animal.acclimated_{gh_d, kh_d, tds_mg_per_l}` from the loaded
  tank's water and geometry with zero accumulated osmotic stress. This
  initialization and hourly acclimation use the same `[0, 1e32]` bounds;
- enforces identical finite/range bounds at import, export, and hourly commit.

## 7. Primary evidence

1. L. L. Iversen, A. Winkel, L. Baastrup-Spohr et al. (2019). *Catchment
   properties and the photosynthetic trait composition of freshwater plant
   communities*. *Science* 366(6467), 878–881.
   DOI: [10.1126/science.aay5945](https://doi.org/10.1126/science.aay5945).
2. S. C. Maberly & D. H. N. Spence (1983). *Photosynthetic inorganic carbon use
   by freshwater plants*. *Journal of Ecology* 71(3), 705–724.
3. S. C. Maberly & T. V. Madsen (2002). *Freshwater angiosperm carbon
   concentrating mechanisms: processes and patterns*. *Functional Plant
   Biology* 29(3), 393–405.
   DOI: [10.1071/PP01187](https://doi.org/10.1071/PP01187).
4. T. V. Madsen & K. Sand-Jensen (1991). *Photosynthetic carbon assimilation in
   aquatic macrophytes*. *Aquatic Botany* 41, 5–40.
5. P. G. Brewer & J. C. Goldman (1976). *Alkalinity changes generated by
   phytoplankton growth*. *Limnology and Oceanography* 21(1), 108–117.
6. S. Prati, P. Valade, L. Faivre, A. Jabłońska, R. Maciaszek, C. A. Miyai,
   A. M. O. M. Lima & S. Jaquemet (2026). *Thermal and salinity tolerance of
   feral and pet-traded cherry shrimp Neocaridina davidi (Bouvier, 1904)*.
   *Journal of Thermal Biology* 141, 104582.
   DOI: [10.1016/j.jtherbio.2026.104582](https://doi.org/10.1016/j.jtherbio.2026.104582).
7. C. A. Freire, H. Onken & J. C. McNamara (2008). *A structure-function
   analysis of ion transport in crustacean gills and excretory organs*.
   *Comparative Biochemistry and Physiology Part A: Molecular & Integrative
   Physiology* 151(3), 272–304.
   DOI: [10.1016/j.cbpa.2007.05.008](https://doi.org/10.1016/j.cbpa.2007.05.008).
8. A. Augusto, L. J. Greene, H. J. Laure & J. C. McNamara (2007). *The Ontogeny
   of Isosmotic Intracellular Regulation in the Diadromous, Freshwater
   Palaemonid Shrimps, Macrobrachium amazonicum and M. olfersi (Decapoda)*.
   *Journal of Crustacean Biology* 27(4), 626–634.
   DOI: [10.1651/S-2796.1](https://doi.org/10.1651/S-2796.1).
9. Y. Okamura & K. Wada (1984). *Ammonium-calcium exchange equilibria in soils
   and weathered pumices that differ in cation-exchange materials*. *Journal of
   Soil Science* 35(3), 387–396.
   DOI: [10.1111/j.1365-2389.1984.tb00295.x](https://doi.org/10.1111/j.1365-2389.1984.tb00295.x).
10. J. K. Rosenfeld (1979). *Ammonium adsorption in nearshore anoxic
    sediments*. *Limnology and Oceanography* 24(2), 356–364.
    DOI: [10.4319/lo.1979.24.2.0356](https://doi.org/10.4319/lo.1979.24.2.0356).

## 8. Limits and deferred scope

- **Guild aggregation**: Macrophyte carbon use remains represented by two bulk
  guilds (`FastStem`, `RootFeedingRosette`); species-specific CCM affinity
  curves and root-zone CO₂ uptake from sediment porewater are not resolved.
- **Heuristic physiological scalars**: While the mechanisms and timescales are
  anchored in primary literature, the scalar efficiencies, osmotic shock scales,
  and aquasoil initial charge are explicitly labeled `heuristic` in preset
  `param_meta` and [PROVENANCE_STATUS.md](PROVENANCE_STATUS.md).
- **Single-ion CEC isotherm**: Substrate exchange tracks proton-ammonium
  exchange (`NH₄⁺ ⇌ H⁺`) without explicit competitive Ca²⁺/Mg²⁺ hardness
  softening or humic/organic-acid pH buffering (M5 Rank #5 remains deferred).
