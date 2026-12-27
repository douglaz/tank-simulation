# The film on the water

Where nothing moves the water, a thin dull skin gathers on it. Keepers know it from tanks with a gentle filter and no air stone. The page used to guess it
from the readings. Now the engine has it: microbes that settle under a calm surface, live on what reaches them, feed shrimp and are torn off when the water moves.

## What a keeper sees change

- **A tank with its usual filter stays clear,** all but the Nano Cycle. Every new tank starts clear.
- **Turn the filter to gentle and a film comes.** In a Medium Planted a year old the page names it after about a week, from 0.05 g/m² on, and after two months it has nearly 0.4 g/m².
- **Ripples end it.** The usual flow or an air pump leaves a third to two fifths after half a day, a seventh after a day and nothing after three. A water change of a quarter takes a quarter, and that grows back within a week.
- **A few shrimp hang under it.** Of 60 shrimp 1.3% are there after a month and 2.1% after two, up to six at once, and more of the small ones. Without a film there is none.
- **Filter flow is a care action now:** gentle, normal or strong, with one tap. While it waits for the next hour the same tap takes it back, unless a save was loaded in between (tanksim-q7wd). A tank whose filter was set to another flow keeps it and is told in volumes an hour.
- **Details names it,** with its grams and what helps: "A thin film lies on the calm water. More flow, air or a water change breaks it up."
- **The Nano Cycle shows a faint film with its usual filter,** 0.11 g/m² after a year. Its filter moves few litres, so its surface goes at 6 cm/s where the others go at 15.

## At what flow a film stands

Medium Planted, 58 L and 60 cm long, a year old, no air. The film in g/m² after the filter was turned to this flow:

| Volumes an hour | L/h | Surface, cm/s | 7 days | 14 days | 30 days | 60 days |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 58 | 1.5 | 0.062 | 0.130 | 0.291 | 0.489 |
| 2, gentle | 115 | 3.0 | 0.058 | 0.116 | 0.240 | 0.378 |
| 3 | 173 | 4.5 | 0.048 | 0.085 | 0.145 | 0.195 |
| 4 | 230 | 6.0 | 0.034 | 0.050 | 0.065 | 0.076 |
| 5 | 288 | 7.5 | 0.021 | 0.025 | 0.028 | 0.032 |
| 7 | 403 | 10.5 | 0.005 | 0.005 | 0.006 | 0.007 |
| 10, usual | 576 | 15.1 | 0.000 | 0.000 | 0.001 | 0.001 |

So a film stands up to about four volumes an hour, and is seen from 0.05 g/m² on. Air at a twentieth of its strength holds the gentle tank at 0.02 to 0.03 g/m², at a tenth at 0.01, at four tenths at 0.001.
Oxygen stays between 8.3 and 8.4 mg/L in all of them.

What is left of a film of two months, in %:

| After | Usual flow | Strong flow | Air at 0.4 | Air at 0.15 | A quarter of the water changed | Nothing done |
|---|---:|---:|---:|---:|---:|---:|
| 1 hour | 92 | 75 | 93 | 97 | 75 | 100 |
| 6 hours | 61 | 18 | 63 | 85 | 76 | 101 |
| 12 hours | 37 | 3 | 40 | 71 | 77 | 102 |
| 1 day | 14 | 0 | 16 | 51 | 79 | 104 |
| 3 days | 0 | 0 | 1 | 15 | 87 | 112 |
| 1 week | 0 | 0 | 0 | 2 | 103 | 126 |

### Against what keepers report

| Keepers' guides | The model |
|---|---|
| A film comes from too little movement of the surface | The same |
| Shrimp tanks run at 3 to 5 volumes an hour, sponge filters at 1 to 3, some at 1 | Film to the eye up to about 4 |
| Raising the outflow until the surface ripples prevents it | None at 15 cm/s, which stands for a ripple here |
| An air stone at night has broken it by morning | An air pump at 0.4 leaves 40% after 12 hours, and too little to see after two days. That is slower |
| Skimmed off, it is back within hours or a day if nothing else changes | After a quarter was taken, a week until all is back. That is slower too |

The last row is the weak one. Part of what keepers skim is a skin of proteins and fats without life, which rises within hours. The model has the living film only (tanksim-xu5k).

## How it works

The film is a stock of its own, `surface_film_biomass_g`. It starts at zero.

- **It settles.** As many decomposers let go of all surfaces each hour as decay, and those that drift under the water's surface stay there if the water leaves them for some 24 hours.
- **It lives on what arrives.** Organics gather at the surface, so that few cells have plenty and many share what comes. The skin of lakes holds more organic carbon than the water
  below it. The film takes them up, breathes and grows as decomposers do, through the same function.
