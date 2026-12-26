# Realism fixes after Caridina

M19 settles questions that [M18](REALISM_M18.md) left open.

## What a keeper sees change

- **Bee Tank.** pH stays at 5.9–6.6 instead of sinking to 5.5. Tigers no longer
  have a pH warning. Total ammonia reads 0.04 mg N/L instead of 0.6–0.8.
- **Small shrimp eat less and large ones more.** Cardinal colonies are about twice
  as large after six months, and bee and tiger colonies are larger too. Amano
  want 3.5 times the food of a Neocaridina, so a nano tank feeds fewer of them.
- **Neocaridina** are the same in every starting tank. On fresh soil their numbers
  change.
- **The line under the clock** says when plants raise the pH and that no action is
  needed, but only when that is so.
- **A bee tank saved before M19** still loads and still falls to pH 5.5 within two
  weeks. Start a new one to get the new soil.

## Food by size

Every adult ate the same, whatever its size. Demand now follows wet mass to the
power 0.72, with an adult Neocaridina as 1. Glazier (2005) gives a mean of
0.718 ± 0.056 within 29 species of decapods, 95% limits
([doi:10.1017/S1464793105006834][glazier]). Only the exponent is new. The mass is
the one of [M18](REALISM_M18.md#one-species-list-and-one-mass-rule).

| | Before | After |
|---|---:|---:|
| Amano, 0.687 g, demand | 1 | 3.51 |
| Harlequin, 0.008 g, demand | 1 | 0.14 |

The metabolic rate per gram, mass to the power −0.28, sets three more things: the
reserve a molt needs per gram, the pace at which condition falls and recovers,
and the daily chance to die of hunger. Grazing, waste and breathing follow the
food eaten. Growth, dead bodies and crowding already followed mass. Neocaridina
runs are the same to the last digit.

| Day 180, seeds 42 / 7 / 1001 | Before | Food | Food and [soil](#the-bee-tanks-soil) |
|---|---:|---:|---:|
| Bee shrimp | 95 / 131 / 127 | 166 / 165 / 156 | 138 / 154 / 131 |
| Tiger shrimp | 70 / 35 / 68 | 77 / 54 / 74 | 120 / 132 / 121 |
| Cardinal | 61 / 71 / 67 | 135 / 122 / 164 | the same |
| Vietnam Leopard, Medium Planted | 205 / 187 / 190 | 222 / 210 / 218 | the same |
| Amano, Nano | 6 / 8 / 6 | 6 / 2 / 6 | the same |
| Amano, Medium Planted | 9 / 7 / 8 | 8 / 7 / 8 | the same |
| Amano, Warm Room | 5 / 3 / 4 | 5 / 3 / 4 | the same |

Cardinal colonies are twice as large because a 13 mg shrimp no longer needs the
food of a 120 mg one. Before, about half of their young died.

Two rules of the care table compare two species, and one seed each lets chance
decide them. They are now judged on the mean over seeds 1 to 8, chosen before
their results were seen. They hold with and without each change:

| Mean over seeds 1–8 | Before | Food | Soil | Both |
|---|---:|---:|---:|---:|
| Amano / Neocaridina adults after six weeks, Nano | 9.4 / 7.9 | 8.9 / 7.9 | 9.4 / 7.9 | 8.9 / 7.9 |
| The same, Medium Planted | 9.6 / 8.8 | 9.6 / 8.8 | 9.6 / 8.8 | 9.6 / 8.8 |
| The same, Warm Room | 5.0 / 4.9 | 5.0 / 4.9 | 5.0 / 4.9 | 5.0 / 4.9 |
| Cardinal / bee shrimp on day 180 | 66 / 114 | 144 / 153 | 66 / 118 | 143.5 / 144.8 |

With both changes, cardinals and bee shrimp are level by day 180. The rule holds
by one shrimp, less than the spread between seeds, so it no longer shows that
cardinals grow more slowly. They still hatch fewer young. [Since M24](REALISM_M24.md#shrimp)
the two are 178.5 / 172.8, and the rule no longer holds. No source for it was found, and
[M26](REALISM_M26.md#cardinals-and-bee-shrimp) replaced it.

## Midday pH

Medium Planted reaches pH 8.76 at midday on KH 4 water. **This is right for the
tank, so the model and the preset stay.** The page now says that plants raise
the pH and that no action is needed. It says so only when pH is the one reading
out of range, it is high, the tank has lit plants, and the model counts no water
stress. For a shrimp with a pH limit, the water must also have been within it when
the light last came on, and at no hour of the last 24 bad enough to stress it.
Otherwise the water is wrong for it, plants or not, and the page asks to check the
readings. It does so after a save is loaded too, until a night has passed, because a
save holds no past readings (tanksim-78ej). For Neocaridina, on which the model
gives pH no effect, the page says at night that the KH of the water holds pH up.
The reading keeps its range and its mark.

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
page every hour. No reading may ask for a check and no stress may show, ammonia,
nitrite and oxygen included. Lowest to highest readings:

| Tank | Species | °C | pH | KH | GH |
|---|---:|---|---|---|---|
| Medium Planted | 9 | 24.7–25.0 | 7.27–8.76 | 3.7–4.0 | 5.8 |
| Bee Tank | 9 | 22.0 | 5.89–6.59 | 0–0.1 | 4.7–5.2 |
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
| Rosettes, day 180 | 7.8 g | 8.1 g |
| Total ammonia, day 90, mg N/L | 0.6–0.8 | 0.04 |

Aged soil holds nothing to give back, so the other starting tanks are the same to
the last digit.

Neocaridina in Medium Planted on **fresh** soil do change:

| Fresh soil, seeds 42 / 7 / 1001 | Before | After |
|---|---:|---:|
| Added on day 28, shrimp on day 180 | 48 / 28 / 20 | 59 / 25 / 67 |
| Added on day 0, shrimp on day 180 | 6 / 0 / 0 | 7 / 0 / 0 |
| Daily mean pH between water changes | 5.5 | 6.2 |
| Rise of the daily mean at a 25% change | 1.2 | 0.6 |
| Total ammonia, day 90, mg N/L | 0.17–0.20 | 0.03 |

The water no longer falls to pH 5.5 between changes, so each change of KH 4 water
moves pH half as far, which spares the shrimp, and nitrification keeps up with
the ammonia. Seed 7 loses three shrimp, within what chance does to one seed.

A bee tank saved before this change holds only the few cations it had taken up.
It spends them in two weeks and then rests at pH 5.53, as it did before
(tanksim-uddu).

## Unknown shrimp in a save

No part of the project accepts a species of one's own: the API, the terminal and
the page pick from one list, and a forked comparison copies a tank that is
already running. A save with a blank or unknown `shrimp_params.species_id` is
therefore refused with a message that names the field. Schema 19–21 saves
predate the choice of species and still load as Neocaridina. The save schema
stays at 22.

## Stems in very soft water

Setup shows one line when stems are chosen for a tank whose water starts below
KH 0.5: they may shrink there and rosettes cope better
([why](REALISM_M18.md#plants-and-ammonium-in-the-bee-tank)). No tank starts that way.

## Gravel behind tiny shrimp

A close-up of the 1.1 cm Harlequin showed flat edges on the gravel. The bed is
now drawn in 36 cells instead of 3 strips. Grains stay where they were, cells out
of sight are skipped, and the nearest cells use rounder grains. With both
versions drawn in turn in one page, a close-up of the Harlequin takes 4.2% more
time and the whole tank 2.9% more. The limit was 5%.

[dennerle]: https://dennerle.com/en/products/shrimp-king-active-soil
[cornell]: https://www.css.cornell.edu/courses/260/pH%202.pdf
[glazier]: https://doi.org/10.1017/S1464793105006834
[red-nose-guide]: https://fishi-pedia.com/crustacea/caridina-gracilirostris
[ph-drift]: https://doi.org/10.3389/fpls.2013.00140
