# Realism in M5

## Which changes matter to a keeper?

Two numerical errors affect decisions about aeration and cycling. Both can
be measured with existing inputs. The biological candidates need observations
that distinguish competing explanations for the same tank readings.

Scores run from 1 (low) to 3 (high). S measures sensitivity in these runs,
E strength of evidence for a specific correction, V value to a keeper,
C implementation cost and R risk to validated behavior. A question mark
means the available controls cannot isolate even a useful proxy. Rank puts
a reproducible fault and an identifiable correction first. A strong proxy
alone cannot establish a missing mechanism.

| Rank and candidate | S | E | V | C | R | Decision and evidence |
|---|---|---|---|---|---|---|
| 1. Rapid O₂ transfer | 3 | 3 | 3 | 1 | 2 | Fix. A known analytical solution [1] separates aerators that the hourly cap treats identically. |
| 2. Within-hour nitrogen cascade | 3 | 3 | 3 | 2 | 2 | Fix. Refining only nitrogen shifts the first downward crossing of the nitrite threshold. |
| 3. Rapid CO₂ transfer | 2 | 2 | 3 | 2 | 3 | Stop. A trial with the molecular deficit closed exponentially loses a passing calibration field. Buffering changes the free fraction during exchange. |
| 4. Free CO₂ versus bicarbonate uptake | 3 | 2 | 3 | 2 | 3 | Wait. Plant carbon use varies by community [2]. Final plants span 5.81–9.40 g across RO-like and hard water. Both ionic composition and DIC vary. No source found to assign uptake rates to these two guilds. |
| 5. Carbonate activity and organic acids | 3 | 1 | 3 | 3 | 3 | Wait. The same waters span pH ranges 1.873 and 1.284. No source found quantifying the error for these ion mixtures or the titratable fraction of DOC. |
| 6. Algae guilds | 2 | 1 | 2 | 2 | 2 | Wait. Increasing suspended growth 10% adds 0.00475 g final algae versus 0.000087 g for attached growth. Existing habitats already differ. No source found for additional guild-specific kinetics here. |
| 7. Substrate CEC and aquasoil ammonia | 2 | 1 | 3 | 3 | 3 | Wait. Sand versus active bed gives 0.0303 versus 0.0348 mg N/L peak TAN. No source found for exchange and release curves for the modeled bed. A charged reservoir needs counterions. |
| 8. Shrimp osmotic shock and acclimation | 1 | 2 | 3 | 3 | 3 | Wait. Increasing weekly replacement from 20% to 50% changes mean survival from 0.943 to 0.936 with matching source. [3] tests salinity and temperature. No source found for freshwater step size and recovery independent of current instability stress. |
| 9. Fe/K co-limitation | ? | 1 | 2 | 3 | 3 | Wait. Fast-stem growth +10% reduces algae by 0.0113 g, but growth has many drivers. No source found for guild quotas paired with feed, bed and water supply. K is an ion inventory and Fe has no ledger. |
| 10. Microfauna routing | ? | 1 | 2 | 2 | 2 | Wait. Periphyton production changes food supply but cannot identify reserve turnover. No source found for maintenance or loss rates per population index. Current elemental ledgers close. |
| 11. More species | ? | 1 | 2 | 3 | 3 | Wait. Single-guild plant setups finish at 5.71 and 3.64 g with different starting stocks. No source found for a complete species parameter set and independent validation. |
| 12. Spatial dynamics | 1 | 1 | 2 | 3 | 3 | Wait. Filter flow 50 versus 500 L/h shifts peak nitrite from 0.1208 to 0.1195 mg N/L. No source found demonstrating unresolved gradients for this geometry. |

