# Realism fixes after Caridina

M19 settles questions that [M18](REALISM_M18.md) left open.

## Midday pH

Medium Planted reaches pH 8.76 at midday on KH 4 water. **This is right for the
tank, so the model and the preset stay.** The page now says that plants raise
the pH and that no action is needed. It says so only when pH is the one reading
out of range, it is high, the tank has lit plants, and the model counts no water
stress. The reading keeps its range and its mark.

The tank holds 41 L under 1,800 cm² of open surface, with 10.8 g of plants, 10 h
of light, a filter, no air stone and no added CO₂. One day of its inorganic
carbon, on day 89:

| Flow | mg C per day |
|---|---:|
| Plant growth | −50.9 |
| Other photosynthesis | −7.3 |
| Plants and algae breathing | +6.2 |
| Bacteria and shrimp breathing | +0.7 |
| Gas exchange, net | −3.0 |
| Decay in water and soil, and the rest | +52.8 |

Growth takes 8–9 mg C an hour in the morning. By midday dissolved CO₂ is
0.06 mg C/L, about 5 µmol/L, a third of what water in balance with air holds.
Air then returns only 1.3 mg C an hour, at a gas transfer speed of 6.7 cm/h.

No plausible error in one flow removes the peak. Highest pH over 90 days with
one thing changed:

| Changed | Highest pH |
|---|---:|
| Nothing | 8.76 |
| Room air at 600 / 1,000 ppm CO₂ | 8.75 / 8.71 |
| Gas exchange × 2 / × 3 | 8.74 / 8.72 |
| Air pump on | 8.74 |
| Respiration × 5 | 8.74 |
| Light 0.70 → 0.40 | 8.74 |
| Half the plants | 8.75 |
| No bicarbonate use | 8.71 |
| 800 ppm and gas exchange × 2 | 8.64 |

Measurements agree with the size of the peak. Plants shut in a vessel stop at
2–10 µmol/L of CO₂ if they cannot use bicarbonate, with water at pH 8.6–9.8, and
go higher if they can. [Pedersen, Colmer and Sand-Jensen 2013][ph-drift]. No
source found gives a logged pH curve for an aquarium like this one.

## A month in the tank that setup gives

A test keeps each of the 29 species for 30 days in the tank that setup picks for
it, with 0.02 g of food a day and a 25% water change each week, and reads the
page every hour. Lowest to highest readings:

| Tank | Species | °C | pH | KH | GH |
|---|---:|---|---|---|---|
| Medium Planted | 9 | 24.7–25.0 | 7.27–8.76 | 3.7–4.0 | 5.8 |
| Bee Tank | 9 | 22.0 | 5.90–6.59 | 0–0.1 | 4.7–5.2 |
| Sulawesi Tank | 11 | 28.0 | 8.03–8.49 | 4.8–5.1 | 7.0 |

Two species had a warning:

- **Red Nose**, for 213 hours around midday. Its upper pH of 8.2 was a guess, and
  the widest guide gives [6 to 8.5][red-nose-guide]. Ryukyu rivers where it was
  collected read 7.2–7.7. The limit is now 8.5, like that of Typus, which lives
  in the same waters.
- **Tiger**, for 692 hours, below its 5.8, with the bee tank at pH 5.50–6.29. The
  soil was wrong, as the next section says, and not the tiger.

## The bee tank's soil

The soil only ever took alkalinity. Nitrification then pulled the water to
pH 5.5, the lowest the model can show, and it stayed there. Keepers' ranges for
tigers start at pH 6, so 5.8 is already generous. A soil sold for these shrimp
is said to hold pH at about 6.0–6.5 by ion exchange ([Dennerle][dennerle]). Three things changed:

- The exchange works both ways, as it does in real soil
  ([Cornell][cornell]). Below its resting pH the soil gives back cations and
  alkalinity, at the same 20% of the gap an hour.
- Fresh soil starts with cations on its other sites. M18 put the whole capacity
  at 147 meq/L or more and the acid part at 48, which leaves 99. Their mix is
  80% calcium, 15% magnesium, 4% potassium and 1% sodium by charge, within the
  shares wanted in a fertile soil.
- The soil rests at pH 6.25, the middle of 6.0–6.5, instead of a guess of 6.15.

| Bee Tank | Before | After |
|---|---:|---:|
| Daily mean pH over a year | 5.52–5.75 | 6.04–6.45 |
| Bee shrimp, day 180, seeds 42 / 7 / 1001 | 95 / 131 / 127 | 131 / 134 / 118 |
| Tiger shrimp, day 180 | 70 / 35 / 68 | 120 / 135 / 119 |
| Rosettes, day 180 | 7.8 g | 8.1 g |
| Total ammonia, day 90, mg N/L | 0.6–0.8 | 0.04 |

Aged soil holds nothing to give back, so the other starting tanks are the same to
the last digit. Neocaridina added on day 28 to Medium Planted on **fresh** soil
number 59 / 25 / 67 on day 180 instead of 48 / 28 / 20. A bee tank saved before
this change keeps its small store and can still fall to pH 5.5.

## Unknown shrimp in a save

No part of the project accepts a species of one's own: the API, the terminal and
the page pick from one list, and a forked comparison copies a tank that is
already running. A save with a blank or unknown `shrimp_params.species_id` is
therefore refused with a message that names the field. Schema 19–21 saves
predate the choice of species and still load as Neocaridina. The save schema
stays at 22.

## Stems in very soft water

Setup shows one line when stems are chosen for a tank whose water starts below
KH 0.5: they shrink there and rosettes grow
([why](REALISM_M18.md#plants-and-ammonium-in-the-bee-tank)). No tank starts that way.

## Gravel behind tiny shrimp

A close-up of the 1.1 cm Harlequin showed flat edges on the gravel. The bed is
now drawn in 36 cells instead of 3 strips. Grains stay where they were, cells out
of sight are skipped, and the nearest cells use rounder grains. With both
versions drawn in turn in one page, a close-up of the Harlequin takes 3.9% more
time and the whole tank 1.4% more. The limit was 5%.

## Still open

One correction is worked out and waits for a decision, because it moves
survival numbers that M18 set down:

- **Food by size** (tanksim-3x5p). Demand by mass to the power 0.72 leaves
  Neocaridina unchanged, but two rows of the care table no longer hold.

[dennerle]: https://dennerle.com/en/products/shrimp-king-active-soil
[cornell]: https://www.css.cornell.edu/courses/260/pH%202.pdf
[red-nose-guide]: https://fishi-pedia.com/crustacea/caridina-gracilirostris
[ph-drift]: https://doi.org/10.3389/fpls.2013.00140
