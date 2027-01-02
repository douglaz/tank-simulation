# Parameter Provenance Status

This reference describes the evidence behind selected parameters. Preset annotations
record confidence, working ranges and sources alongside the shipped values.

## Coverage Summary

| Parameter family | File(s) | Annotated? | Notes |
|---|---|---|---|
| Nitrogen kinetics (Ks, Vmax, yields, decay) | `process/default.toml` | Yes | Mix of literature, expert, and heuristic |
| Denitrification | `process/default.toml` | Yes | Rate, affinities, mixing and activity maturation |
| Carbonate solver constants | `chemistry.rs` (code) | Documented here + code comments | Not TOML-backed |
| Source water: hard_shrimp, moderate | `source_water/*.toml` | Yes (6 entries each) | Heuristic and expert |
| Source water: soft_acidic, ro_like | `source_water/*.toml` | **No** | Lower priority |
| Substrate: active_planted, coarse_porous | `substrate/*.toml` | Partial (`colonizable_area_factor`, `exchangeable_ammonia_mg_n_total`) | Other indices pending |
| Substrate: inert_sand, inert_gravel | `substrate/*.toml` | **No** | |
| Shrimp biology | `shrimp/neocaridina_davidi.toml` | Yes (30 entries) | Literature anchors + heuristic thresholds and osmotic acclimation |
| Plant presets | `plants/*.toml` | **No** | Growth rates, uptake biases |
| Feed and tissue P | `process/default.toml`, shrimp preset and `types/budget.rs` | Yes | Explicit composition in mg P per modeled, dry or wet gram |
| Process routing fractions | `process/default.toml` | **No** | Assimilation, respiration, excretion splits |
| Thermal transport | `process/default.toml` | **No** | k_surface, k_wall |

## Confidence Tiers

| Tier | Meaning | Action needed |
|------|---------|---------------|
| **literature** | Peer-reviewed source or stoichiometric derivation | None — strong anchor |
| **expert** | Domain-expert recommendation, widely cited but not from a single controlled study | Confirm with literature review if parameter becomes load-bearing for a claim |
| **heuristic** | Calibration fit, rule of thumb, or analogy | Priority target for sensitivity analysis and literature search |
| **placeholder** | Temporary stand-in awaiting better data | Must be resolved before any scientific claim depends on it |

---

## Nitrogen Kinetics (process/default.toml)

### Strong Anchors (literature)
| Parameter | Value | Unit | Source |
|-----------|-------|------|--------|
| `aob_k_tan_mg_n_per_l` | 1.0 | mg N/L | Prosser 1990; Rittmann & McCarty 2001 |
| `aob_k_do_mg_per_l` | 0.5 | mg O₂/L | Rittmann & McCarty 2001; Henze et al. 2008 |
| `nob_k_nitrite_mg_n_per_l` | 0.5 | mg N/L | Blackburne et al. 2007; Henze et al. 2008 |
| `nob_k_do_mg_per_l` | 0.8 | mg O₂/L | Rittmann & McCarty 2001; Blackburne et al. 2007 |
| `comammox_k_tan_mg_n_per_l` | 0.2 | mg N/L | Kits et al. 2017; Daims et al. 2015 |
| `decomposer_k_doc_mg_c_per_l` | 3.0 | mg C/L | Wetzel 2001; Boulton et al. 1998 |
| `decomposer_k_do_mg_per_l` | 0.5 | mg O₂/L | Rittmann & McCarty 2001 |
| `o2_per_mg_n_nitrified` | 4.57 | mg O₂/mg N | Stoichiometric (64/14) |
| `alkalinity_meq_per_mg_n_nitrified` | 0.1428 | meq/mg N | Stoichiometric (2/14.007) |

### Biomass-rate and turnover controls
These coefficients now carry `param_meta`, but they remain more model-structural than the
half-saturation anchors above because the biomass units and guild aggregation are simplified.
Future calibration should prioritize the heuristic rows first.

