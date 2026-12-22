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
