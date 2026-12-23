# Frozen nitrogen start-up evaluation

## Split and conditions

Use [McKnight et al. (2025), Figure 1 and Table 1](https://doi.org/10.1093/ismeco/ycaf212).
The [data notes](../../data/observations/README.md) document transcription,
actual calendar offsets, precision, licenses and censoring. The first
post-fish sample initializes each series. Exclude it from error scores.

| Tank | Role | Scored weeks | Days from initialization | Temperature |
|---|---|---|---|---|
| 1 | Calibration | 1–3 | 9, 16, 25 | 27 °C |
| 2 | Calibration | 1–3 | 7, 14, 21 | 23 °C |
| 3 | Held out | 1–12 | 8 then weekly through 85 | 24 °C |

Tank 3 is **not blind**. Its M6 results motivated this diagnosis.
Keep it out of the search. Tanks 1 and 2 cover the early rise and first
reported disappearance of nitrite. Stop at week 3 to limit exposure to
unrecorded maintenance. Later samples in those tanks are unused.

Reuse the [M6 aquarium 3 mapping and amendments](empirical-evaluation.md)
for all tanks except temperature and observed starting nitrogen.
Use seed 6001, 75.7 L, gravel, unseeded fixture, 568 L/h filter, no
light, no extra air, no water changes and 0.1 g of modeled feed daily
from hour zero. Sample before any dose at the same hour. Initialize
nondetect nitrite to zero in tanks 1 and 3. Persist each initial value
as a simple reference. Use identical proxies with M6 revision
`d004592d996a3c277d631bc86aa4dc93f36ccf09` and the shipping engine.

All three are freshwater fish tanks extrapolated to a shrimp simulator.
Tank 1 had seven fish, Java fern and Anubias. Tank 2 had staged stocking
up to 16 fish and live plants. Tank 3 had seven fish and artificial
plants. Omit animals and plants in the simulations to avoid assigning
unmeasured biomass or light schedules. The resulting common loading
proxy ignores those differences, particularly plant uptake and inoculation.

## Scoring and selection

- Apply M6 per-channel MAE, signed bias (prediction minus measurement),
  sampled peak timing error (hours, first maximum, undefined for flat
  or single-point series) and direction rules to numeric follow-up
  pairs in mg N/L. Omit nondetects with unknown limits. Show predictions
  at censored times without assigning concentration errors to them.
- For TAN and nitrite report the first sampled fall from ≥0.2 to
  <0.2 mg N/L in elapsed hours. Evaluate adjacent samples including
  initialization, independently for observations and each trajectory.
  Require both endpoints numeric, with no interpolation across gaps.
  A missing crossing is undefined. This descriptive threshold is neither
  a detection limit nor a safety limit. Nitrate is an accumulation endpoint.
- Compare the Cartesian grid of AOB maximum rates 250, 200, 300 mg N/g/h
  and NOB nitrite half-saturation 0.5, 0.35, 0.2 mg N/L in that order.
  Leave comammox at its existing fraction. For each tank sum the three
  MAEs divided respectively by 1, 1 and 10 mg N/L to account for the
  larger nitrate scale. Minimize the mean of these scores over tanks 1
  and 2 only, using unrounded errors and the first pair on ties. Show
  all grid scores as sensitivity. See the [diagnosis](../NITROGEN_STARTUP.md)
  for parameter bounds. Separately vary feed by a factor of two in either
  direction under M6 to show input sensitivity without fitting the ration.
- Evaluate only the selected pair against tank 3. Require a lower score
  than M6 there, no increase in absolute TAN peak timing error or maximum
  predicted weeks 1–6 nitrite, and the existing validation and calibration
  guards. Otherwise retain M6. No second selection using tank 3.
  These dependent samples from one study support descriptive errors only.

## 2026-12-22 sampling validation amendment

The start-up prediction and report commands now require every elapsed
sampling offset in the table above, including minute zero. The original
window check could accept a missing or shifted sample. This enforces the
existing split and timing. The observations, grid and acceptance rule
are unchanged. No new selection or fitting was performed.

## 2026-12-23 joint recalibration protocol

This protocol refits the start-up rates together with buffered CO₂
exchange. It was fixed before any grid point ran on that engine. The
split, sampling, feed proxy and score above are unchanged. The bounds
and their sources are in the [diagnosis](../NITROGEN_STARTUP.md#joint-recalibration).

**Grid.** The full product of these values, in this order, 324 points.

| Parameter | Values |
|---|---|
| AOB maximum, mg N/g/h | 250, 200, 300 |
| AOB yield, g/mg N | 0.00018, 0.00016, 0.00014, 0.00012 |
| NOB maximum, mg N/g/h | 70, 56, 84 |
| NOB yield, g/mg N | 0.00015, 0.00011, 0.00019 |
| NOB nitrite K, mg N/L | 0.5, 0.35, 0.2 |

**Filters.** A point is admissible only if it meets all of these, compared
with the previous engine (`49400f8022c8740638264ce2d7ae7f50b3872cc2`).

1. The calibration report reads 6 pass, 2 marginal, 0 fail, and no
   checkpoint field has a worse rating.
2. VS08 week two TAN passes for the calibration seed and for each of the
   40 seeds 7309–7348. The lowest of these 41 readings clears the
   8.7 mg N/L edge by at least their range, so seed noise cannot
   decide the rating.
3. The 180-day and 360-day routine-care tests and the rest of the test
   suite pass with their thresholds unchanged.

**Selection.** Take the admissible point with the lowest mean score over
aquaria 1 and 2, using unrounded scores and the first point on ties.
Tests in filter 3 run in ascending score order until one point passes.

**Held-out test.** Run aquarium 3 once, for the selected point only. Adopt
it if the aquarium 3 score, the absolute TAN peak timing error and the
maximum predicted nitrite in weeks 1–6 are each no higher than with the
previous engine. Otherwise keep the previous engine and rates and report
the trade-off. Aquarium 3 selects nothing.

### Outcome

All 324 points ran. Filters 1 and 2 admit 187 and filter 3 admits none, so
nothing was selected, aquarium 3 was not run and the previous engine and rates
stay. The [diagnosis](../NITROGEN_STARTUP.md#result-no-admissible-rates) gives the
result and the exact [Pareto frontier](../NITROGEN_STARTUP.md#pareto-frontier).

One clarification to filter 3, made after the run: `phase_b.rs` compares the
calibration report with a recorded fixture. It allows a small numerical tolerance
on continuous observations and compares the rest of the normalized report
exactly. The trial changes observations by more than that tolerance, so adopting
it would require a fixture update. That mismatch was excluded from filter 3. For
the best scoring point it and the routine-care pH swing were the only failures in
the whole suite.