The 10% contrasts use the original [sensitivity manifest](../experiments/sensitivity.toml).
The other rows use the [proxy manifest](../experiments/realism-proxies.toml)
with the pre-M5 runner on revision `8c78f4a`. To reproduce that ranking, run
the manifest by absolute path from a checkout of that revision, using the
[release runner command](EXPERIMENTS.md). The [shipped proxy report](experiments/realism-proxies.md)
uses the current engine. The study uses medium_planted, seeds 42, 7 and
1001, ten adults, 60 days, daily 0.02 g from hour zero, weekly source changes
from hour 168 and daily samples. It varies one setting at a time and averages
over seeds. The single plant selections
are fast stems and root rosettes respectively. Matching water changes test
the existing care response and say little about a sudden salinity mismatch.
Increasing stress mortality 10% in the original sensitivity study changed
mean survival by just −0.00065.

### Primary evidence

1. K. K. Al-Ahmady (2006). [Analysis of Oxygen Transfer Performance on
   Sub-surface Aeration Systems](https://doi.org/10.3390/ijerph2006030037).
   International Journal of Environmental Research and Public Health 3,
   301–308. The deficit equation supports the transfer law. The experimental
   geometry and measured coefficients do not calibrate these presets.
2. L. L. Iversen, A. Winkel, L. Baastrup-Spohr et al. (2019).
   [Catchment properties and the photosynthetic trait composition of freshwater plant communities](https://doi.org/10.1126/science.aay5945).
   Science 366, 878–881.
3. S. Prati, P. Valade, L. Faivre, A. Jabłońska, R. Maciaszek, C. A. Miyai,
   A. M. O. M. Lima and S. Jaquemet (2026).
   [Thermal and salinity tolerance of feral and pet-traded cherry shrimp Neocaridina davidi (Bouvier, 1904)](https://doi.org/10.1016/j.jtherbio.2026.104582).
   Journal of Thermal Biology, 104582.

## Timestep check before changing the engine

On `8c78f4a` the hour starts with ordered, instantaneous actions. Ambient
heat exchange is exponential with a discrete thermostat and a capped energy
increment. Light is the exact overlap with the photoperiod. The original
kinetic block then runs once per hour, in this order.

1. Transfer fractions of particles and detritus, then step decomposers,
   AOB, comammox, NOB and denitrification explicitly in sequence. Growth,
   decay, substrates, O₂ and charge are limited by available pools.
2. Step plant and algae growth explicitly in proportion to the lit dose,
   sharing the current molecular CO₂ allowance. Turnover and health update
   at day end.
3. Apply explicit respiratory and light fluxes plus capped Euler gas
   exchange to DIC and O₂. Carbonate speciation uses an algebraic solve
   with boundary projections. Recompute substrate penetration at steady state.

Shrimp stress samples hourly endpoints. Events, clocks, habitat refresh,
daily grazing, reserves, molt, breeding, stage transfers, mortality, filter
clogging, maturity and denitrifier activity retain their discrete schedules.

For the refinement, repeat steps 1–3 twice or four times between the same
hour boundaries in a scratch build. For N repetitions scale each microbial
maximum and decay rate, lit dose, respiratory and light flux by 1/N.
Use `1 − (1 − f)^(1/N)` for each hourly particle fraction after trapping,
and `min(k/N, 1)` for gas transfer. Recompute available pools, carbonate
and substrate each time. Apply day-end losses only on the last repetition.
Keep the hourly thermal forcing, observations, actions and random draws
on their original clocks. These coupled-block runs are historical. The
repository does not include that probe or its results files. Run the release calibration and each manifest
with unchanged seeds. All three resolutions gave 6 pass, 2 marginal, 0 fail.
The refined builds moved VS08 week two TAN into the marginal band.

| Calibration reading | 60 min | 30 min | 15 min |
|---|---:|---:|---:|
| VS01 week 8 nitrate, mg N/L | 17.273 | 17.306 | 17.331 |
| VS02 passive DO, mg/L | 0.22 | 0.10 | 0.04 |
| VS03 pH swing | 1.385 | 1.387 | 1.388 |
| VS04 pH gap | 1.400 | 1.400 | 1.400 |
| VS05 cool shrimp / cycles | 260 / 10 | 235 / 9 | 235 / 9 |
| VS06 algae, g | 5.534 | 5.534 | 5.534 |
| VS07 N₂ export, mg N | 99.72 | 101.60 | 102.53 |
| VS08 final TAN, mg N/L | 123.14 | 123.08 | 123.04 |

Maximum absolute paired differences across configurations and seeds follow.
The last study also tests the new aerator contrast on the original engine.

| Study (runs) | Reading | 60 to 30 min | 30 to 15 min |
|---|---|---:|---:|
| Cycling (48) | TAN peak, mg N/L | 0.00324 | 0.00136 |
| | Nitrite peak, mg N/L | 0.0622 | 0.0302 |
| | First clearance, days | 49 | 6.25 |
| | End nitrate, mg N/L | 0.110 | 0.0234 |
| | End alkalinity, meq/L | 0.00840 | 0.00145 |
| Husbandry (30) | Nitrate exposure, mg N·day/L | 42.27 | 56.28 |
| | Nitrite exposure, mg N·day/L | 0.243 | 0.401 |
| | Minimum DO, mg/L | 0.0341 | 0.0501 |
| | pH range | 0.162 | 0.00225 |
| | Survival fraction / adults | 0.0258 / 3 | 0.0280 / 2 |
| Replay (1) | Nitrite peak, mg N/L | 0.00363 | 0.00424 |
| | Survival fraction | 0 | 0 |
| | Budget maximum, mg | 2.91e−13 | 1.69e−13 |
| Sensitivity (105) | Algae, g | 0.0773 | 0.1974 |
| | Nitrite peak, mg N/L | 0.00503 | 0.00639 |
| | Survival fraction | 0.0507 | 0.0291 |
| Reaeration (12) | Minimum DO, mg/L | 0.0398 | 0.0199 |
| | TAN peak, mg N/L | 0.0180 | 0.00655 |
| | Budget maximum, mg | 1.95e−13 | 1.64e−13 |

Refinement reduces cycling peak differences. It does not establish uniform
convergence. In particular, resolving fresh molecular CO₂ after each growth
step changes access to buffered carbon, and a single clutch changes the
population discontinuously. Treat multi-month exposures, algae and counts
as timestep-sensitive. Repeating the entire block would also change the
hourly carbon allowance and lose a passing calibration field.

## Changes and limits

### Oxygen exchange

For fixed temperature and transfer rate k in h⁻¹, the deficit obeys
`d(Csat − C)/dt = −k(Csat − C)` [1]. Replace the capped fraction with
`−expm1(−k Δt)` for Δt = 1 h. At 1/h this closes 63.21% of the gap.
Two half-hour exchanges give the same result analytically. The same
signed mass enters the gross O₂ budget. Background metabolism and
nitrification remain separate steps.

The [three-day challenge](experiments/reaeration.md) warms a fed nano
tank. Boosts of 0.7 and 1.0/h both gave 6.6901 mg/L mean minimum DO.
Changing only O₂ gives 6.6456 and 6.6652 mg/L. Coefficients are still
heuristic. This test isolates numerical discrimination, with no claim
of measured pump performance.

CO₂ remains a capped Euler flux. Simply applying the same exponential
to the molecular pool moves VS08 week two TAN from 9.523 to 8.458 mg N/L
and changes its rating to marginal. Including continuous background
fluxes in both gas solutions gives 8.526, also marginal. Both trials
were rejected. [M11](REALISM_M11.md) compares a buffered reference for gas
exchange during speciation. The [calibration comparison](experiments/calibration-m5.md)
lists every changed checkpoint and the pathways involved.

### Nitrogen turnover

Repeat leaching through denitrification four times per hour. The fraction
rule above keeps hourly transfer from an existing particle pool unchanged.
Fresh fines can dissolve only in the remaining steps, and newly dissolved
material can enter the next reaction. Microbial rates now see intermediate
substrate, biomass, buffer and oxygen levels. The hourly trace sums the
actual fluxes. Temperature, pH and habitat exposures remain fixed within
this block. No rates, save fields, RNG schedules or action times changed.

In [cycling](experiments/biofilter-cycling.md) configuration 0, seed 42,
the first downward crossing of 0.1 mg N/L shifts from day 7.04 with one
nitrogen step to day 56.04 with four or eight. The readings below bracket
the 15% water changes at hours 168 and 1344. The post-change reading also
includes the ensuing hour of reactions.

| Nitrogen steps | Hour 168 | Hour 169 | Hour 1344 | Hour 1345 |
|---:|---:|---:|---:|---:|
| 1 | 0.101575 | 0.088115 | 0.104443 | 0.090491 |
| 4 | 0.098391 | 0.085367 | 0.110229 | 0.095275 |
| 8 | 0.097860 | 0.084909 | 0.111177 | 0.096061 |

Concentrations are in mg N/L. Nitrite rises above 0.1 again after day 56.04
in both refined runs. The runner records the first downward crossing.
The five-to-nine-week window checked that crossing under this schedule
across all 48 runs. It is a regression check for the modeled response
to weekly care. [Since M24](REALISM_M24.md#clearance) the metric counts from the
highest nitrite and reads the fall below 0.2, in a window of 35 to 55 days.

To reproduce the comparison, copy [the cycling manifest](../experiments/biofilter-cycling.toml)
for each of 1, 4 and 8 substeps. Set `nitrogen_substeps` at the top level
and `sample_every_hours = 1`. Remove only the expected range from
`nitrite_clearance_day` so the one-step crossing is reported without
failing the regression window. Run each copy in release mode into its
own empty output directory. Read the hourly samples above from
`timeseries/0000-seed-42.csv`. Since M24 `nitrite_clearance_day` no longer holds the first crossing of 0.1:
take it from the hourly samples of each run. Pair rows in `results.json` by
configuration and seed and take the absolute difference of each metric.

With oxygen fixed, the mean absolute shift in the first crossing across
those pairs falls from 7.96 days (one versus four nitrogen steps) to 0.33
(four versus eight). The latter comparison still shifts by up to 5 days
near a weekly change. Maximum peak nitrite differences fall from 0.03235
to 0.00539 mg N/L.
Four steps capture the early crossing correction at half the reaction
work of eight. The full tank still uses hourly gas and producer updates.
The final warm-tank minimum DO means at the two higher boosts are 6.6417
and 6.6657 mg/L.

Across all 196 runs the worst absolute hourly residual falls from
5.1883e−12 to 5.0775e−12 mg. Individual maxima move at roundoff scale.

| Mass, mg | Original | Oxygen only | Both changes |
|---|---:|---:|---:|
| N | 9.095e−13 | 9.095e−13 | 1.137e−12 |
| C | 5.188e−12 | 5.057e−12 | 5.077e−12 |
| P | 8.527e−14 | 7.105e−14 | 8.527e−14 |
| O₂ | 1.616e−13 | 1.528e−13 | 2.771e−13 |
| O₂ floor debt | 0 | 0 | 0 |

The 1e−6 mg guard and charge stoichiometry are unchanged. The alkalinity
tests reconcile net oxidation and assimilation over the hour. Denitrification
tests check equal starting inventories, conservation including exported N₂,
greater N₂ export from the active bed and lower final nitrate mass. These
checks establish lower retained nitrogen without a separate comparison. Other fixture updates compound decay and staged leaching, match
biomass per liter as DOC depletes, compare a zero exchange against a
simultaneous control and isolate light, carbonate and nitrite oxidation
from same-hour ammonification. Calibration bounds and tolerances stay fixed.