| Parameter | Value | Unit | Confidence | Notes |
|-----------|-------|------|------------|-------|
| `decomposer_vmax_per_hour` | 0.02 | per hour | heuristic | Biomass-normalized DOC-processing ceiling calibrated to aquarium DOC turnover rather than a portable literature constant |
| `decomposer_growth_yield` | 0.3 | g biomass / g DOC | expert | Lower-half heterotroph yield anchor for refractory aquarium DOC |
| `decomposer_decay_rate_per_hour` | 0.002 | per hour | expert | Starvation/persistence knob rather than a tightly measured aquarium constant |
| `aob_vmax_mg_n_per_g_per_hour` | 250 | mg N/g active dry biomass/h | heuristic | Tested 200–300. Combines with the active inoculum to give an early TAN peak. |
| `aob_growth_yield` | 0.00018 | g active dry biomass/mg N | heuristic | Plausible working range 0.00012–0.00024. The old value implied 50 g dry biomass per g N oxidized. |
| `aob_decay_rate_per_hour` | 0.00065 | 1/h | heuristic | Tested 0.00052–0.00078 for persistence under a low TAN load. |
| `nob_vmax_mg_n_per_g_per_hour` | 70 | mg N/g active dry biomass/h | heuristic | Tested 56–84. The slower second stage yields a distinct nitrite peak. |
| `nob_growth_yield` | 0.00015 | g active dry biomass/mg N | literature | Range 0.00011–0.00019. Blackburne et al. measured 0.15 ± 0.04 g VSS/g nitrite-N for enriched Nitrospira. |
| `nob_decay_rate_per_hour` | 0.00065 | 1/h | heuristic | Tested 0.00052–0.00078 for persistence between nitrite pulses. |
| `comammox_vmax_fraction` | 0.4 | fraction of AOB rate | heuristic | Shared biomass scaffold and a low-ammonia niche. |
| `comammox_growth_yield` | 0.00010 | g active dry biomass/mg N | heuristic | Calibration working range 0.00007–0.00014 (0.07–0.14 g/g N). This is a mixed-guild model tuning range. |
| `comammox_decay_rate_per_hour` | 0.001 | 1/h | heuristic | Tested 0.0008–0.0012. Faster decay balances the low-TAN niche. |

The core defaults and packaged process preset use the same rates. The starting active dry biomass
at the reference footprint is 0.001 g AOB, 0.0004 g NOB, and 0.0001 g comammox.
Each inoculum is heuristic. The sensitivity interval is 80–120% of each value.
The stocked presets carry 24 times this inoculum (tested 19.2–28.8).
Both kinds of startup inventory scale with footprint. An explicit media-area
override on an enabled filter scales only the filter-media share by the ratio to the default media
area. Glass, plant and substrate shares keep their footprint-scaled inoculum.
The startup calculation partitions the shares by effective carrying area,
weighted by flow and oxygen exposure.

