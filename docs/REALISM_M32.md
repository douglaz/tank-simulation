# What makes a colony come in waves, and what crowded the Cardinals

Two things looked odd. In the first year of a tank young shrimp nearly vanish in one month and are most of the colony three months later. And the Sulawesi Tank held 21 shrimp a liter.

**The waves remain, as strong as they were.** Their cause is known, but no source says how to mend it.
**The crowd of Cardinals is gone.** Young ones died too seldom, and the **Feed** button gave them five times what they eat. Both are mended.
**The plants of the Sulawesi Tank still grow.** They had lived on the food that was too much, so the tank now stands on planted soil and not on gravel.

**Since [M33](REALISM_M33.md#the-bed-of-the-sulawesi-tank) it stands on gravel again,** where its stems now live. The tables here are as M32 left them.

## What a keeper sees change

- **Feed gives small species a smaller pinch,** and the line that confirms a tap says how much: 0.004 g for Cardinals, 0.014 g for Bee shrimp, 0.02 g as before for *Neocaridina* and all larger species. The Care tab still gives any amount.
- **The Sulawesi Tank holds far fewer.** After a year it has 147 shrimp where it had 526, and 187 after two. Those longer than 5 mm, which are the ones that anybody sees, are 2.1 a liter where they were 7.0. 31 are grown, 1.3 a liter, a little more than keepers report.
- **Its stem plants grow** from 0.9 g to 1.6 g in a year, as they did. **Its bed is brown planted soil** where it was black gravel.
- **Its front pane stays clearer** for most of the year, 1.3 g/m² of algae on day 90 where it had 3.3. At the end of the year it is a little greener, 1.5 for 1.4.
- **Grown Cardinals live as long as before:** of the full-grown, half are alive after 257 days and nearly one in four after a year. More of the young die instead.
- **The Bee Tank holds fewer too,** 123 after a year where it had 182, and 16 grown ones for 21.
- **Tanks with *Neocaridina* are the same to the last digit.**

## What still looks wrong

- **Waves.** In Medium Planted 1% of the shrimp in sight are young on day 180, 65% on day 270 and 26% on day 365.
- **Stems on gravel with Cardinals starved,** until [M33](REALISM_M33.md) let their tissue thin. The figures of plants here are from before that.
- **The Sulawesi Tank goes on filling in its second year,** to 3.1 a liter in sight on day 730. The limit of 2.6 was set for one year. Since [M33](REALISM_M33.md#the-bed-of-the-sulawesi-tank), on gravel, it holds 1.8 after one and 2.7 after two.
- **A Sulawesi Tank that nobody feeds or cleans** has 10 shrimp left after a year, where there were 28. After two years it is empty on 2 of 16 seeds.

## The Cardinals

**What was wrong.** Small animals die more often, with mass to the −0.43 in tanks ([Lorenzen 1996](https://doi.org/10.1006/jfbi.1996.0192)). That is one line for species of all sizes. The model drew a line for each species from its own adult,
so a hatchling of a Cardinal died two fifths as often as one of a *Neocaridina* of the same weight would.

**What holds now.** Both ends are held by what is known best about them:

- a hatchling dies as its mass says on the line of all species, for nothing else is known of it;
- a full-grown shrimp dies at the chance of its profile, and more often with age, because keepers know how long it lives;
- between them the chance follows a straight line in the logarithms of mass and chance.

For *Neocaridina* this is the line that was there. No number was added. Age aside, a small one never dies less often than a grown one of its species. Only a made-up profile with very frail grown ones comes to that, and there the hatchling leaves the line.

**The whole line for all, tried first, killed grown Cardinals too young.** The tank held 5.4 a liter, 4.0 in sight. But half of the grown were dead after 131 days and one in fourteen saw another year, where keepers say one to two years.
The line comes from fish of 1 g and more, and what keepers see of the species itself weighs more.

**Species larger than *Neocaridina*** are four. Their grown ones die as before. The young of Amano, Red Nose and Mandarin need salt water and never grow up in a tank. That leaves the Princess Bee, whose hatchlings now die at 3.5% a day and not 3.7.

**How many are too many** was set from reports before the measurement: at most 2.6 a liter of those longer than 5 mm, the ten a US gallon at which guides stop. [M50](REALISM_M50.md#what-it-misses) raised the limit of the check to 3.3. It holds the mean of several seeds after a year, not each tank. Colonies in reports are smaller: about 50 grown ones and some young in 45 liters, 40 to 50 in 60, more than 60 in 54 after some years.
With this pinch, on soil, the tank had 2.1, 2.9 in the fullest of 16 seeds, and `cardinals_do_not_crowd_their_tank` in `crates/tank_harness/tests/growing_up.rs` is green and part of the usual run. On gravel it had 1.5, and 7.2 with 0.02 g.

### The ration

0.02 g a day is made for ten *Neocaridina*, which weigh nine times as much as ten Cardinals. Appetite goes with the metabolic rate, by mass to the 0.72, so the pinch does too, to the milligram.
It is what the keeper gives. The engine does not know it.

**Species larger than *Neocaridina* get no more than 0.02 g.** Amano would get 0.07 g, and the Nano Cycle cannot take that: TAN reaches 10 mg N/L there after day 60, where 0.02 g gives 0.08. On the 0.032 g of Red Nose 6 of 80 are left there on day 180, not 50 (8 seeds). In Medium Planted and the Warm Room as many grown ones live on the one as on the other.

A year of care, 16 seeds. The last row of each tank is what the page gave until now:

| Tank, food a day | In sight a liter, day 365, 730 | Alive on day 180, 365, 730 | Adults, fewest of any seed | Colonies lost in two years | Front pane day 30, 90, 180, 365, g/m² |
|---|---:|---:|---:|---:|---:|
| **Sulawesi Tank, 0.004 g, on soil** | **2.1**, 3.1 | 83, 147, 187 | 31, 26 | 0 | 0.47, 1.29, 1.61, 1.52 |
| 0.004 g, on gravel | 1.5, 1.9 | 78, 123, 123 | 24, 16 | 0 | 0.44, 1.23, 1.63, 1.74 |
| 0.02 g, five times the appetite, on gravel | 7.2, 6.1 | 90, 410, 407 | 119, 99 | 0 | 0.76, 3.29, 3.76, 2.03 |
| **Bee Tank, 0.014 g** | **2.0**, 1.8 | 86, 123, 112 | 16, 13 | 0 | 0.52, 0.68, 0.67, 0.58 |
| 0.02 g, 1.4 times the appetite | 2.4, 2.3 | 101, 180, 136 | 19, 12 | 0 | 0.52, 0.74, 0.64, 0.53 |

| Tank, food a day | TAN, nitrite, nitrate, mg N/L | Phosphate, mg P/L | Lowest and highest pH | Lowest oxygen, mg/L | Plants, g |
|---|---:|---:|---:|---:|---:|
| **Sulawesi Tank, 0.004 g, on soil** | 0.024, 0.044, 0.27 | 0.06 | 7.99, 8.56 | 7.85 | 1.59 |
| 0.004 g, on gravel | 0.020, 0.040, 0.25 | 0.06 | 7.98, 8.40 | 7.87 | 0.17 |
| 0.02 g, on gravel | 0.025, 0.046, 2.15 | 0.25 | 7.98, 8.65 | 7.77 | 1.59 |
| **Bee Tank, 0.014 g** | 0.033, 0.062, 1.48 | 0.19 | 6.06, 6.55 | 8.69 | 9.75 |
| 0.02 g | 0.036, 0.065, 2.23 | 0.26 | 6.04, 6.54 | 8.67 | 10.26 |

**Nobody starves.** Grown shrimp keep their full condition, and the Cardinals still hatch 650 young in a year. Most of those stay specks: 97 of the 147 are shorter than 5 mm.

### The bed of the Sulawesi Tank

On gravel the small pinch starved the stems before [M33](REALISM_M33.md), from 0.91 g to 0.17 in a year, for food was their only fertilizer. Fewer stems starved as fast, because the water is too lean for each of them.
Three ways were looked at in this order, and the first with a source that also works was taken:

1. **Richer water: no source.** Lake Matano holds less than 0.002 mg/L of nitrogen as nitrate and of phosphorus, the water of the page 0.10 and 0.02. One keeper of Cardinals measured 0.5 mg/L of nitrate, which is 0.11 of nitrogen, and less than 0.02 of phosphate.
   Guides and keepers of these shrimp say not to fertilize, or only before the shrimp come. So the water stays.
2. **Rosettes in place of stems: they died** until [M34](REALISM_M34.md). Keepers do grow *Cryptocoryne*, *Sagittaria* and dwarf sword plants with Cardinals. In the model rosettes can hardly use the carbon of water at pH 8.3, and gravel feeds no roots: 0.91 g becomes 0.26 in half a year. Java fern, *Anubias* and moss on rock are more usual, but the model has no such plants.
3. **Planted soil that has lost its acidity: taken.** It is the bed that the page calls "Aged planted soil", with nothing changed. The stems go from 0.91 g to 1.17 on day 180, 1.59 on day 365 on 16 seeds, and to 1.89 on day 730 on 4. TAN is 0.024 mg N/L for 0.020 on gravel with the same pinch, and the highest pH of the year 8.56 for 8.40, as the plants grow. Before, on gravel with 0.02 g, they were 0.024 and 8.64.

**The source for soil is thin.** One keeper tells of a planted tank with Sulawesi salt, nutrient soil under a cap, berried Cardinals and young. Another advises porous soil that is not active. Most guides ask for an inert bed and few plants, because active soil lowers the pH, which this soil does not do.
That the soil would work was seen in a trial before these two were searched for.

**All eleven lake species** were kept on it for two years with 4 seeds each. Every colony lives, no tank ends with less plant than it started with, and the mean pH of a day stays between 8.2 and 8.3. On gravel seven of them end with about a quarter of their plants or less.
The pH passes 8.5 for 149 hours of the year with Cardinals, where it did so for 688 before, and since [M33](REALISM_M33.md#hours-above-ph-85) on gravel for 217.

### Each cause alone

On the engine before, 16 seeds, all shrimp a liter on day 365:

| What was changed | A liter | Reported for *C. dennerli* |
|---|---:|---|
| Nothing | 20.6 | |
| **The young die as their mass says, the grown as their profile says** | **16.1** | One to two years, up to three |
| All die as their mass says | 5.4 | |
| Half and a fifth of the ration | 15.9, 8.5 | |
| Eggs of a clutch ×0.75, ×1.25 | 18.5, 20.7 | 8 to 14 in the description, 10 to 15 with keepers; the model has 12 |
| Twice the days between clutches | 18.5 | "Slow breeders" |
| 0.7 of the eggs hatch | 17.4 | |
| Eggs carried for a fifth longer | 20.3 | 28 to 35 days |
| A third more days to grow up | 19.2 | Four to five months to the adult size |
| Crowding slows breeding at a tenth, a thirtieth of the mass | 20.6, 19.0 | |
| Film shared by mass to the 0.72 | 27.9 | |
| Young of a night differ in pace | 20.8 | |

Crowding never slows them, because it counts mass, and 526 Cardinals weigh 1.4 g.

## The waves

**How strong they are** is one number, fixed before anything was measured: for each month of 30 days from day 181 to 360, the share of young among the shrimp above 5 mm; the largest less the smallest, in points, as the mean of 16 seeds. For the second year it is the same over twelve months.
Medium Planted has a swing of 72 ± 2, and 74 ± 1 in the second year. It does not fade in four years, so it is no echo of the ten shrimp from the shop but a cycle that the colony keeps up by itself.

**The cause: large shrimp find nearly all the film and crumbs when they are short.** Scarce food is shared by body mass. A crowd that has grown up holds the small ones back until it dies of age, then one crowd of young grows up together and does the same.
Models and fish show such cycles where one size outcompetes another ([de Roos, Persson and McCauley 2003](https://staff.fnwi.uva.nl/a.m.deroos/downloads/pdf_pubs/world/EcolLetters03.pdf)).

**The share stays at mass itself.** The ground that an animal searches grows with its mass to the 0.85 on a surface and to the 1.06 in the open, across species, and shrimp do both. No study of shrimp of one colony was found, so any number below 1 would have been picked for the look of the tank.
A share that calms the waves also leaves far too few medium and large ones.

**The ration is no excuse.** Waves come with half and with twice of it.

### Places that only the young reach

Keepers say that shrimplets live in moss, dense plants and between the grains of the bed. In a culture nine of ten young *N. davidi* lived on moss and about six of ten on other grounds. The model let every size reach the same film, so such places were built, measured and **dropped: they do not calm the waves.**

The form and its value were set beforehand. The film within reach on leaves and bed grows as the body gets shorter, as on surfaces that are fractal ([Morse and others 1985](https://doi.org/10.1038/314731a0)), with the length to the −0.29 to −0.62 that photographs of water plants give, and −0.45 as the value.
A hatchling then reaches all film on leaves where a grown *Neocaridina* reaches 45%. What lies beyond the reach of the grown is shared among the small.

Medium Planted, 16 seeds. Mixes are young / medium / large in %:

| Power of the length | Swing, first and second year | Day 365 | Days 180 to 365 | Days 366 to 730 | Alive on day 365 | Adults hatched there |
|---|---:|---:|---:|---:|---:|---:|
| None, as it is | 72, 74 | 26/47/26 | 49/22/29 | 34/38/28 | 221 | 22 |
| −0.29 | 75, 77 | 40/38/23 | 53/19/28 | 36/38/26 | 263 | 20 |
| −0.37 | 78, 75 | 30/48/22 | 52/21/27 | 33/39/28 | 252 | 19 |
| **−0.45** | **77, 77** | 29/47/23 | 52/22/26 | 35/39/26 | 252 | 18 |
| −0.53 | 78, 78 | 42/35/23 | 53/18/29 | 37/36/27 | 286 | 20 |
| −0.62 | 79, 77 | 38/41/21 | 55/18/27 | 38/36/26 | 278 | 19 |
| None, scarce food shared by mass to the 0.85 | 61, 55 | 59/23/18 | 57/18/25 | 43/35/22 | 330 | 21 |
| −0.29, the same | 54, 42 | 61/21/18 | 58/16/25 | 45/36/19 | 335 | 21 |
| −0.37, the same | 50, 44 | 62/20/18 | 57/17/26 | 44/36/20 | 337 | 22 |
| −0.45, the same | 50, 42 | 60/22/18 | 58/17/25 | 46/35/19 | 331 | 21 |
| −0.53, the same | 49, 43 | 59/23/18 | 58/18/24 | 45/35/21 | 333 | 21 |
| −0.62, the same | 49, 42 | 60/22/18 | 57/18/24 | 46/35/19 | 327 | 21 |

With the share at 0.85 the places take some 10 points more off, but three of five shrimp in sight are then young on day 365, which `a_mature_colony_is_seen_in_all_sizes` refuses.

**Why so little.** Over the second half of a year, in one seed, 40% of what the colony of Medium Planted eats is given food, 41% crumbs and 20% film. The film that only the small reach comes to 2%. Where every smaller shrimp reaches all film on leaves and bed, far outside the range, the swing is still 68 ± 4.
What the young lack is mostly crumbs, and the model says nothing of where those lie. It also keeps one film for a whole surface, so what the grown graze outside is missing in the gaps too.

Swing of the first and of the second year in the other tanks:

| | Bee Tank | Sulawesi Tank | Nano Cycle | Warm Room |
|---|---:|---:|---:|---:|
| As it is | 62, 67 | 19, 25 | 46, 52 | 37, 52 |
| Places at −0.29 | 63, 66 | 19, 27 | 47, 55 | 41, 51 |
| **−0.45** | 63, 69 | 19, 25 | 48, 50 | 42, 46 |
| −0.62 | 66, 69 | 19, 26 | 45, 53 | 41, 54 |
| Share at 0.85 alone | 65, 53 | 19, 27 | 40, 38 | 47, 51 |
| Share at 0.85 with −0.45 | 62, 50 | 18, 25 | 45, 42 | 37, 45 |

At −0.37 and −0.53 the swings differ by no more than 9 points from those of the next values.

### What else was tried

Each alone, Medium Planted, 16 seeds:

| What was changed | Swing | |
|---|---:|---|
| Scarce food shared by mass to the 0.72, 0.76, 0.80 | 14, 17, 27 | At 0.72 days 180 to 365 have 62% young, 26% medium and 12% large |
| Shared by mass to the 1.06 | 73 | |
| Young of a night differ in pace by 5, 8, 15% | 77, 75, 73 | Weights of siblings differ by 12 to 16% in cultured *Neocaridina heteropoda*, which 8% in pace gives. With 64 seeds 74 became 70, for 11% more work a year where 5% is the limit |
| The fast ones also find more film | 58, 64 seeds | Rests on whiteleg shrimp with too little time to eat; day 365 has 31% young, 32% medium and 37% large |
| First clutches of the bought females spread over 60 days | 75 | |
| Females lay only after a molt | 73 | |
| Given food shared by mass, not largest first | 75 | |
| Half and twice the ration | 73, 68 | |
| 0.2 and 0.5 of upkeep keep the weight, not 0.3 | 78, 65 | |
| A ration that grows with the colony | 36 | 13 shrimp a liter, up to 849: nobody is hungry, so nobody is held back |

**Do real colonies do this?** Partly, as far as was found. Recruits come in one season in the Tomoe River and in one to three episodes a year among *Caridina* of Hong Kong. One keeper's log goes from 12 shrimp to 85, then 180, then back to 150.
But a guide says that a healthy colony always shows every size. No count by size over a first year in a tank was found, so nobody can say how much of a swing of 72 is wrong.

**[M45](REALISM_M45.md) tried again,** with a ration for the colony that is there, slower growth in a crowd and the share at 0.85, in all combinations. None met the limits that were set for it, and the waves remain.

**The test for it is red.** The limits were set beforehand: a swing of at most 50 points, and the [bands of sizes](REALISM_M29.md) over days 181 to 360. The tank has 72, and 50% young, 22% medium and 29% large where 15 to 40, 35 to 60 and 15 to 40 are asked.
`young_do_not_come_in_waves` in `crates/tank_harness/tests/growing_up.rs` is left out of the usual run and named as red. The test of day 365 passed with its bands and seeds as they were; since [M50](REALISM_M50.md#the-check-of-the-sizes) it looks at years 2 and 3.

## Measures

The engine alone: a year of each starting tank with its usual filter, 16 seeds, 25% new water a week and **0.02 g of food a day in every tank**, which is five times the appetite in the Sulawesi Tank. What the page gives now is under [The ration](#the-ration). Means, before → now, where before is the end of M31. The Nano Cycle gets ten shrimp on day 60.
**Medium Planted, Nano Cycle and Warm Room did not move at all,** so they have one figure.
The Sulawesi Tank stands on gravel in these tables, as in those of the causes and the waves above, so that they show the engine alone.

| | Medium Planted | Bee Tank | Sulawesi Tank | Nano Cycle | Warm Room |
|---|---:|---:|---:|---:|---:|
| Alive on day 180 | 143 | 93 → 101 | 130 → 90 | 48 | 55 |
| Alive on day 270 | 299 | 129 → 138 | 360 → 224 | 66 | 64 |
| Alive on day 365 | 221 | 182 → 180 | 526 → 410 | 58 | 69 |
| A liter on day 365 | 5.3 | 7.5 → 7.4 | 20.6 → 16.1 | 6.4 | 3.2 |
| Longer than 5 mm, a liter | 1.9 | 2.5 → 2.4 | 7.0 → 7.2 | 3.3 | 1.8 |
| Young / medium / large, day 180, % | 1/50/49 | 0/55/45 → 6/52/42 | 28/67/4 → 30/64/6 | 8/70/22 | 6/44/50 |
| Day 270 | 65/8/26 | 32/21/47 → 42/16/42 | 40/49/11 → 31/55/14 | 30/34/36 | 11/33/56 |
| Day 365 | 26/47/26 | 52/17/31 → 40/29/31 | 67/20/13 → 56/29/15 | 20/39/40 | 17/32/51 |
| Days 180 to 365 | 49/22/29 | 36/23/41 → 38/21/41 | 52/37/11 → 39/48/13 | 27/35/38 | 14/34/52 |
| Days 366 to 730 | 34/38/28 | 38/34/28 → 37/34/29 | 75/16/10 → 65/20/16 | 32/34/33 | 22/36/42 |
| Swing of the young, first year | 72 | 55 → 62 | 36 → 19 | 46 | 37 |
| Second year | 74 | 69 → 67 | 31 → 25 | 52 | 52 |
| Adults | 23 | 21 → 19 | 128 → 119 | 14 | 22 |
| of them hatched there | 22 | 20 → 19 | 127 → 118 | 13 | 21 |
| Fewest adults of any seed | 14 | 16 → 12 | 119 → 99 | 10 | 15 |
| Shells a day of grown, sub-adult, young, day 336 to 365 | 0.8, 0.4, 45 | 0.8, 0.1, 34 → 0.7, 0.2, 32 | 4.6, 1.7, 46 → 4.1, 2.2, 23 | 0.5, 0.1, 8 | 0.5, 0.2, 5 |
| Work for a year | 0.0% | +0.2% | −0.7% | 0.0% | 0.0% |

The sizes go by the share of the full length of a species, as in [M29](REALISM_M29.md), so every Cardinal counts, for it hatches at a quarter of its length. The row of 5 mm goes by true length, as do all counts in sight a liter: a grown *Neocaridina* has 27.25 mm there, the mean of both sexes, and 24 mm in the mixes, the male that the page draws.

**Left alone, without food or new water,** alive on day 365, fewest adults of any seed: Medium Planted 48, 9; Bee Tank 25 → 19, 0; Sulawesi Tank 28 → 6, 0 on gravel and 10, 0 on soil; Warm Room 4, 0. The Nano Cycle starts without shrimp.

Water, plants and algae of the two tanks that moved:

| | Bee Tank | Sulawesi Tank |
|---|---:|---:|
| Carbon of plants, algae in a year, g | 6.26, 1.74 → 6.26, 1.75 | 2.16, 6.38 → 2.15, 6.57 |
| Plants, g | 10.26 | 1.61 → 1.59 |
| Front pane day 30, 90, 180, g/m² | 0.52, 0.72, 0.62 → 0.52, 0.74, 0.64 | 0.76, 3.29, 3.75 → 0.76, 3.29, 3.76 |
| Front pane day 365 | 0.53 | 1.35 → 2.03 |
| Lowest and highest pH | 6.04, 6.54 | 7.98, 8.64 → 7.98, 8.65 |
| Lowest oxygen, mg/L | 8.67 | 7.77 |
| TAN, nitrite, nitrate, mg N/L | 0.036, 0.066, 2.24 → 0.036, 0.065, 2.23 | 0.024, 0.042, 2.17 → 0.025, 0.046, 2.15 |
| Sub-adults, juveniles | 1, 160 → 4, 157 | 27, 371 → 35, 256 |

**Why they moved, and against which source:** all through the number of young that live. With 0.02 g the Sulawesi Tank is nearer to what keepers report as a whole, though not in what they can see at a year. The life of one grown Cardinal is where keepers put it.
The Bee Tank's changes lie within its scatter. The greener pane has no source. No rating or observation of the calibration moved, and the study reports are the same to the byte.

## Saves

The format is schema 29 as before. Two things that only a file can bring are treated differently:

- **Shrimp that an old file holds in no brood** now shed on days of their own, like all others, and not all on one night.
- **A file with more than 32 nights of shells for a stage is refused,** and so is one whose shells hold more than a tank may hold as fine detritus.

## Sources

All were read as excerpts of a search only, none in full.

- Deaths by size: Lorenzen 1996. Ground searched: Pawar, Dell and Savage 2012, [doi:10.1038/nature11131](https://doi.org/10.1038/nature11131).
- *Caridina dennerli*: its description, von Rintelen and Cai 2009; keepers' guides on eggs, days, colonies and age; colonies in threads of [garnelenforum.de](https://www.garnelenforum.de/board/threads/sulawesigarnelen.118256/) ([another](https://www.garnelenforum.de/board/threads/mein-54liter-sulawesibecken-kardinalsgarnelen.89067/)) and [aquariumforum-ost.de](https://aquariumforum-ost.de/forum/index.php?thread/12189-sulawesibecken-mit-kardinalsgarnelen-und-tylos/).
- Water of the lakes: phosphate below 50 nM and nitrate below 100 nM in Lake Matano ([a review of its microbes](https://pmc.ncbi.nlm.nih.gov/articles/PMC4928248/), Crowe and others 2011 at second hand); both below 5 µM in [Lake Towuti](https://bg.copernicus.org/articles/17/1955/2020/).
- Fertilizer, plants and beds with Cardinals: [my-fish.org](https://my-fish.org/my-fishothek/caridina-dennerli-kardinalsgarnele/), [aquasabi](https://www.aquasabi.com/aquascaping-wiki_invertebrate_shrimp-in-a-planted-tank), [sulawesikeepers.org](https://sulawesikeepers.org/what-is-so-difficult-about-keeping-sulawesi-shrimps/), [shrimpkeepers.com](https://www.shrimpkeepers.com/guides/sulawesi/), [flowgrow](https://www.flowgrow.de/threads/planung-eines-sulawesi-becken.30732/).
  For soil: [a planted tank](https://plantedtank.net/forums/88-shrimp-other-invertebrates/744193-planted-sulawesi-tank.html), [soil that is not active](https://www.wirbellotse.de/thread/2253-welcher-bodengrund-und-welchen-filter-f%C3%BCr-kardinalsgarnelen/).
- Young on moss: [Vazquez and others 2022](https://doi.org/10.1111/are.15812). Grown *N. davidi* sit in moss as well, 82% of all in some shelter ([Nauplius 31, 2023](https://www.scielo.br/j/nau/a/PwFWjsCR64qPNSfGgYPK3xv/?lang=en)), so it is no place of the young alone.
- Where young and grown live: juveniles of a Brazilian *Palaemon* in banks of water grass and egg-bearing females elsewhere; only juvenile atyids buried in the gravel of rivers on Guam. Small *Palaemonetes pugio* were found farther from structure than large ones, so not all agree. No width of gaps in moss for shrimp was found.
- Surface by body length: Morse and others 1985; a review of water plants with fractal dimensions from 1.29 to 1.62; body sizes on pond plants, [McAbendroth and others 2005](https://doi.org/10.1111/j.0030-1299.2005.13804.x).
- Cycles of sizes: de Roos, Persson and McCauley 2003, a review in Ecology Letters 6. Refuges are not always calming: they made the cycles of a cannibal fish shorter and more like cohorts.
- Spread of weights: a study of *Neocaridina heteropoda* in culture; *Litopenaeus vannamei* with six and with two hours to eat.
- Colonies over time: Mitsugi and Suzuki 2018 on the Tomoe River; Schoolmann and Arndt 2018 on the Gillbach, with about two generations a year; a study of *Caridina* in Hong Kong streams; a keeper's log and guides.