- **It decays** as they do.
- **It is torn** with the cube of the speed of the surface, and drifts off as fine detritus.
- **Shrimp graze it** at midnight like the growth on a pane.

The speed of the surface comes from what is there. The filter's jet slows with its way along the tank, and air adds to what stirs the water. A clogged filter moves less, so a neglected
tank can film over.

N, P, C and oxygen are balanced each hour as for every other pool, and the ammonium that it frees brings its alkalinity. See [mass flow](MASS_FLOW.md#4c-the-film-on-the-water).

| Constant in `systems/surface_film.rs` | Value | Range | Basis |
|---|---:|---|---|
| Organics that reach a calm surface | 0.01 m/h | 0.003–0.02 | Choice. Oxygen crosses still water at 0.01 to 0.02, larger molecules are slower |
| Torn at a ripple | 1/12 an hour | 1/24–1/2 | Choice. Guides promise a clear surface overnight or within hours |
| Time a cell needs to hold | 24 h | 6–72 | Choice |
| A ripple | 15 cm/s | | Choice. Films on Lake Geneva turn patchy above a wind of 1.5 m/s, and one of 5 m/s ripples all of a lake. The skin of water drifts at about 3% of the wind |
| Width of the outflow pipe | 1.2 cm | 0.9–1.6 | Pipes of filters for 10 to 100 L |
| Surface with air at full strength | 20 cm/s | 10–30 | Choice |

No source gives how fast a film grows in an aquarium. So its growth follows from these numbers, and none was fitted to a film.

### Shrimp under it

A shrimp that hangs from the water's surface reaches less than one that stands on a leaf. How much less was not found, only that keepers now and then see it.
`HANGING_REACH` is 0.16 for a full-grown one, a choice in a range of 0.05 to 0.45, and more for a small one by its length, up to all of it for a hatchling. With this the film counts as one more
surface to graze, by what is on it. Nothing else draws shrimp up. The same number decides where the page puts them.

At most half of the film is eaten in a day. Those under it have on average 0.57 of the full length, all shrimp 0.65.

## What was left out, and what still looks wrong

**A film does not slow gas exchange here.** On the sea and in wind tanks natural films lower it by 10 to 62%, and pure layers of one substance by up to 90%. All those figures are for wind and waves. For a tank without wind none was found,
and there the water below holds gas back more than its skin does. So the term is left out rather than guessed (tanksim-18js). A keeper who fears for oxygen under a film gets no such warning from the model.

**No film without life.** Fats from food and dust from the room make a film too, and sooner.

**How many shrimp hang there is not known.** 1 or 2 of 60 follow from a reach that nobody has measured.

**Water does not evaporate in the model,** so a falling water level never sets the outflow free to ripple more.

**The surface has one speed.** A real one has calm corners behind plants or wood, where a film stands though the rest is clear.

## Measures

A year of each starting tank with its usual filter, 16 seeds, 0.02 g of food a day and 25% new water a week. Means, before → now.

| | Medium Planted | Bee Tank | Sulawesi Tank | Nano Cycle | Warm Room |
|---|---:|---:|---:|---:|---:|
| Carbon of plants, g | 21.69 → 21.61 | 6.27 → 6.26 | 2.16 | 2.92 → 2.90 | 8.81 → 8.80 |
| Carbon of algae, g | 6.63 → 6.73 | 1.75 | 6.39 | 2.52 → 2.51 | 5.64 → 5.63 |
| Stems, g | 12.10 → 12.05 | | 1.61 | 1.79 → 1.77 | 6.08 → 6.06 |
| Rosettes, g | 5.42 → 5.41 | 10.26 | | | |
| Front pane day 30, g/m² | 0.66 | 0.52 | 0.76 | 1.28 | 1.38 |
| Front pane day 90 | 0.76 | 0.74 → 0.73 | 3.29 | 3.31 → 3.30 | 3.39 |
| Front pane day 180 | 1.13 | 0.64 | 3.76 → 3.75 | 3.51 → 3.50 | 2.28 → 2.26 |
| Front pane day 365 | 0.82 → 0.80 | 0.51 | 1.36 → 1.37 | 3.51 → 3.50 | 1.35 → 1.36 |
| Lowest and highest pH | 7.26, 8.74 | 6.04, 6.54 | 7.98, 8.63 | 6.97, 8.64 | 7.46, 8.71 |
| Lowest oxygen, mg/L | 8.04 | 8.67 | 7.77 | 8.29 | 7.56 |
| TAN, mg N/L | 0.031 | 0.036 | 0.024 | **0.0196 → 0.0212** | 0.028 → 0.029 |
| Nitrite, mg N/L | 0.047 | 0.066 → 0.065 | 0.042 → 0.043 | 0.054 | 0.050 → 0.052 |
| Nitrate, mg N/L | 6.19 → 6.21 | 2.23 | 2.18 → 2.17 | 6.71 → 6.67 | 7.56 → 7.55 |
| Shrimp alive | 198 → 229 | 195 → 183 | 502 → 504 | none | 68 → 72 |
| of them adults | 20 → 21 | 19 | 128 → 127 | | 21 → 22 |
| sub-adults | 18 → 12 | 2 → 5 | 34 → 29 | | 6 → 5 |
| juveniles | 160 → 196 | 174 → 159 | 340 → 347 | | 41 → 45 |

The Nano Cycle has no shrimp in this run. Day 365 unless a day is named.

**More than 2% moved:**

- **TAN of the Nano Cycle, +8%.** The only one that the film moves. Its faint film turns organics into ammonium close to where they gather. 0.002 mg/L is far below what a test kit shows, and no source is that fine.
- **The number of shrimp,** +16% in Medium Planted, −6% in the Bee Tank, +6% in the Warm Room. Not the film: the same runs with [the eggs of a clutch kept](#two-faults-of-the-colony-mended) and no film gave 222, 180 and 71.
  The difference of two means of 16 seeds scatters by 12%, 6% and 9%. Day 365 lies somewhere on a wave of young, and the number of the stages with it.
- **Pane of Medium Planted on day 365, TAN and nitrite of the Warm Room,** 2 to 3%. Less than twice their scatter, and they follow the shrimp.

A year from new with a fifth of the usual flow gives Medium Planted 0.34 g/m² of film, 0.39 if no shrimp ate it. With the filter off it is 0.65.

## Figures that moved elsewhere

| Figure | Before | Now | Why | Against its source |
|---|---:|---:|---|---|
| Peak TAN of the cycling study | 0.438 | 0.431 | A film stands in its calm tanks | No source |
| Peak nitrite of the cycling study | 2.30 | 2.27 | The same | No source |
| Error against the third aquarium of McKnight | 1.3227 | 1.3215 | The same | Nearer by a thousandth |
| Survival over the husbandry study, 6 plans | 0.36 to 0.38 | 0.33 to 0.36 | The clutches, and where the wave stands | No source |

None of the 67 ratings of the calibration changed. A year takes 2.9 to 3.5% more instructions than before.

## Two faults of the colony mended

- **A clutch keeps the number of eggs that it was laid with.** It was counted by the mean adult of the day on which it hatched, so shrimp that came to the tank changed eggs laid weeks before.
- **No adult counts for another.** For breathing and crowding, what one had in store beyond its full body made up for what another had not grown yet.

## Saves

Save files have schema 28. Files of schema 19 to 27 load, and start without a film. The first day after loading a year-old file of each starting tank goes as it did before: all readings agree to four digits, but in the Nano Cycle, where
a film begins, TAN is 0.0125 after 24 hours instead of 0.0123 mg/L. A film below zero, not a number, or heavier than the largest amount of any living matter is refused.

## Sources

All were read as excerpts of a search only, none in full.

- Keepers' guides on films and on flow in shrimp tanks: gensou.sg (four pages), gcshop-sg, vvanat.fr.
- [Lake Geneva, Journal of Limnology 2022](https://www.jlimnol.it/jlimnol/article/view/2048): the surface is patchy just above a wind of 1.5 m/s, and the smooth parts hold more organics.
- Liu and Dickhut 1998, Journal of Geophysical Research, on bays: the skin of the water thins with wind and holds more organic carbon.
- [Mountain lakes](https://pmc.ncbi.nlm.nih.gov/articles/PMC2955963/) and [Lake Baikal](https://pmc.ncbi.nlm.nih.gov/articles/PMC6266163/): more organic carbon in the skin than below it.
- Gas exchange under films: 23% less with natural surfactants and 62% in slicks, up to 54% at 8.5 m/s of wind, 10 to 50% in tanks, up to 80% for CO₂ and 60 to 90% for oxygen under pure layers.
  The search gave these together from [2021](https://nora.nerc.ac.uk/id/eprint/530955/1/s41598-021-92947-w.pdf), [PMC8245487](https://pmc.ncbi.nlm.nih.gov/articles/PMC8245487),
  [PMC7069489](https://pmc.ncbi.nlm.nih.gov/articles/PMC7069489) and [2018](https://www.frontiersin.org/journals/marine-science/articles/10.3389/fmars.2018.00457/pdf).
- [UF/IFAS](https://ask.ifas.ufl.edu/publication/IN1301/pdf): *Neocaridina davidi* eats biofilm.
- One thread of keepers about shrimp that hang from the surface. An anecdote.
