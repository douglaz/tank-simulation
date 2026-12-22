# Frozen empirical evaluation

This evaluation compares two independent fish systems with the stock
freshwater engine. The first sample of each series supplies initial values
for both the engine and a persistence reference. All later samples are
reserved for scoring. There is no calibration subset and no parameter
fitting. Conditions and proxies are fixed before generating predictions.

| Series | Initialization | Held-out observations |
|---|---|---|
| McKnight et al. (2025), Figure 1, aquarium 3 | Post-fish | Weeks 1–12, TAN, nitrite and nitrate |
| Ortega Fernández et al. (2026), manual RAS readings | Measurement 6, first experiment-phase reading | Measurements 7–17, DO only |

Aquarium 3 was selected because it had no live plants and exhibited a delayed
startup. The experiment-phase RAS block is complete for manual DO, and ends
before the logged oxygen pump activation on September 12. Manual temperature
and pH provide context. DO is absent from the automatic series.

## Alignment and metrics

The rules below record the original freeze. The dated amendment supersedes
the aquarium timing and clarifies how the source's nondetects are applied.

- Advance from the first sample. The aquarium's first weekly sample is
  nominally seven days after the post-fish sample, followed by seven-day
  intervals. Convert reported nitrogen concentrations from µg N/L to mg N/L.
  Keep figure-resolution estimates in source units in the observation file.
- Align RAS rows to the nearest engine hour from 08:30 local on September 10,
  with half-hours rounded forward. Measurements sharing an engine hour
  keep their separate observed values. No interpolation or averaging.
- Calculate per-variable mean absolute error (MAE) and signed mean bias
  (prediction minus observation) on the held-out paired samples. Omit
  nondetects from concentration and direction scoring. Figure estimates
  whose markers coincide with the zero line are omitted when the article
  describes them as undetectable. Preserve missing fields in the import.
- Report signed sampled-peak timing error (model minus observation, hours).
  Compare on the same held-out times with numeric observations. Use the
  earliest tied maximum for a nonconstant trajectory. A flat series has no
  peak timing. The annotation describes the sampled maximum only.
- Report direction agreement as a count over consecutive held-out
  observations with two numeric endpoints and a nonzero observed change.
  For TAN and nitrite, classify differences within 0.01 mg N/L as flat;
  for nitrate use 0.1 mg N/L and for DO use 0.1 mg/L. A flat prediction
  disagrees with an observed rise or fall.
- Compare both the stock engine and pre-M5 revision
  `8c78f4a5da5b31d9c06201b6f0e698280012e001` using identical initial
  conditions, inputs and scoring. Persistence repeats each first reading
  for the whole series. Report each time series and its residual context.
  These sample-level metrics carry no independent-sample inference.

## Conditions fixed for the comparison

**Aquarium 3.** The source used a nominal 20 US gal aquarium; assume 75.7 L
of water, a 60 × 32 cm footprint, a lid and 2 cm of gravel. Simulate
a well-mixed tank at 24 °C with the default unseeded cycling biofilm,
gravel, no live plants or simulated animals, light off, filter flow
568 L/h as a nominal proxy, stock filter media area, and no added air.
Initialize nitrogen from the post-fish markers. Use default dissolved
oxygen, carbonate and salt values because concurrent chemistry is unknown.
Use 0.1 g/d of the stock pellet-equivalent feed, starting at time zero,
as a fixed input proxy for the unquantified feed and fish load. Fish
metabolism, exact filter flow and area, lighting-driven algae, conditioning
and inoculation with Cycle, and unreported water changes and dosing cannot
be reconstructed from this record. Leave water changes and dosing out.

**Goldfish RAS.** Use a 19.5 L proxy (30 × 25 cm footprint) because operating
volume and geometry are missing. Initialize DO and temperature from the
first experiment reading, hold room temperature at that value, and start
from the default carbonate chemistry and nitrogen pools. The first manual
pH is context given missing alkalinity and DIC. Use a bare open tank,
default filter flow/media, no simulated fish or plants, light off and no
added air. Simulate no feeding, water changes or dosing because the loads
and timings needed by the engine are unknown. The logged 20:00 local acid
dispense on September 11 is inside the scored window, but dose and acid
composition are unavailable and the engine has no acid-dosing action.
The comparison covers a passive well-mixed proxy with surface exchange.
It cannot represent the adult goldfish's gas demand, separate recirculation
compartments, or changes in oxygen transfer through the plumbing.

## 2026-12-22 amendment

After the first results, review identified a factual correction to the
aquarium timeline. Use the Aquarium 3 sampling dates in Michelle Marie
McKnight (2025), *Microbial ecology of nitrification in engineered water
treatment systems*, University of Waterloo, [Table 3.2, p. 85](https://dspacemainprd01.lib.uwaterloo.ca/server/api/core/bitstreams/cc4b164d-1df0-4496-abba-81c28a9109b6/content#page=105).
The post-fish sample was on September 9 and week 1 was on September 17,
eight days later. The remaining dates are seven days apart through
December 3 (day 85). Sampling hours are unavailable. Assume a common
hour of day and count each calendar day as 24 hours, ignoring clock changes.

The [article's Results](https://academic.oup.com/ismecommun/article/5/1/ycaf212/8323200)
classify earlier Aquarium 3 nitrite readings as undetectable until week 7
despite small above-zero marks in Figure 1 at weeks 2–5. Apply the original
nondetect exclusion to those marks. Use the assumed post-fish zero for
initialization only. The single numeric held-out nitrite reading yields
a concentration error and leaves sampled peak timing and direction
agreement undefined. No parameter or timing offset was fitted.

### 2026-12-22 scenario-mapping correction

After the results, maintenance review found that Aquarium 3 inherited the
sand colonizable-area factor when the proxy substrate was changed to
gravel. Both engines now use the gravel default of 0.6 per cm instead of
the inherited 0.5 per cm. At 2 cm depth and a 60 × 32 cm footprint, the
proxy layer area changes from 1,920 to 2,304 cm². This implements the
specified gravel mapping. No parameter was fitted and the frozen scoring
rules still apply. The report displays the source-classified nondetects
as “n.d.” and continues to exclude them from the numeric metrics.
