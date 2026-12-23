# Nitrogen start-up diagnosis

## Why the M6 aquarium peaks early

In the M6 mapping (`d004592d996a3c277d631bc86aa4dc93f36ccf09`),
the simulation of aquarium 3 starts with
active ammonia oxidation. McKnight et al. [1] first detected comammox
and bacterial ammonia oxidizer genes on the sampled filter media at
week 6 in that tank. Their other tanks had comammox signals by week 1
or earlier. Gene detection measures neither activity nor biomass in
grams. It does give a reason to doubt one common inoculum and lag.

The [observations and M6 predictions](experiments/empirical-comparison.md)
show TAN already declining between days 8 and 15 in the simulation,
while measured TAN rises from 0.11 to 0.83 mg N/L. By day 36 the
simulation has accumulated 3.359 mg N/L nitrite. By day 50 it has
converted most of that pool to nitrate, just when the first numeric
nitrite observation appears. The initial biomass and the growth and
resource limits below shape the simulated sequence.

1. **The initial oxidation capacity is asymmetric.** In grams of modeled
   active biomass, `tank_scenarios::cycling_fixture_pair` starts unseeded
   AOB, nitrite oxidizers (NOB) and comammox at 0.001, 0.0004 and 0.0001.
   Seeded values are 0.020, 0.015 and 0.005. Decomposers start at 0.1 g
   in both. The M6 mapping takes the unseeded fixture even though the
   keeper added Cycle. It resizes the geometry after construction.
   Ordinary preset starts can scale the inoculum with footprint, media
   override and a scenario multiplier. These paths need different
   interpretations of a “new” filter.
2. **The lag emerges from growth.** Each quarter hour AOB take TAN,
   comammox take remaining TAN directly to nitrate and NOB take nitrite,
   followed by denitrification. For each guild the rate contains
   Vmax × biomass × S/(K+S), with S in mg N/L. The
   [process pack](../crates/tank_data/data/process/default.toml)
   and [nitrogen cycle](../crates/tank_core/src/systems/nitrogen_cycle.rs)
   give the following engineering assumptions.

   | Guild | Vmax (mg N/g/h) | K (mg N/L) | Initial ceiling (mg N/h) | Yield (g/mg N) | Decay (/h) | Vmax × yield − decay (/h) |
   |---|---:|---:|---:|---:|---:|---:|
   | AOB | 250 | 1 | 0.250 | 0.00018 | 0.00065 | 0.04435 |
   | Comammox | 100 | 0.2 | 0.010 | 0.00010 | 0.001 | 0.009 |
   | NOB | 70 | 0.5 | 0.028 | 0.00015 | 0.00065 | 0.00985 |

   Those are ceilings before environmental and resource limits. At
   0.17 mg N/L TAN the two ammonia rates before those limits are about
   0.0363 and 0.0046 mg N/h. Comammox accounts for roughly 11% despite
   its greater affinity. Its Vmax is 40% of AOB Vmax. The simplified
   bypass cannot capture transient intermediate release or separate
   archaeal activity. Kits et al. [2] support the high-affinity,
   low-maximum-rate direction in one isolate. Neither the fraction nor
   the absolute rates are isolate measurements. NOB initially lack
   substrate and then grow more slowly than saturated AOB. Nitrite
   saturates the NOB response without inhibiting it. Inhibition would
   further retard removal. There is no explicit immigration or lag timer.
3. **Under the fixed proxy settings, oxidation starts within days.** Growth
   of nitrifiers scales with free capacity. The capacity uses 0.00025 g/cm² times
   area weighted by oxygen and flow exposure across habitats, including
   2,000 cm² of filter media and the 2,304 cm² gravel layer before
   exposure adjustments. Maturity reports occupancy. The direct flow
   multiplier is already capped at one at 568 L/h in 75.7 L. Clogging,
   oxygen limitation, pH, available alkalinity and growth nutrients
   can still constrain turnover. All guilds share the same temperature
   multiplier exp(−(T−28)²/200), about 0.923 at 24 °C, 0.882 at 23 °C
   and 0.995 at 27 °C. This smooth response also affects decomposition.
   This describes the fixed proxy and its multipliers only. Area and
   temperature were not varied separately here, and nothing bounds the
   effective media area in the real tanks.

## Unknown input load

By the [routing contract](MASS_FLOW.md), 0.1 g/d at N:C 0.16 adds
13.79 mg N/d, or 0.182 mg N/L/d. In 85 days that is 15.49 mg N/L
before retention and export. The final nitrate excess alone is
8.352 mg N/L. Faster NOB can advance nitrate appearance but cannot
dispose of that load. Coarse feed leaches at an hourly fraction of
0.12 reduced by trapping, then fine detritus dissolves at 0.08/h.
Decomposers process DOC and proportional DON, retaining growth N and
releasing the rest as TAN. Decay recycles dissolved organics.
This omits direct fish excretion and fish growth. The modeled N+C gram
is not a measured dry ration. The actual ration, changing fish load,
plant uptake, microbial inoculum, water exchanges, conditioning,
media surface and starting buffer are poorly constrained [1].
A late nitrate drop could reflect exchange or sampling error. Inferring
a unique bacterial growth rate from these curves would confound those
inputs with the biology.

