# Observations and redistribution

The files here contain source-scale observations and elapsed minutes.
[Evaluation and alignment rules](../../docs/experiments/empirical-evaluation.md)
and [simulation results](../../docs/experiments/empirical-comparison.md) are
stored separately. The [format and collection protocol](../../docs/OBSERVATION_PROTOCOL.md)
documents the loader.

## mcknight-aquarium-3.toml

Michelle M. McKnight, Natasha Szabolcs, Alyssa Graham, and Josh D. Neufeld
(2025). *Microbial community succession of home aquarium biofilters associated
with early establishment of comammox Nitrospira*. ISME Communications 5(1),
ycaf212. [DOI 10.1093/ismeco/ycaf212](https://doi.org/10.1093/ismeco/ycaf212).
Copyright © The Authors 2025. [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

Transcribed and digitized from [Figure 1](https://pmc-oa-opendata.s3.amazonaws.com/PMC12704419.1/ycaf212f1.jpg).
From the 555 × 780 image, read blue square centers along each panel's
vertical axis. The baselines and tick spacings were approximately
219 px and 50.5 px per 250 µg N/L for TAN, 455 px and 58 px per 200 µg N/L
for nitrite, and 693 px and 71.5 px per 5000 µg N/L for nitrate. Round
to roughly 10 µg N/L for TAN and nitrite and 100 µg N/L for nitrate.
Overlap can introduce larger error, especially nitrate at week 7.
The Results classify aquarium 3 nitrite before week 7 as undetectable.
Figure 1 shows small above-zero markers at weeks 2–5 (approximately
20–80 µg N/L), and the Discussion notes small early signals. Use the
Results classification for scoring. The TOML records the post-fish and
weeks 1–6 nitrite as nondetects. Week 7 is the only numeric nitrite
concentration. Weeks 8–12 TAN and nitrite carry the same marker where
the graph and text indicate nondetection. The
simulation assumes 0 mg N/L nitrite at initialization. The source provides
no numeric detection limit for these readings. Pre-fish samples are
outside the selected block. The plotted means come from technical
triplicates, with plotted standard deviations. For scale, the week 11
nitrate error bar spans roughly ±3 mg N/L. The table contains the
approximate means and excludes the bars.

Sampling dates were transcribed from Michelle Marie McKnight (2025),
*Microbial ecology of nitrification in engineered water treatment systems*,
doctoral thesis, University of Waterloo, [Table 3.2, p. 85](https://dspacemainprd01.lib.uwaterloo.ca/server/api/core/bitstreams/cc4b164d-1df0-4496-abba-81c28a9109b6/content#page=105).
September 9 (post-fish) is minute zero. Subtract that calendar date
from each sample date and multiply by 1,440. Sampling hours are unknown.
Assume the same hour of day for each sample and use 24-hour days with
no clock change. No smoothing or pooling across tanks was applied.

## ortega-goldfish-ras.toml

Héctor Enrique Ortega Fernández, Jesús Flores Díaz, Pablo A. Alcaraz-Valencia,
and Laura Sanely Gaytán-Lugo (2026). *Multivariate dataset from a low-cost
IoT-instrumented recirculating aquaculture system (RAS) with synchronized
operational logbook (Carassius auratus, 2025)*. Zenodo, record 20277084.
[DOI 10.5281/zenodo.20277084](https://doi.org/10.5281/zenodo.20277084).
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), confirmed by the
deposit metadata and its `LICENSE.txt`.

Selected manual measurements 6–17 (all experiment-phase samples) from
`ras_manual_measurements.csv`; copied the DO, pH and temperature values
without rounding. The first timestamp, 2025-09-10T08:30:00-06:00, is minute
zero. Converted subsequent timestamps to elapsed minutes at the common
UTC offset. Manual sample times have reported precision ±2 minutes.
DO was measured with a commercial colorimetric kit; brand, calibration
and concentration accuracy were unspecified. Five pre-experiment rows
are excluded. The automatic series has no measured DO. No averaging.

## mcknight-aquarium-1.toml and mcknight-aquarium-2.toml

Michelle M. McKnight, Natasha Szabolcs, Alyssa Graham and Josh D. Neufeld
(2025). [Microbial community succession of home aquarium biofilters
associated with early establishment of comammox Nitrospira](https://doi.org/10.1093/ismeco/ycaf212).
*ISME Communications* 5(1), ycaf212. © The Authors 2025.
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

Adapted the post-fish to week 3 block spanning the first reported nitrite
peak and subsequent nondetection in both tanks. Read the red circles and
green triangles in the [same Figure 1](https://pmc-oa-opendata.s3.amazonaws.com/PMC12704419.1/ycaf212f1.jpg)
at x ≈ 126, 159, 193 and 227 px using the panel scales and rounding
above. Use the article's Results for the two exact week 2 nitrite means
and for TAN from week 2 and nitrite at week 3 below detection. Treat
the post-fish aquarium 1 nitrite marker on the baseline as undetected.
Limits unknown. The plotted means come from technical triplicates.
Overlapping markers, particularly nitrate, and a few pixels of reading
error can shift estimates by several hundred µg N/L for nitrate and tens
of µg N/L for TAN or nitrite. No interpolation or error bars imported.

Small date transcription from Michelle Marie McKnight (2025),
*Microbial ecology of nitrification in engineered water treatment systems*,
doctoral thesis, University of Waterloo, [Table 3.2, p. 85](https://dspacemainprd01.lib.uwaterloo.ca/server/api/core/bitstreams/cc4b164d-1df0-4496-abba-81c28a9109b6/content#page=105).
Aquarium 1 dates are September 3, 12, 19 and 28. Aquarium 2 dates are
September 5, 12, 19 and 26. Multiply calendar days since each first
date by 1,440 assuming a common sampling hour. The CC BY terms above
apply to the article. Only factual dates are taken from the thesis.

See the [nitrogen evaluation](../../docs/experiments/nitrogen-startup-evaluation.md)
for the fish-to-shrimp extrapolation and treatment of missing inputs.