[Blackburne et al. (2007)](https://pubmed.ncbi.nlm.nih.gov/17553540/).

### Provisional (heuristic)
| Parameter | Value | Unit | Why provisional |
|-----------|-------|------|-----------------|
| `comammox_k_do_mg_per_l` | 0.6 | mg O₂/L | Analogy with Nitrospira; limited direct measurements |
| `plant_max_growth_rate_fast_stem_per_day` | 0.08 | per day | Calibrated to Hygrophila observations, not from controlled studies |
| `plant_max_growth_rate_root_rosette_per_day` | 0.06 | per day | Calibrated to Cryptocoryne/Echinodorus, limited quantitative data |
| Litter: rot, worth, drifting share, the most that a shrimp eats, and the scarce N and P that it keeps | `process/default.toml` | | Estimates and choices one by one, with ranges, in [M50](REALISM_M50.md#the-rules). No rate of rot was found for fine matter at 20 to 28 °C |
| Breath of planted soil: organic matter, rate of rot, warmth, O₂ for CO₂ | in code | | Sourced or chosen one by one, with ranges, in [M49](REALISM_M49.md#the-values). Sand, gravel and porous rock have none |
| Moss: growth, CO2, bicarbonate, light, warmth, leaf area, full cover | in code | | Sourced, derived or chosen one by one, with ranges, in [M48](REALISM_M48.md#the-values). Half saturation of CO2 is derived and not measured |

### Starting-tank plant turnover and health (M16)

| Parameter | Default | Confidence | Meaning |
|---|---:|---|---|
| `plant_respiration_fraction_per_day` | 0.005 | heuristic | Historical key for attrition of unanchored shoots. The rate was halved from 0.01 after screening against the starting-tank targets. Both daily losses already went to detritus as tissue turnover. |
| `plant_senescence_fraction_per_day` | 0.005 | heuristic | Daily leaf loss before the health adjustment. The fully rooted 70% leaf share comes from one *Vallisneria* stand. |
| `plant_health_response_per_day` | 0.06 | heuristic | Hourly exponential health response to realized growth relative to turnover. The same rate applies above and below current health. |

The rooting formula and its 0.65 divisor, the exact leaf and root split of N
and P uptake, and the canopy ceiling of 30 cm are heuristics screened against
the starting-tank targets. Canopy height is limited by water depth. The uptake
study documents foliar uptake. [M16 plant survival](REALISM_M16.md)

### Literature-backed but broad range
| Parameter | Value | Unit | Range | Notes |
|-----------|-------|------|-------|-------|
| `algae_max_growth_rate_per_day` | 0.2 | per day | 0.1–0.5 | Conservative within Eppley curve predictions |
| `periphyton_max_growth_rate_per_day` | 0.35 | per day | 0.25–0.60 | Middle of 0.25 to 0.44 per day for periphyton on ash-free dry mass, noted from [Schmidt et al. 2019](https://doi.org/10.1111/1752-1688.12797) and not checked against the full text |

### Denitrification Parameters (`process/default.toml`)
These fields now load through `ProcessParamsPreset`, carry `param_meta`, and map through
scenario materialization without falling back to runtime defaults.

| Parameter | Value | Unit | Confidence | Notes |
|-----------|-------|------|------------|-------|
| `denitrification_vmax_mg_n_per_l_per_hour` | 0.1 | mg N/L/h | literature | Conservative mid-range freshwater sediment anchor for mature suboxic pore water |
| `denitrification_k_no3_mg_n_per_l` | 2.0 | mg N/L | literature | Middle-of-range Monod constant to avoid nitrate-unlimited denitrification at trace NO₃ |
| `denitrification_k_doc_mg_c_per_l` | 5.0 | mg C/L | literature | Assumes mixed aquarium DOC quality rather than acetate-like lab substrates |
| `denitrification_pore_water_mixing_factor` | 0.5 | fraction | heuristic | Geometry/flow proxy for pore-water access, not a directly measured constant |
| `denitrification_activity_maturation_days` | 60.0 | days | expert | Encodes the slower establishment of denitrifiers versus nitrifiers in new tanks |

---

## Carbonate Chemistry

### Source-water presets (`hard_shrimp.toml`, `moderate.toml`)
| Parameter | hard_shrimp | moderate | Confidence | Notes |
|-----------|-------------|----------|------------|-------|
| `dic_mg_c_per_l` | 36.0 | 20.0 | heuristic | Derived from target KH plus carbonate equilibrium preview |
| `alkalinity_meq_per_l` | 2.857 | 1.429 | heuristic | KH 8.0 / KH 4.0 respectively |
| `bicarbonate_mg_per_l` | 174.3 | 87.2 | heuristic | Explicit reservoir view: alkalinity × 61.02 |
| `calcium_mg_per_l` | 42.0 | 25.0 | expert | Mineral targets chosen to clear shrimp molt minima with explicit margin |
| `magnesium_mg_per_l` | 15.0 | 10.0 | expert | Paired with Ca to keep shrimp-safe Ca:Mg ratios |
| `chloride_mg_per_l` | 20.0 | 18.0 | heuristic | Sets the Cl:NO₂ protection baseline |

Interpretation:
- `dic_mg_c_per_l`, `alkalinity_meq_per_l`, `bicarbonate_mg_per_l`, and `chloride_mg_per_l`
  are preset heuristics. They are derived from target KH/GH bands and utility-water style
  assumptions rather than measured from a named source.
- `calcium_mg_per_l` and `magnesium_mg_per_l` are stronger expert-curated anchors. They are
  still preset defaults, but they now explicitly stand apart from the heuristic carbonate values.

### Code-resident solver and boundary constants (`crates/tank_core/src/systems/chemistry.rs`)

These coefficients stay in code rather than TOML `param_meta` because every source-water
preset shares the same carbonate solver. Canonical provenance currently lives in the
doc comments in `chemistry.rs` and in this table until a dedicated code-constant metadata
registry exists.

| Constant | Value | Confidence | Source | Notes |
|----------|-------|------------|--------|-------|
| `ROOM_CO2_PPM` | `675 ppm` | literature range, expert value | Middle of 564 ppm, the median of new Californian homes (Offermann 2009), and 783 ppm, the median of bedrooms in the second French survey of homes | The air of a lived-in room, the same day and night. Both read as excerpts, the second at second hand. See [REALISM_M28](REALISM_M28.md) |
| `DRIFTING_HALF_SATURATION_C_MG_C_PER_L` (`algae_growth.rs`) | `0.06 mg C/L` | literature range, expert value | Diaz & Maberly 2009, 2 to 12.7 µM in small algae of acid lakes | Free CO₂ at which drifting algae grow at half their rate, 5 µM. Read as an excerpt |
| `KH_CO2_25C_MOL_PER_L_ATM` | `3.4e-2 mol/(L·atm)` | literature | Stumm & Morgan 1996 | 25°C Henry-law anchor for CO₂ exchange with the air |
| `KH_TEMP_FACTOR_K` | `2400 K` | expert | First-pass van 't Hoff fit for the 15-35°C aquarium envelope | Revisit if salinity or temperature envelope expands |
| `pKa1(T)` | `3404.71/T + 0.032786*T - 14.8435` (`T` in K); `pKa1(25°C) ≈ 6.35` | literature | Harned & Davis 1943 | Full temperature correction across the current freshwater range |
| `PKA2` | `10.33` | expert | 25 °C freshwater carbonate tables | At pH 9.0, fixed pKa2 changes CO₃/HCO₃ by +25.4% at 15 °C and −16.4% at 35 °C relative to the temperature expression. See the [carbonate contract](carbonate_state_contract.md). |
| `CARBONATE_PH_MAX` | `9.0` | expert | U.S. EPA (1986), Quality Criteria for Water | Freshwater envelope ceiling. Alkalinity-preserving cache projection and signed DIC residual. |
| `respiration_dic_rate_mg_c_per_g_per_hour` | `0.01875` | expert | Oxygen default × 12/32 | Live hourly DIC source term for respiring biomass. |
| `photosynthesis_dic_rate_mg_c_per_g_per_hour` | `0.075` | expert | Oxygen default × 12/32 | Live hourly DIC sink for photosynthetic biomass with light scaling. |

### Not Yet Annotated
- `soft_acidic.toml` and `ro_like.toml` source water profiles do not yet carry `param_meta`.
  These are lower-priority because their extreme values (very low KH/GH) are less likely
  to be cited as representative defaults.

---

## Habitat / Biofilter Scaling (substrate/*.toml)

### Representative annotated presets
| Preset | Parameter | Value | Confidence | Notes |
|--------|-----------|-------|------------|-------|
| `active_planted.toml` | `colonizable_area_factor` | 0.8 | heuristic | Rooted aquasoil sits above inert gravel but below dedicated porous media for attachment area |
| `coarse_porous.toml` | `colonizable_area_factor` | 0.9 | heuristic | Highest shipped factor; directly signals this preset's role as the strongest nitrifier habitat substrate, with >1.0 still physically meaningful for pore-wall surface area beyond projected footprint |

`colonizable_area_factor` is the current load-bearing substrate scaling knob because
`footprint × colonizable_area_factor` feeds colonizable area and downstream biofilm/periphyton
capacity. Other substrate indices and nutrient-charge fields are still pending annotation.

---

## Shrimp Biology (shrimp/neocaridina_davidi.toml)

### Strong Anchors (literature)
| Parameter | Value | Unit | Source |
|-----------|-------|------|--------|
| `body_nitrogen_mg_per_g_wet_mass` | 27.6 | mg N/g | Anger 2001 (crustacean stoichiometry) |
| `body_carbon_mg_per_g_wet_mass` | 172.4 | mg C/g | Anger 2001 |
| `high_temp_repro_penalty_full_c` | 33.0 | °C | No female with eggs at 33 °C, Baliña 2018, read in excerpts |
| `no_hatch_from_c` | 32.0 | °C | All eggs lost of females that matured at 32 °C, Tropea 2015. It counts at laying ([M44](REALISM_M44.md)). Only *Neocaridina* |
| `egg_days_at_c` | 20.84, 14.62, 12.4 at 24, 28, 32 °C | days | Eggs laid at 27 °C and moved, Tropea 2015. Only *Neocaridina* |
| `juvenile_days_at_c` | 48.5, 29, 32 at 24, 28, 32 °C | days | Set so that a fed brood weighs on day 30 what those of Tropea 2015 did, 11, 28.5 and 24 mg ([M53](REALISM_M53.md)). Flat below 24 and above 32 °C. Only *Neocaridina* |

### Expert-level (well-supported but not quantitatively precise)
| Parameter | Value | Unit | Notes |
|-----------|-------|------|-------|
| `high_temp_repro_penalty_start_c` | 28.0 | °C | Widely cited hobbyist + Tropea 2015 |
| `high_temp_repro_shoulder` | 1.0 | fraction | Most females seen with eggs at 28 °C, Tropea 2015; in the wild fewer above 25 °C, Prati 2024. Only *Neocaridina*, others have a half |
| `ca_min_mg_per_l` | 20.0 | mg/L | Crustacean mineralization literature |
| `mg_min_mg_per_l` | 5.0 | mg/L | Less studied than Ca for dwarf shrimp |
| `tan_repro_threshold_mg_n_per_l` | 1.0 | mg N/L | EPA criteria + invertebrate sensitivity |
| `no2_repro_threshold_mg_n_per_l` | 0.5 | mg N/L | Precautionary; species data sparse |
| `nh3_stress_threshold_mg_n_per_l` | 0.02 | mg NH3-N/L | Conservative unionized-ammonia onset anchor; species-specific Neocaridina data remain sparse |

### Provisional (heuristic / placeholder)
| Parameter | Value | Confidence | Why provisional |
|-----------|-------|------------|-----------------|
| `low_temp_repro_ramp_width_c` | 4.0 | **placeholder** | Pure tuning parameter; no literature support |
| `temp_condition_low_divisor_c` / `temp_condition_high_divisor_c` | 10.0 / 16.4 | heuristic | Cold: a gradual taper, no measured slope. Hot: condition 0.5 at 34.2 °C, the end of the range given for the species ([M43](REALISM_M43.md)). *Caridina* has 8.0, without a source |
| `temp_condition_min_factor` | 0.2 | heuristic | Floor that keeps temperature stress from forcing condition fully to zero by itself |
| `failed_molt_mortality_scale` | 0.15 | heuristic | Maximum mortality probability of a failed molt after the days that the profile gives the stage; smaller shrimp shed more often and risk less each time. The score shortfall scales the probability. No species-specific survival curve is available at the modeled hardness. |
| `molt_stress_condition_midpoint` | 0.5 | heuristic | Model threshold that turns low condition into daily molt-stress pressure |
| `molt_stress_thermal_cap` | 0.5 | heuristic | Blend cap preventing heat alone from saturating daily molt stress |
| `tan_repro_full_suppression_mg_n_per_l` | 3.0 | heuristic | Derived from the corrected TAN onset threshold plus the legacy decline-span formula |
| `density_repro_threshold_per_l` / `density_repro_half_suppression_per_l` | 10 / 20 | **placeholder** | Grown *Neocaridina* a liter, by mass, from which crowding caps the readiness to lay, and at which the cap is one half. The lowest of all factors counts, so this does not halve the clutches. No source is written. Females had eggs at 2.5, 5 and 10 a liter, without a share (Vazquez 2017, read in full); at 10 the mean shrimp weighed 36 to 48 mg after 60 to 90 days, so the stock weighed as much as 3 to 4 grown ones a liter. [What ends births in a crowd is open](REALISM_M45.md#what-is-left) |
| `hatchling_loss_cm2_per_day` | 8 | **placeholder** | cm² that a grown shrimp of 120 mg clears of hatchlings in a night, by the square of the length for others. An estimate from two facts of one keeper's tank, its mix of sizes and its number of shrimp. No study of *Neocaridina* tells of such a loss ([M50](REALISM_M50.md#hatchlings-lost-in-a-crowd)) |
| `no2_repro_full_suppression_mg_n_per_l` | 1.5 | heuristic | Derived from the corrected NO₂ onset threshold plus the legacy decline-span formula |
| `chloride_protection_factor` | 0.5 | heuristic | Mechanism well-established in fish; transfer to Neocaridina is medium-confidence |
| `nh3_stress_response_scale` | 2.0 | heuristic | Converts NH3 excess into hourly stress; curve-shape calibration, not a toxicology datum |
| `molt_stress_mineral_*_weight` | 0.5/0.3/0.2 | heuristic | Calibration weights, not derived from data |

---

The packaged intake target is 0.0055 g of periphyton-equivalent biomass per
adult feeding unit per day, down from 0.010 g. The heuristic sensitivity range
is 0.0044–0.0066 g. This sets the existing food routing demand relative to the
available periphyton and fine detritus. Other species multiply it by their
relative adult mass to the power 0.72 (Glazier 2005, doi:10.1017/S1464793105006834:
0.718 ± 0.056 across 29 decapods).

Shrimp eat by the body they have ([M27](REALISM_M27.md)) and grow on after they mature ([M29](REALISM_M29.md)). Each profile gives the days of both young stages. For Neocaridina
they are 36 and 24, together 60 (range 45–90); until M27 they were 18 and 12.

| Constant in `types/growing.rs` | Value | Range | Status | Basis |
|---|---:|---|---|---|
| `GROWTH_EFFICIENCY` | 0.75 | | literature | Wieser (1994), partial efficiency of growth in animals |
| `MOLT_SPREAD` | 0.15 | 0.13–0.21 | literature | Spread of the days between molts in *Crangon crangon* and *Palaemon argentinus*, read in excerpts |
| `SHELL_SHARE` | 0.03 | 0.01–0.08 | choice | Of the body that the store can build. Krill sheds 1.1–2.3% of its N and C, *Metapenaeus dobsoni* 7.9% of its dry mass, read in excerpts |
| `SHELL_HALF_DAYS` | 7 | 4–14 | choice | Shells of midge larvae and of a mantis shrimp, read in excerpts |
| `WEIGHT_KEEPING` | 0.3 | 0.2–0.5 | choice | Lets a hatchling without food last about ten days. Pantaleão et al. (2015): half are past saving after 9 to 16 |
| `BODY_TO_BURN` | 0.5 | 0.4–0.6 | choice | |
| `DAYS_OF_HUNGER` in `systems/shrimp.rs` | 3 | | choice | Food on every other day counts like half of it every day |
| `DEADLY_CONDITION` in `systems/shrimp.rs` | 0.5 | | choice | The condition from which it killed before. Hunger alone stops there, since it has its own chance to kill |
| `FEMALES` | 0.5 | | choice | An even sex ratio, as before |
| Power of the mass by which found food is shared | 1 | 0.85–1.06 | choice within a literature range | Pawar, Dell and Savage (2012): ground searched on a surface and in the open. No study within a colony was found, and [the waves of a colony](REALISM_M32.md#the-waves) come from it. All reach the same film: [places that only the young reach](REALISM_M32.md#places-that-only-the-young-reach) were measured and changed little. At 0.85 two of three in sight are young, [measured in M45](REALISM_M45.md) |
| `DEATH_POWER` | 0.43 | 0.29–0.43 | literature proxy | Lorenzen (1996): fish in ponds, cages and tanks; 0.29 in nature. One line for species of all sizes, through a grown *Neocaridina*. It holds for hatchlings. A full-grown shrimp has the chance of its profile, and [between them](REALISM_M32.md#the-cardinals) the power follows from both ends, 0.66 for a Cardinal |
| `OLD_DAYS` | 230 | | choice | With it half of the well kept that mature reach 10.5 months and one in six 15. Mitsugi and Suzuki (2018): 10 to 15 months in a river |
| `BOUGHT_DAYS` | 90 | | choice | A shrimp from the shop is five months old |
| `MATURE_SHRIMP_BIOMASS_G` in `types/budget.rs` | 0.05 g | | literature | Tropea et al. (2015): *N. davidi* has ovaries from about 40 mg, and the lightest bought females that hatched young had about 53. Those raised there had eggs from 60 ([M57](REALISM_M57.md#a-mark-of-60-mg)). *Caridina* have the same share, 5/12 of the adult, without a source of their own |
| `SUB_ADULT_SHRIMP_BIOMASS_G` | 0.024 g | | choice | A fifth of the adult, 0.58 of its length |

The [film on the water](REALISM_M30.md) has its constants in `systems/surface_film.rs`, and shrimp reach it by one in `systems/shrimp.rs`. It takes up organics with
the rates of the decomposers above. No figure for its growth in an aquarium was found, and none was fitted.

| Constant | Value | Range | Status | Basis |
|---|---:|---|---|---|
| `ARRIVAL_M_PER_HOUR` | 0.01 m/h | 0.003–0.02 | choice | Oxygen crosses still water at 0.01 to 0.02, larger molecules are slower |
| `TORN_PER_HOUR` | 1/12 | 1/24–1/2 | choice | Keepers' guides: clear overnight or within hours |
| `HOURS_TO_HOLD` | 24 h | 6–72 | choice | |
| `RIPPLED_CM_PER_S` | 15 cm/s | | choice | 3% of a wind of 5 m/s. Films on Lake Geneva turn patchy above 1.5 m/s |
| `OUTFLOW_PIPE_CM` | 1.2 cm | 0.9–1.6 | choice within a range | Pipes of filters for 10 to 100 L |
| `AIR_CM_PER_S` | 20 cm/s | 10–30 | choice | |
| `CLOGGED_FLOW` | 0.15 | | choice | |
| `HANGING_REACH` | 0.16 | 0.05–0.45 | choice | Keepers see it now and then. No study was found |

New recruits begin at 0.0002 g wet body mass, with an observed mean of
0.00015–0.00020 g across the two experiments. Subsequent stage transitions
draw the remaining mass from reserves. Direct heat stress accumulates above
30 °C at 0.0015 per degree cubed per day (heuristic range 0.0012–0.0018),
for every species: [no source gives an onset](REALISM_M44.md#amano-shrimp-at-32-c)
for one of them.
With only baseline and direct heat mortality, the model predicts about 95.5%
adult survival over 12 days at 32 °C. Tropea and colleagues reported 95.4%
survival pooled across incubation treatments, with similar survival at each
temperature. Their 32 °C growth arm lost second-generation broods. The condition
curve, which takes over near 33.6 °C, and the end of hatching at 32 °C are
separate from it ([M43](REALISM_M43.md)).
[Tropea, Stumpf and López Greco (2015)](https://doi.org/10.1371/journal.pone.0119468).

## Caridina profiles and active soil (M18)

The shared [Caridina data](../crates/tank_data/data/shrimp/caridina.toml)
records the source and evidence standing for each profile. Lab observations
establish salt-dependent larval development. Care bands combine habitat and
aquarium husbandry evidence. Adult masses follow from drawn body lengths by one
cubic rule anchored on Neocaridina. That rule, chronic pH/KH stress responses
and a two-day freshwater larval lifetime are heuristic. The [species table
and sensitivity results](REALISM_M18.md) identify the borrowed profiles
and distinguish fixed model inputs from the observations that anchor them.

`active_planted.exchange_acidity_meq_per_l` is a heuristic acid-form share
of exchange capacity. It defaults to 48 meq per bulk litre of fresh soil.
`shrimp_params.instability_ph_swing` is the daily pH change that counts as full
instability. It moved from 0.5 to 1.0 pH, range 0.5–2.0, because planted tanks
with CO₂ swing by up to one unit a day without harm to shrimp.
The two new source waters carry synthetic ion compositions and DIC. Commercial
GH-only bee salts and a Sulawesi remineralizer anchor their hardness targets.
The Sulawesi Tank stands on `inert_gravel`, as most guides for its shrimp ask. The choice is heuristic, for the guides were read as excerpts.
See [REALISM_M33](REALISM_M33.md#the-bed-of-the-sulawesi-tank).

## Parameters Not Yet Annotated

The following parameter families still need additional `param_meta` coverage and remain
candidates for future annotation beads:

- **Substrate presets** (`inert_sand`, `inert_gravel`, plus non-`colonizable_area_factor`
  fields in `active_planted` / `coarse_porous`): detritus trapping indices, nutrient charges,
  and secondary habitat modifiers
- **Plant presets** (fast_stem, root_rosette): growth_rate_index, uptake bias weights
- **Remaining source water** (soft_acidic, ro_like): full chemistry profiles
- **Process routing fractions**: shrimp/microfauna assimilation, respiration, excretion splits
- **Process thermal transport**: k_surface_w_per_m2_k, k_wall_w_per_m2_k

---

## How to Use This Summary

1. **Before making a scientific claim**: check that the parameter's confidence is `literature`.
   If it's `heuristic` or `placeholder`, the claim needs qualification.
2. **Before tuning a parameter**: check its `valid_range` in the TOML `param_meta`. For
   code-resident constants such as the carbonate solver coefficients, check the doc comments
   in `crates/tank_core/src/systems/chemistry.rs` and the table above instead.
3. **When adding new parameters**: add a `[param_meta.name]` entry in the same TOML file.
   Use the `ConfidenceLevel` enum: `literature`, `expert`, `heuristic`, or `placeholder`.
4. **When a parameter graduates**: update its `confidence` and `source` fields in the TOML.
   Update this summary doc if it was listed as provisional.

## Macrophyte carbon composition

A modeled gram of plant biomass represents a gram of dry tissue. W3b uses a
representative **18 mol C per mol N** within the 15–30 design band. The code
uses the mass ratio (N:C = 14.007 / (18 \times 12.011)), about 0.06479 mg N/mg C.
At 28 mg N/g and 4 mg P/g, C is about 432.18 mg/g and the three elements total
about 464.18 mg/g. These are the most that tissue holds. Where they are scarce it thins to the least below, and its carbon stays. This bulk
composition is provisional across species, plant parts, and nutrient supply.
Duarte's cross-species survey is the composition anchor.
[Duarte (1992)](https://doi.org/10.4319/lo.1992.37.4.0882)

| Constant | Value | Range | Status | Basis |
|---|---:|---|---|---|
| `LEAST_PLANT_TISSUE`, N | 10 mg/g | 7–13 | literature | PCLake 6.13.16, `cNDVegMin` of submerged plants, code and parameters read in full. Upper end: Gerloff and Krombholz (1966), read as an excerpt |
| `LEAST_PLANT_TISSUE`, P | 0.8 mg/g | 0.5–1.3 | literature | The same, `cPDVegMin` |

Growth by the tissue has the form of PCLake too. See [REALISM_M33](REALISM_M33.md#the-term).

## Phosphorus composition and scope

| Parameter | Default | Basis and confidence | Source and assumption |
|---|---:|---|---|
| `feed_phosphorus_mg_per_g` | 13.8 | mg P/modeled feed gram, heuristic | National Research Council (2011), *Nutrient Requirements of Fish and Shrimp*, supports percent-level total P in formulated feed. This value preserves the legacy default feed P input by mass. |
| `body_phosphorus_mg_per_g_wet_mass` | 2.0 | mg P/wet shrimp gram, heuristic | Vrede, Andersen & Hessen (1999), *Limnology and Oceanography* 44:225–229, is a cross-taxon freshwater crustacean proxy. It applies 1% dry-mass P and a provisional 20% dry fraction. |
| `MICROBE_P_MG_PER_G_BIOMASS` | 7.4 | mg P/modeled microbial gram, heuristic | Cleveland & Liptzin (2007), *Biogeochemistry* 85:235–252, gives a soil microbial C:P proxy of about 60 mol/mol. This uses about 172.4 mg C per modeled gram. |
| `PLANT_P_MG_PER_G_BIOMASS` | 4.0 | mg P/dry plant gram, heuristic | Existing plant uptake composition carried through from the W1b implementation spec. |
| `ALGAE_P_MG_PER_G_BIOMASS` | 5.0 | mg P/modeled algae gram, heuristic | Existing algae uptake composition carried through from the W1b implementation spec. |

Water phosphate remains elemental mg P and participates in uptake, recycling
and water-change export. Potassium is an explicit major-ion pool and
source-water input. The N/C/P guard verifies material routing, and oxygen
has a separate gross-flux balance. Composition and uptake estimates remain
provisional even when those balances close.

## Reaeration integration

The existing base and boost rates are heuristic (h⁻¹). The one-hour
exchange fraction is now the integrated first-order deficit law, bounded
by 0 and 1. No rate has been fitted. See the [M5 evidence](REALISM_M5.md).

## Nitrogen integration

Four equal substeps per hour (fixed 0.25 h each) are a numerical choice
based on the [cycling refinement](REALISM_M5.md#nitrogen-turnover).
This adds no biological parameters. Trapping-adjusted leaching and
dissolution are hourly fractions in [0, 1]. Kinetic rates retain their
existing per-hour units.

## Empirical comparison

The original [empirical tests](EMPIRICAL_DATA.md) use the stock parameters.
The unknown feed and fish-waste loading in the aquarium and incomplete
oxygen-transfer and demand inputs in the RAS preclude attributing the
reported errors to individual rates. Neither case updates parameter
provenance or validates a deferred M5 mechanism.

The [nitrogen start-up grid](experiments/nitrogen-startup.md) selected
an AOB maximum of 300 mg N/g/h and NOB nitrite K of 0.2 mg N/L on
McKnight aquaria 1 and 2. The linked comammox maximum was therefore
120 mg N/g/h. The [diagnosis](NITROGEN_STARTUP.md) records the sources
and bounds. These trial values increased all three held-out MAEs.
The shipped defaults remain 250 mg N/g/h, 0.5 mg N/L and a comammox
fraction of 0.4 (100 mg N/g/h). No new parameter enters saves.

A second grid varies the AOB and NOB maximum rates and yields and the NOB
nitrite K together with buffered CO₂ exchange. Its AOB yields follow the
0.14 ± 0.02 g VSS/g N measured by
[Blackburne et al. (2007)](https://doi.org/10.2175/106143007X212139) in an
enriched *Nitrosomonas* culture. The [diagnosis](NITROGEN_STARTUP.md#joint-recalibration)
lists every bound with its source, and the
[protocol](experiments/nitrogen-startup-evaluation.md#2026-12-23-joint-recalibration-protocol)
fixes the selection rule. No grid point passed routine care with that exchange,
so the shipped values above are unchanged.

## M9 deferred biological mechanisms

All 13 parameters added in Stage M9 carry explicit `[param_meta.*]` blocks in
their TOML presets (`process/default.toml`, `shrimp/neocaridina_davidi.toml`,
and `substrate/active_planted.toml`). Mechanisms and timescales are anchored in
primary literature (see [REALISM_M9.md](REALISM_M9.md)); all scalar
coefficients below are explicitly marked `heuristic`.

| Parameter | Default | Unit | Engine bounds | Confidence | Primary context |
|---|---:|---|---|---|---|
| `plant_bicarbonate_efficiency_fast_stem` | 0.25 | fraction | `[0, 1]` | heuristic | Iversen et al. (2019), *Science* 366:878–881; Maberly & Madsen (2002) |
| `plant_bicarbonate_efficiency_root_rosette` | 0.04 | fraction | `[0, 1]` | heuristic | Iversen et al. (2019), *Science* 366:878–881; Maberly & Madsen (2002) |
| `osmotic_acclimation_tau_days` | 4.0 | days | `[0.1, 365]` | heuristic | Freire, Onken & McNamara (2008); Augusto et al. (2007) |
| `osmotic_shock_gh_scale_d` | 2.5 | °dGH | `[0.01, 100]` | heuristic | Prati et al. (2026); Freire et al. (2008) |
| `osmotic_shock_kh_scale_d` | 2.0 | °dKH | `[0.01, 100]` | heuristic | Prati et al. (2026); Freire et al. (2008) |
| `osmotic_shock_tds_scale_mg_per_l` | 120.0 | mg/L | `[1, 10000]` | heuristic | Prati et al. (2026); Freire et al. (2008) |
| `osmotic_shock_deadband` | 0.15 | fraction | `[0, 0.95]` | heuristic | Acute osmotic deadband heuristic |
| `osmotic_stress_response_scale` | 0.8 | 1/day | `[0, 10]` | heuristic | Acute osmotic stress-to-condition coupling |
| `osmotic_molt_risk_weight` | 0.6 | multiplier | `[0, 1]` | heuristic | Acute osmotic shock-to-molt-failure coupling |
| `substrate_cec_exchange_rate_per_hour` | 0.004 | 1/h | `[0, 0.5]` | heuristic | ~10.4-day aquasoil leaching / CEC equilibration timescale |
| `substrate_cec_nh4_partition_l_per_l` | 2.5 | L/L | `[0, 50]` | heuristic | Rosenfeld (1979), *Limnol. Oceanogr.* 24:356–364; Okamura & Wada (1984) |
| `substrate_cec_max_mg_n_per_l` | 200.0 | mg N/L | `[0, 5000]` | heuristic | Okamura & Wada (1984), *J. Soil Sci.* 35:387–396 |
| `exchangeable_ammonia_mg_n_total` (`active_planted`) | 30.0 | mg N | `[0, 1e15]` | heuristic | Finite startup leachable NH₄⁺ pool on fresh active aquasoil |