## Evidence for a bounded test

Nowka et al. [3] reported mean nitrite half-saturation values of 9–27 µM for
*Nitrospira*, equivalent to 0.126–0.378 mg N/L using 14.007 mg/mmol N.
Other genera in the same study had lower affinities. Testing 0.2 and
0.35 alongside the mixed-guild 0.5 asks whether faster low-concentration
removal helps. Culture kinetics are an extrapolation to mixed biofilms.
For ammonia oxidation, bracket the existing routine-care Vmax within
the process pack's heuristic routine-care calibration range of
200–300 mg N/g/h (`aob_vmax_mg_n_per_g_per_hour`). The culture measurements
motivate the two lower nitrite K values. The 0.5 mg N/L point is the
engine reference. Changing AOB maximum also changes the linked comammox
maximum and the supply to NOB.
All other numbers above describe the cited implementation. There is no
direct primary measurement of its effective rates, inoculum grams,
temperature curve or feed proxy in these tanks. Keep the mass flows
and schema intact and test transfer before replacing a default.

1. Michelle M. McKnight, Natasha Szabolcs, Alyssa Graham and Josh D.
   Neufeld (2025). [Microbial community succession of home aquarium
   biofilters associated with early establishment of comammox Nitrospira](https://doi.org/10.1093/ismeco/ycaf212).
   *ISME Communications* 5, ycaf212. Table 1 and Figures 1–2.
2. K. Dimitri Kits, Christopher J. Sedlacek, Elena V. Lebedeva, Ping Han,
   Alexandr Bulaev, Petra Pjevac, Anne Daebeler, Stefano Romano, Mads
   Albertsen, Lisa Y. Stein, Holger Daims and Michael Wagner (2017).
   [Kinetic analysis of a complete nitrifier reveals an oligotrophic lifestyle](https://doi.org/10.1038/nature23679).
   *Nature* 549, 269–272.
3. B. Nowka, H. Daims and E. Spieck (2015).
   [Comparison of oxidation kinetics of nitrite-oxidizing bacteria:
   nitrite availability as a key factor in niche differentiation](https://doi.org/10.1128/AEM.02734-14).
   *Applied and Environmental Microbiology* 81, 745–753.

## Transfer result

In the [frozen comparison](experiments/nitrogen-startup.md), the highest
tested AOB maximum and lowest tested NOB K gave the lowest mean
calibration score. Both choices are at grid boundaries. Each early tank
contributes only one numeric TAN follow-up, and the fit uses a shared
feed proxy with unknown error.
The fit lowers the early nitrite maximum in aquarium 3, but moves
nitrogen to nitrate sooner. At day 36 nitrate rises from 3.126 to
5.425 mg N/L against 1.500 observed. At day 50 nitrite falls from
0.088 to 0.033 against 0.390 observed. The held-out score worsens,
so the defaults stay at M6.

Halving the assumed feed in aquarium 3 at M6 rates lowers final nitrate
from 16.552 to 8.993 mg N/L against 8.200 observed. Doubling feed raises
it to 26.966 mg N/L. Even the lower ration produces a sampled nitrite
maximum of 1.669 mg N/L. These are sensitivity checks. Selecting the
ration from the last observation would use held-out data for fitting.

A discriminating comparison would measure the daily input and exchange
volumes alongside the first appearance of guild activity and report
numeric detection limits. The present data cannot distinguish a small
inoculum from a delay in colonization or infer the plant sink from the
fish count.

## Joint recalibration

[Buffered CO₂ exchange](REALISM_M11.md) keeps more CO₂ in the water,
lowers pH and speeds up nitrifier growth. The start-up rates were set
against the older exchange step, so the two changes have to be judged
together. The [frozen protocol](experiments/nitrogen-startup-evaluation.md#2026-12-23-joint-recalibration-protocol)
fixes the grid, filters, selection rule and held-out test.

| Parameter | Grid | Basis |
|---|---|---|
| AOB yield, g/mg N | 0.00012, 0.00014, 0.00016, 0.00018 | Blackburne et al. [4] measured 0.14 ± 0.02 g VSS/g N in an enriched *Nitrosomonas* culture. The grid takes that mean and one standard deviation either side, plus the current heuristic value, which lies above them. |
| AOB maximum, mg N/g/h | 200, 250, 300 | Existing heuristic working range. |
| NOB yield, g/mg N | 0.00011, 0.00015, 0.00019 | 0.15 ± 0.04 g VSS/g nitrite-N in an enriched *Nitrospira* culture [5]. |
| NOB maximum, mg N/g/h | 56, 70, 84 | Existing heuristic working range. *Nitrospira* maxima of 18–48 µmol nitrite/mg protein/h [3] are 252–672 mg N per g of protein per hour. |
| NOB nitrite K, mg N/L | 0.2, 0.35, 0.5 | As in the first grid. *Nitrospira* means are 0.126–0.378 [3]. |

The same study [4] gives a maximum AOB growth rate of 0.54 ± 0.09 per day.
The current rates give 1.08 per day before decay and environmental limits,
and the grid spans 0.58–1.30.

Three quantities stay out of the grid. The starting inoculum is not
measured, and in exponential growth a different inoculum looks the same as a
delay, so it cannot be separated from the growth rate here. The comammox
fraction keeps its value because that guild grows too slowly to shape the
first weeks. No lag timer is added.

### Result: rejected on the held-out aquarium

**The stock rates and the capped Euler exchange stay.** At first no grid point
passed routine care, because every one exceeded its 1.2 limit on the daily pH
swing. That limit was then [reviewed against published pond cycles](experiments/nitrogen-startup-evaluation.md#2026-12-23-daily-ph-limit-amendment)
and set to 1.5 for this protocol, before aquarium 3 was run. The best counted
point became the selected one, and it [failed the held-out test](#held-out-test).

The grid results follow. Lower scores are better.

| AOB maximum | AOB yield | Keep all ratings, VS08 passes 41 seeds | Best score | VS08 week two TAN | Nano daily pH swing |
|---:|---:|---:|---:|---:|---:|
| 200 | 0.00012 | 20 of 27 | 0.55738 | 17.45–17.65 | 1.215–1.217 |
| 200 | 0.00014 | 20 of 27 | 0.55420 | 17.28–17.48 | 1.220–1.229 |
| 200 | 0.00016 | 20 of 27 | 0.54451 | 16.92–17.13 | 1.229–1.231 |
| 200 | 0.00018 | 20 of 27 | 0.52804 | 16.16–16.36 | 1.230–1.232 |
| 250 | 0.00012 | 21 of 27 | 0.49918 | 17.01–17.22 | 1.228–1.229 |
| 250 | 0.00014 | 21 of 27 | 0.47722 | 16.10–16.31 | 1.229–1.231 |
| 250 | 0.00016 | 21 of 27 | 0.44907 | 13.78–13.97 | 1.225–1.232 |
| 250 | 0.00018 | 0 of 27 | 0.42240 | 7.99–8.15 | 1.227–1.229 |
| 300 | 0.00012 | 22 of 27 | 0.42361 | 15.43–15.63 | 1.223–1.232 |
| **300** | **0.00014** | **22 of 27** | **0.39198** | **10.95–11.12** | **1.225–1.228** |
| 300 | 0.00016 | 0 of 27 | 0.36068 | 0.64–0.70 | 1.227–1.230 |
| 300 | 0.00018 | 0 of 27 | 0.32478 | 0.11–0.14 | 1.229–1.231 |

The score is the mean over aquaria 1 and 2 and comes from the best of the
counted NOB settings, or of all 27 where none counts. The ranges cover all 27
settings, and for TAN all 41 seeds. The pass edge for TAN is 8.7 mg N/L and the
routine-care limit on the swing was 1.2 when the grid ran. The best score and
the lowest swing in a row can belong to different points, so this table is an
overview, not the [frontier](#pareto-frontier).

- **Aquaria 1 and 2 pull against VS08.** They favor fast ammonia oxidation, and
  the two fastest settings collapse TAN before week two. A higher AOB maximum
  with the measured, lower yield meets both. The best counted point scores
  0.39198 against 0.43275 for the stock engine, with an NOB maximum of 70 mg N/g/h,
  an NOB yield of 0.00015 g/mg N and a nitrite K of 0.35 mg N/L.
- **Changing nitrifier rates never brings the pH swing below 1.2.** The swing
  varies by 0.017 over the whole grid (1.215–1.232), with the shift above 1.2
  driven by the exchange. See the
  [CO₂ study](REALISM_M11.md#joint-refit-with-the-start-up-rates).
- **Other care limits also bind.** Of the 187 points, 82 keep alive the colony
  that is stocked early with heavy feeding, which routine care expects to die.
  The other 105 fail only on the pH swing. The best counted point is one of them.

### Held-out test

The selected point was run once on aquarium 3, weeks 1–12. It has an AOB maximum
of 300 mg N/g/h, an AOB yield of 0.00014 g/mg N, an NOB maximum of 70 mg N/g/h, an NOB
yield of 0.00015 g/mg N and a nitrite K of 0.35 mg N/L, with buffered exchange.

| Aquarium 3 | Stock engine | Selected point |
|---|---:|---:|
| **Scaled score** | **1.32199** | **1.36948** |
| TAN MAE / bias, mg N/L | 0.709 / −0.654 | 0.702 / −0.652 |
| Nitrite MAE / bias, mg N/L (week 7 only) | 0.302 / −0.302 | 0.334 / −0.334 |
| Nitrate MAE / bias, mg N/L | 3.104 / +2.948 | 3.332 / +3.230 |
| TAN peak timing error, h | −336 | −336 |
| Maximum predicted nitrite, weeks 1–6, mg N/L | 3.359 | 2.521 |

- **The gain on aquaria 1 and 2 does not transfer.** Their mean score fell from
  0.43275 to 0.39198, while the held-out score rose by 0.047. Nitrite adds 0.032 and
  nitrate 0.023 to it, and TAN takes off 0.007.
- **Nitrite clears sooner but turns into nitrate too early.** At day 43
  nitrite falls from 2.614 to 0.669 mg N/L, while nitrate rises from 5.996 to 7.934
  against 2.100 observed. The [first fit](#transfer-result) failed the same way.
- **The TAN peak does not move.** It stays two weeks early in both fits.

The nitrite error rests on one numeric reading, 0.390 mg N/L at week 7. The
[rule fixed beforehand](experiments/nitrogen-startup-evaluation.md#held-out-result-rejected)
decides all the same. Aquarium 3 is no longer available as held-out data, so
another refit needs a new series, ideally with measured feed and water changes.

### Pareto frontier

Of the 187 points that pass filters 1 and 2, these nine are nondominated: none of
the 187 matches or beats one of them on both score and swing and is strictly
lower on at least one. Unrounded values decide. Each row is one grid point with
its own score, TAN and swing.

| `aob_vmax` | `aob_yield` | `nob_vmax` | `nob_yield` | `nob_k_nitrite` | Aquaria 1–2 score | VS08 week two TAN, mg N/L (41 seeds) | Stocked nano daily pH swing |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 300 | 0.00014 | 70 | 0.00015 | 0.35 | 0.39198 | 11.05 (10.95–11.12) | 1.22634 |
| 300 | 0.00014 | 56 | 0.00015 | 0.2 | 0.39307 | 11.05 (10.95–11.12) | 1.22630 |
| 300 | 0.00014 | 70 | 0.00019 | 0.35 | 0.39416 | 11.05 (10.95–11.12) | 1.22601 |
| 300 | 0.00014 | 84 | 0.00019 | 0.5 | 0.39519 | 11.05 (10.95–11.12) | 1.22598 |
| 300 | 0.00014 | 70 | 0.00019 | 0.5 | 0.39628 | 11.05 (10.95–11.12) | 1.22568 |
| 300 | 0.00014 | 56 | 0.00019 | 0.35 | 0.39633 | 11.05 (10.95–11.12) | 1.22549 |
| 300 | 0.00014 | 56 | 0.00019 | 0.5 | 0.40130 | 11.05 (10.95–11.12) | 1.22514 |
| 300 | 0.00012 | 56 | 0.00019 | 0.5 | 0.42361 | 15.55 (15.43–15.63) | 1.22326 |
| 200 | 0.00012 | 56 | 0.00019 | 0.5 | 0.55738 | 17.56 (17.45–17.65) | 1.21512 |

Maximum rates are in mg N/g/h, yields in g/mg N and the nitrite K in mg N/L. TAN
is the calibration seed 7308, then the range over seeds 7308–7348. The swing is
the largest over 180 days and seeds 42, 7 and 1001.

- **Trading score for swing gains little.** From the first row to the last the
  swing falls only from 1.226 to 1.215, still above 1.2, while the score rises
  from 0.39198 to 0.55738.
- **Six of the nine fail routine care only on the swing.** The third, fourth and
  fifth rows also keep the early-stocked colony alive.
- **The AOB maximum is not bounded from above.** The best point has the highest
  value in the grid.

4. R. Blackburne, V. M. Vadivelu, Z. Yuan and J. Keller (2007).
   [Determination of growth rate and yield of nitrifying bacteria by
   measuring carbon dioxide uptake rate](https://doi.org/10.2175/106143007X212139).
   *Water Environment Research* 79, 2437–2445.
5. R. Blackburne, V. M. Vadivelu, Z. Yuan and J. Keller (2007).
   [Kinetic characterisation of an enriched Nitrospira culture with
   comparison to Nitrobacter](https://doi.org/10.1016/j.watres.2007.01.043).
   *Water Research* 41, 3033–3042.
